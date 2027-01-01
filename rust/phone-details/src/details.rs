//! The object that holds the history of one Fonso: what is asked, what comes back, and what stays.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use alfonso_chat::transcript::FonsoPaused;
use phone_board::OwnWords;
use phone_merge::{FonsoId, QuestionId};
use serde_json::json;

use crate::{
    asking::{
        Asked, Habits, NOT_UNDERSTOOD, Next, Omit, PAGE, Pages, Request, RequestId, Tab, What,
    },
    joined::{Joined, Key},
    json::Unexpected,
    reply::{self, Now, Reply},
    rows::{ClosedAsk, Event, WorkKey, WorkKind},
    work::{Listed, Told, Work},
};

/// The history of one Fonso, as far as it was read.
///
/// It says what to ask and takes what comes back. What it shows are the three pages [`work`](Self::work),
/// [`asks`](Self::asks) and [`timeline`](Self::timeline), and the cards behind them. Two pages that are equal look the same,
/// so a caller finds what has changed by comparing.
#[derive(Clone, Debug)]
pub struct Details {
    pub(crate) fonso: FonsoId,
    limit: u8,
    pub(crate) chosen: Option<WorkKind>,
    /// The places of the work. What it says is in [`copies`](Self::copies).
    pub(crate) work: Joined<WorkKey, ()>,
    pub(crate) asks: Joined<QuestionId, Arc<ClosedAsk>>,
    pub(crate) timeline: Joined<Arc<str>, Arc<Event>>,
    pub(crate) copies: HashMap<WorkKey, Copy>,
    pub(crate) top: Top,
    turn_paused: Option<FonsoPaused>,
    /// The whole requests, as far as they are known. `None` for a work that has none.
    pub(crate) requests: HashMap<WorkKey, Option<OwnWords>>,
    pub(crate) on_their_way: Vec<Asked>,
    /// The number of the next request.
    next: u64,
}

/// What an answer has said about one piece of work of the list, or about one that has started some of it.
#[derive(Clone, Debug)]
pub(crate) struct Copy {
    /// The number of the request with that answer. Of two copies, the one with the higher number counts.
    pub asked: u64,
    pub work: Arc<Work>,
    /// It ran or was paused by its last copy, and a later answer says that it doesn't and isn't any more.
    pub is_lost: bool,
    /// It was asked for by itself since it was lost.
    is_checked: bool,
}

/// The current work above the dated history.
#[derive(Clone, Debug, Default)]
pub(crate) struct Top {
    pub asked: u64,
    /// The one kind that was asked for.
    pub kind: Option<WorkKind>,
    pub now: Now,
    /// The work of the three lists by its key.
    by_key: HashMap<WorkKey, (Listed, Arc<Work>)>,
}

impl Top {
    fn new(asked: u64, kind: Option<WorkKind>, mut now: Now) -> Self {
        let occupied: HashSet<&WorkKey> = now
            .running
            .iter()
            .chain(&now.paused)
            .map(|work| &work.key)
            .collect();
        if let Some(waiting) = &mut now.waiting {
            waiting.retain(|work| {
                !occupied.contains(&work.key)
                    && kind.as_ref().is_none_or(|kind| *kind == work.key.kind)
            });
        }
        let waiting = now
            .waiting
            .iter()
            .flatten()
            .map(|work| (Listed::Waiting, work));
        let running = now.running.iter().map(|work| (Listed::Running, work));
        let paused = now.paused.iter().map(|work| (Listed::Paused, work));
        let by_key = (running.chain(paused).chain(waiting))
            .map(|(listed, work)| (work.key.clone(), (listed, work.clone())))
            .collect();
        Self {
            asked,
            kind,
            now,
            by_key,
        }
    }

    pub(crate) fn has(&self, key: &WorkKey) -> bool {
        self.by_key.contains_key(key)
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = &WorkKey> {
        self.by_key.keys()
    }

    pub(crate) fn get(&self, key: &WorkKey) -> Option<&(Listed, Arc<Work>)> {
        self.by_key.get(key)
    }

    /// Whether work of this kind would be named if it ran. `None` stands for all kinds.
    pub(crate) fn covers(&self, kind: Option<&WorkKind>) -> bool {
        !self.now.is_cut && (self.kind.is_none() || self.kind.as_ref() == kind)
    }
}

impl Details {
    /// Nothing is known yet, and all kinds of work are chosen.
    pub fn new(fonso: FonsoId) -> Self {
        Self {
            fonso,
            limit: PAGE,
            chosen: None,
            work: Joined::new(),
            asks: Joined::new(),
            timeline: Joined::new(),
            copies: HashMap::new(),
            top: Top::default(),
            turn_paused: None,
            requests: HashMap::new(),
            on_their_way: Vec::new(),
            next: 1,
        }
    }

    /// Pages of another length than the app has, for tests. The computers take 1 to 50.
    #[doc(hidden)]
    pub fn with_limit(mut self, limit: u8) -> Self {
        self.limit = limit;
        self
    }

    /// The Fonso whose history it is.
    pub fn fonso(&self) -> &FonsoId {
        &self.fonso
    }

    /// The request for the newest page of all three lists. `None` while one is on its way.
    pub fn newest(&mut self, habits: &Habits) -> Option<Request> {
        let will_do = |asked: &Asked| match &asked.what {
            What::Pages(pages) => {
                pages.older.is_none()
                    && pages.kind == self.chosen
                    && self.work.wants(asked.number)
                    && self.asks.wants(asked.number)
                    && self.timeline.wants(asked.number)
            }
            What::One(_) => false,
        };
        if self.on_their_way.iter().any(will_do) {
            return None;
        }
        Some(self.ask_pages(None, habits))
    }

    /// The request for the rows below the last one of a list. `None` if there is nothing below, if nobody knows how to
    /// go on until the newest page was read, or while they are on their way.
    pub fn older(&mut self, tab: Tab, habits: &Habits) -> Option<Request> {
        let cursor = self.cursor(tab)?.clone();
        if self.is_older_on_its_way(tab) {
            return None;
        }
        Some(self.ask_pages(Some((tab, cursor)), habits))
    }

    /// Chooses one kind of work, or all with `None`, and gives the request for it. `None` if it's chosen already.
    ///
    /// The rows of that kind which are here already stay until the answer comes. Then the list begins anew, because the way
    /// on that a computer names holds only for the kinds that were asked for.
    pub fn choose(&mut self, kind: Option<WorkKind>, habits: &Habits) -> Option<Request> {
        if self.chosen == kind {
            return None;
        }
        self.chosen = kind;
        self.work.begin_anew();
        self.work.is_known = false;
        if let Some(kind) = &self.chosen {
            // Nobody knows of which kind a row is that can't be read.
            (self.work.slots)
                .retain(|slot| matches!(&slot.key, Key::Row(key) if key.kind == *kind));
            let mut top = std::mem::take(&mut self.top);
            top.now.running.retain(|work| work.key.kind == *kind);
            top.now.paused.retain(|work| work.key.kind == *kind);
            if let Some(waiting) = &mut top.now.waiting {
                waiting.retain(|work| work.key.kind == *kind);
            }
            top.now.unreadable.clear();
            self.top = Top::new(top.asked, top.kind, top.now);
        }
        self.tidy();
        self.newest(habits)
    }

    /// The Fonso is on another computer now, which has its own history of it. What is here stays until the newest page of
    /// that computer replaces it, and answers that are still on their way from the old one are ignored.
    pub fn moved(&mut self) {
        self.on_their_way.clear();
        self.turn_paused = None;
        self.work.begin_anew();
        self.asks.begin_anew();
        self.timeline.begin_anew();
        self.work.is_known = false;
        self.asks.is_known = false;
        self.timeline.is_known = false;
    }

    /// Whether the latest reading says the Fonso's own turn has paused, not its delegated work.
    pub fn turn_paused(&self) -> Option<FonsoPaused> {
        self.turn_paused
    }

    /// The request for the whole text with which a work was given away, for its card. `None` if the text is here, if there
    /// is none, or while it's on its way.
    pub fn whole_request(&mut self, key: &WorkKey) -> Option<Request> {
        if self.requests.contains_key(key) || self.is_one_on_its_way(key) {
            return None;
        }
        Some(self.ask_one(key.clone()))
    }

    /// A request that finds out what has become of a work, or `None` if nothing is unclear.
    ///
    /// When a long work ends that began before everything on the newest page, no page says how: its row was read long ago,
    /// and only the list of running work lacks it now. Its row says [`Unknown`](crate::Doing::Unknown) then. Each such work
    /// is asked for once, and once more only after [`gave_up`](Self::gave_up). There's one at a time.
    pub fn next_check(&mut self) -> Option<Request> {
        if (self.on_their_way.iter()).any(|asked| matches!(asked.what, What::One(_))) {
            return None;
        }
        let shown = self.others();
        let key = shown
            .into_iter()
            .map(|placed| placed.work.key.clone())
            .find(|key| {
                (self.copies.get(key)).is_some_and(|copy| copy.is_lost && !copy.is_checked)
            })?;
        self.copies.get_mut(&key)?.is_checked = true;
        Some(self.ask_one(key))
    }

    /// Takes the answer to a request. `false` if nobody waits for it any more; then nothing has changed.
    ///
    /// # Errors
    ///
    /// [`Unexpected`] if the answer isn't one. All that was here stays, and the request isn't on its way any more.
    pub fn answered(
        &mut self,
        id: RequestId,
        answer: &[u8],
        habits: &mut Habits,
    ) -> Result<bool, Unexpected> {
        let Some(asked) = self.take(id) else {
            return Ok(false);
        };
        match asked.what {
            What::One(key) => self.take_one(asked.number, key, answer)?,
            What::Pages(pages) => {
                let reply = reply::details(answer, pages.is_newest_of(Tab::Work))?;
                if pages.omit {
                    habits.omit = Omit::Takes;
                } else if pages.refused_with_omit && habits.omit == Omit::Untried {
                    habits.omit = Omit::Refuses;
                }
                self.take_pages(asked.number, &pages, reply);
            }
        }
        self.tidy();
        Ok(true)
    }

    /// Takes the refusal of a request, with the code that the computer gives as its reason.
    pub fn refused(&mut self, id: RequestId, code: &str, habits: &Habits) -> Next {
        let Some(asked) = self.take(id) else {
            return Next::Nothing;
        };
        let What::Pages(pages) = asked.what else {
            return Next::NotRead;
        };
        if code != NOT_UNDERSTOOD {
            return Next::NotRead;
        }
        if pages.omit && habits.omit != Omit::Takes {
            // An older computer doesn't know the member. Whether it was that or the cursor shows when the same is asked
            // without it.
            return Next::Ask(self.send(What::Pages(Pages {
                omit: false,
                refused_with_omit: true,
                ..pages
            })));
        }
        let Some((tab, cursor)) = pages.older else {
            return Next::NotRead;
        };
        // After an update of the computer, or a move of the Fonso, the way on isn't known there. Only a newest page has a new
        // one, and it's asked without a cursor, so this happens once.
        if self.cursor(tab) != Some(&cursor) || (tab == Tab::Work && pages.kind != self.chosen) {
            return Next::Nothing;
        }
        match tab {
            Tab::Work => self.work.begin_anew(),
            Tab::Asks => self.asks.begin_anew(),
            Tab::Timeline => self.timeline.begin_anew(),
        }
        self.newest(habits).map_or(Next::Nothing, Next::Ask)
    }

    /// The request will never bring anything, and neither will the same one later.
    pub fn is_over(&mut self, id: RequestId) {
        self.take(id);
    }

    /// The request got no answer, and none is expected any more. The same one can bring something later.
    pub fn gave_up(&mut self, id: RequestId) {
        if let Some(asked) = self.take(id)
            && let What::One(key) = asked.what
            && let Some(copy) = self.copies.get_mut(&key)
        {
            // Nobody has said what became of the work. Otherwise its row would say "unknown" for as long as the page lives.
            copy.is_checked = false;
        }
    }

    fn take(&mut self, id: RequestId) -> Option<Asked> {
        let index = (self.on_their_way.iter()).position(|asked| asked.number == id.0)?;
        Some(self.on_their_way.remove(index))
    }

    fn cursor(&self, tab: Tab) -> Option<&Arc<str>> {
        match tab {
            Tab::Work => self.work.cursor.as_ref(),
            Tab::Asks => self.asks.cursor.as_ref(),
            Tab::Timeline => self.timeline.cursor.as_ref(),
        }
    }

    pub(crate) fn is_older_on_its_way(&self, tab: Tab) -> bool {
        let Some(cursor) = self.cursor(tab) else {
            return false;
        };
        self.on_their_way.iter().any(|asked| match &asked.what {
            What::Pages(pages) => (pages.older.as_ref())
                .is_some_and(|(older, asked)| *older == tab && asked == cursor),
            What::One(_) => false,
        })
    }

    pub(crate) fn is_newest_on_its_way(&self, tab: Tab) -> bool {
        self.on_their_way.iter().any(|asked| match &asked.what {
            What::Pages(pages) => {
                pages.is_newest_of(tab) && (tab != Tab::Work || pages.kind == self.chosen)
            }
            What::One(_) => false,
        })
    }

    pub(crate) fn is_one_on_its_way(&self, key: &WorkKey) -> bool {
        (self.on_their_way.iter()).any(|asked| matches!(&asked.what, What::One(one) if one == key))
    }

    fn ask_pages(&mut self, older: Option<(Tab, Arc<str>)>, habits: &Habits) -> Request {
        self.send(What::Pages(Pages {
            kind: self.chosen.clone(),
            older,
            omit: habits.omit != Omit::Refuses,
            refused_with_omit: false,
        }))
    }

    fn ask_one(&mut self, key: WorkKey) -> Request {
        self.send(What::One(key))
    }

    fn send(&mut self, what: What) -> Request {
        let number = self.next;
        self.next += 1;
        let (operation, params) = match &what {
            What::Pages(pages) => ("agent.details", pages.params(&self.fonso, self.limit)),
            What::One(key) => ("work.row", json!({"id": &*key.id}).to_string()),
        };
        self.on_their_way.push(Asked { number, what });
        Request {
            id: RequestId(number),
            operation,
            params,
        }
    }

    fn take_one(&mut self, asked: u64, key: WorkKey, answer: &[u8]) -> Result<(), Unexpected> {
        let (work, request) = reply::one_work(answer)?;
        // The question has only the id, and work of another kind can have the same.
        if work.key != key {
            return Err(Unexpected::new("the work is another one"));
        }
        let request = match request {
            Told::Words(words) => Some(words),
            Told::NotThere | Told::Unreadable => None,
        };
        if self.copies.contains_key(&key) {
            self.learn(asked, Arc::new(work));
        }
        self.requests.insert(key, request);
        Ok(())
    }

    fn take_pages(&mut self, asked: u64, pages: &Pages, reply: Reply) {
        for (key, told) in reply.requests {
            match told {
                Told::Words(words) => {
                    self.requests.insert(key, Some(words));
                }
                // When it wasn't asked for, it can still be there.
                Told::NotThere if !pages.omit => {
                    self.requests.entry(key).or_insert(None);
                }
                Told::NotThere | Told::Unreadable => {}
            }
        }
        let older = |tab| {
            (pages.older.as_ref()).and_then(|(older, cursor)| (*older == tab).then_some(cursor))
        };
        // An answer about another kind than the chosen one says nothing that could be shown.
        if pages.kind == self.chosen {
            let is_taken = match older(Tab::Work) {
                Some(cursor) => self.work.take_older(cursor, reply.work),
                None if self.work.wants(asked) => {
                    self.turn_paused = reply.turn_paused;
                    self.work.take_newest(asked, reply.work);
                    true
                }
                None => false,
            };
            if is_taken {
                for work in reply.works {
                    self.learn(asked, work);
                }
                if let Some(mut now) = reply.now.filter(|_| self.top.asked < asked) {
                    if older(Tab::Work).is_some() && now.waiting.is_none() {
                        // Older work may repeat the running lists without saying anything about waiting work.
                        now.waiting.clone_from(&self.top.now.waiting);
                        now.waiting_counts.clone_from(&self.top.now.waiting_counts);
                    }
                    self.take_now(asked, now);
                }
            }
        }
        match older(Tab::Asks) {
            Some(cursor) => {
                self.asks.take_older(cursor, reply.asks);
            }
            None if self.asks.wants(asked) => self.asks.take_newest(asked, reply.asks),
            None => {}
        }
        match older(Tab::Timeline) {
            Some(cursor) => {
                self.timeline.take_older(cursor, reply.timeline);
            }
            None if self.timeline.wants(asked) => self.timeline.take_newest(asked, reply.timeline),
            None => {}
        }
    }

    /// Keeps the newer copy of a work.
    fn learn(&mut self, asked: u64, work: Arc<Work>) {
        let old = self.copies.get(&work.key);
        if old.is_some_and(|old| old.asked > asked) {
            return;
        }
        let copy = Copy {
            asked,
            is_lost: false,
            is_checked: old.is_some_and(|old| old.is_checked),
            work,
        };
        self.copies.insert(copy.work.key.clone(), copy);
    }

    /// Takes the current lists and finds work that has left them without a word.
    fn take_now(&mut self, asked: u64, now: Now) {
        let top = Top::new(asked, self.chosen.clone(), now);
        let former = std::mem::replace(&mut self.top, top);
        for (key, (_, work)) in &former.by_key {
            if let Some(copy) = self.copies.get_mut(key) {
                if copy.asked < former.asked {
                    copy.asked = former.asked;
                    copy.work = work.clone();
                }
                copy.is_lost |= copy.asked < asked;
            }
        }
        for (key, copy) in &mut self.copies {
            if self.top.has(key) {
                copy.is_lost = false;
                copy.is_checked = false;
                continue;
            }
            copy.is_lost |= copy.asked < asked
                && copy.work.says_it_is_listed()
                && self.top.covers(Some(&key.kind));
            // An end stays an end, whatever has left which list.
            copy.is_lost &= copy.work.how_ended().is_none();
        }
    }

    /// Drops what no row needs any more: copies of work that is neither in the list nor has started something there, and
    /// their whole requests.
    fn tidy(&mut self) {
        let listed = self.work.slots.iter().filter_map(|slot| match &slot.key {
            Key::Row(key) => Some(key),
            Key::Unreadable(..) => None,
        });
        let on_top = self.top.by_key.keys();
        let mut needed: HashSet<WorkKey> = HashSet::new();
        for key in listed.chain(on_top) {
            let mut key = key.clone();
            while needed.insert(key.clone()) {
                let copy = self.copies.get(&key).map(|copy| &copy.work);
                let work = copy.or_else(|| self.top.get(&key).map(|(_, work)| work));
                match work.and_then(|work| work.parent.as_ref()) {
                    Some((parent, _)) => key = parent.clone(),
                    None => break,
                }
            }
        }
        self.copies.retain(|key, _| needed.contains(key));
        self.requests.retain(|key, _| needed.contains(key));
    }
}
