//! One computer: what it has said last, and when it's asked again.
//!
//! It's read at once when the page comes to the front, and its watch is opened just before that. So whatever changes after the reading is
//! told. Where no watch stays open, it's read every minute, and each time the watch is tried again.

use std::collections::HashMap;
use std::sync::Arc;

use phone_merge::Millis;

use crate::events::{Computer, Order, ReadId, WatchId};
use crate::join::{CHATGPT, keys};
use crate::limits::{ACCOUNTS, GOOD_WATCH, NOTICE_GAP, READING, REPORT, SHORT_DROP, WITHOUT_WATCH};
use crate::read::{Entry, Reading};
use crate::rows::AccountKey;

/// What a lane needs while one event is handled.
#[derive(Debug)]
pub(crate) struct Turn {
    /// The clock that never jumps.
    pub now: Millis,
    pub lasting: Millis,
    /// Nothing else has happened, so no answer is known to wait in the caller's queue.
    pub is_tick: bool,
    pub wake: Option<Millis>,
    pub orders: Vec<Order>,
    /// The last number that was given to anything.
    pub number: u64,
}

impl Turn {
    /// Whether this moment has come. If it hasn't, the machine wants to be woken then.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    pub fn next(&mut self) -> u64 {
        self.number += 1;
        self.number
    }
}

#[derive(Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    /// The last answer. `None` until there is one.
    pub reading: Option<Reading>,
    /// The last reading has brought nothing, so this one is an older one.
    pub has_failed: bool,
    /// The reading that is out, and when it's given up.
    open: Option<Read>,
    /// When the last one was begun.
    begun_at: Option<Millis>,
    /// When the next one is due.
    due: Option<Millis>,
    /// The watch that is open, and since when.
    watch: Option<(WatchId, Millis)>,
    /// Since when it can't be asked while the page is in front.
    away_since: Option<Millis>,
    seen: HashMap<(AccountKey, Option<Arc<str>>), Seen>,
}

#[derive(Clone, Copy, Debug)]
struct Read {
    id: ReadId,
    until: Millis,
    asked_at: Millis,
}

#[derive(Debug)]
struct Seen {
    fetched_at: Millis,
    asked_at: Millis,
    read_lasting: Option<Millis>,
}

impl Lane {
    pub fn new(computer: Computer) -> Self {
        Self {
            computer,
            reading: None,
            has_failed: false,
            open: None,
            begun_at: None,
            due: None,
            watch: None,
            away_since: None,
            seen: HashMap::new(),
        }
    }

    /// Whether it surely can't tell its limits.
    pub fn offers_nothing(&self) -> bool {
        self.computer.offers.is_some_and(|offers| !offers.reading)
    }

    fn can_be_asked(&self) -> bool {
        self.computer.is_here && self.computer.offers.is_some_and(|offers| offers.reading)
    }

    /// It has been away for longer than a short drop.
    pub fn is_away(&self, now: Millis) -> bool {
        self.away_since
            .is_some_and(|since| since.saturating_add(SHORT_DROP) <= now)
    }

    /// Its last answer says nothing about this account, and doesn't say that it's gone.
    pub fn has_kept(&self, account: &AccountKey) -> bool {
        (self.reading.as_ref()).is_some_and(|reading| reading.kept.contains(account))
    }

    /// It has answered, and doesn't know its accounts yet.
    pub fn knows_nothing_yet(&self) -> bool {
        (self.reading.as_ref()).is_some_and(|reading| reading.complete.is_empty())
    }

    /// Whether anything has become of the wish to read it.
    pub fn was_tried(&self, now: Millis) -> bool {
        self.reading.is_some() || self.has_failed || self.offers_nothing() || self.is_away(now)
    }

    /// Something about the computer has changed.
    pub fn is_now(&mut self, computer: Computer, turn: &mut Turn) {
        let could = self.can_be_asked();
        self.computer = computer;
        if could && !self.can_be_asked() {
            // The reading and the watch have ended with the session. If the watch hasn't, closing it costs nothing.
            self.open = None;
            self.stops_watching(turn);
        }
        if !could && self.can_be_asked() {
            self.reads_now(turn);
        }
        if self.offers_nothing() {
            self.reading = None;
            self.has_failed = false;
        }
    }

    /// It's read as soon as the page is in front, or at once if it is.
    pub fn reads_now(&mut self, turn: &Turn) {
        self.due = Some(turn.now);
    }

    /// It isn't watched and not read any more. What is out may still bring something.
    pub fn leaves_the_front(&mut self, turn: &mut Turn) {
        self.stops_watching(turn);
        self.due = None;
        self.away_since = None;
    }

    pub fn stops_watching(&mut self, turn: &mut Turn) {
        if let Some((id, _)) = self.watch.take() {
            turn.orders.push(Order::Unwatch(id));
        }
    }

    pub fn reads_as(&self, id: ReadId) -> bool {
        self.open.is_some_and(|open| open.id == id)
    }

    pub fn watches_as(&self, id: WatchId) -> bool {
        self.watch.is_some_and(|(open, _)| open == id)
    }

    /// A reading has ended. Returns whether there are other numbers now.
    ///
    /// An account that was there before and isn't in the new answer has only gone if the computer says that it knows all accounts of its
    /// provider. Otherwise it stays, marked as an old one: after a restart, or while the vault is locked, a computer tells nothing about
    /// its accounts for a while, and they would all vanish from the page and come back.
    pub fn has_read(&mut self, reading: Option<Reading>) -> bool {
        let open = self.open.take();
        self.has_failed = reading.is_none();
        let Some(mut reading) = reading else {
            return false;
        };
        if let Some(open) = open {
            self.dates(&mut reading, open.asked_at);
        }
        self.keeps_newer_numbers(&mut reading);
        self.keeps_what_may_be_there(&mut reading);
        let is_other = self.reading.as_ref() != Some(&reading);
        self.reading = Some(reading);
        is_other
    }

    /// Only the newest numbers the computer itself gives can date another reading.
    fn dates(&mut self, reading: &mut Reading, asked_at: Millis) {
        let keys = keys(&self.computer.key, &reading.entries);
        let mut newest = HashMap::new();
        for (index, (key, entry)) in keys.into_iter().zip(&reading.entries).enumerate() {
            if entry.account.is_none() || !matches!(entry.provider.as_ref(), CHATGPT | "claude") {
                continue;
            }
            let Some(fetched_at) = entry.fetched_at else {
                continue;
            };
            let key = (key, entry.source.clone());
            let rank = (fetched_at, entry.is_sound() && entry.has_numbers());
            let best = newest.entry(key).or_insert((rank, index));
            if rank > best.0 {
                *best = (rank, index);
            }
        }
        for (key, ((fetched_at, has_numbers), index)) in newest {
            if !has_numbers {
                continue;
            }
            // A long-lived page can see more accounts than fit in any one answer.
            if self.seen.len() == ACCOUNTS && !self.seen.contains_key(&key) {
                self.seen.clear();
            }
            let seen = self.seen.entry(key).or_insert(Seen {
                fetched_at,
                asked_at,
                read_lasting: None,
            });
            if fetched_at > seen.fetched_at {
                seen.read_lasting = Some(phone_changes::reading_after_question(seen.asked_at));
                seen.fetched_at = fetched_at;
            }
            if fetched_at == seen.fetched_at {
                seen.asked_at = asked_at;
                Arc::make_mut(&mut reading.entries[index]).read_lasting = seen.read_lasting;
            }
        }
    }

    /// A computer that was off can come back with an older memory. Numbers that were read later than those of its answer stay.
    fn keeps_newer_numbers(&self, reading: &mut Reading) {
        let Some(before) = &self.reading else {
            return;
        };
        let key = &self.computer.key;
        let mut known: HashMap<_, &Arc<Entry>> = HashMap::new();
        for (key, entry) in keys(key, &before.entries).into_iter().zip(&before.entries) {
            let last = known.entry(key).or_insert(entry);
            if entry.fetched_at > last.fetched_at {
                *last = entry;
            }
        }
        let new = keys(key, &reading.entries);
        for (key, entry) in new.iter().zip(&mut reading.entries) {
            let is_newer = |held: &&&Arc<Entry>| {
                let both = held.fetched_at.zip(entry.fetched_at);
                both.is_some_and(|(held, new)| held > new)
            };
            if let Some(held) = known.get(key).filter(is_newer) {
                *entry = Arc::clone(held);
            }
        }
    }

    fn keeps_what_may_be_there(&self, reading: &mut Reading) {
        let Some(before) = &self.reading else {
            return;
        };
        let is_told = |entry: &Entry| {
            let is_its = |new: &&Arc<Entry>| {
                let is_of_nobody = new.account.is_none() && new.sign_in.is_none();
                new.provider == entry.provider
                    && match entry.account {
                        Some(_) => new.account == entry.account,
                        // The key can have got another id since. And one row that names no key at all is about all of them.
                        None => new.sign_in == entry.sign_in || is_of_nobody,
                    }
            };
            reading.complete.contains(&*entry.provider)
                || reading.entries.iter().any(|it| is_its(&it))
        };
        let before = keys(&self.computer.key, &before.entries)
            .into_iter()
            .zip(&before.entries);
        // Without a name there's nothing to go by: what the computer says about that provider now takes its place.
        let has_name = |entry: &Entry| entry.account.is_some() || entry.same_key.is_some();
        let stay: Vec<_> = before
            .filter(|(_, entry)| has_name(entry) && !entry.is_hidden() && !is_told(entry))
            .map(|(key, entry)| (key, Arc::clone(entry)))
            .collect();
        for (key, entry) in stay {
            reading.kept.insert(key);
            reading.entries.push(entry);
        }
    }

    pub fn is_noticed(&mut self, turn: &Turn) {
        let gap = self.begun_at.map_or(turn.now, |at| at + NOTICE_GAP);
        let at = gap.max(turn.now);
        self.due = Some(self.due.map_or(at, |due| due.min(at)));
    }

    pub fn watch_has_ended(&mut self, turn: &Turn) {
        let Some((_, since)) = self.watch.take() else {
            return;
        };
        let wait = match turn.now - since >= GOOD_WATCH {
            true => 0,
            false => WITHOUT_WATCH,
        };
        let at = turn.now + wait;
        self.due = Some(self.due.map_or(at, |due| due.min(at)));
    }

    /// Does what is due while the page is in front. Returns whether something has changed that the page shows.
    pub fn go_on(&mut self, turn: &mut Turn) -> bool {
        if !self.can_be_asked() {
            if self.offers_nothing() {
                self.away_since = None;
                return false;
            }
            let since = *self.away_since.get_or_insert(turn.now);
            turn.has_come(since + SHORT_DROP);
            return false;
        }
        self.away_since = None;
        let mut has_changed = false;
        if let Some(open) = self.open
            && turn.has_come(open.until)
        {
            if turn.is_tick {
                has_changed = !self.has_failed;
                self.has_read(None);
            } else {
                // The answer may wait in the caller's queue. The next tick comes after it.
                turn.wake = Some(turn.now);
            }
        }
        if self.open.is_none() {
            if self.due.is_some_and(|due| turn.has_come(due)) {
                self.reads(turn);
            } else if self.due.is_none() && (self.watch.is_none() || self.has_failed) {
                let at = turn.now + WITHOUT_WATCH;
                self.due = Some(at);
                turn.has_come(at);
            }
        }
        has_changed
    }

    fn reads(&mut self, turn: &mut Turn) {
        self.watches(turn);
        let id = ReadId(turn.next());
        self.due = None;
        self.begun_at = Some(turn.now);
        let until = turn.now + READING + REPORT;
        self.open = Some(Read {
            id,
            until,
            asked_at: turn.lasting,
        });
        turn.has_come(until);
        turn.orders.push(Order::Read {
            id,
            computer: self.computer.key.clone(),
            time: READING,
        });
    }

    fn watches(&mut self, turn: &mut Turn) {
        let has_one = self.computer.offers.is_some_and(|offers| offers.watch);
        if self.watch.is_some() || !has_one {
            return;
        }
        let id = WatchId(turn.next());
        self.watch = Some((id, turn.now));
        turn.orders.push(Order::Watch {
            id,
            computer: self.computer.key.clone(),
        });
    }
}
