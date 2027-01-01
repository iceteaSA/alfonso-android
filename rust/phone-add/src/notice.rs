//! What this phone says about computers that were added on the account's other devices, and the one press that takes such an addition back.
//!
//! **Only the account's own list says anything.** A frame or an alert is a reason to read it, and nothing of what they claim gets in here. One
//! reading serves everything that wants to know something from the list, see [`Reading`].
//!
//! **A press is stored before anything goes out,** and stays until its end is known or a day is over. So after a restart it's given to a
//! new card, and as long as it stands, [`Notices::removals`] has a row for it. Each addition has a card of its own, and only one stands on the
//! screen at a time.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

use add_computer_page::{self as page, Added, News};
use serde::{Deserialize, Serialize};

use crate::machine::replies;
use crate::{
    AddState, AddView, Answer, Approver, ButtonKey, Bytes, CallError, Challenge, Identity,
    ListedAdd, Listing, Now, On, Order, Page, Press, Standing, TheirName, Work, record,
    standing_for, taking_back,
};

const DAY: u64 = 86_400_000;
/// The list goes seven days back. What it hasn't had for this long never comes back.
const FORGETS: u64 = 8 * DAY;
/// Nobody has asked for the list, and the app is only in front again.
const BETWEEN_READINGS: u64 = 180_000;
/// The page for the removal can need a moment after the start until it knows the devices.
const OPENS_AGAIN: u64 = 2_000;
/// A reading without any answer counts as lost after this time. Nothing else would ever ask for the list again.
const ANSWERS: u64 = 60_000;
const MOST_OPENINGS: u8 = 5;

/// Who this phone is in its account.
#[derive(Clone, PartialEq, Eq)]
pub struct Own {
    /// The account.
    pub account: String,
    /// This phone's device key.
    pub device_id: String,
    /// What it's called there.
    pub name: String,
    /// With its approval key. `None` as long as it has none. Then it can say what was added, and take nothing back.
    pub identity: Option<Identity>,
}

/// What the storage has for the account.
#[derive(Default)]
pub struct Remembered {
    /// What [`Work::Remember`] has brought, by request.
    pub additions: Vec<(String, Bytes)>,
    /// When this phone joined the account, by its own clock.
    pub joined_at: Option<u64>,
    /// What [`Work::KeepReading`] has brought. An addition up to this time is older than the phone.
    pub since: Option<u64>,
    /// How many marks there were so far.
    pub marks: u64,
    /// The last of them that came before a reading of the list.
    pub answered: u64,
}

/// An addition that this phone has allowed, as it's kept beside its pairing.
#[derive(Clone, PartialEq, Eq)]
pub struct Watched {
    /// Its request.
    pub request: String,
    /// What the computer is called here.
    pub name: String,
}

/// Without the names and keys.
impl fmt::Debug for Own {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Own(redacted)")
    }
}

/// What has happened.
#[allow(missing_docs)]
pub enum Heard {
    Own(Own),
    Remembered(Remembered),
    /// The app is in front again, or the account can be reached again.
    Online,
    Woke,
    /// The service has said that something has changed, and the storage has this many such marks now.
    Marked(u64),
    AlertCame,
    AlertTapped,
    /// A tap on a row.
    Open(String),
    Pressed(ButtonKey),
    Closed,
    /// The storage has this wish of [`Notices::wish`], and the pairing is gone.
    Wished(String, Bytes),
    /// The devices of the account.
    Devices(BTreeSet<String>),
    Answer {
        number: u64,
        answer: Answer,
    },
}

/// A row about one addition.
pub struct NoticeRow {
    /// By what it's opened.
    pub request: String,
    /// The new computer's key.
    pub device_id: String,
    /// The card, for its words.
    pub page: Page,
}

/// What is kept about one addition.
#[derive(Clone, Default, Deserialize, Serialize)]
struct Kept {
    version: u32,
    /// The person has closed the card without a press, or it's known to be over.
    put_away: bool,
    /// The person wants it gone. In the milliseconds of the clock that shows the time of day, because the steady one begins anew.
    wanted_at: Option<u64>,
    /// The signed request, until its answer.
    cancel: Option<Bytes>,
    about: About,
    /// When the list had it last.
    listed_at: u64,
}

/// What a card says, for the time until the list was read after a start.
#[derive(Clone, Default, Deserialize, Serialize)]
struct About {
    device_id: String,
    name: String,
    by: Option<String>,
    works_at: u64,
}

const VERSION: u32 = 1;

impl About {
    fn of(view: &AddView) -> Self {
        Self {
            device_id: view.device_id.clone(),
            name: view.name.clone(),
            by: Some(view.approver_name.clone()),
            works_at: if view.far { view.works_at_ms } else { 0 },
        }
    }

    fn news(&self, request: &str, now: Now) -> News {
        News {
            request: request.to_owned(),
            name: self.name.clone().into(),
            by: self.by.clone().map(TheirName::from),
            works_at: (self.works_at > now.wall)
                .then(|| replies::wall(self.works_at))
                .flatten(),
        }
    }
}

struct Card {
    rules: Added,
    /// The person has opened it from its row, although the rules think that it's closed and go on without it.
    is_reopened: bool,
    /// It was opened from a row, and the person has pressed before.
    is_again: bool,
    /// The service didn't take the stored signature any more, so this press has asked for a new one. That happens once for each press, or the
    /// phone could go on asking without an end.
    has_asked_anew: bool,
}

impl Card {
    fn new(on: On, news: News) -> Self {
        Self {
            rules: Added::new(on, news),
            is_reopened: false,
            is_again: false,
            has_asked_anew: false,
        }
    }

    fn is_shown(&self) -> bool {
        self.rules.is_shown() || self.is_reopened && !self.rules.is_over()
    }
}

/// The page for removing the computer from the account couldn't be opened yet.
struct Opening {
    device_id: String,
    by: Option<String>,
    at: Option<u64>,
    tries: u8,
}

#[derive(Default)]
struct Addition {
    kept: Option<Kept>,
    /// `kept` isn't on the storage as it stands here.
    is_dirty: bool,
    /// The storage has just refused it. It's tried again with the next press, or when the app comes back.
    was_refused: bool,
    /// What the list has said about it, as far as that can be read.
    view: Option<AddView>,
    card: Option<Card>,
    /// The press was given to a card since the start, so none is made by itself any more.
    was_given: bool,
    opening: Option<Opening>,
}

/// An alert was tapped. It leads to the card if the list has exactly one row.
#[derive(PartialEq)]
enum Tap {
    None,
    /// For the next reading of the list, whether it succeeds or not.
    Waits,
    /// For the moment in which a card may open.
    Leads,
}

/// The one reading of the list. A reason that comes while one is out gets another one, because the answer can be older than the reason.
#[derive(Default)]
struct Reading {
    /// The order that is out, the marks that it answers, and when it went out.
    out: Option<(u64, u64, u64)>,
    is_wanted: bool,
    /// When the last one went out that has brought a list.
    at: Option<u64>,
    /// When the service has answered last, also with a refusal.
    answered_at: Option<u64>,
    /// It has come with this very event, so nothing newer can be had.
    is_fresh: bool,
    /// When it's tried again for a mark.
    again_at: Option<u64>,
    failures: u32,
    /// The cards that wait for the one that is out, and for the next one.
    asked: Vec<(String, u64)>,
    next: Vec<(String, u64)>,
}

enum Wait {
    List,
    Kept(String, Then),
    Challenge(String, u64),
    Sign(String, u64, Challenge),
    Cancel(String, u64),
    Opened(String),
}

/// What goes out as soon as the storage has it.
enum Then {
    Nothing,
    Read(u64),
    Cancel(u64),
}

/// The notices of one account, until it's another one.
pub struct Notices {
    on: On,
    now: Now,
    is_free: bool,
    own: Option<Own>,
    is_remembered: bool,
    joined_at: Option<u64>,
    since: Option<u64>,
    marks: u64,
    answered: u64,
    additions: BTreeMap<String, Addition>,
    /// The list as it came, and the order of its rows.
    list: Option<Vec<ListedAdd>>,
    reading: Reading,
    /// The card on the screen.
    shown: Option<String>,
    tap: Tap,
    devices: BTreeSet<String>,
    alerts_are_over: bool,
    number: u64,
    pending: BTreeMap<u64, Wait>,
    todo: VecDeque<(String, page::Event)>,
    orders: Vec<Order>,
}

impl Notices {
    /// Before [`Heard::Own`] and [`Heard::Remembered`] it only remembers what it's told.
    pub fn new(on: On) -> Self {
        Self {
            on,
            now: Now::default(),
            is_free: false,
            own: None,
            is_remembered: false,
            joined_at: None,
            since: None,
            marks: 0,
            answered: 0,
            additions: BTreeMap::new(),
            list: None,
            reading: Reading::default(),
            shown: None,
            tap: Tap::None,
            devices: BTreeSet::new(),
            alerts_are_over: false,
            number: 0,
            pending: BTreeMap::new(),
            todo: VecDeque::new(),
            orders: Vec::new(),
        }
    }

    /// Something happened. `is_free` says whether a card may open now: the app is in front, and nothing else stands over its pages. A card
    /// that stands there already doesn't count as something else.
    pub fn handle(&mut self, now: Now, is_free: bool, heard: Heard) -> Vec<Order> {
        self.now = Now {
            steady: self.now.steady.max(now.steady),
            ..now
        };
        self.is_free = is_free;
        self.reading.is_fresh = false;
        let woke = matches!(heard, Heard::Woke);
        match heard {
            Heard::Own(own) => self.own = Some(own),
            Heard::Remembered(remembered) => self.remembers(remembered),
            Heard::Online => self.is_online(),
            Heard::Woke => {}
            Heard::Marked(marks) => {
                self.marks = self.marks.max(marks);
                self.reading.is_wanted = true;
            }
            Heard::AlertCame => {
                self.reading.is_wanted = true;
                self.alerts_are_over = false;
            }
            Heard::AlertTapped => {
                self.reading.is_wanted = true;
                self.tap = Tap::Waits;
            }
            Heard::Open(request) => self.opens(&request),
            Heard::Pressed(key) => self.pressed(key),
            Heard::Closed => {
                if let Some(request) = self.shown.clone() {
                    self.todo.push_back((request, page::Event::Closed));
                }
            }
            Heard::Wished(request, content) => {
                if let Some(kept) = read(&content) {
                    let its = self.additions.entry(request.clone()).or_default();
                    (its.kept, its.is_dirty) = (Some(kept), false);
                    self.gives_the_press(&request);
                }
            }
            Heard::Devices(devices) => self.devices_are(devices),
            Heard::Answer { number, answer } => self.answer(number, answer),
        }
        self.goes_on(woke);
        std::mem::take(&mut self.orders)
    }

    /// When to call [`Notices::handle`] with [`Heard::Woke`], at the latest.
    pub fn wakes_at(&self) -> Option<u64> {
        if !self.is_ready() {
            return None;
        }
        let additions = self.additions.iter().flat_map(|(request, its)| {
            let card = its
                .card
                .as_ref()
                .filter(|_| self.may_go_on(request))
                .and_then(|card| card.rules.wakes_at());
            let opening = its.opening.as_ref().filter(|_| self.is_free);
            [card, opening.and_then(|opening| opening.at)]
        });
        additions
            .flatten()
            .chain(self.reading.again_at)
            .chain(self.reading.out.map(|(.., at)| at.saturating_add(ANSWERS)))
            .chain(self.wishes_end_at())
            .min()
    }

    /// Whether somebody still waits for the answer to this order.
    pub fn waits_for(&self, number: u64) -> bool {
        self.pending.contains_key(&number)
    }

    /// The rows of the bell, the newest first.
    pub fn rows(&self) -> Vec<NoticeRow> {
        let order = self.list.iter().flatten().filter_map(|row| match row {
            ListedAdd::Readable(view) => Some(view.request.as_str()),
            ListedAdd::Unreadable(request) => request.as_deref(),
        });
        let mut seen = BTreeSet::new();
        let listed = order
            .filter(|request| seen.insert(*request))
            .collect::<Vec<_>>();
        // One that an unreadable row without an id may stand for comes last.
        let others = self.additions.keys().map(String::as_str);
        let others = others.filter(|request| !listed.contains(request));
        let all = listed.iter().copied().chain(others);
        all.filter(|request| self.has_a_row(request))
            .filter_map(|request| {
                let about = About::of(self.additions.get(request)?.view.as_ref()?);
                Some(self.row(request, about, None))
            })
            .collect()
    }

    /// The additions that the person wants gone and whose card isn't on the screen. They stay in the list of the computers until it's settled.
    pub fn removals(&self) -> Vec<NoticeRow> {
        let wanted = self.additions.iter().filter_map(|(request, its)| {
            let kept = its.kept.as_ref()?;
            let is_hidden = self.shown.as_deref() != Some(request);
            (kept.wanted_at.is_some() && is_hidden).then_some((request, its, kept))
        });
        wanted
            .map(|(request, its, kept)| {
                let note = its.card.as_ref().and_then(|card| card.rules.page().note);
                let note = note.unwrap_or(page::Text::NotRemovedYet);
                self.row(request, kept.about.clone(), Some(note))
            })
            .collect()
    }

    fn row(&self, request: &str, about: About, note: Option<page::Text>) -> NoticeRow {
        let mut page = Added::new(self.on, about.news(request, self.now)).page();
        page.note = note;
        NoticeRow {
            request: request.to_owned(),
            device_id: about.device_id,
            page,
        }
    }

    /// The service has said that something has changed, and the list wasn't read since. So nobody knows whether something waits.
    pub fn is_unread(&self) -> bool {
        self.marks > self.answered
    }

    /// The addition whose card stands on the screen, and the card.
    pub fn shown(&self) -> Option<(&str, Page)> {
        let request = self.shown.as_deref()?;
        let card = self.additions.get(request)?.card.as_ref()?;
        let mut page = card.rules.page();
        let waits = page
            .main
            .as_ref()
            .is_some_and(|main| main.press == Press::NotMe && main.works);
        if card.is_again && waits && page.note.is_none() {
            page.note = Some(page::Text::NotRemovedYet);
        }
        Some((request, page))
    }

    /// What has to be stored together with the end of a pairing, when the person removes a computer that can still be taken back. `None` if it
    /// has joined the account by now, or never was added this way. The storage's word comes back as [`Heard::Wished`].
    pub fn wish(
        &self,
        now: Now,
        device_id: &str,
        watched: Option<&Watched>,
    ) -> Option<(String, Bytes)> {
        let own = self.own.as_ref()?;
        let waits = |view: &&AddView| {
            view.device_id == device_id && matches!(view.state, AddState::Waiting | AddState::Ready)
        };
        let listed = self.additions.values().filter_map(|its| its.view.as_ref());
        let (request, about) = match (listed.clone().find(waits), watched) {
            (Some(view), _) => (view.request.clone(), About::of(view)),
            (None, Some(watched)) => {
                if listed.clone().any(|view| view.request == watched.request) {
                    return None;
                }
                let about = About {
                    device_id: device_id.to_owned(),
                    name: watched.name.clone(),
                    by: Some(own.name.clone()),
                    works_at: 0,
                };
                (watched.request.clone(), about)
            }
            (None, None) => return None,
        };
        let kept = self
            .additions
            .get(&request)
            .and_then(|its| its.kept.as_ref());
        let kept = Kept {
            put_away: false,
            wanted_at: Some(now.wall),
            about,
            ..self.kept_or_new(kept, now)
        };
        Some((request, record::json(&kept)?))
    }

    // What comes in

    fn is_ready(&self) -> bool {
        self.own.is_some() && self.is_remembered
    }

    fn remembers(&mut self, remembered: Remembered) {
        self.joined_at = remembered.joined_at;
        self.since = self.since.or(remembered.since);
        self.marks = self.marks.max(remembered.marks);
        self.answered = self.answered.max(remembered.answered);
        for (request, content) in remembered.additions {
            let Some(mut kept) = read(&content) else {
                continue;
            };
            // Somebody has set the clock back. The day begins now, or it would take as long as the clock was wrong.
            let ahead = kept.wanted_at.is_some_and(|at| at > self.now.wall);
            if ahead {
                kept.wanted_at = Some(self.now.wall);
            }
            let its = self.additions.entry(request).or_default();
            if its.kept.is_none() {
                (its.kept, its.is_dirty) = (Some(kept), ahead);
            }
        }
        self.is_remembered = true;
        self.reading.is_wanted = true;
    }

    fn is_online(&mut self) {
        self.reading.failures = 0;
        let is_old = self
            .reading
            .answered_at
            .is_none_or(|at| self.now.steady.saturating_sub(at) >= BETWEEN_READINGS);
        self.reading.is_wanted |= is_old || self.reading.again_at.take().is_some();
        let requests = self.additions.iter_mut().filter_map(|(request, its)| {
            its.was_refused = false;
            if let Some(opening) = &mut its.opening {
                (opening.at, opening.tries) = (Some(self.now.steady), 0);
            }
            its.card.is_some().then(|| request.clone())
        });
        let online = requests.map(|request| (request, page::Event::Online));
        self.todo.extend(online.collect::<Vec<_>>());
    }

    /// A computer that has joined and was removed from the account since. The list goes on saying that it has joined.
    fn devices_are(&mut self, devices: BTreeSet<String>) {
        let before = std::mem::replace(&mut self.devices, devices);
        let gone = self.additions.iter().filter(|(_, its)| {
            its.view.as_ref().is_some_and(|view| {
                view.state == AddState::Joined
                    && before.contains(&view.device_id)
                    && !self.devices.contains(&view.device_id)
            })
        });
        for request in gone.map(|(request, _)| request.clone()).collect::<Vec<_>>() {
            self.is_over(&request);
        }
    }

    fn opens(&mut self, request: &str) {
        if !self.is_free || self.shown.is_some() {
            return;
        }
        let now = self.now;
        let (on, has_a_row) = (self.on, self.has_a_row(request));
        let Some(its) = self.additions.get_mut(request) else {
            return;
        };
        let is_wanted = its
            .kept
            .as_ref()
            .is_some_and(|kept| kept.wanted_at.is_some());
        if !has_a_row && !is_wanted {
            return;
        }
        if its.card.is_none() {
            let about = match (&its.view, &its.kept) {
                (Some(view), _) => About::of(view),
                (None, Some(kept)) => kept.about.clone(),
                (None, None) => return,
            };
            its.card = Some(Card {
                is_again: is_wanted,
                ..Card::new(on, about.news(request, now))
            });
        }
        if let Some(card) = &mut its.card {
            card.is_reopened = true;
        }
        // The person looks at it now, and decides by themselves.
        its.was_given = true;
        self.shown = Some(request.to_owned());
    }

    fn pressed(&mut self, key: ButtonKey) {
        let Some((request, page)) = self.shown() else {
            return;
        };
        let request = request.to_owned();
        if press_of(&page, key) == Some(Press::NotMe) {
            self.wants(&request);
        }
        self.todo.push_back((request, page::Event::Pressed(key)));
    }

    /// The press is kept with the next order of the card.
    fn wants(&mut self, request: &str) {
        let now = self.now;
        let Some(its) = self.additions.get(request) else {
            return;
        };
        let mut kept = self.kept_or_new(its.kept.as_ref(), now);
        if let Some(view) = &its.view {
            kept.about = About::of(view);
        }
        kept.wanted_at = Some(now.wall);
        if let Some(its) = self.additions.get_mut(request) {
            (its.kept, its.is_dirty, its.was_given) = (Some(kept), true, true);
            if let Some(card) = &mut its.card {
                (card.has_asked_anew, card.is_again) = (false, false);
            }
        }
    }

    fn kept_or_new(&self, kept: Option<&Kept>, now: Now) -> Kept {
        kept.cloned().unwrap_or_else(|| Kept {
            version: VERSION,
            listed_at: now.wall,
            ..Kept::default()
        })
    }

    fn answer(&mut self, number: u64, answer: Answer) {
        let Some(wait) = self.pending.remove(&number) else {
            return;
        };
        match (wait, answer) {
            (Wait::List, Answer::Listed(result)) => self.listed(number, result),
            (Wait::Kept(request, then), Answer::Remembered(is_kept)) => {
                self.was_kept(request, then, is_kept);
            }
            (Wait::Challenge(request, page), Answer::Challenge(result)) => {
                self.challenged(request, page, result);
            }
            (Wait::Sign(request, page, challenge), Answer::Checked(checked)) => {
                let identity = self.own.as_ref().and_then(|own| own.identity.as_ref());
                match taking_back::signed(&challenge, checked, identity, self.now) {
                    Ok(body) => {
                        if let Some(kept) = self
                            .additions
                            .get_mut(&request)
                            .and_then(|its| its.kept.as_mut())
                        {
                            kept.cancel = Some(body);
                        }
                        self.keep(&request, Then::Cancel(page));
                    }
                    Err(answer) => self.taken_back(request, page, answer),
                }
            }
            (Wait::Cancel(request, page), Answer::AddView(result)) => {
                self.cancelled(request, page, result);
            }
            (Wait::Opened(request), Answer::Opened(is_open)) => self.opened(&request, is_open),
            _ => {}
        }
    }

    // The list

    fn listed(&mut self, number: u64, result: Result<Listing, CallError>) {
        let Some((_, marks, began)) = self.reading.out.take_if(|(out, ..)| *out == number) else {
            return;
        };
        let asked = std::mem::take(&mut self.reading.asked);
        if !matches!(result, Err(CallError::NotSent(_) | CallError::Unknown(_))) {
            self.reading.answered_at = Some(began);
        }
        match result {
            Ok(listing) => {
                self.reading.at = Some(began);
                self.reading.is_fresh = true;
                (self.reading.failures, self.reading.again_at) = (0, None);
                self.takes(listing, marks);
                for (request, number) in asked {
                    let standing = self.standing(&request);
                    self.stands(request, number, standing);
                }
            }
            Err(error) => {
                let standing =
                    replies::refused(error, self.now).map_or(Standing::NoAnswer, Standing::Refused);
                for (request, number) in asked {
                    self.stands(request, number, standing);
                }
                if self.is_unread() {
                    let pause = 10_000_u64 << self.reading.failures.min(5);
                    self.reading.again_at = Some(self.now.steady.saturating_add(pause));
                    self.reading.failures = self.reading.failures.saturating_add(1);
                }
            }
        }
        if self.tap == Tap::Waits {
            self.tap = Tap::Leads;
        }
    }

    /// The time at which this phone joined, as the service counts it: the additions have the service's times, and the phone's clock can be
    /// wrong by days. It was wrong by as much a moment ago, when the phone joined.
    fn joined(&self, listing: &Listing) -> u64 {
        let newest = listing.rows.iter().filter_map(|row| match row {
            ListedAdd::Readable(view) => Some(view.approved_at_ms),
            ListedAdd::Unreadable(_) => None,
        });
        match (self.joined_at, listing.service_ms) {
            (Some(joined), Some(service)) => {
                let ago = self.now.wall.saturating_sub(joined);
                service.saturating_sub(ago)
            }
            (Some(joined), None) => joined,
            (None, _) => newest.max().unwrap_or(0),
        }
    }

    fn takes(&mut self, listing: Listing, marks: u64) {
        let since = self.since.unwrap_or_else(|| self.joined(&listing));
        if self.since.is_none() || marks > self.answered {
            // A mark that has come since gets a reading of its own.
            self.order(Work::KeepReading { since, marks }, None);
            self.answered = self.answered.max(marks);
        }
        self.since = Some(since);
        let rows = listing.rows;

        let mut readable: BTreeMap<&str, Option<&AddView>> = BTreeMap::new();
        let mut is_one_unknown = false;
        for row in &rows {
            match row {
                // Two rows for one request say nothing about it.
                ListedAdd::Readable(view) => {
                    readable
                        .entry(&view.request)
                        .and_modify(|its| *its = None)
                        .or_insert(Some(view));
                }
                ListedAdd::Unreadable(Some(request)) => {
                    readable.insert(request, None);
                }
                ListedAdd::Unreadable(None) => is_one_unknown = true,
            }
        }
        let wall = self.now.wall;
        for (request, its) in &mut self.additions {
            match readable.get(request.as_str()) {
                // One that can't be read may still wait.
                Some(None) => {}
                None if is_one_unknown => {}
                None => its.view = None,
                Some(Some(view)) => its.view = Some((*view).clone()),
            }
            if let Some(kept) = &mut its.kept
                && readable.contains_key(request.as_str())
                && wall.abs_diff(kept.listed_at) >= DAY
            {
                (kept.listed_at, its.is_dirty) = (wall, true);
            }
        }
        for (request, view) in readable {
            if let Some(view) = view
                && !self.additions.contains_key(request)
            {
                let its = Addition {
                    view: Some(view.clone()),
                    ..Addition::default()
                };
                self.additions.insert(request.to_owned(), its);
            }
        }
        self.list = Some(rows);

        let mut over = Vec::new();
        let mut forgotten = Vec::new();
        for (request, its) in &self.additions {
            let state = its.view.as_ref().map(|view| view.state);
            if matches!(state, Some(AddState::Cancelled | AddState::Expired)) {
                over.push(request.clone());
            } else if state.is_none() && its.card.is_none() {
                match &its.kept {
                    Some(kept) if kept.wanted_at.is_some() => {}
                    Some(kept) if wall.saturating_sub(kept.listed_at) < FORGETS => {}
                    _ => forgotten.push(request.clone()),
                }
            }
        }
        for request in over {
            let its = self.additions.get(&request);
            if its.is_some_and(|its| its.card.is_some()) {
                let event = page::Event::RemovedElsewhere {
                    request: request.clone(),
                };
                self.todo.push_back((request.clone(), event));
            } else if its.is_some_and(Addition::is_wanted) {
                self.takes_out(&request);
            }
            self.is_over(&request);
        }
        for request in forgotten {
            let its = self.additions.remove(&request);
            if its.is_some_and(|its| its.kept.is_some()) {
                let work = Work::Remember {
                    request,
                    content: None,
                };
                self.order(work, None);
            }
        }
    }

    /// How an addition stands by the last list. A row that can't be read, or that may be this one, is no answer: it ends nothing.
    fn standing(&self, request: &str) -> Standing {
        let (Some(own), Some(rows)) = (&self.own, &self.list) else {
            return Standing::NoAnswer;
        };
        let its = rows.iter().filter(|row| match row {
            ListedAdd::Readable(view) => view.request == request,
            ListedAdd::Unreadable(id) => id.as_deref().is_none_or(|id| id == request),
        });
        match its.collect::<Vec<_>>()[..] {
            [] => Standing::NotListed,
            [ListedAdd::Readable(_)] => standing_for(&own.account, request, None, rows),
            _ => Standing::NoAnswer,
        }
    }

    fn stands(&mut self, request: String, number: u64, standing: Standing) {
        if matches!(standing, Standing::Gone | Standing::NotListed) {
            self.is_over(&request);
        }
        let event = page::Event::Standing(number, standing);
        self.todo.push_back((request, event));
    }

    // Taking back

    fn takes_back(&mut self, request: String, number: u64) {
        let answer = |this: &mut Self, answer| this.taken_back(request.clone(), number, answer);
        if !self.may_check(&request) {
            return answer(self, page::TakenBack::NotSent);
        }
        let its = self.additions.get(&request);
        if let Some(body) = its.and_then(|its| its.kept.as_ref()?.cancel.clone()) {
            return self.sends(request, number, body);
        }
        self.asks_for_a_question(request, number);
    }

    /// No check opens over something else, and none without the card that says what it's for.
    fn may_check(&self, request: &str) -> bool {
        self.is_free && self.shown.as_deref() == Some(request)
    }

    fn asks_for_a_question(&mut self, request: String, number: u64) {
        let Some(identity) = self.own.as_ref().and_then(|own| own.identity.as_ref()) else {
            let refused = page::TakenBack::Refused(page::Refusal::NoKey);
            return self.taken_back(request, number, refused);
        };
        let Some(selected) = self
            .additions
            .get(&request)
            .and_then(|its| its.view.clone())
        else {
            return self.taken_back(request, number, page::TakenBack::NotSent);
        };
        let work = Work::CancelChallenge {
            selected,
            approver: Approver {
                device_id: identity.phone.device_key.clone(),
                key_id: identity.key_id.clone(),
            },
            facts: None,
        };
        self.order(work, Some(Wait::Challenge(request, number)));
    }

    fn challenged(&mut self, request: String, page: u64, result: Result<Challenge, CallError>) {
        let view = self
            .additions
            .get(&request)
            .and_then(|its| its.view.as_ref());
        let identity = self.own.as_ref().and_then(|own| own.identity.as_ref());
        let Some((view, identity)) = view.zip(identity).filter(|_| self.may_check(&request)) else {
            return self.taken_back(request, page, page::TakenBack::NotSent);
        };
        match taking_back::asks(result, (view, None), identity, self.now) {
            Ok((work, challenge)) => {
                self.order(work, Some(Wait::Sign(request, page, challenge)));
            }
            Err(answer) => self.taken_back(request, page, answer),
        }
    }

    fn sends(&mut self, request: String, number: u64, body: Bytes) {
        let work = Work::Cancel {
            request: request.clone(),
            body,
        };
        self.order(work, Some(Wait::Cancel(request, number)));
    }

    fn cancelled(&mut self, request: String, page: u64, result: Result<AddView, CallError>) {
        let Some(its) = self.additions.get_mut(&request) else {
            return;
        };
        if result
            .as_ref()
            .is_err_and(taking_back::needs_another_question)
        {
            if let Some(kept) = &mut its.kept {
                (kept.cancel, its.is_dirty) = (None, true);
            }
            let asked = its.card.as_mut().map(|card| &mut card.has_asked_anew);
            if asked.is_some_and(|asked| !std::mem::replace(asked, true)) {
                return self.asks_for_a_question(request, page);
            }
        }
        let asked = its.view.clone();
        let is_it = |view: &AddView| asked.is_some_and(|asked| asked.is_the_same(view));
        let answer = taking_back::answered(result, is_it, self.now);
        self.taken_back(request, page, answer);
    }

    fn taken_back(&mut self, request: String, number: u64, answer: page::TakenBack) {
        use page::{Refusal::NoRequest, TakenBack};
        if matches!(answer, TakenBack::Done | TakenBack::Refused(NoRequest)) {
            self.is_over(&request);
        }
        if matches!(answer, TakenBack::Joined)
            && let Some(view) = self
                .additions
                .get_mut(&request)
                .and_then(|its| its.view.as_mut())
        {
            view.state = AddState::Joined;
        }
        let event = page::Event::TakenBack(number, answer);
        self.todo.push_back((request, event));
    }

    fn takes_out(&mut self, request: &str) {
        let Some(its) = self.additions.get(request) else {
            return;
        };
        let device_id = match (&its.view, &its.kept) {
            (Some(view), _) => Some(view.device_id.clone()),
            (None, Some(kept)) => Some(kept.about.device_id.clone()),
            (None, None) => None,
        };
        let work = Work::EndPairing {
            request: request.to_owned(),
            device_id,
        };
        self.order(work, None);
    }

    /// The list or the service has said so. It has no row any more, and no wish.
    fn is_over(&mut self, request: &str) {
        let now = self.now;
        let Some(its) = self.additions.get(request) else {
            return;
        };
        if its
            .kept
            .as_ref()
            .is_some_and(|kept| kept.put_away && kept.wanted_at.is_none() && kept.cancel.is_none())
        {
            return;
        }
        let has_ended = its
            .view
            .as_ref()
            .is_some_and(|view| matches!(view.state, AddState::Cancelled | AddState::Expired));
        if its.kept.is_none() && has_ended {
            // The list says it by itself, each time.
            return;
        }
        let kept = Kept {
            put_away: true,
            wanted_at: None,
            cancel: None,
            ..self.kept_or_new(its.kept.as_ref(), now)
        };
        if let Some(its) = self.additions.get_mut(request) {
            its.opening = None;
            (its.kept, its.is_dirty) = (Some(kept), true);
        }
    }

    // The page that removes a computer from the account

    fn opens_the_removal(&mut self, request: String) {
        let Some(its) = self.additions.get_mut(&request) else {
            return;
        };
        let (device_id, by) = match (&its.view, &its.kept) {
            (Some(view), _) => (view.device_id.clone(), Some(view.approver_name.clone())),
            (None, Some(kept)) => (kept.about.device_id.clone(), kept.about.by.clone()),
            (None, None) => return,
        };
        let opening = its.opening.get_or_insert(Opening {
            device_id,
            by,
            at: None,
            tries: 0,
        });
        opening.at = None;
        opening.tries += 1;
        let work = Work::OpenRemoval {
            device_id: opening.device_id.clone(),
            by: opening.by.clone(),
        };
        self.order(work, Some(Wait::Opened(request)));
    }

    fn opened(&mut self, request: &str, is_open: bool) {
        let Some(its) = self.additions.get_mut(request) else {
            return;
        };
        if is_open {
            // The decision is on that page now. The row stays here, because the person may close it there.
            (its.opening, its.card) = (None, None);
            if let Some(kept) = &mut its.kept {
                (kept.wanted_at, kept.cancel, its.is_dirty) = (None, None, true);
            }
            if self.shown.as_deref() == Some(request) {
                self.shown = None;
            }
            return;
        }
        let Some(opening) = &mut its.opening else {
            return;
        };
        if opening.tries < MOST_OPENINGS {
            opening.at = Some(self.now.steady.saturating_add(OPENS_AGAIN));
            return;
        }
        // The wish stays, and so does its row in the list of the computers, which is where the person is led to.
        (its.opening, its.card) = (None, None);
        if self.shown.as_deref() == Some(request) {
            self.shown = None;
        }
        self.order(Work::OpenComputers, None);
    }

    // What follows

    fn goes_on(&mut self, woke: bool) {
        if !self.is_ready() {
            return;
        }
        self.wishes_end();
        if woke {
            self.wakes();
        }
        self.works();
        if self.is_free && self.shown.is_none() {
            self.shows_the_next();
            self.works();
        }
        self.keeps_the_rest();
        self.reads();
        self.clears_alerts();
    }

    /// A card that needs the person comes back. Otherwise the next press that waits since the start gets one.
    fn shows_the_next(&mut self) {
        if self.tap == Tap::Leads {
            self.tap = Tap::None;
            if let [row] = self.rows().as_slice() {
                return self.opens(&row.request);
            }
        }
        let back = self.additions.iter().find(|(_, its)| {
            its.opening.is_none() && its.card.as_ref().is_some_and(Card::is_shown)
        });
        if let Some((request, _)) = back {
            self.shown = Some(request.clone());
            return;
        }
        // The list comes first, because nothing opens if it says that this is over.
        if self.list.is_none() {
            return;
        }
        let waits = self
            .additions
            .iter()
            .find(|(_, its)| its.is_wanted() && !its.was_given && its.card.is_none());
        if let Some(request) = waits.map(|(request, _)| request.clone()) {
            self.gives_the_press(&request);
        }
    }

    /// The press from before the start, or from the page of the computer, on a card of its own.
    fn gives_the_press(&mut self, request: &str) {
        if !self.is_free || self.shown.is_some() || !self.is_ready() {
            if let Some(its) = self.additions.get_mut(request) {
                its.was_given = false;
            }
            return;
        }
        if let Some(its) = self.additions.get_mut(request) {
            its.card = None;
        }
        self.opens(request);
        let Some(its) = self.additions.get_mut(request) else {
            return;
        };
        let Some(card) = &mut its.card else { return };
        (card.is_again, card.is_reopened) = (false, false);
        if let Some(main) = card.rules.page().main {
            let event = page::Event::Pressed(main.key);
            self.todo.push_back((request.to_owned(), event));
        }
    }

    /// Hands the events to the cards, and does what the cards say, until nothing is left.
    fn works(&mut self) {
        while let Some((request, event)) = self.todo.pop_front() {
            let Some(card) = self
                .additions
                .get_mut(&request)
                .and_then(|its| its.card.as_mut())
            else {
                continue;
            };
            let closes = match &event {
                page::Event::Closed => true,
                page::Event::Pressed(key) => {
                    press_of(&card.rules.page(), *key) == Some(Press::Done)
                }
                _ => false,
            };
            card.is_reopened &= !closes;
            let orders = card.rules.handle(self.now.steady, event);
            let (is_shown, is_over) = (card.is_shown(), card.rules.is_over());
            if !is_shown && self.shown.as_ref() == Some(&request) {
                self.shown = None;
            } else if is_shown && self.shown.is_none() && self.is_free {
                self.shown = Some(request.clone());
            }
            for order in orders {
                self.does(&request, order);
            }
            if is_over {
                self.was_closed(&request);
            }
        }
    }

    fn does(&mut self, request: &str, order: page::Do) {
        use page::Do;
        match order {
            Do::ReadAdds { number, .. } => self.keep(request, Then::Read(number)),
            Do::TakeBack { number, .. } => self.takes_back(request.to_owned(), number),
            Do::TakeOut { .. } => self.takes_out(request),
            Do::OpenRemoval { .. } => self.opens_the_removal(request.to_owned()),
            Do::OpenComputers => {
                self.order(Work::OpenComputers, None);
                // The sheet would stand over them.
                self.todo
                    .push_back((request.to_owned(), page::Event::Closed));
            }
            // The rules have hidden the card already. The others are never said by this card.
            _ => {}
        }
    }

    /// The card is away for good. If the person has closed it without a press, or after it was settled, the row goes, too.
    fn was_closed(&mut self, request: &str) {
        let now = self.now;
        let Some(its) = self.additions.get_mut(request) else {
            return;
        };
        its.card = None;
        if its.opening.is_some() || its.is_wanted() {
            return;
        }
        if its.kept.as_ref().is_none_or(|kept| !kept.put_away) {
            let kept = self
                .additions
                .get(request)
                .and_then(|its| its.kept.as_ref());
            let kept = Kept {
                put_away: true,
                ..self.kept_or_new(kept, now)
            };
            if let Some(its) = self.additions.get_mut(request) {
                (its.kept, its.is_dirty) = (Some(kept), true);
            }
        }
    }

    /// Whether the time may bring this card further. One that isn't on the screen waits as long as another one or something else is.
    fn may_go_on(&self, request: &str) -> bool {
        match &self.shown {
            Some(shown) => shown == request,
            None => self.is_free,
        }
    }

    fn wakes(&mut self) {
        let now = self.now.steady;
        let cards = self.additions.iter().filter(|(request, its)| {
            let at = its.card.as_ref().and_then(|card| card.rules.wakes_at());
            at.is_some_and(|at| at <= now) && self.may_go_on(request)
        });
        let cards = cards.map(|(request, _)| (request.clone(), page::Event::Woke));
        self.todo.extend(cards.collect::<Vec<_>>());
        let openings = self.additions.iter().filter(|(_, its)| {
            let at = its.opening.as_ref().and_then(|opening| opening.at);
            self.is_free && at.is_some_and(|at| at <= now)
        });
        for request in openings
            .map(|(request, _)| request.clone())
            .collect::<Vec<_>>()
        {
            self.opens_the_removal(request);
        }
        let lost = self
            .reading
            .out
            .take_if(|(.., at)| at.saturating_add(ANSWERS) <= now);
        if self.reading.again_at.take_if(|at| *at <= now).is_some() || lost.is_some() {
            self.reading.is_wanted = true;
        }
    }

    fn wishes_end_at(&self) -> Option<u64> {
        let first = self
            .additions
            .values()
            .filter_map(|its| its.kept.as_ref()?.wanted_at)
            .min()?;
        let left = first.saturating_add(DAY).saturating_sub(self.now.wall);
        Some(self.now.steady.saturating_add(left))
    }

    /// After a day nothing is tried any more. The row stands there again as long as the list has the addition.
    fn wishes_end(&mut self) {
        let now = self.now;
        let on = self.on;
        for (request, its) in &mut self.additions {
            let Some(kept) = &mut its.kept else { continue };
            if kept
                .wanted_at
                .is_none_or(|at| now.wall < at.saturating_add(DAY))
            {
                continue;
            }
            (kept.wanted_at, kept.cancel, its.is_dirty) = (None, None, true);
            its.opening = None;
            if let Some(card) = &mut its.card {
                if self.shown.as_ref() == Some(request) {
                    *card = Card {
                        is_again: true,
                        ..Card::new(on, kept.about.news(request, now))
                    };
                } else {
                    its.card = None;
                }
            }
        }
    }

    fn reads(&mut self) {
        let wants = self.reading.is_wanted || !self.reading.next.is_empty();
        if !wants || self.reading.out.is_some() {
            return;
        }
        let Some(account) = self.own.as_ref().map(|own| own.account.clone()) else {
            return;
        };
        self.reading.is_wanted = false;
        self.reading.again_at = None;
        self.reading.asked = std::mem::take(&mut self.reading.next);
        let number = self.order(Work::ListAdds { account }, Some(Wait::List));
        self.reading.out = Some((number, self.marks, self.now.steady));
    }

    /// The alerts on the lock screen are over when the list was read after them and nothing waits any more.
    fn clears_alerts(&mut self) {
        let Some(before) = self.reading.at.filter(|_| !self.alerts_are_over) else {
            return;
        };
        if self.additions.keys().any(|request| self.has_a_row(request)) {
            return;
        }
        self.alerts_are_over = true;
        self.order(Work::ClearAlerts { before }, None);
    }

    fn has_a_row(&self, request: &str) -> bool {
        let Some(own) = &self.own else { return false };
        let Some(its) = self.additions.get(request) else {
            return false;
        };
        let Some(view) = &its.view else { return false };
        let is_put_away = its.kept.as_ref().is_some_and(|kept| kept.put_away);
        let waits = matches!(
            view.state,
            AddState::Waiting | AddState::Ready | AddState::Joined
        );
        view.account == own.account
            && waits
            && view.approver_device_id != own.device_id
            && view.device_id != own.device_id
            && self.since.is_some_and(|since| view.approved_at_ms > since)
            && !is_put_away
    }

    // What goes out

    fn order(&mut self, work: Work, wait: Option<Wait>) -> u64 {
        self.number += 1;
        if let Some(wait) = wait {
            self.pending.insert(self.number, wait);
        }
        self.orders.push(Order {
            number: self.number,
            work,
        });
        self.number
    }

    /// Stores what is known about an addition, and goes on when the storage has it.
    fn keep(&mut self, request: &str, then: Then) {
        let content = self
            .additions
            .get_mut(request)
            .filter(|its| its.is_dirty || matches!(then, Then::Cancel(_)))
            .and_then(|its| {
                its.is_dirty = false;
                record::json(its.kept.as_ref()?)
            });
        let Some(content) = content else {
            return self.was_kept(request.to_owned(), then, true);
        };
        let work = Work::Remember {
            request: request.to_owned(),
            content: Some(content),
        };
        self.order(work, Some(Wait::Kept(request.to_owned(), then)));
    }

    fn keeps_the_rest(&mut self) {
        let dirty = self
            .additions
            .iter()
            .filter(|(_, its)| its.is_dirty && !its.was_refused);
        for request in dirty
            .map(|(request, _)| request.clone())
            .collect::<Vec<_>>()
        {
            self.keep(&request, Then::Nothing);
        }
    }

    fn was_kept(&mut self, request: String, then: Then, is_kept: bool) {
        if !is_kept && let Some(its) = self.additions.get_mut(&request) {
            (its.is_dirty, its.was_refused) = (true, true);
        }
        match then {
            Then::Nothing => {}
            Then::Read(number) if is_kept && self.reading.is_fresh => {
                let standing = self.standing(&request);
                self.stands(request, number, standing);
            }
            Then::Read(number) if is_kept => self.reading.next.push((request, number)),
            Then::Read(number) => self.stands(request, number, Standing::NoAnswer),
            Then::Cancel(number) => {
                let its = self.additions.get(&request);
                match its.and_then(|its| its.kept.as_ref()?.cancel.clone()) {
                    Some(body) if is_kept => self.sends(request, number, body),
                    _ => self.taken_back(request, number, page::TakenBack::NotSent),
                }
            }
        }
    }
}

impl Addition {
    fn is_wanted(&self) -> bool {
        self.kept
            .as_ref()
            .is_some_and(|kept| kept.wanted_at.is_some())
    }
}

impl AddView {
    /// Whether another answer is about the same addition. Its state and times can differ.
    fn is_the_same(&self, other: &Self) -> bool {
        self.request == other.request
            && self.account == other.account
            && self.device_id == other.device_id
            && self.name == other.name
            && self.platform == other.platform
            && self.network() == other.network()
            && self.approver_device_id == other.approver_device_id
    }
}

/// What a button does, if it stands on this page and works.
fn press_of(page: &Page, key: ButtonKey) -> Option<Press> {
    let buttons = [page.main.as_ref(), page.second.as_ref()];
    let mut buttons = buttons.into_iter().flatten();
    let button = buttons.find(|button| button.key == key)?;
    button.works.then_some(button.press)
}

fn read(content: &Bytes) -> Option<Kept> {
    serde_json::from_slice::<Kept>(content.expose())
        .ok()
        .filter(|kept| kept.version == VERSION)
}
