//! One computer: its list, how that is kept right, and what is asked for next.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    sync::Arc,
};

use phone_merge::Millis;

use crate::{
    answer::{Sent, Template},
    automations::{AskId, Computer, Now, Offers, Reach, WatchId},
    held::{Held, State},
    limits,
    rows::{ComputerName, More, Refusal},
};

/// Moments that somebody waits for, with the next one of those that haven't come.
pub(crate) struct Clock {
    pub now: Now,
    pub next: Option<Millis>,
}

impl Clock {
    pub(crate) fn new(now: Now) -> Self {
        Self { now, next: None }
    }

    pub(crate) fn has_come(&mut self, at: Millis) -> bool {
        let has_come = at <= self.now.steady;
        if !has_come {
            self.next = Some(self.next.map_or(at, |next| next.min(at)));
        }
        has_come
    }
}

/// The automations of a computer, by its last word.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct List {
    pub rows: BTreeMap<Arc<str>, Arc<Held>>,
    /// Those that can't be read.
    unreadable: BTreeSet<Arc<str>>,
    /// How many can't be read of which not even the id is known.
    nameless: u32,
    pub removed: Option<u32>,
}

impl List {
    pub(crate) fn unreadable(&self) -> u32 {
        u32::try_from(self.unreadable.len())
            .unwrap_or(u32::MAX)
            .saturating_add(self.nameless)
    }

    pub(crate) fn has_unreadable(&self, id: &str) -> bool {
        self.unreadable.contains(id)
    }

    /// Puts a whole list in the place of this one. A row that is the same stays the same object, so that nobody makes its
    /// card again.
    fn replace(&mut self, sent: Sent) {
        let mut old = std::mem::take(&mut self.rows);
        self.unreadable = sent.unreadable.into_iter().collect();
        self.nameless = sent.nameless;
        self.removed = sent.removed;
        for row in sent.rows {
            // Only those that are left are asked for, and an older computer may send others with them.
            if row.state == State::Removed {
                continue;
            }
            // Two rows had this id, and the other one can't be read.
            self.unreadable.remove(&row.id);
            let row = match old.remove(&row.id) {
                Some(before) if *before == row => before,
                _ => Arc::new(row),
            };
            self.rows.insert(row.id.clone(), row);
        }
    }

    fn change(&mut self, sent: Sent, gone: Vec<Arc<str>>) {
        for id in gone {
            self.rows.remove(&id);
            self.unreadable.remove(&id);
        }
        for id in sent.unreadable {
            // How it stood before isn't true any more.
            self.rows.remove(&id);
            self.unreadable.insert(id);
        }
        for row in sent.rows {
            self.unreadable.remove(&row.id);
            if row.state == State::Removed {
                self.rows.remove(&row.id);
            } else {
                self.rows.insert(row.id.clone(), Arc::new(row));
            }
        }
        if sent.removed.is_some() {
            self.removed = sent.removed;
        }
    }
}

/// Why the last word of a computer isn't a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    NoAnswer,
    NotAllowed(Refusal),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Watch {
    /// It isn't open, and is opened next.
    Closed,
    Open {
        id: WatchId,
        since: Millis,
        /// It has sent its first frame.
        has_told: bool,
    },
    /// It has ended, and is opened again at this moment.
    Resting(Millis),
    /// It can't be had for now, and the list is read instead.
    Replaced,
}

#[derive(Clone, Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    pub name: Arc<ComputerName>,
    pub reach: Reach,
    /// `None` until there is one. It stays when the computer doesn't answer.
    pub list: Option<List>,
    pub trouble: Option<Trouble>,
    /// When the list was last known to be right, unless a watch keeps it so.
    pub checked_at: Option<Now>,
    pub watch: Watch,
    /// What the last frame was called. The next changes have to build on it.
    digest: Option<Arc<str>>,
    /// The computer doesn't know changes in its watch. True until the next session.
    pub knows_no_changes: bool,
    /// The computer can't send the removed ones alone. True until the next session.
    pub knows_no_only_removed: bool,
    /// The reading of the list that is under way.
    pub read: Option<AskId>,
    /// Only a new watch or read can answer the request for a fresh overview.
    refresh: bool,
    /// The last reading of the list, also one that has ended.
    last_read: u64,
    /// When that was asked for, on the steady clock.
    read_at: Option<Millis>,
    /// When it's to be read next, if no watch keeps it right.
    poll_at: Millis,
    /// The watch has said that the list is another one and too long for a frame. Only a reading that was asked for after
    /// this number brings it.
    owed: Option<u64>,
    /// The list is as new as something that was asked for with this number. Of two that come in the wrong order the older one
    /// is thrown away.
    pub number: u64,
    /// How often in a row the watch had to rest.
    rests: u32,
    ended_early: bool,
    pub templates: Templates,
    pub removed: Removed,
}

/// The templates of a computer.
#[derive(Clone, Debug, Default)]
pub(crate) struct Templates {
    /// `None` until they are read.
    pub list: Option<HashMap<Arc<str>, Arc<Template>>>,
    pub unreadable: u32,
    pub read: Option<AskId>,
    read_at: Option<Millis>,
    /// Somebody has opened the page since.
    pub wanted: bool,
    /// Names that the computer doesn't have, although an automation says so. Nobody asks for them again.
    missing: HashSet<Arc<str>>,
    /// The computer doesn't show them.
    pub is_refused: bool,
    /// The last reading has brought nothing. The next one is a minute after it.
    pub has_failed: bool,
}

impl Templates {
    /// Nothing is there to be shown, and nobody knows whether the next reading will bring it.
    pub(crate) fn cant_be_read(&self) -> bool {
        self.has_failed && self.list.is_none()
    }
}

/// The removed ones of a computer, as far as they were asked for.
#[derive(Clone, Debug, Default)]
pub(crate) struct Removed {
    pub rows: Vec<Arc<Held>>,
    ids: HashSet<Arc<str>>,
    pub total: Option<u32>,
    cursor: Option<String>,
    pub read: Option<AskId>,
    /// A page is to be asked for.
    is_wanted: bool,
    /// The next page is the first one, and takes the place of what is here.
    is_first: bool,
    has_failed: bool,
    /// Something of it has come since the page was opened.
    has_come: bool,
    /// The computer didn't know the place of a next page since the page was opened.
    has_begun_anew: bool,
    /// Somebody looks at the page of them.
    is_looked_at: bool,
    /// How many there were by the list when the first page was asked for.
    counted: Option<u32>,
}

/// What to do for the list of a computer.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Next {
    CloseWatch(WatchId),
    OpenWatch,
    Read,
}

impl Lane {
    pub(crate) fn new(computer: &Computer, name: &Arc<ComputerName>) -> Self {
        Self {
            computer: computer.clone(),
            name: name.clone(),
            reach: Reach::Connecting,
            list: None,
            trouble: None,
            checked_at: None,
            watch: Watch::Closed,
            digest: None,
            knows_no_changes: false,
            knows_no_only_removed: false,
            read: None,
            refresh: false,
            last_read: 0,
            read_at: None,
            poll_at: 0,
            owed: None,
            number: 0,
            rests: 0,
            ended_early: false,
            templates: Templates::default(),
            removed: Removed::default(),
        }
    }

    pub(crate) fn offers(&self) -> Offers {
        match self.reach {
            Reach::Here { offers, .. } => offers,
            Reach::Connecting | Reach::Silent => Offers::default(),
        }
    }

    pub(crate) fn is_here(&self) -> bool {
        matches!(self.reach, Reach::Here { .. })
    }

    /// It's there, and nothing of it could show the automations.
    pub(crate) fn offers_no_list(&self) -> bool {
        self.is_here() && !self.offers().overview && !self.offers().overview_watch
    }

    pub(crate) fn is_refused(&self) -> bool {
        matches!(self.trouble, Some(Trouble::NotAllowed(_)))
    }

    /// Whether a watch keeps the list right.
    pub(crate) fn is_watched(&self) -> bool {
        matches!(self.watch, Watch::Open { has_told: true, .. }) && self.trouble.is_none()
    }

    /// The page has come to the front, or there is a new session: everything gets a new chance.
    pub(crate) fn begin(&mut self, now: Now) {
        self.watch = Watch::Closed;
        self.rests = 0;
        self.ended_early = false;
        self.owed = None;
        if self.trouble == Some(Trouble::NoAnswer) {
            self.trouble = None;
        }
        // The first frame of a watch is the list. It's only read if that doesn't come.
        self.poll_at = if self.offers().overview_watch {
            now.steady + limits::READ_EVERY
        } else {
            now.steady
        };
        self.templates.wanted = true;
        if self.templates.cant_be_read() {
            (self.templates.has_failed, self.templates.read_at) = (false, None);
        }
    }

    /// The session is gone with everything that was open in it.
    pub(crate) fn end_session(&mut self, now: Now) {
        self.stop_watching(now);
        self.read = None;
        self.knows_no_changes = false;
        self.knows_no_only_removed = false;
        if self.is_refused() {
            self.trouble = None;
        }
        self.templates.read = None;
        self.templates.is_refused = false;
        if self.removed.read.take().is_some() {
            self.removed.is_wanted = true;
        }
    }

    pub(crate) fn refresh_overview(&mut self) -> (Option<AskId>, Option<WatchId>) {
        self.refresh = true;
        self.checked_at = None;
        self.digest = None;
        self.owed = None;
        self.read_at = None;
        let watch = match std::mem::replace(&mut self.watch, Watch::Closed) {
            Watch::Open { id, .. } => Some(id),
            _ => None,
        };
        (self.read.take(), watch)
    }

    /// The watch isn't open any more. Returns its number if it was.
    pub(crate) fn stop_watching(&mut self, now: Now) -> Option<WatchId> {
        if self.is_watched() && self.owed.is_none() {
            self.checked_at = Some(now);
        }
        self.digest = None;
        self.owed = None;
        match std::mem::replace(&mut self.watch, Watch::Closed) {
            Watch::Open { id, .. } => Some(id),
            _ => None,
        }
    }

    /// The watch has ended for a reason that may be over soon. The first time it's opened again at once.
    pub(crate) fn rest(&mut self, now: Now) {
        let Watch::Open { since, .. } = self.watch else {
            return;
        };
        let has_lasted = now.steady - since >= limits::LASTED;
        if has_lasted {
            self.rests = 0;
        }
        let twice_early = !has_lasted && self.ended_early;
        self.ended_early = !has_lasted;
        self.stop_watching(now);
        if twice_early {
            let wait = limits::SECOND << self.rests.min(16);
            self.rests += 1;
            self.watch = Watch::Resting(now.steady + wait.min(limits::LONGEST_REST));
        }
    }

    /// The watch can't be had, so the list is read from time to time, at first now.
    pub(crate) fn replace_watch(&mut self, now: Now) {
        self.stop_watching(now);
        self.watch = Watch::Replaced;
        self.poll_at = now.steady;
    }

    pub(crate) fn opened(&mut self, id: WatchId, now: Now) {
        if std::mem::take(&mut self.refresh) {
            // The new watch starts with a whole list. Give it the same chance as on opening the page.
            self.poll_at = now.steady + limits::READ_EVERY;
        }
        self.watch = Watch::Open {
            id,
            since: now.steady,
            has_told: false,
        };
    }

    pub(crate) fn asked(&mut self, id: AskId, now: Now) {
        self.refresh = false;
        self.read = Some(id);
        self.last_read = id.0;
        self.read_at = Some(now.steady);
        self.poll_at = now.steady + limits::READ_EVERY;
    }

    /// What has to be done for the list. `unproven` has the taps of which only a list that was asked for later can say what
    /// became of them: the number after which it has to be asked for, and when the tap ended.
    pub(crate) fn next(&self, unproven: &[(u64, Millis)], clock: &mut Clock) -> Option<Next> {
        let offers = self.offers();
        if self.is_refused() || self.offers_no_list() || !self.is_here() {
            return None;
        }
        let watch = match &self.watch {
            Watch::Open { id, .. } => id.0,
            _ => 0,
        };
        // Also a reading that has failed: the next one has its own time, or a computer in trouble would be asked without end.
        let newest = self.last_read.max(watch);
        let mut must_read = false;
        for (after, ended) in unproven {
            if newest > *after {
                continue;
            }
            match &self.watch {
                // Mostly the next frame shows it. If none does, somebody has undone it before the computer put its changes
                // together, and then this watch never speaks of it.
                Watch::Open { id, .. } if clock.has_come(ended + limits::SHOWS_WITHIN) => {
                    return Some(Next::CloseWatch(*id));
                }
                Watch::Open { .. } => {}
                Watch::Closed if offers.overview_watch => {}
                _ => must_read = true,
            }
        }
        if offers.overview_watch {
            match self.watch {
                Watch::Closed => return Some(Next::OpenWatch),
                Watch::Resting(until) if clock.has_come(until) => return Some(Next::OpenWatch),
                _ => {}
            }
        }
        if self.read.is_some() || !offers.overview {
            return None;
        }
        let is_due = if self.owed.is_some() {
            let next = self.read_at.map(|at| at + limits::HINT_EVERY);
            next.is_none_or(|at| clock.has_come(at))
        } else {
            self.refresh || must_read || !self.is_watched() && clock.has_come(self.poll_at)
        };
        is_due.then_some(Next::Read)
    }

    fn is_told(&mut self, now: Now) {
        self.checked_at = Some(now);
        self.trouble = None;
        self.poll_at = now.steady + limits::READ_EVERY;
    }

    /// The first frame of a watch is as new as its opening. Returns whether this is one, and with which number.
    fn hears(&mut self, number: u64) -> Option<u64> {
        self.number = number;
        match &mut self.watch {
            Watch::Open { id, has_told, .. } => {
                (!std::mem::replace(has_told, true)).then_some(id.0)
            }
            _ => None,
        }
    }

    /// A whole list from the watch. `number` is a new one. Returns after which number it was asked for, if that is known.
    pub(crate) fn snapshot(
        &mut self,
        digest: Option<Arc<str>>,
        sent: Sent,
        number: u64,
        now: Now,
    ) -> Option<u64> {
        let first = self.hears(number);
        self.digest = digest;
        self.owed = None;
        self.is_told(now);
        self.list.get_or_insert_default().replace(sent);
        first
    }

    /// Changes from the watch. Returns `false` if they don't build on what is held: then the watch has to be opened anew.
    pub(crate) fn changes(
        &mut self,
        base: Option<&Arc<str>>,
        digest: Option<Arc<str>>,
        sent: Sent,
        gone: Vec<Arc<str>>,
        number: u64,
        now: Now,
    ) -> bool {
        if self.digest.is_none() || base != self.digest.as_ref() {
            return false;
        }
        let Some(list) = &mut self.list else {
            return false;
        };
        list.change(sent, gone);
        self.number = number;
        self.digest = digest;
        self.is_told(now);
        true
    }

    /// The list is another one, and has to be read.
    pub(crate) fn hint(&mut self, number: u64, now: Now) {
        if self.is_watched() && self.owed.is_none() {
            self.checked_at = Some(now);
        }
        if let Watch::Open { has_told, .. } = &mut self.watch {
            *has_told = true;
        }
        // Changes that follow would build on a list that nobody has.
        self.digest = None;
        self.owed = Some(number);
    }

    /// A whole list from the reading with this number. Returns `false` if something newer is held already.
    pub(crate) fn whole(&mut self, id: AskId, sent: Sent, now: Now) -> bool {
        if self.owed.is_some_and(|owed| owed < id.0) {
            self.owed = None;
        }
        if id.0 < self.number {
            return false;
        }
        self.number = id.0;
        self.is_told(now);
        self.list.get_or_insert_default().replace(sent);
        true
    }
}

impl Templates {
    /// The templates that the automations of a computer name.
    fn names(list: Option<&List>) -> impl Iterator<Item = &Arc<str>> {
        (list.into_iter())
            .flat_map(|list| list.rows.values())
            .flat_map(|row| {
                let package = row.persona.as_ref().map(|persona| &persona.package);
                row.template.iter().chain(package)
            })
    }

    pub(crate) fn is_due(&self, list: Option<&List>, clock: &mut Clock) -> bool {
        if self.is_refused || self.read.is_some() {
            return false;
        }
        let is_new = |name: &Arc<str>| {
            !self.missing.contains(name)
                && (self.list.as_ref()).is_some_and(|known| !known.contains_key(name))
        };
        let is_wanted = self.wanted || Self::names(list).any(is_new);
        is_wanted && (self.read_at).is_none_or(|at| clock.has_come(at + limits::TEMPLATES_EVERY))
    }

    pub(crate) fn asked(&mut self, id: AskId, now: Now) {
        self.read = Some(id);
        self.read_at = Some(now.steady);
    }

    pub(crate) fn whole(&mut self, templates: Vec<Template>, unreadable: u32, list: Option<&List>) {
        let mut old = self.list.take().unwrap_or_default();
        let keep = |template: Template| {
            let name = template.name.clone();
            let same = old.remove(&name).filter(|before| **before == template);
            (name, same.unwrap_or_else(|| Arc::new(template)))
        };
        let known: HashMap<_, _> = templates.into_iter().map(keep).collect();
        self.missing = Self::names(list)
            .filter(|name| !known.contains_key(*name))
            .cloned()
            .collect();
        self.list = Some(known);
        self.unreadable = unreadable;
        self.wanted = false;
        self.has_failed = false;
    }
}

impl Removed {
    /// The page was opened. It begins with the first page again, and what is here stays until that has come.
    pub(crate) fn begin(&mut self) {
        self.is_wanted = true;
        self.is_first = true;
        self.has_failed = false;
        self.has_come = false;
        self.has_begun_anew = false;
        self.is_looked_at = true;
        self.counted = None;
        self.cursor = None;
        // An answer that is still on its way belongs to the last time.
        self.read = None;
    }

    pub(crate) fn stop(&mut self) {
        self.is_looked_at = false;
        self.is_wanted = false;
        self.read = None;
    }

    /// The person wants more, or another try.
    pub(crate) fn more(&mut self) {
        if self.read.is_none() && (self.has_failed || self.cursor.is_some()) {
            self.is_wanted = true;
            self.has_failed = false;
        }
    }

    /// `count` is what the list says about them. If that is another number than when they were read, one was removed since, and
    /// they're read from the first page again. What is here stays until that has come.
    pub(crate) fn compare(&mut self, count: Option<u32>) {
        let before = self.counted.or(self.total);
        let is_other = count.is_some() && before.is_some() && count != before;
        let is_at_rest = self.has_come && self.read.is_none() && !self.has_failed;
        if self.is_looked_at && is_at_rest && is_other {
            self.is_wanted = true;
            self.is_first = true;
            self.cursor = None;
        }
    }

    pub(crate) fn is_due(&self, count: Option<u32>) -> bool {
        // There's nothing to ask for.
        let is_empty = self.is_first && count == Some(0);
        self.is_wanted && self.read.is_none() && !is_empty
    }

    pub(crate) fn cursor(&self) -> Option<&str> {
        self.cursor.as_deref()
    }

    pub(crate) fn asked(&mut self, id: AskId, count: Option<u32>) {
        self.read = Some(id);
        self.is_wanted = false;
        if self.is_first {
            self.counted = count;
        }
    }

    pub(crate) fn page(&mut self, sent: Sent) {
        self.read = None;
        if std::mem::take(&mut self.is_first) {
            self.rows.clear();
            self.ids.clear();
        }
        self.has_come = true;
        // An older computer sends those that are still there along.
        let removed = (sent.rows.into_iter()).filter(|row| row.state == State::Removed);
        for row in removed {
            if self.rows.len() < limits::ROWS && self.ids.insert(row.id.clone()) {
                self.rows.push(Arc::new(row));
            }
        }
        self.total = sent.removed.or(self.total);
        // The same place twice would lead to the same page for ever.
        self.has_failed = sent.next.is_some() && sent.next == self.cursor;
        self.cursor = sent.next.filter(|_| self.rows.len() < limits::ROWS);
        if self.has_failed {
            self.cursor = None;
            self.is_first = true;
        }
    }

    /// Asks for the same page once more, with other words.
    pub(crate) fn again(&mut self) {
        self.read = None;
        self.is_wanted = true;
    }

    /// The computer doesn't know the place at which the next page begins. Returns `false` if it wasn't asked from one, or if
    /// this happens for the second time: then beginning anew leads nowhere.
    pub(crate) fn begin_anew(&mut self) -> bool {
        let had_cursor = self.cursor.take().is_some();
        self.is_first |= had_cursor;
        let is_new = had_cursor && !std::mem::replace(&mut self.has_begun_anew, true);
        if is_new {
            self.read = None;
            self.is_wanted = true;
        }
        is_new
    }

    pub(crate) fn failed(&mut self) {
        self.read = None;
        self.has_failed = true;
    }

    /// `count` is what the list says about them.
    pub(crate) fn shown(&self, count: Option<u32>) -> (Option<u32>, More) {
        let total = if self.has_come { self.total } else { None };
        let more = if self.has_failed {
            More::NotRead
        } else if self.read.is_some() || self.is_due(count) {
            More::OnItsWay
        } else if self.cursor.is_some() {
            More::Yes
        } else {
            More::No
        };
        (total.or(count), more)
    }
}
