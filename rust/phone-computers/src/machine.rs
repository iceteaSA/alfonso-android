//! Who is asked when, and which answer counts.

use std::collections::BTreeMap;

use all_computers::{
    FromHere, Notes, Reach, Seen, Snapshot, Update, Which, ask_notes, updates, words,
};
use phone_views::Millis;
use sentences::Language;

use crate::KEPT;
use crate::events::{At, Came, Computer, Event, Offered, Order, QuestionId, What};
use crate::form::form;
use crate::made;
use crate::notes::versions;
use crate::page::{Opened, Page, Pulls, VersionNotes};

/// A page that comes to the front asks no computer whose last answer is younger than this.
const FRESH: Millis = 10_000;
/// So often a computer is asked while a page is in front.
const EVERY: Millis = 60_000;
/// The answer of a computer is written down at most so often while a page is in front.
const KEEP_EVERY: Millis = 60_000;
/// A larger answer isn't read at all. It's twice of what the service sends at most.
const MOST: usize = 2 * KEPT;

/// The answer of a computer whose service is too old to tell anything about itself.
const SERVICE_TOO_OLD: &str = "service_too_old";

/// The rules for the four pages.
#[derive(Debug)]
pub struct Computers {
    language: Language,
    all: Vec<One>,
    last_question: u64,
    is_open: bool,
    app_is_in_front: bool,
    at: Option<At>,
    /// The person has pulled the page down, and the answers aren't there yet.
    is_refreshing: bool,
    whats_new: Option<WhatsNew>,
}

/// What is known while the page with the updates is open, also below another one.
#[derive(Debug, Default)]
struct WhatsNew {
    /// The id of the part whose row is open.
    open: Option<String>,
    notes: BTreeMap<Which, (Notes, Vec<VersionNotes>)>,
}

/// One computer.
#[derive(Debug)]
struct One {
    its: Computer,
    /// The question that is under way.
    out: Option<Out>,
    /// What it said last.
    snapshot: Option<Snapshot>,
    /// It has answered since the start, or refused, so what was kept of it doesn't count any more.
    has_told: bool,
    /// Its service is too old to tell of itself. In this session that's its last word about it.
    is_too_old: bool,
    /// When it has answered in this session last.
    answered_at: Option<Millis>,
    /// When it's asked next in this session.
    next: Millis,
    /// Whom it couldn't tell what is new: the part and the version.
    no_notes: Vec<(Which, String)>,
    /// What was found in the storage, until a page is open and somebody needs it.
    found: Option<Vec<u8>>,
    keeping: Keeping,
}

#[derive(Debug)]
struct Out {
    id: QuestionId,
    session: u64,
    about: About,
}

#[derive(Debug, PartialEq)]
enum About {
    Itself,
    /// The part, and the version to which its row leads.
    Notes(Which, String),
}

/// What of a computer's answers is in the storage.
#[derive(Debug, Default)]
struct Keeping {
    /// What the one that is there says, without its measurements.
    form: Option<u64>,
    written_at: Option<Millis>,
    /// A newer one that says something else, and that has to be written.
    waits: Option<(Option<u64>, Vec<u8>)>,
}

impl One {
    fn new(its: Computer) -> Self {
        Self {
            its,
            out: None,
            snapshot: None,
            has_told: false,
            is_too_old: false,
            answered_at: None,
            next: 0,
            no_notes: Vec::new(),
            found: None,
            keeping: Keeping::default(),
        }
    }

    fn is_asked_about_itself(&self) -> bool {
        (self.out.as_ref()).is_some_and(|out| out.about == About::Itself)
    }

    /// Asks it at once, unless it's being asked already.
    fn is_due(&mut self, now: Millis) {
        if !self.is_asked_about_itself() {
            self.next = self.next.min(now);
        }
    }

    /// A new page is in front.
    fn is_looked_at(&mut self, now: Millis) {
        let is_fresh = self
            .answered_at
            .is_some_and(|at| now.saturating_sub(at) < FRESH);
        if !is_fresh {
            self.is_due(now);
        }
    }

    fn becomes(&mut self, its: Computer, now: Millis) {
        let (before, before_it) = (self.its.link.map(|link| link.session), self.its.can_tell());
        self.its = its;
        if self.its.link.map(|link| link.session) != before {
            self.is_too_old = false;
            self.answered_at = None;
            self.next = 0;
            self.no_notes.clear();
        } else if before_it.is_none() && self.its.can_tell().is_some() {
            self.is_looked_at(now);
        }
    }

    fn reach(&self) -> Reach {
        let since_ms = self.its.last_answer();
        if !self.its.is_there() {
            return Reach::Off { since_ms };
        }
        match self.its.link.map(|link| link.read) {
            Some(Offered::TooOld) => Reach::TooOld,
            Some(Offered::SwitchedOff) => Reach::Refused,
            Some(Offered::Yes) if self.is_too_old => Reach::TooOld,
            // While it's being updated there can be no session, and it's there all the same.
            Some(Offered::Yes | Offered::NotKnownYet) | None => Reach::Connected,
        }
    }

    /// Takes the first look at what was found.
    fn unpacks(&mut self) {
        let Some(found) = self.found.take() else {
            return;
        };
        if !self.has_told && self.snapshot.is_none() {
            self.snapshot = Snapshot::read_answer(&found).ok();
        }
        if self.keeping.form.is_none() && self.keeping.written_at.is_none() {
            self.keeping.form = form(&found);
        }
    }

    /// An answer has come, and the storage may have to hear of it.
    fn is_to_keep(&mut self, answer: &[u8]) {
        // A computer that sends more than the service ever does is believed, but it takes no room here.
        if answer.len() > KEPT {
            return;
        }
        let form = form(answer);
        self.keeping.waits =
            (form.is_none() || form != self.keeping.form).then(|| (form, answer.to_owned()));
    }

    fn keeps(&mut self, now: Millis) -> Option<Order> {
        let (form, answer) = self.keeping.waits.take()?;
        self.keeping.form = form;
        self.keeping.written_at = Some(now);
        Some(Order::Keep {
            computer: self.its.key.clone(),
            answer,
        })
    }

    /// When what waits may be written while a page is in front. It can have passed.
    fn keeps_at(&self) -> Option<Millis> {
        self.keeping.waits.as_ref()?;
        Some(self.keeping.written_at.map_or(0, |at| at + KEEP_EVERY))
    }
}

/// What this phone calls a computer, in one text. Two with the same name have to be told apart in a sentence, too.
fn called(its: &Computer) -> String {
    match &its.name.mark {
        Some(mark) => format!("{} ({mark})", its.name.name),
        None => its.name.name.to_string(),
    }
}

fn seen<'a>(all: &'a [One], names: &'a [String]) -> Vec<Seen<'a>> {
    let all = all.iter().zip(names);
    all.map(|(one, name)| Seen {
        id: one.its.key.as_str(),
        name,
        here: false,
        // No computer tells a phone which one that is.
        main: false,
        reach: one.reach(),
        snapshot: one.snapshot.as_ref(),
        // Nothing is updated from here, so no row may say that it could be, or why not.
        updates_from_here: FromHere::NotKnown,
        counts_there: None,
        start_sent: false,
    })
    .collect()
}

/// Those that can't say what this update brings.
fn without<'a>(all: &'a [One], update: &Update) -> Vec<&'a str> {
    let cant = |one: &&One| {
        let offers = (one.its.link).is_some_and(|link| link.notes == Offered::Yes);
        let has_refused =
            (one.no_notes.iter()).any(|(which, to)| *which == update.which && *to == update.to);
        !offers || !one.its.is_there() || has_refused
    };
    let all = all.iter().filter(cant);
    all.map(|one| one.its.key.as_str()).collect()
}

impl Default for Computers {
    fn default() -> Self {
        Self {
            language: Language::English,
            all: Vec::new(),
            last_question: 0,
            is_open: false,
            app_is_in_front: false,
            at: None,
            is_refreshing: false,
            whats_new: None,
        }
    }
}

impl Computers {
    /// Takes an event, and says what to do. `now` is a clock that only goes on.
    pub fn handle(&mut self, event: Event<'_>, now: Millis) -> Vec<Order> {
        let mut orders = Vec::new();
        let was_in_front = self.is_in_front();
        match event {
            Event::Computers(computers) => self.are(computers, now, &mut orders),
            Event::Speaks(language) => self.language = language,
            Event::InFront(is_in_front) => self.app_is_in_front = is_in_front,
            Event::Opened => {
                self.is_open = true;
                self.all.iter_mut().for_each(One::unpacks);
            }
            Event::Closed => {
                self.is_open = false;
                self.at = None;
                self.whats_new = None;
                let out = self.all.iter_mut().filter_map(|one| one.out.take());
                orders.extend(out.map(|out| Order::Forget(out.id)));
            }
            Event::Comes(at) => self.comes(at, now),
            Event::Leaves(at) => {
                if self.at == Some(at) {
                    self.at = None;
                }
            }
            Event::Pulled => self.is_pulled(now),
            Event::Unfolds { part, is_open } => {
                if let Some(new) = &mut self.whats_new {
                    if is_open {
                        new.open = Some(part.to_owned());
                    } else if new.open.as_deref() == Some(part) {
                        new.open = None;
                    }
                }
            }
            Event::Ended(id, came) => self.ended(id, came, now, &mut orders),
            Event::Found(computer, value) => {
                let one = self.all.iter_mut().find(|one| one.its.key == computer);
                if let Some(one) = one {
                    one.found = value.map(<[u8]>::to_owned);
                    if self.is_open {
                        one.unpacks();
                    }
                }
            }
            Event::Tick => {}
        }
        if self.is_in_front() && !was_in_front {
            self.all.iter_mut().for_each(|one| one.is_looked_at(now));
        }
        self.goes_on(now, &mut orders);
        orders
    }

    fn is_in_front(&self) -> bool {
        self.is_open && self.app_is_in_front && self.at.is_some()
    }

    fn are(&mut self, computers: Vec<Computer>, now: Millis, orders: &mut Vec<Order>) {
        let mut before = std::mem::take(&mut self.all);
        for its in computers {
            let known = (before.iter())
                .position(|one| one.its.key == its.key && one.its.pairing == its.pairing);
            self.all.push(match known {
                Some(at) => {
                    let mut one = before.swap_remove(at);
                    one.becomes(its, now);
                    one
                }
                None => {
                    orders.push(Order::Find(its.key.clone()));
                    One::new(its)
                }
            });
        }
        let gone = before.into_iter().filter_map(|one| one.out);
        orders.extend(gone.map(|out| Order::Forget(out.id)));
    }

    fn comes(&mut self, at: At, now: Millis) {
        if !self.is_open || self.at.as_ref() == Some(&at) {
            return;
        }
        // What is new is forgotten with its page, and not when another page lies over that.
        if at == At::Updates {
            self.whats_new.get_or_insert_default();
        } else {
            self.whats_new = None;
        }
        self.at = Some(at);
        self.all.iter_mut().for_each(|one| one.is_looked_at(now));
    }

    fn is_pulled(&mut self, now: Millis) {
        if !self.is_in_front() {
            return;
        }
        for one in &mut self.all {
            one.is_due(now);
            one.no_notes.clear();
        }
        self.is_refreshing = true;
    }

    fn ended(&mut self, id: QuestionId, came: Came<'_>, now: Millis, orders: &mut Vec<Order>) {
        let is_its = |one: &&mut One| one.out.as_ref().is_some_and(|out| out.id == id);
        let Some(one) = self.all.iter_mut().find(is_its) else {
            return;
        };
        let Some(out) = one.out.take() else { return };
        // What ended with the last session says nothing about this one.
        let is_this_session = one.its.link.is_some_and(|link| link.session == out.session);
        match out.about {
            About::Itself => {
                match came {
                    Came::Answer(body) => match read(body) {
                        Ok(snapshot) => {
                            one.snapshot = Some(snapshot);
                            (one.has_told, one.is_too_old) = (true, false);
                            one.is_to_keep(body);
                        }
                        Err(why) => orders.push(Order::Note(why)),
                    },
                    Came::Refused(SERVICE_TOO_OLD) if is_this_session => {
                        (one.has_told, one.is_too_old) = (true, true);
                    }
                    // `not_ready` is among them: it says so for some seconds after a start.
                    Came::Refused(_) | Came::Nothing => {}
                }
                if is_this_session && came != Came::Nothing {
                    one.answered_at = Some(now);
                }
            }
            About::Notes(which, to) => {
                let notes = match came {
                    Came::Answer(body) => Notes::read_answer(body)
                        .map_err(|why| orders.push(Order::Note(why.to_string())))
                        .ok()
                        .filter(|notes| *notes.which() == which),
                    Came::Refused(_) | Came::Nothing => None,
                };
                let found = notes
                    .as_ref()
                    .is_some_and(|notes| is_for(notes, &which, &to));
                // It can also have another update by now, or none. It says so itself when it's asked about itself the next time.
                if !found && is_this_session {
                    one.no_notes.push((which.clone(), to));
                }
                if let (Some(notes), Some(new)) = (notes, &mut self.whats_new) {
                    let shown = versions(&notes);
                    new.notes.insert(which, (notes, shown));
                }
            }
        }
    }

    /// Everything that follows from how things are now: what is asked and what is written.
    fn goes_on(&mut self, now: Millis, orders: &mut Vec<Order>) {
        let is_in_front = self.is_in_front();
        for one in &mut self.all {
            if !is_in_front || one.keeps_at().is_some_and(|at| at <= now) {
                orders.extend(one.keeps(now));
            }
        }
        if is_in_front {
            self.asks_what_is_new(orders);
            for at in 0..self.all.len() {
                let one = &mut self.all[at];
                let Some(session) = one.its.can_tell() else {
                    continue;
                };
                if one.out.is_none() && one.next <= now {
                    one.next = now + EVERY;
                    self.asks(at, session, About::Itself, orders);
                }
            }
        }
        self.is_refreshing &= is_in_front
            && (self.all.iter()).any(|one| {
                one.is_asked_about_itself() || one.its.can_tell().is_some() && one.next <= now
            });
    }

    fn asks(&mut self, at: usize, session: u64, about: About, orders: &mut Vec<Order>) {
        self.last_question += 1;
        let id = QuestionId(self.last_question);
        let Some(one) = self.all.get_mut(at) else {
            return;
        };
        orders.push(Order::Ask {
            id,
            computer: one.its.key.clone(),
            what: match &about {
                About::Itself => What::Itself,
                About::Notes(which, _) => What::Notes(which.id().to_owned()),
            },
        });
        one.out = Some(Out { id, session, about });
    }

    /// Asks one computer what the version in the open row brings, unless that's known or being asked.
    fn asks_what_is_new(&mut self, orders: &mut Vec<Order>) {
        let Some(open) = self.whats_new.as_ref().and_then(|new| new.open.clone()) else {
            return;
        };
        let names: Vec<String> = self.all.iter().map(|one| called(&one.its)).collect();
        let (update, whom) = {
            let seen = seen(&self.all, &names);
            let mut rows = updates(&seen).into_iter();
            let update = rows.find(|update| update.which.id() == open);
            let whom = (update.as_ref())
                .and_then(|update| ask_notes(&seen, &update.which, &without(&self.all, update)))
                .and_then(|id| self.all.iter().position(|one| one.its.key.as_str() == id));
            (update, whom)
        };
        let known = (update.as_ref()).is_some_and(|update| self.notes_for(update).is_some());
        let Some(update) = update.filter(|update| known || whom.is_some() || self.is_asked(update))
        else {
            // The row is gone, or nobody can say what stands in it. It closes, and doesn't open again by itself.
            if let Some(new) = &mut self.whats_new {
                new.open = None;
            }
            return;
        };
        if known || self.is_asked(&update) {
            return;
        }
        let Some(whom) = whom else { return };
        let Some(one) = self.all.get(whom) else {
            return;
        };
        let session = one.its.link.filter(|_| one.out.is_none());
        if let Some(link) = session {
            let about = About::Notes(update.which, update.to);
            self.asks(whom, link.session, about, orders);
        }
    }

    fn is_asked(&self, update: &Update) -> bool {
        let mut out = self.all.iter().filter_map(|one| one.out.as_ref());
        out.any(|out| match &out.about {
            About::Notes(which, to) => *which == update.which && *to == update.to,
            About::Itself => false,
        })
    }

    fn notes_for(&self, update: &Update) -> Option<&(Notes, Vec<VersionNotes>)> {
        let its = self.whats_new.as_ref()?.notes.get(&update.which)?;
        its.0.belongs_to(update).then_some(its)
    }

    /// The next moment for an [`Event::Tick`]. It lies behind the last event.
    pub fn wake_at(&self) -> Option<Millis> {
        if !self.is_in_front() {
            return None;
        }
        let asks = self
            .all
            .iter()
            .filter(|one| one.out.is_none() && one.its.can_tell().is_some());
        let asks = asks.map(|one| one.next);
        asks.chain(self.all.iter().filter_map(One::keeps_at)).min()
    }

    /// Everything that the four pages show now.
    pub fn page(&self) -> Page {
        let language = self.language;
        let can_be_asked = self.all.iter().any(|one| one.its.can_tell().is_some());
        let pulls = match (self.is_refreshing, can_be_asked) {
            (true, _) => Pulls::UnderWay,
            (false, true) => Pulls::Offered,
            (false, false) => Pulls::Not,
        };
        if !can_be_asked && self.all.iter().all(|one| one.snapshot.is_none()) {
            return Page {
                pulls,
                ..Page::default()
            };
        }
        let names: Vec<String> = self.all.iter().map(|one| called(&one.its)).collect();
        let seen = seen(&self.all, &names);
        let computers: Vec<Computer> = self.all.iter().map(|one| one.its.clone()).collect();
        let pairs = || self.all.iter().zip(&seen);
        let is_awaited = |one: &One| {
            one.snapshot.is_none()
                && one.reach() == Reach::Connected
                && (one.answered_at.is_none() && one.its.can_tell().is_some())
        };
        let opens = |update: &Update| {
            let known = self.notes_for(update);
            let can_be_asked =
                || ask_notes(&seen, &update.which, &without(&self.all, update)).is_some();
            let opens = known.is_some() || self.is_asked(update) || can_be_asked();
            let open = self.whats_new.as_ref().and_then(|new| new.open.as_deref());
            let is_open = opens && open == Some(update.which.id());
            (opens, is_open.then(|| self.opened(update)))
        };
        let has_told = |its: &Computer| {
            let one = self.all.iter().find(|one| one.its.key == its.key);
            one.is_some_and(|one| one.snapshot.is_some() || one.answered_at.is_some())
        };
        Page {
            pulls,
            updates_row: made::updates_row(language, &seen),
            list: pairs()
                .filter_map(|(one, its)| made::in_list(language, &one.its, its))
                .collect(),
            computers: (self.all.iter())
                .map(|one| made::parts_of(language, &one.its, &seen, is_awaited(one)))
                .collect(),
            updates: Some(made::updates_page(
                language, &seen, &computers, has_told, opens,
            )),
        }
    }

    fn opened(&self, update: &Update) -> Opened {
        let language = self.language;
        let known = self.notes_for(update);
        let notes = known.map(|(notes, _)| notes);
        Opened {
            is_awaited: known.is_none(),
            notes: known.map(|(_, shown)| shown.clone()).unwrap_or_default(),
            older: notes.and_then(|notes| words::older_notes(language, notes)),
            comes_with: (notes.and_then(Notes::notes_in))
                .map(|which| words::notes_in(language, which)),
            others: words::others(language, &update.others),
        }
    }
}

/// Whether these notes are about this version of this part.
fn is_for(notes: &Notes, which: &Which, to: &str) -> bool {
    notes.belongs_to(&Update {
        which: which.clone(),
        name: String::new(),
        from: None,
        to: to.to_owned(),
        others: Vec::new(),
        notes_in: None,
    })
}

fn read(body: &[u8]) -> Result<Snapshot, String> {
    if body.len() > MOST {
        return Err(format!("a computer's answer has {} bytes", body.len()));
    }
    Snapshot::read_answer(body).map_err(|why| why.to_string())
}
