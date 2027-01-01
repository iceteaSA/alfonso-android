//! One computer: what is held of its notices, and what is asked for next.
//!
//! The newest page comes from the watch and from the list, and each one takes the place of the last. Under it lie the older pages that the
//! person has asked for. **Both together have no hole.** When a new page pushes notices out at its lower end, they move over to the older
//! ones, and when so much is new that the page doesn't touch what was held, the older ones go.

use std::sync::Arc;

use phone_changes::Owed;
use phone_views::{ComputerName, Millis};

use crate::held::{Held, Mute, Sent};
use crate::limits::{FIRST_PAUSE, LONGEST_PAUSE, OLDER, QUIET, STOOD};
use crate::marks::Marks;
use crate::notices::{AskId, Computer, WatchId};

/// When something that has failed is tried again.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pause {
    failures: u32,
    until: Option<Millis>,
}

impl Pause {
    pub fn fails(&mut self, now: Millis) {
        let pause = FIRST_PAUSE << self.failures.min(8);
        self.failures += 1;
        self.until = Some(now.saturating_add(pause.min(LONGEST_PAUSE)));
    }

    pub fn has_failed(&self) -> bool {
        self.failures > 0
    }

    /// The moment from which on it can be done, if that isn't now.
    pub fn until(&self) -> Option<Millis> {
        self.until
    }

    pub fn is_over(&self, now: Millis) -> bool {
        self.until.is_none_or(|until| until <= now)
    }
}

/// The question for the newest page.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Asked {
    pub id: AskId,
    pub at: Millis,
    /// How often the watch had brought a page when it left, or the computer had done something for the person. The list has no version, so
    /// one that comes behind something newer is thrown away.
    frames: u64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Watching {
    pub id: WatchId,
    since: Millis,
}

/// What has brought a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum By {
    Watch,
    /// The list, asked for at this moment.
    List(Millis),
}

#[derive(Clone, Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    /// Whether it has notices for this phone at all. It isn't unlearned when the computer goes.
    pub offers: Option<bool>,
    /// The newest page. It stays when the computer goes.
    pub newest: Option<Sent>,
    pub older: Older,
    pub marks: Marks,
    /// What was said last about the tap that has read them all. It's said once, however often somebody asks what is to be done.
    pub said_of_all: Option<Owed>,

    pub list: Option<Asked>,
    /// The list is to be read, whatever the watch says.
    pub must_read: bool,
    pub list_pause: Pause,
    pub watch: Option<Watching>,
    pub watch_pause: Pause,
    frames: u64,
    /// When the computer has said last how its notices are.
    pub heard_at: Millis,
}

/// The pages under the newest one, as far as the person has asked for them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Older {
    /// The person has asked for the first of them.
    is_open: bool,
    pub rows: Vec<Arc<Held>>,
    next: Option<Arc<str>>,
    pub asked: Option<AskId>,
    pub is_wanted: bool,
    pub pause: Pause,
}

impl Lane {
    pub fn new(computer: Computer) -> Self {
        Self {
            offers: computer.offers,
            computer,
            newest: None,
            older: Older::default(),
            marks: Marks::default(),
            said_of_all: None,
            list: None,
            must_read: false,
            list_pause: Pause::default(),
            watch: None,
            watch_pause: Pause::default(),
            frames: 0,
            heard_at: 0,
        }
    }

    pub fn name(&self) -> &Arc<ComputerName> {
        &self.computer.name
    }

    /// It's there and has notices.
    pub fn can_be_asked(&self) -> bool {
        self.computer.session.is_some() && self.offers == Some(true)
    }

    /// The page stands as the computer has it, and nothing that is on its way is newer.
    pub fn is_right(&self) -> bool {
        self.can_be_asked() && self.newest.is_some() && self.list.is_none() && !self.must_read
    }

    /// Nobody can say by now what it has, and that won't change within seconds.
    pub fn cant_be_read(&self) -> bool {
        let is_away = self.computer.session.is_none() && !self.computer.may_come;
        let has_failed = self.list_pause.has_failed() || self.older.pause.has_failed();
        self.offers != Some(false) && (is_away || has_failed)
    }

    /// Everything that is asked there gets a new chance: the page was opened, the app has come back to the front, or there's a new session.
    pub fn begins(&mut self) {
        self.must_read = true;
        self.list_pause = Pause::default();
        self.watch_pause = Pause::default();
        self.older.pause = Pause::default();
    }

    /// Nothing that was asked for has an answer any more.
    pub fn has_lost_its_session(&mut self) {
        (self.list, self.watch) = (None, None);
        self.older.asked = None;
        self.older.is_wanted = false;
    }

    /// The page was closed. Only what the person has done stays.
    pub fn forgets(&mut self) {
        self.has_lost_its_session();
        (self.newest, self.older) = (None, Older::default());
        self.marks.everything_is_known();
        self.begins();
        self.must_read = false;
    }

    // What is due

    pub fn asks(&mut self, id: AskId, now: Millis) {
        self.must_read = false;
        self.list = Some(Asked {
            id,
            at: now,
            frames: self.frames,
        });
    }

    pub fn watches(&mut self, id: WatchId, now: Millis) {
        self.watch = Some(Watching { id, since: now });
    }

    /// When the list is to be read. `None` while it's under way.
    pub fn reads_at(&self, now: Millis) -> Option<Millis> {
        if self.list.is_some() {
            return None;
        }
        let quiet_until = self.heard_at.saturating_add(QUIET);
        let due = match self.must_read || self.newest.is_none() {
            true => now,
            false => quiet_until,
        };
        Some(self.list_pause.until().map_or(due, |until| until.max(due)))
    }

    /// When the watch is to be opened. `None` while it's open.
    pub fn watches_at(&self, now: Millis) -> Option<Millis> {
        let opens = || self.watch_pause.until().map_or(now, |until| until.max(now));
        self.watch.is_none().then(opens)
    }

    /// When the next older page is to be read. `None` when nobody wants one, or while it's under way.
    pub fn reads_older_at(&self, now: Millis) -> Option<Millis> {
        let is_due = self.older.is_wanted && self.older.asked.is_none() && self.newest.is_some();
        let until = self.older.pause.until();
        is_due.then(|| until.map_or(now, |until| until.max(now)))
    }

    /// The computer has done what the person wanted. An answer that is on its way can still be from before that.
    pub fn has_heard_of_something(&mut self) {
        // Without its watch, nobody else would say how it stands now.
        self.must_read |= self.list.is_some() || self.watch.is_none();
        self.frames += 1;
    }

    // What has come

    /// How the question for the newest page has ended. What comes back is whether this page is newer than what is held.
    pub fn is_answered(&mut self, asked: Asked) -> bool {
        self.list = None;
        asked.frames == self.frames
    }

    /// The question for it has come to nothing.
    pub fn list_has_failed(&mut self, now: Millis) {
        self.list_pause.fails(now);
        self.must_read = true;
    }

    /// The watch is over. A new one opens after a pause.
    pub fn watch_has_ended(&mut self, now: Millis) {
        let stood = self
            .watch
            .take()
            .is_some_and(|its| now - its.since >= STOOD);
        if stood {
            self.watch_pause = Pause::default();
        }
        self.watch_pause.fails(now);
        // What it would have said is missing from here on.
        self.must_read = true;
    }

    /// A page takes the place of the newest one.
    pub fn takes(&mut self, sent: Sent, by: By, now: Millis) {
        if by == By::Watch {
            self.frames += 1;
            self.must_read = self.marks.wait_for_a_list();
        }
        self.heard_at = now;
        self.list_pause = Pause::default();
        for row in &sent.rows {
            self.marks.sees(row.id, row.updated_at);
            // A list that was asked for before the computer had heard something never gets here.
            if by != By::Watch {
                self.marks.is_known(row.id);
            }
        }
        if by != By::Watch && sent.next.is_none() && sent.is_whole {
            self.marks.everything_is_known();
        }
        let before = self.newest.take();
        if self.older.is_open {
            self.older
                .goes_under(&sent, before.map(|before| before.rows).unwrap_or_default());
        }
        self.newest = Some(sent);
    }

    /// The person wants the next older page.
    pub fn wants_older(&mut self) {
        let Some(newest) = &self.newest else { return };
        if !self.older.is_open {
            self.older.next.clone_from(&newest.next);
            self.older.is_open = self.older.next.is_some();
        }
        if self.older.next.is_some() && self.older.asked.is_none() {
            self.older.is_wanted = true;
            self.older.pause = Pause::default();
        }
    }

    /// There's one that can be asked for.
    pub fn has_older(&self) -> bool {
        let next = match (self.older.is_open, &self.newest) {
            (true, _) => &self.older.next,
            (false, Some(newest)) => &newest.next,
            (false, None) => &None,
        };
        next.is_some() && self.can_be_asked()
    }

    pub fn takes_older(&mut self, sent: Sent) {
        for row in &sent.rows {
            self.marks.sees(row.id, row.updated_at);
        }
        let newest = self.newest.as_ref();
        // The newest page wins, also when it doesn't have a notice any more that should stand there.
        let is_above = |row: &Held| {
            newest.is_some_and(|newest| {
                newest.covers(row.place()) || newest.rows.iter().any(|its| its.id == row.id)
            })
        };
        self.older.takes(sent, is_above);
    }

    /// The notices, each once.
    pub fn rows(&self) -> impl Iterator<Item = &Arc<Held>> {
        let newest = self.newest.iter().flat_map(|newest| &newest.rows);
        newest.chain(&self.older.rows)
    }

    pub fn row(&self, id: i64) -> Option<&Arc<Held>> {
        self.rows().find(|row| row.id == id)
    }

    /// The computer has said that it doesn't have this one any more.
    pub fn loses(&mut self, id: i64) {
        self.older.rows.retain(|row| row.id != id);
        if let Some(newest) = &mut self.newest {
            newest.rows.retain(|row| row.id != id);
        }
    }

    /// Whether this version of a notice waits for the person.
    pub fn is_unread(&self, row: &Held) -> bool {
        row.state == crate::held::State::Unread && !self.marks.have_read(row.id, row.updated_at)
    }

    /// Those that the person sees as unread, the newest first.
    pub fn unread(&self) -> impl Iterator<Item = &Arc<Held>> {
        self.rows()
            .filter(|row| self.is_unread(row) && !self.is_hidden(row))
    }

    /// When the newest of all notices that it has served had changed last.
    pub fn newest_at(&self) -> Option<Millis> {
        self.rows().map(|row| row.updated_at).max()
    }

    pub fn is_hidden(&self, row: &Held) -> bool {
        self.marks.hide(row.id, row.updated_at)
    }

    pub fn mutes(&self) -> &[Mute] {
        self.newest.as_ref().map_or(&[], |newest| &newest.mutes)
    }
}

impl Older {
    pub fn cursor(&self) -> Option<&Arc<str>> {
        self.next.as_ref()
    }

    /// Everything of it goes, and nothing of it is waited for.
    pub fn starts_over(&mut self) {
        *self = Self::default();
    }

    /// The newest page is another one now, and `before` stood in its place.
    fn goes_under(&mut self, newest: &Sent, before: Vec<Arc<Held>>) {
        if newest.next.is_none() && newest.is_whole {
            // All that there is stands on the newest page.
            return self.starts_over();
        }
        // Below a notice that hasn't changed, everything is as it was. Without one, nobody knows what lies between the two.
        let is_the_same = |row: &Arc<Held>| {
            let mut new = newest.rows.iter();
            new.any(|its| its.id == row.id && its.updated_at == row.updated_at)
        };
        if !before.iter().chain(&self.rows).any(is_the_same) {
            return self.starts_over();
        }
        let held = before.into_iter().chain(std::mem::take(&mut self.rows));
        let is_below = |row: &Arc<Held>| {
            let is_there = newest.rows.iter().any(|its| its.id == row.id);
            !is_there && !newest.unreadable.contains(&row.id) && !newest.covers(row.place())
        };
        self.rows = held.filter(is_below).collect();
        self.is_cut();
    }

    fn takes(&mut self, sent: Sent, is_above: impl Fn(&Held) -> bool) {
        (self.asked, self.is_wanted, self.pause) = (None, false, Pause::default());
        // The same cursor again would lead to the same page for ever.
        self.next = sent.next.filter(|next| Some(next) != self.next.as_ref());
        for row in sent.rows {
            self.rows.retain(|its| its.id != row.id);
            if !is_above(&row) {
                self.rows.push(row);
            }
        }
        self.is_cut();
    }

    fn is_cut(&mut self) {
        self.rows.sort_by_key(|row| row.place());
        self.rows.truncate(OLDER);
        if self.rows.len() == OLDER {
            self.next = None;
        }
    }
}
