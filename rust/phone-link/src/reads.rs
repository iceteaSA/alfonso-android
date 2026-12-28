//! The readings of one thing: whether one is owed, and when it may begin.

use crate::events::{Millis, ReadingId};
use crate::patience::Patience;
use crate::turn::{SECOND, Turn};

/// Two readings of one thing begin at least this far apart, however many hints come.
const APART: Millis = 2 * SECOND;

/// A thing whose watch rests is read this often. It's also the longest wait after a reading that failed.
pub(crate) const INSTEAD_OF_A_WATCH: Millis = 30 * SECOND;

/// The wait after a failure doubles from one second, so after so many it has reached [`INSTEAD_OF_A_WATCH`].
const FAILURES_WITH_THE_LONGEST_WAIT: u32 = 5;

/// More pages than this don't belong to one answer. A computer that always says that another one follows would be asked
/// for ever.
const PAGES: u32 = 50;

/// The reading that is under way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Open {
    pub id: ReadingId,
    /// When its last page was asked for.
    pub asked: Millis,
    /// How many pages were asked for.
    pages: u32,
}

#[derive(Clone, Debug)]
pub(crate) struct Reads {
    pub open: Option<Open>,
    /// Since when a reading is owed that hasn't begun.
    ///
    /// A reading pays only for what was owed when it began, because its answer may be older than a hint that comes
    /// while it is under way. So such a hint makes a new debt.
    pub owed: Option<Millis>,
    /// Until when the thing was up to date for sure.
    fresh: Option<Millis>,
    /// The next one may not begin earlier, because of the last one.
    not_before: Option<Millis>,
    /// The next one may not begin earlier, because the last one failed.
    retry_at: Option<Millis>,
    /// How often in a row it has failed.
    failures: u32,
    /// How long the computer may take for the next page that is asked for. The page that is under way keeps what it was
    /// given.
    pub patience: Patience,
    /// The computer refuses it in a way that trying again doesn't change.
    shut: bool,
}

impl Reads {
    pub fn new() -> Self {
        Self {
            open: None,
            owed: None,
            fresh: None,
            not_before: None,
            retry_at: None,
            failures: 0,
            patience: Patience::default(),
            shut: false,
        }
    }

    pub fn owe(&mut self, now: Millis) {
        self.owed.get_or_insert(now);
    }

    /// The session has ended, and in the next one nothing of what went wrong counts any more. What was owed stays.
    pub fn session_ended(&mut self, now: Millis) {
        self.stop(now);
        self.not_before = None;
        self.shut = false;
        self.try_again(now);
    }

    /// See [`Watching::try_again`](crate::watching::Watching::try_again). Returns a reading that has to be forgotten.
    ///
    /// The reading that is under way can't be given less time any more. So one that has had the first patience already is
    /// ended here: a person who opens the app again mustn't wait for one that was begun with much of it.
    pub fn try_again(&mut self, now: Millis) -> Option<ReadingId> {
        self.retry_at = None;
        self.failures = 0;
        self.patience = Patience::default();
        let open = self.open?;
        if Patience::is_quick(open.asked, now) {
            return None;
        }
        self.stop(now)
    }

    /// The computer offers other operations now.
    pub fn allowed(&mut self) {
        self.shut = false;
    }

    /// The thing was up to date until now without being read.
    pub fn was_fresh(&mut self, now: Millis) {
        self.fresh = Some(now);
    }

    /// Whether a reading should begin now. With `every`, one is owed whenever this time has passed since the last one.
    pub fn is_due(&mut self, every: Option<Millis>, turn: &mut Turn) -> bool {
        if self.open.is_some() || self.shut {
            return false;
        }
        if let Some(every) = every
            && self.owed.is_none()
            && self
                .fresh
                .is_none_or(|at| turn.has_come(at.saturating_add(every)))
        {
            self.owed = Some(turn.now);
        }
        self.owed.is_some()
            && self
                .not_before
                .max(self.retry_at)
                .is_none_or(|at| turn.has_come(at))
    }

    pub fn begin(&mut self, id: ReadingId, now: Millis) {
        self.open = Some(Open {
            id,
            asked: now,
            pages: 1,
        });
        self.owed = None;
        self.fresh = Some(now);
        self.not_before = Some(now.saturating_add(APART));
    }

    /// The next one may begin right behind the one that has just begun.
    pub fn needs_no_distance(&mut self) {
        self.not_before = None;
    }

    /// The next one may begin as soon as nothing else is under way, whatever became of the last.
    pub fn needs_no_wait(&mut self) {
        self.not_before = None;
        self.retry_at = None;
    }

    /// A page has come, and another one follows. Says whether it's to be asked for, or whether there were too many.
    ///
    /// The next page gets as much time as this one, however quick this one was. If a quick page ended the patience, a
    /// slow one after it would be given up each time, and the reading would never come to its end.
    pub fn goes_on(&mut self, now: Millis) -> bool {
        let Some(open) = self.open.as_mut().filter(|open| open.pages < PAGES) else {
            return false;
        };
        open.asked = now;
        open.pages += 1;
        true
    }

    pub fn answered(&mut self, now: Millis) {
        self.learn_from_the_answer(now);
        self.open = None;
        self.retry_at = None;
        self.failures = 0;
    }

    /// The reading has ended before anything was sent, because there is nothing to ask for yet.
    ///
    /// Nobody was asked, so the next one needn't keep its distance. When this one began stays noted: a thing that is read
    /// instead of being watched would otherwise begin the next one at once, and go round in a circle.
    pub fn had_nothing_to_ask(&mut self) {
        self.open = None;
        self.not_before = None;
    }

    /// The answer to the reading has come, or a refusal. A quick one ends the patience. After a slow one it stays,
    /// because the next answer will need as long.
    pub fn learn_from_the_answer(&mut self, now: Millis) {
        if let Some(open) = self.open {
            self.patience.learn(open.asked, now);
        }
    }

    /// The reading brought nothing, and another one may.
    pub fn failed(&mut self, turn: &mut Turn) {
        self.stop(turn.now);
        self.failures = self.failures.saturating_add(1);
        let wait = turn.wait(self.failures, INSTEAD_OF_A_WATCH);
        self.retry_at = Some(turn.now.saturating_add(wait));
    }

    /// The reading brought nothing, and it will be hours until one does. So the next one waits as long as after many failures.
    pub fn failed_for_hours(&mut self, turn: &mut Turn) {
        self.failures = self.failures.max(FAILURES_WITH_THE_LONGEST_WAIT);
        self.failed(turn);
    }

    /// The reading brought nothing, and another one in this session wouldn't either.
    pub fn refused_for_good(&mut self, now: Millis) {
        self.stop(now);
        self.shut = true;
    }

    /// Ends the reading that is under way without an answer. What it should have brought is owed again.
    pub fn stop(&mut self, now: Millis) -> Option<ReadingId> {
        let open = self.open.take()?;
        self.owe(now);
        Some(open.id)
    }

    /// The same when its time was used up. The next one gets more, and needn't wait as after a failure: the computer has
    /// been busy with it all the time.
    pub fn too_slow(&mut self, now: Millis) {
        self.patience.was_too_short();
        self.stop(now);
    }
}
