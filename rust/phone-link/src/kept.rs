//! One thing that is kept up to date.

use crate::events::{Action, ComputerId, Millis, ReadingId, WatchId};
use crate::patience::Patience;
use crate::reads::{INSTEAD_OF_A_WATCH, Reads};
use crate::things::{How, Notices, Rank, Readings, Thing};
use crate::turn::{MINUTE, SECOND, Turn};
use crate::watching::{State, Watching};
use crate::words::{Refusal, WatchEnd};

/// An update that is over sooner isn't shown, and a watch that has stood so long after one shows that it is over.
const UPDATE_SHOWS_AFTER: Millis = 2 * SECOND;

/// What is read now and then while it's shown is read so often. Whatever is new in between and matters, the caller says.
const NOW_AND_THEN: Millis = MINUTE;

/// A service that stays away for longer isn't being updated, whatever it said.
pub(crate) const LONGEST_UPDATE: Millis = 2 * MINUTE;

/// Whether an update that has begun at this moment shows now.
pub(crate) fn update_shows(since: Millis, turn: &mut Turn) -> bool {
    turn.has_come(since.saturating_add(UPDATE_SHOWS_AFTER))
        && !turn.has_come(since.saturating_add(LONGEST_UPDATE))
}

/// One thing of one computer, and everything the keeper knows about it.
#[derive(Clone, Debug)]
pub(crate) struct Kept {
    pub thing: Thing,
    pub how: How,
    /// Its rank at the moment.
    pub rank: Rank,
    /// Since when no screen needs it any more.
    pub left: Option<Millis>,
    pub watching: Watching,
    pub reads: Reads,
    /// A reading has begun since its watch last said something. Matters only for what is read just while the watch
    /// rests: there the answer of a reading isn't a beginning from which a watch can go on.
    read_since: bool,
    /// The last reading that was begun in the back was answered.
    pub is_answered: bool,
    /// The caller has asked for one more reading in this session. Matters only for what is read just once more.
    asked_again: bool,
    /// When the computer first said that the service behind it is being updated. It stands until the thing works again.
    updating_since: Option<Millis>,
}

impl Kept {
    pub fn new(thing: Thing, now: Millis) -> Self {
        let how = thing.how();
        let mut kept = Self {
            thing,
            how,
            rank: how.rank,
            left: None,
            watching: Watching::new(),
            reads: Reads::new(),
            read_since: false,
            is_answered: false,
            asked_again: false,
            updating_since: None,
        };
        kept.owe_for_the_session(now);
        kept
    }

    fn owe_for_the_session(&mut self, now: Millis) {
        self.asked_again = false;
        if let Readings::EachSession | Readings::OnceAndOnceMore | Readings::WhileShown =
            self.how.reading
        {
            self.reads.owe(now);
        }
    }

    pub fn watch(&self) -> Option<WatchId> {
        match self.watching.state {
            State::Open { id, .. } => Some(id),
            _ => None,
        }
    }

    pub fn reading(&self) -> Option<ReadingId> {
        self.reads.open.map(|open| open.id)
    }

    /// Everything in the session is over, and nothing that went wrong in it counts for the next one.
    pub fn session_ended(&mut self, now: Millis) {
        self.watching = Watching::new();
        self.reads.session_ended(now);
        self.owe_for_the_session(now);
    }

    /// The person or the network gives everything that didn't work another chance.
    pub fn try_again(&mut self, turn: &mut Turn) {
        self.watching.try_again();
        if let Some(reading) = self.reads.try_again(turn.now) {
            turn.act(Action::ForgetReading(reading));
        }
    }

    pub fn allowed(&mut self) {
        self.watching.allowed();
        self.reads.allowed();
    }

    /// Closes the watch and gives the reading up, while the session goes on.
    pub fn stop(&mut self, turn: &mut Turn) {
        if let Some(watch) = self.watch() {
            turn.act(Action::CloseWatch(watch));
        }
        self.watching = Watching::new();
        if let Some(reading) = self.reads.stop(turn.now) {
            turn.act(Action::ForgetReading(reading));
        }
        self.updating_since = None;
    }

    pub fn noticed(&mut self, turn: &mut Turn) {
        self.updating_since = None;
        if self.how.watch == Notices::Hints {
            self.reads.owe(turn.now);
        } else if self.how.reading == Readings::WhileTheWatchRests {
            // The watch was opened from nothing, if that was owed, and has begun to bring everything. A reading from
            // before that can only bring something older.
            self.needs_no_reading(turn);
            self.read_since = false;
        }
    }

    /// The notice of its watch names what the caller holds.
    pub fn has_nothing_new(&mut self, turn: &mut Turn) {
        self.updating_since = None;
        self.needs_no_reading(turn);
    }

    /// What the caller holds is right at this moment, so nothing is owed, and a reading from before can only bring
    /// something older.
    fn needs_no_reading(&mut self, turn: &mut Turn) {
        if let Some(reading) = self.reads.stop(turn.now) {
            turn.act(Action::ForgetReading(reading));
        }
        self.reads.owed = None;
    }

    pub fn noticed_unreadable(&mut self, turn: &mut Turn) {
        if self.watching.is_garbled(turn.now) {
            self.reads.owe(turn.now);
            self.close_and_end(WatchEnd::NotNow, turn);
        } else {
            self.must_be_read(turn);
        }
    }

    pub fn must_be_read(&mut self, turn: &mut Turn) {
        if self.how.reading == Readings::OnceAndOnceMore {
            // One that hasn't begun yet will do. Otherwise this is the only time: a computer that says after each reading
            // that its answer is out of date would be asked for ever.
            let will_be_read = self.reads.owed.is_some();
            if will_be_read || std::mem::replace(&mut self.asked_again, true) {
                return;
            }
        }
        self.reads.owe(turn.now);
        match self.how.reading {
            Readings::WhileTheWatchRests => self.close_and_end(WatchEnd::Moved, turn),
            Readings::WhileShown => self.reads.needs_no_wait(),
            _ => {}
        }
    }

    /// Closes the watch as if the computer had ended it, so that the same waits hold.
    fn close_and_end(&mut self, end: WatchEnd, turn: &mut Turn) {
        if let Some(watch) = self.watch() {
            turn.act(Action::CloseWatch(watch));
            self.watch_ended(end, turn);
        }
    }

    pub fn watch_ended(&mut self, end: WatchEnd, turn: &mut Turn) {
        if end == WatchEnd::Restarted {
            self.updating_since.get_or_insert(turn.now);
        }
        if self.watching.ended(end, turn) {
            self.reads.was_fresh(turn.now);
        }
    }

    pub fn answered(&mut self, now: Millis) {
        self.updating_since = None;
        self.is_answered = true;
        self.reads.answered(now);
    }

    pub fn answered_in_part(&mut self, reading: ReadingId, turn: &mut Turn) {
        if self.reads.goes_on(turn.now) {
            turn.act(Action::ReadNextPage {
                reading,
                patience: self.reads.patience.millis(),
            });
        } else {
            turn.act(Action::ForgetReading(reading));
            self.reads.failed(turn);
        }
    }

    pub fn refused(&mut self, refusal: Refusal, turn: &mut Turn) {
        self.reads.learn_from_the_answer(turn.now);
        match refusal {
            Refusal::Updating => {
                self.updating_since.get_or_insert(turn.now);
                self.reads.failed(turn);
            }
            // The person isn't told that it's an update: that would be over in two minutes.
            Refusal::Restoring => self.reads.failed_for_hours(turn),
            Refusal::NotNow | Refusal::NotUnderstood
                if self.how.reading == Readings::OnceAndOnceMore =>
            {
                self.reads.refused_for_good(turn.now);
            }
            Refusal::NotNow | Refusal::NotUnderstood => self.reads.failed(turn),
            _ if self.how.reading == Readings::WhileShown => self.reads.failed(turn),
            Refusal::TooLarge | Refusal::NotAllowed => self.reads.refused_for_good(turn.now),
        }
    }

    /// The caller doesn't know yet from where to watch it.
    pub fn had_nothing_to_watch(&mut self) {
        self.watching.waits_for_the_caller();
    }

    /// The caller knows from where to watch it, and it's another place than that of the open watch.
    pub fn watch_anew(&mut self, turn: &mut Turn) {
        if let Some(watch) = self.watch() {
            turn.act(Action::CloseWatch(watch));
        }
        self.watching.begins_anew();
    }

    pub fn open_if_due(&mut self, computer: ComputerId, turn: &mut Turn) {
        if self.how.watch == Notices::None || !self.watching.is_due(turn) {
            return;
        }
        let watch = WatchId(turn.number());
        self.watching.state = State::Open {
            id: watch,
            since: turn.now,
        };
        turn.act(Action::OpenWatch {
            watch,
            computer,
            thing: self.thing,
            from_nothing: self.begins_from_nothing(),
        });
    }

    /// Whether the next watch has to bring everything. For what can be read at any time the reading does that.
    fn begins_from_nothing(&self) -> bool {
        self.how.reading == Readings::WhileTheWatchRests
            && (self.read_since || self.reads.owed.is_some())
    }

    pub fn is_reading_due(&mut self, turn: &mut Turn) -> bool {
        let instead_of_a_watch =
            (self.watching.is_replaced_by_readings()).then_some(INSTEAD_OF_A_WATCH);
        match self.how.reading {
            Readings::WhileTheWatchRests => {
                instead_of_a_watch.is_some() && self.reads.is_due(instead_of_a_watch, turn)
            }
            Readings::WhenAsked | Readings::OneByOne => self.reads.is_due(instead_of_a_watch, turn),
            Readings::NowAndThen => {
                self.left.is_none() && self.reads.is_due(Some(NOW_AND_THEN), turn)
            }
            Readings::WhileShown => {
                self.left.is_none() && self.reads.is_due(Some(INSTEAD_OF_A_WATCH), turn)
            }
            Readings::EachSession | Readings::OnceAndOnceMore => self.reads.is_due(None, turn),
        }
    }

    pub fn begin_reading(&mut self, computer: ComputerId, turn: &mut Turn) {
        let reading = ReadingId(turn.number());
        self.reads.begin(reading, turn.now);
        if self.how.reading == Readings::OneByOne {
            self.reads.needs_no_distance();
        }
        self.read_since = true;
        turn.act(Action::Read {
            reading,
            computer,
            thing: self.thing,
            patience: self.reads.patience.millis(),
        });
    }

    /// The app is in the back, and something that waits needs this. It gets the ordinary time, however slow the computer was before:
    /// nobody waits for it for longer in a pocket.
    pub fn is_read_in_the_back(&mut self, computer: ComputerId, turn: &mut Turn) {
        self.reads.patience = Patience::default();
        self.is_answered = false;
        self.begin_reading(computer, turn);
    }

    /// Whether the person should see that this computer is being updated. `answers` says whether it isn't silent.
    pub fn is_updating(&mut self, answers: bool, turn: &mut Turn) -> bool {
        let Some(updating_since) = self.updating_since else {
            return false;
        };
        // The watch of a service that is being updated has ended, and a reading that it refused is owed. So with an
        // open watch and nothing owed, the service is back. When nothing has changed there, the new watch says nothing,
        // and that it stands for a moment is the only sign. It's none while nothing at all comes from the computer.
        if answers
            && let State::Open { since, .. } = self.watching.state
            && self.reads.open.is_none()
            && self.reads.owed.is_none()
            && turn.has_come(since.saturating_add(UPDATE_SHOWS_AFTER))
        {
            self.updating_since = None;
            return false;
        }
        update_shows(updating_since, turn)
    }
}
