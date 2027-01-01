//! The object that holds everything: what each computer has said, what the person does, and the one list that comes out.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::Arc;

use phone_changes::{AllRead, HowRead, Owed};
use phone_views::{ComputerKey, ComputerName, FonsoId, Millis};
use serde_json::json;

use crate::held::{Held, Mute, Sender, SenderKind, Sent, State, read_answer, read_frame};
use crate::json::Unexpected;
use crate::lane::{By, Lane};
use crate::limits::{FIRST_UNREAD, NAMED};
use crate::marks::Mark;
use crate::rows::{
    CanMute, Does, Full, MuteKey, Muted, NoticeKey, NoticeKind, Opened, Page, ReadUpTo, Resolved,
    Row, Told, Who,
};
use crate::search::{Search, Step};

/// Names a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(u64);

/// Names a watch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchId(u64);

/// Names an "Unmute".
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnmuteId(u64);

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its key.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// The session with it, by a number that never comes twice.
    pub session: Option<u64>,
    /// Without a session: there may be one within seconds.
    pub may_come: bool,
    /// It has both operations for this phone. `None` while nobody can say it.
    pub offers: Option<bool>,
}

/// Something that a computer is owed. Everything that isn't about a notice is passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwedHere {
    /// The computer.
    pub computer: ComputerKey,
    /// What.
    pub what: Owed,
    /// The computer has it.
    pub is_heard: bool,
}

/// A computer has refused something that it was owed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedHere {
    /// Rises with each refusal.
    pub nth: u64,
    /// The computer.
    pub computer: ComputerKey,
    /// What.
    pub what: Owed,
    /// With which code.
    pub code: Arc<str>,
}

/// Something to be done, in the order in which it comes out.
#[derive(Clone, Debug, PartialEq)]
#[must_use = "nothing is read or changed before this is done"]
pub enum Order {
    /// Ask [`LIST`](crate::LIST). It comes back in [`Notices::heard`], once.
    Ask {
        /// For that.
        id: AskId,
        /// The computer.
        computer: ComputerKey,
        /// The parameters, as JSON.
        params: String,
    },
    /// Open [`WATCH`](crate::WATCH). It comes back in [`Notices::told`], and its end in [`Notices::watch_ended`].
    Watch {
        /// For that.
        id: WatchId,
        /// The computer.
        computer: ComputerKey,
        /// The parameters, as JSON.
        params: String,
    },
    /// The computer has to hear this some time. Nobody waits for it, and it comes back in [`Notices::are_owed`].
    Owe {
        /// The computer.
        computer: ComputerKey,
        /// What.
        what: Owed,
    },
    /// Take a mute back, once. It comes back in [`Notices::unmuted`].
    Unmute {
        /// For that.
        id: UnmuteId,
        /// The computer.
        computer: ComputerKey,
        /// The number of the mute there.
        mute: i64,
    },
    /// The person has the list in front, and this is what a computer has just said of its notices.
    Saw(Saw),
}

/// What the newest page of a computer says about its notices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saw {
    /// The computer.
    pub computer: ComputerKey,
    /// When the list was asked for.
    pub asked: Millis,
    /// The notices on it that don't wait for the person any more.
    pub settled: Vec<i64>,
    /// Those that wait, and those of which nobody can say it.
    pub waiting: Vec<i64>,
    /// A notice that has changed at this moment or later would stand on it. The lowest number when no older page follows, and `None` when a
    /// row on it can't be read.
    pub back_to: Option<Millis>,
}

/// How a question or a watch has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// The whole answer.
    Answer(&'a [u8]),
    /// The computer has refused, with this code.
    Refused(&'a str),
    /// Nothing has come.
    NoAnswer,
}

/// How an "Unmute" has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The computer has done it.
    Done,
    /// It has refused.
    Refused,
    /// It surely never left the phone.
    NotSent,
    /// Nobody knows.
    NotKnown,
}

/// The code with which a computer says that a notice is gone.
const NOT_FOUND: &str = "notice.not_found";
/// The one for a mute that isn't possible.
const MUTE_INVALID: &str = "notice.mute_invalid";
/// The one for a cursor that leads nowhere any more.
const CURSOR_INVALID: &str = "notice.cursor_invalid";

/// The notices of all computers of a person.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Notices {
    language: phone_causes::Language,
    lanes: Vec<Lane>,
    names: BTreeMap<FonsoId, Arc<str>>,
    is_open: bool,
    /// The app is in front.
    is_seen: bool,
    opened: Option<Open>,
    search: Option<Search>,
    unmutes: BTreeMap<MuteKey, Unmuting>,
    told: Option<Told>,
    /// What the lanes were told of last.
    owed: Vec<OwedHere>,
    refusals: u64,
    /// The page may look different than when it was asked for last.
    has_news: bool,
    orders: Vec<Order>,
    last: u64,
}

/// The notice in the place of the list.
#[derive(Debug)]
struct Open {
    key: NoticeKey,
    row: Arc<Held>,
    /// The version of which the computer was told that it's read. A refusal doesn't lead to another try.
    read: Option<Millis>,
}

/// How far an "Unmute" is.
#[derive(Clone, Copy, Debug)]
enum Unmuting {
    UnderWay(UnmuteId),
    /// It has ended at this moment. A list that was asked for after it says what counts.
    Ended {
        at: Millis,
        /// Nobody knows whether it was done.
        is_unknown: bool,
    },
}

impl Notices {
    /// Rebuild the words without asking the computer again or moving an open notice.
    pub fn set_language(&mut self, language: phone_causes::Language) {
        if self.language != language {
            self.language = language;
            self.has_news = true;
        }
    }
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    // What is around it

    /// The paired computers, in the order of pairing. One that is gone takes everything with it that it said. With the end of a session,
    /// every question and watch in it has ended, too.
    pub fn set_computers(&mut self, computers: Vec<Computer>) {
        if self.lanes.iter().map(|lane| &lane.computer).eq(&computers) {
            return;
        }
        self.has_news = true;
        let mut old = std::mem::take(&mut self.lanes);
        for computer in computers {
            let known = old
                .iter()
                .position(|lane| lane.computer.key == computer.key);
            let Some(at) = known else {
                let mut lane = Lane::new(computer);
                lane.begins();
                self.lanes.push(lane);
                continue;
            };
            let mut lane = old.remove(at);
            if lane.computer.session != computer.session {
                lane.has_lost_its_session();
                lane.begins();
                if let Some(search) = &mut self.search
                    && search.key.computer == computer.key
                {
                    search.has_lost_its_question();
                    search.pause = Default::default();
                }
            }
            lane.offers = computer.offers.or(lane.offers);
            if lane.offers == Some(false) {
                lane.forgets();
            }
            lane.computer = computer;
            self.lanes.push(lane);
        }
        let is_paired = |key: &ComputerKey| self.lanes.iter().any(|lane| lane.computer.key == *key);
        self.unmutes.retain(|mute, _| is_paired(&mute.computer));
        // One that was just paired hasn't heard of it.
        self.lays_over();
        self.looks_whether_it_can_be_there();
    }

    /// The Fonsos' names on this phone.
    pub fn set_names(&mut self, names: BTreeMap<FonsoId, Arc<str>>) {
        self.names = names;
        self.has_news = true;
    }

    /// Everything about notices that computers are owed, or have heard since the start of the app.
    pub fn are_owed(&mut self, owed: Vec<OwedHere>) {
        if self.owed != owed {
            self.owed = owed;
            self.has_news = true;
            self.lays_over();
        }
    }

    fn lays_over(&mut self) {
        for lane in &mut self.lanes {
            let its = self
                .owed
                .iter()
                .filter(|its| its.computer == lane.computer.key);
            let marks = its.filter_map(|its| match its.what {
                Owed::NoticeRead { notice } => Some((notice, Mark::Read, its.is_heard)),
                Owed::NoticeDismissed { notice } => Some((notice, Mark::PutAway, its.is_heard)),
                _ => None,
            });
            let has_heard = lane.marks.are(marks);
            let its = self
                .owed
                .iter()
                .filter(|its| its.computer == lane.computer.key);
            let through = its.filter_map(|its| match &its.what {
                Owed::NoticesRead(all) => {
                    let unanswered = match all.how {
                        HowRead::Unanswered(times) => times,
                        _ => 0,
                    };
                    Some((all.through, its.is_heard, unanswered))
                }
                _ => None,
            });
            let has_ended = lane.marks.are_read_through(through.max());
            if has_heard || has_ended {
                lane.has_heard_of_something();
            }
            // The list says what is unread now and which alerts are over, and nobody waits for the watch with that.
            lane.must_read |= has_ended;
            lane.said_of_all = None;
            if lane.newest.is_none() {
                lane.marks.everything_is_known();
            }
            let rows = lane.rows().map(|row| (row.id, row.updated_at));
            let mut rows: Vec<_> = rows.collect();
            if let Some(opened) = &self.opened
                && opened.key.computer == lane.computer.key
            {
                rows.push((opened.row.id, opened.row.updated_at));
            }
            for (id, updated_at) in rows {
                lane.marks.sees(id, updated_at);
            }
        }
        // It was put away in another place of the app.
        if let Some(opened) = &self.opened
            && let Some(lane) = self.lane_of(&opened.key.computer)
            && lane.is_hidden(&opened.row)
        {
            self.opened = None;
        }
    }

    /// The last things that computers have refused of that.
    pub fn were_refused(&mut self, refused: &[RefusedHere]) {
        let known = self.refusals;
        for its in refused.iter().filter(|its| its.nth > known) {
            self.refusals = its.nth;
            self.has_news = true;
            self.was_refused(its);
        }
    }

    fn was_refused(&mut self, its: &RefusedHere) {
        if matches!(its.what, Owed::NoticesRead(_)) {
            // They are unread again, as the computer has them.
            if let Some(lane) = self.lane_mut(&its.computer) {
                lane.must_read = true;
            }
            return;
        }
        let (notice, is_a_wish) = match its.what {
            // The person hasn't asked for it, so they aren't told.
            Owed::NoticeRead { notice } => (notice, false),
            Owed::NoticeDismissed { notice } | Owed::NoticeMuted { notice, .. } => (notice, true),
            _ => return,
        };
        let Some(lane) = self.lane_mut(&its.computer) else {
            return;
        };
        lane.must_read = true;
        let is_gone = &*its.code == NOT_FOUND;
        if is_gone {
            lane.loses(notice);
        }
        if !self.is_open {
            return;
        }
        let was_open = is_gone && self.has_open(&its.computer, notice);
        if was_open {
            self.opened = None;
        }
        self.told = match &*its.code {
            NOT_FOUND if is_a_wish || was_open => Some(Told::NotThere),
            NOT_FOUND => return,
            _ if !is_a_wish => return,
            MUTE_INVALID => Some(Told::NotMuted),
            _ => Some(Told::NotChanged),
        };
    }

    fn has_open(&self, computer: &ComputerKey, notice: i64) -> bool {
        let opened = self.opened.as_ref().map(|opened| &opened.key);
        opened.is_some_and(|key| key.computer == *computer && key.id == notice)
    }

    fn lane_of(&self, key: &ComputerKey) -> Option<&Lane> {
        self.lanes.iter().find(|lane| lane.computer.key == *key)
    }

    fn lane_mut(&mut self, key: &ComputerKey) -> Option<&mut Lane> {
        self.lanes.iter_mut().find(|lane| lane.computer.key == *key)
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    // The page

    /// The page opens, with the list or with one notice.
    pub fn open(&mut self, one: Option<NoticeKey>) {
        self.close();
        self.has_news = true;
        self.is_open = true;
        for lane in &mut self.lanes {
            lane.begins();
        }
        if let Some(key) = one {
            self.opens(key);
        }
    }

    /// The page is closed. Nothing is asked any more, and nothing of what was read stays.
    pub fn close(&mut self) {
        self.is_open = false;
        (self.opened, self.search, self.told) = (None, None, None);
        self.unmutes.clear();
        self.orders
            .retain(|order| matches!(order, Order::Owe { .. } | Order::Unmute { .. }));
        for lane in &mut self.lanes {
            lane.forgets();
        }
    }

    /// The app comes to the front with this page, or it goes to the back.
    pub fn set_seen(&mut self, is_seen: bool) {
        if std::mem::replace(&mut self.is_seen, is_seen) || !is_seen || !self.is_open {
            return;
        }
        self.has_news = true;
        for lane in &mut self.lanes {
            lane.begins();
        }
        if let Some(search) = &mut self.search {
            search.pause = Default::default();
        }
    }

    /// The person does something.
    pub fn does(&mut self, what: Does) {
        if !self.is_open {
            return;
        }
        (self.told, self.has_news) = (None, true);
        match what {
            Does::Open(key) => self.opens(key),
            Does::ReadAll(all) => {
                for ReadUpTo { computer, through } in all {
                    self.reads_all(computer, through);
                }
            }
            Does::Back => (self.opened, self.search) = (None, None),
            Does::Dismiss(key) => {
                (self.opened, self.search) = (None, None);
                let what = Owed::NoticeDismissed { notice: key.id };
                self.owes(key.computer, what);
            }
            Does::Mute {
                notice,
                scope,
                time,
            } => {
                let what = Owed::NoticeMuted {
                    notice: notice.id,
                    scope,
                    time,
                };
                self.owes(notice.computer, what);
            }
            Does::Unmute(key) => {
                if self.unmutes.contains_key(&key) || self.lane_of(&key.computer).is_none() {
                    return;
                }
                let id = UnmuteId(self.next());
                self.unmutes.insert(key.clone(), Unmuting::UnderWay(id));
                self.orders.push(Order::Unmute {
                    id,
                    computer: key.computer,
                    mute: key.id,
                });
            }
            Does::More => {
                for lane in self.lanes.iter_mut().filter(|lane| lane.can_be_asked()) {
                    lane.wants_older();
                }
            }
        }
    }

    fn owes(&mut self, computer: ComputerKey, what: Owed) {
        if self.lane_of(&computer).is_some() {
            self.orders.push(Order::Owe { computer, what });
        }
    }

    /// Everything of this computer up to this moment is read. Nothing is owed when no notice that the person saw is unread any more.
    fn reads_all(&mut self, computer: ComputerKey, through: Millis) {
        let Some(lane) = self.lane_of(&computer) else {
            return;
        };
        let unread = lane.unread().filter(|row| row.updated_at <= through);
        let unread: Vec<i64> = unread.map(|row| row.id).take(NAMED).collect();
        if !unread.is_empty() {
            let all = AllRead {
                through,
                unread,
                how: HowRead::AtOnce,
            };
            self.owes(computer, Owed::NoticesRead(all));
        }
    }

    /// A computer may need the page to go on with a tap that has read everything there, or the list has said how that is.
    fn goes_on_reading_all(&mut self, at: usize) {
        let lane = &self.lanes[at];
        let all = self.owed.iter().find_map(|its| match &its.what {
            Owed::NoticesRead(all) if !its.is_heard && its.computer == lane.computer.key => {
                Some(all)
            }
            _ => None,
        });
        let Some(all) = all.filter(|_| lane.is_right()) else {
            return;
        };
        // The computer reads a number whatever its version. So only those go that are still as the person saw them. One that the page has
        // said before stays when only the older pages have gone.
        let is_as_seen = |id: &i64| {
            let is_it = |row: &Arc<Held>| row.updated_at <= all.through;
            lane.row(*id).map_or(all.how == HowRead::OneByOne, is_it)
        };
        let how = match all.how {
            HowRead::Unanswered(_) if lane.marks.is_decided_without_an_answer() => HowRead::Listed,
            HowRead::NeedsNumbers => HowRead::OneByOne,
            HowRead::OneByOne if !all.unread.iter().all(is_as_seen) => HowRead::OneByOne,
            _ => return,
        };
        let all = AllRead {
            through: all.through,
            unread: all.unread.iter().copied().filter(is_as_seen).collect(),
            how,
        };
        let what = Owed::NoticesRead(all);
        if self.lanes[at].said_of_all.as_ref() != Some(&what) {
            let lane = &mut self.lanes[at];
            lane.said_of_all = Some(what.clone());
            let computer = lane.computer.key.clone();
            self.owes(computer, what);
        }
    }

    fn opens(&mut self, key: NoticeKey) {
        (self.opened, self.search) = (None, None);
        let Some(lane) = self.lane_mut(&key.computer) else {
            self.told = Some(Told::NotThere);
            return;
        };
        if let Some(row) = lane.row(key.id).filter(|row| !lane.is_hidden(row)) {
            let row = row.clone();
            return self.has_found(key, row);
        }
        lane.must_read = true;
        self.search = Some(Search::new(key));
        self.looks_whether_it_can_be_there();
    }

    fn has_found(&mut self, key: NoticeKey, row: Arc<Held>) {
        self.search = None;
        self.opened = Some(Open {
            key,
            row,
            read: None,
        });
    }

    fn is_not_there(&mut self) {
        self.search = None;
        self.told = Some(Told::NotThere);
    }

    /// Nobody has to look at a computer that isn't paired or has no notices.
    fn looks_whether_it_can_be_there(&mut self) {
        let has_none = |key: &NoticeKey| {
            let lane = self.lane_of(&key.computer);
            lane.is_none_or(|lane| lane.offers == Some(false))
        };
        let search = self.search.as_ref().map(|search| &search.key);
        let opened = self.opened.as_ref().map(|opened| &opened.key);
        let (is_vain, is_gone) = (search.is_some_and(has_none), opened.is_some_and(has_none));
        if is_gone {
            self.opened = None;
        }
        if is_vain || is_gone {
            self.is_not_there();
        }
    }

    // What is to be done

    /// What has to be done now. Each order comes out once. Whoever sends only a few questions at a time forgets those that nobody
    /// [waits for](Self::waits_for) any more.
    pub fn orders(&mut self, now: Millis) -> Vec<Order> {
        if self.is_open && self.is_seen {
            self.says_what_is_read();
            for at in 0..self.lanes.len() {
                if self.lanes[at].can_be_asked() {
                    self.goes_on_reading_all(at);
                    self.asks(at, now);
                }
            }
        }
        std::mem::take(&mut self.orders)
    }

    /// The person sees the open notice, so it's read. That holds for each new version of it that comes while it's open.
    fn says_what_is_read(&mut self) {
        let Some(opened) = &mut self.opened else {
            return;
        };
        let mut lanes = self.lanes.iter();
        let lane = lanes.find(|lane| lane.computer.key == opened.key.computer);
        let version = Some(opened.row.updated_at);
        if opened.read != version && lane.is_some_and(|lane| lane.is_unread(&opened.row)) {
            opened.read = version;
            let NoticeKey { computer, id } = opened.key.clone();
            let what = Owed::NoticeRead { notice: id };
            self.orders.push(Order::Owe { computer, what });
        }
    }

    fn asks(&mut self, at: usize, now: Millis) {
        let is_due = |at: Option<Millis>| at.is_some_and(|at| at <= now);
        let computer = self.lanes[at].computer.key.clone();
        if is_due(self.lanes[at].watches_at(now)) {
            let id = WatchId(self.next());
            self.lanes[at].watches(id, now);
            self.orders.push(Order::Watch {
                id,
                computer: computer.clone(),
                params: "{}".to_owned(),
            });
        }
        if is_due(self.lanes[at].reads_at(now)) {
            let id = self.asks_for(&computer, None);
            self.lanes[at].asks(id, now);
        }
        if is_due(self.lanes[at].reads_older_at(now)) {
            let cursor = self.lanes[at].older.cursor().cloned();
            let id = self.asks_for(&computer, cursor.as_deref());
            self.lanes[at].older.asked = Some(id);
        }
        let its = self
            .search
            .as_ref()
            .filter(|its| its.key.computer == computer);
        if let Some(cursor) = its.and_then(|its| match &its.step {
            Step::Page {
                cursor,
                asked: None,
            } if its.pause.is_over(now) => Some(cursor.clone()),
            _ => None,
        }) {
            let id = self.asks_for(&computer, Some(&cursor));
            if let Some(search) = &mut self.search {
                let asked = Some(id);
                search.step = Step::Page { cursor, asked };
            }
        }
    }

    fn asks_for(&mut self, computer: &ComputerKey, cursor: Option<&str>) -> AskId {
        let id = AskId(self.next());
        let params = match cursor {
            Some(cursor) => json!({ "cursor": cursor }).to_string(),
            None => "{}".to_owned(),
        };
        self.orders.push(Order::Ask {
            id,
            computer: computer.clone(),
            params,
        });
        id
    }

    /// The next moment at which [`orders`](Self::orders) has something to do that nobody has asked for.
    pub fn wake_at(&self) -> Option<Millis> {
        // What is due already was ordered.
        let now = Millis::MIN;
        if !self.is_open || !self.is_seen {
            return None;
        }
        let lanes = self.lanes.iter().filter(|lane| lane.can_be_asked());
        let lanes = lanes.flat_map(|lane| {
            [
                lane.watches_at(now),
                lane.reads_at(now),
                lane.reads_older_at(now),
            ]
        });
        let search = self.search.as_ref().and_then(|search| match &search.step {
            Step::Page { asked: None, .. } => {
                let lane = self.lane_of(&search.key.computer)?;
                lane.can_be_asked().then(|| search.pause.until())?
            }
            _ => None,
        });
        lanes.flatten().chain(search).min()
    }

    /// Whether the answer to this question is still wanted.
    pub fn waits_for(&self, id: AskId) -> bool {
        self.search
            .as_ref()
            .is_some_and(|search| search.waits_for(id))
            || self.lanes.iter().any(|lane| {
                lane.older.asked == Some(id) || lane.list.is_some_and(|asked| asked.id == id)
            })
    }

    /// Whether this watch is still wanted.
    pub fn watches(&self, id: WatchId) -> bool {
        self.lane_with(id).is_some()
    }

    fn lane_with(&self, id: WatchId) -> Option<usize> {
        let is_it = |lane: &Lane| lane.watch.is_some_and(|watch| watch.id == id);
        self.lanes.iter().position(is_it)
    }

    // What has come

    /// How a question has ended. One that nobody waits for any more changes nothing. What comes back is why the answer couldn't be read, for
    /// the record. It quotes nothing.
    pub fn heard(&mut self, id: AskId, came: Came<'_>, now: Millis) -> Option<Unexpected> {
        self.has_news = true;
        if self
            .search
            .as_ref()
            .is_some_and(|search| search.waits_for(id))
        {
            return self.search_has_heard(came, now);
        }
        let is_it = |lane: &Lane| lane.list.is_some_and(|asked| asked.id == id);
        if let Some(at) = self.lanes.iter().position(is_it) {
            return self.list_has_come(at, came, now);
        }
        let is_it = |lane: &Lane| lane.older.asked == Some(id);
        let at = self.lanes.iter().position(is_it)?;
        self.older_has_come(at, came, now)
    }

    fn list_has_come(&mut self, at: usize, came: Came<'_>, now: Millis) -> Option<Unexpected> {
        let lane = &mut self.lanes[at];
        let asked = lane.list?;
        let is_newest = lane.is_answered(asked);
        let sent = match read(came, &lane.computer.key) {
            Ok(sent) => sent,
            Err(trouble) => {
                lane.list_has_failed(now);
                return trouble.unexpected();
            }
        };
        if self.is_seen {
            self.orders
                .push(Order::Saw(saw(&lane.computer.key, asked.at, &sent)));
        }
        if is_newest {
            self.has_a_page(at, sent, By::List(asked.at), now);
        } else {
            lane.list_pause = Default::default();
            // Only a list says for sure whether a mute that was taken back is gone.
            let computer = &lane.computer.key;
            let mut ended = self.unmutes.iter();
            lane.must_read |= ended.any(|(mute, its)| {
                mute.computer == *computer && matches!(its, Unmuting::Ended { .. })
            });
            lane.must_read |= lane.marks.wait_for_a_list();
        }
        None
    }

    fn older_has_come(&mut self, at: usize, came: Came<'_>, now: Millis) -> Option<Unexpected> {
        let lane = &mut self.lanes[at];
        match read(came, &lane.computer.key) {
            Ok(sent) => {
                lane.takes_older(sent);
                None
            }
            // The list has changed so much that nobody knows any more what is older. The person sees the newest page and can ask again.
            Err(Trouble::Refused(code)) if code == CURSOR_INVALID => {
                lane.older.starts_over();
                lane.must_read = true;
                None
            }
            Err(trouble) => {
                lane.older.asked = None;
                lane.older.pause.fails(now);
                trouble.unexpected()
            }
        }
    }

    fn search_has_heard(&mut self, came: Came<'_>, now: Millis) -> Option<Unexpected> {
        let search = self.search.as_mut()?;
        let NoticeKey { computer, id } = search.key.clone();
        match read(came, &computer) {
            Ok(sent) => {
                let row = sent.rows.iter().find(|row| row.id == id).cloned();
                self.looks_on_the_page(row, sent.next);
                None
            }
            Err(Trouble::Refused(code)) if code == CURSOR_INVALID => {
                if search.starts_over()
                    && let Some(lane) = self.lane_mut(&computer)
                {
                    lane.must_read = true;
                }
                None
            }
            Err(trouble) => {
                search.has_lost_its_question();
                search.pause.fails(now);
                trouble.unexpected()
            }
        }
    }

    /// The search has got a page. `row` is the notice, if it's there.
    fn looks_on_the_page(&mut self, row: Option<Arc<Held>>, next: Option<Arc<str>>) {
        let Some(search) = &mut self.search else {
            return;
        };
        let key = search.key.clone();
        if let Some(row) = row {
            let mut lanes = self.lanes.iter_mut();
            let Some(lane) = lanes.find(|lane| lane.computer.key == key.computer) else {
                return;
            };
            lane.marks.sees(row.id, row.updated_at);
            if lane.is_hidden(&row) {
                self.is_not_there();
            } else {
                self.has_found(key, row);
            }
        } else if !search.goes_on(next) {
            self.is_not_there();
        }
    }

    /// A watch has said something. What comes back is why it couldn't be read, for the record.
    pub fn told(&mut self, id: WatchId, frame: &[u8], now: Millis) -> Option<Unexpected> {
        let at = self.lane_with(id)?;
        self.has_news = true;
        let lane = &mut self.lanes[at];
        match read_frame(frame, &lane.computer.key) {
            Ok(Some(sent)) => {
                self.has_a_page(at, sent, By::Watch, now);
                None
            }
            // It begins with a word that has no notices in it. What has changed before that word, the watch never says.
            Ok(None) => {
                lane.must_read = true;
                None
            }
            Err(unexpected) => {
                lane.must_read = true;
                Some(unexpected)
            }
        }
    }

    /// A watch is over, or was refused.
    pub fn watch_ended(&mut self, id: WatchId, now: Millis) {
        if let Some(at) = self.lane_with(id) {
            self.lanes[at].watch_has_ended(now);
        }
    }

    /// A computer has said how its newest notices are.
    fn has_a_page(&mut self, at: usize, sent: Sent, by: By, now: Millis) {
        let computer = self.lanes[at].computer.key.clone();
        self.lanes[at].takes(sent, by, now);
        self.looks_at_the_unmutes(at, by);
        let Some(newest) = self.lanes[at].newest.as_ref() else {
            return;
        };
        if let Some(opened) = &mut self.opened
            && opened.key.computer == computer
        {
            let its = newest.rows.iter().find(|row| row.id == opened.key.id);
            if let Some(row) = its {
                opened.row = row.clone();
            } else if newest.covers(opened.row.place()) {
                self.opened = None;
                self.told = Some(Told::NotThere);
            }
            return;
        }
        let Some(search) = self
            .search
            .as_ref()
            .filter(|its| its.key.computer == computer)
        else {
            return;
        };
        let row = newest
            .rows
            .iter()
            .find(|row| row.id == search.key.id)
            .cloned();
        // A newer page can bring it at any time. Whether it's missing is a question only at the beginning, and only for a page that was asked
        // for after the tap: the alert can be newer than one that was on its way.
        let is_new = !self.lanes[at].must_read;
        if row.is_some() || (is_new && matches!(search.step, Step::Newest)) {
            let next = newest.next.clone();
            self.looks_on_the_page(row, next);
        }
    }

    // The mutes

    /// How an "Unmute" has ended.
    pub fn unmuted(&mut self, id: UnmuteId, end: End, now: Millis) {
        self.has_news = true;
        let is_it = |its: &Unmuting| matches!(its, Unmuting::UnderWay(its) if *its == id);
        let its = self.unmutes.iter().find(|(_, its)| is_it(its));
        let Some(key) = its.map(|(key, _)| key.clone()) else {
            return;
        };
        let name = self.lane_mut(&key.computer).map(|lane| {
            lane.must_read = true;
            lane.name().clone()
        });
        match end {
            End::Done | End::NotKnown => {
                let is_unknown = end == End::NotKnown;
                let ended = Unmuting::Ended {
                    at: now,
                    is_unknown,
                };
                self.unmutes.insert(key, ended);
            }
            End::Refused | End::NotSent => {
                self.unmutes.remove(&key);
                self.told = match end {
                    End::NotSent => name.map(|computer| Told::NotSent { computer }),
                    _ => Some(Told::NotChanged),
                };
            }
        }
    }

    /// The page says which mutes there are.
    fn looks_at_the_unmutes(&mut self, at: usize, by: By) {
        let lane = &self.lanes[at];
        let mutes = lane.mutes();
        let mut is_refused = false;
        self.unmutes.retain(|key, its| {
            let Unmuting::Ended { at, is_unknown } = *its else {
                return true;
            };
            if key.computer != lane.computer.key {
                return true;
            }
            if !mutes.iter().any(|mute| mute.id == key.id) {
                return false;
            }
            // A page of the watch can have left before the end.
            let is_later = matches!(by, By::List(asked) if asked >= at);
            is_refused |= is_later && is_unknown;
            !is_later
        });
        if is_refused {
            self.told = Some(Told::NotChanged);
        }
    }

    // What the page shows

    /// Whether the page may look different than at the last call of this. Most things that happen in the app change nothing about it, and
    /// it can have hundreds of rows.
    pub fn take_news(&mut self) -> bool {
        std::mem::take(&mut self.has_news)
    }

    /// The page, whole. `None` while it's closed.
    pub fn page(&self) -> Option<Page> {
        if !self.is_open {
            return None;
        }
        let mut rows: Vec<(usize, &Arc<Held>)> = Vec::new();
        for (at, lane) in self.lanes.iter().enumerate() {
            let shown = lane.rows().filter(|row| !lane.is_hidden(row));
            rows.extend(shown.map(|row| (at, row)));
        }
        rows.sort_by_key(|(at, row)| (row.place(), *at));
        let rows: Arc<[Arc<Row>]> = rows
            .into_iter()
            .map(|(at, row)| Arc::new(self.row(&self.lanes[at], row)))
            .collect();
        let unread = rows.iter().filter(|row| row.is_unread);
        let with_notices = || self.lanes.iter().filter(|lane| lane.offers != Some(false));
        let read_all = self.lanes.iter().filter_map(|lane| {
            lane.unread().next()?;
            Some(ReadUpTo {
                computer: lane.computer.key.clone(),
                through: lane.newest_at()?,
            })
        });
        let more = self.lanes.iter().any(Lane::has_older);
        let was_read = |lane: &Lane| lane.newest.is_some() && !lane.cant_be_read();
        Some(Page {
            first_unread: unread.take(FIRST_UNREAD).cloned().collect(),
            read_all: read_all.collect(),
            more,
            loading: with_notices().any(|lane| {
                let is_first = lane.newest.is_none() && !lane.cant_be_read();
                is_first || (lane.older.is_wanted && !lane.older.pause.has_failed())
            }),
            muted: self.muted(),
            unread_from: with_notices()
                .filter(|lane| lane.cant_be_read())
                .map(|lane| lane.name().clone())
                .collect(),
            empty: rows.is_empty() && !more && with_notices().all(was_read),
            open: self.open_one(),
            told: self.told.clone(),
            rows,
        })
    }

    fn row(&self, lane: &Lane, held: &Held) -> Row {
        let filed_by = match held.sender.kind {
            SenderKind::App => Some(crate::SERVICE),
            SenderKind::Module => held.sender.id.as_deref(),
            _ => None,
        };
        let read = held.phrases.as_deref().and_then(|value| {
            card_words::filed::notice(
                value,
                filed_by,
                &lane.name().name,
                lane.computer.key.as_str(),
                self.language,
            )
        });
        let ended = read.as_ref().and_then(|read| read.resolution.clone());
        Row {
            key: NoticeKey {
                computer: lane.computer.key.clone(),
                id: held.id,
            },
            who: self.who(&held.sender, held.about.as_ref()),
            title: held.title.clone(),
            text: held.excerpt.clone(),
            read: read.map(Arc::new),
            filed_in_english: filed_by.is_some()
                && self.language != phone_causes::Language::English,
            is_said: held.is_said,
            is_urgent: held.is_urgent,
            is_unread: lane.is_unread(held),
            resolved: (held.state == State::Resolved).then(|| Resolved {
                words: held.resolution.clone(),
                read: ended,
            }),
            attachments: held.attachments.clone(),
            updated_at: held.updated_at,
        }
    }

    fn who(&self, sender: &Sender, about: Option<&FonsoId>) -> Who {
        let name = sender.name.clone();
        match (sender.kind, &sender.id) {
            (SenderKind::Fonso, Some(id)) => {
                let id = FonsoId::from(&**id);
                let name = self.names.get(&id).cloned().unwrap_or(name);
                Who::Fonso { id, name }
            }
            (SenderKind::Automation, _) => Who::Automation {
                name,
                about: about.cloned(),
            },
            (SenderKind::App, _) => Who::App,
            _ => Who::Other { name },
        }
    }

    fn open_one(&self) -> Option<Opened> {
        if let Some(search) = &self.search {
            let lane = self.lane_of(&search.key.computer)?;
            let has_failed = search.pause.has_failed() || matches!(search.step, Step::Ended);
            return Some(match has_failed || lane.cant_be_read() {
                true => Opened::CantBeRead {
                    computer: lane.name().clone(),
                },
                false => Opened::Looking,
            });
        }
        let opened = self.opened.as_ref()?;
        let lane = self.lane_of(&opened.key.computer)?;
        let held = &opened.row;
        let kind = held.prefix.as_ref().map(|_| NoticeKind {
            label: held.label.clone(),
        });
        // The computer can only be muted by kind, and an automation, too.
        let sender = matches!(held.sender.kind, SenderKind::Fonso | SenderKind::Module);
        let mute = CanMute { kind, sender };
        Some(Opened::Here(Arc::new(Full {
            row: Arc::new(self.row(lane, held)),
            body: held.body.clone(),
            created_at: held.created_at,
            mute: Some(mute).filter(|mute| mute.sender || mute.kind.is_some()),
        })))
    }

    fn muted(&self) -> Arc<[Muted]> {
        let all = self.lanes.iter().flat_map(|lane| {
            lane.mutes().iter().map(|mute| {
                let key = MuteKey {
                    computer: lane.computer.key.clone(),
                    id: mute.id,
                };
                Muted {
                    who: self.who(&mute.sender, None),
                    kind: mute.prefix.as_ref().map(|_| NoticeKind {
                        label: mute.label.clone().or_else(|| label_of(lane, mute)),
                    }),
                    until: mute.until,
                    is_ending: self.unmutes.contains_key(&key),
                    key,
                }
            })
        });
        all.collect()
    }
}

/// An older mute has no name for its kind. A notice of the same kind can have it.
fn label_of(lane: &Lane, mute: &Mute) -> Option<Arc<str>> {
    let is_like_it = |row: &&Arc<Held>| {
        let (one, other) = (&row.sender, &mute.sender);
        (one.kind, &one.id) == (other.kind, &other.id) && row.prefix == mute.prefix
    };
    let mut rows = lane.rows().filter(is_like_it);
    rows.find_map(|row| row.label.clone())
}

fn saw(computer: &ComputerKey, asked: Millis, sent: &Sent) -> Saw {
    let settled = |row: &&Arc<Held>| matches!(row.state, State::Read | State::Resolved);
    let ids = |rows: Vec<&Arc<Held>>| -> Vec<i64> { rows.iter().map(|row| row.id).collect() };
    let (settled, waiting) = sent.rows.iter().partition(settled);
    // Of two notices with the same moment, one can stand on this page and the other one on the next.
    let oldest = sent.rows.iter().map(|row| Reverse(row.updated_at)).max();
    let back_to = match &sent.next {
        None => Some(Millis::MIN),
        Some(_) => oldest.map(|Reverse(oldest)| oldest.saturating_add(1)),
    };
    Saw {
        computer: computer.clone(),
        asked,
        settled: ids(settled),
        waiting: [ids(waiting), sent.unreadable.clone()].concat(),
        back_to: back_to.filter(|_| sent.is_whole),
    }
}

/// Why there's no page.
enum Trouble<'a> {
    Refused(&'a str),
    NoAnswer,
    Unreadable(Unexpected),
}

impl Trouble<'_> {
    fn unexpected(self) -> Option<Unexpected> {
        match self {
            Self::Unreadable(unexpected) => Some(unexpected),
            Self::Refused(_) | Self::NoAnswer => None,
        }
    }
}

fn read<'a>(came: Came<'a>, computer: &ComputerKey) -> Result<Sent, Trouble<'a>> {
    match came {
        Came::Answer(body) => read_answer(body, computer).map_err(Trouble::Unreadable),
        Came::Refused(code) => Err(Trouble::Refused(code)),
        Came::NoAnswer => Err(Trouble::NoAnswer),
    }
}
