//! Using a saved reset of a subscription: a tap that must never use two.
//!
//! A person has only a few saved resets, and a use can't be undone. The computer that gets a request keeps its end under the
//! request's id and gives the same end to a repeat. **No other computer knows that id,** and there the same wish would use a
//! second one. So this crate remembers each request whose end isn't known, also over a new start:
//!
//! - **It has one id from the first hold on,** and it's on the storage with its computer before anything leaves.
//! - **A later hold for the same thing is the same request,** at the same computer with the same bytes. It never goes a second
//!   time by itself: the person holds again.
//! - **Until its end is known nothing else goes for this account:** not to another computer, and no other kind of reset.
//! - **Some refusals of a repeat say nothing about the tries before it,** for example that the computer doesn't know the account
//!   any more. They end the request at this computer, and so does unpairing it. An earlier try may have used a reset all the
//!   same. Then the others wait for half an hour, and for a reading that is newer and would show it.
//! - **That wait counts from the last send that has left.** A repeat can be the one that has used the reset, because the first try
//!   may never have arrived. So a repeat writes its line anew before it leaves, too. One that surely hasn't left changes nothing.
//! - **A request is repeated for one day, counted from the first hold.** A computer never forgets an id, but one with a restored
//!   backup, or one that was set up anew, doesn't know it, and there the same bytes would use a second reset. After that day the
//!   id is dropped. Nobody can say any more what became of it, so the person is told that once. All computers have to wait as
//!   above, also the one that it went to. The phone looks for a newer reading after a question made after the wait.
//!
//! An ordinary line of a command says only that something may have run. So each request has a line of its own among the owed
//! things, under a key that begins with [`KEY`]. The store writes it together with the line of the command.

use std::collections::BTreeSet;

use phone_wire::{SavedReset, SavedResetReply, Settles};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::ends::{Done, End, Refused};
use crate::events::{Action, CommandId, ComputerId, Millis, Now};
use crate::limits::{GUARD, OWED_LIFE, REPEATED};
use crate::owed::{Gone, OwedLine};
use crate::reading::Read;
use crate::table::Stamp;
use crate::turn::Turn;

/// Every key of a line of this module begins with this.
pub(crate) const KEY: &str = "reset:";

/// Uses a saved reset of a subscription.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseSavedReset {
    /// Which one.
    pub reset: SavedReset,
    /// A lower bound for when the numbers were read, on the lasting clock. Another computer may use a reset only if this is newer
    /// than the last send that nobody can ask about any more.
    pub read_lasting: Option<Millis>,
    /// The person was offered a repeat, which can't use a second one. So it never goes as a new request.
    is_repeat: bool,
    /// The request's id. It's the one of the first hold.
    request: String,
}

impl UseSavedReset {
    /// The person has held the button of this one, beside numbers with this bound.
    pub fn new(reset: SavedReset, read_lasting: Option<Millis>) -> Self {
        Self {
            reset,
            read_lasting,
            is_repeat: false,
            request: String::new(),
        }
    }

    /// The same, for a button that offers to ask once more what became of an open one.
    pub fn again(reset: SavedReset, read_lasting: Option<Millis>) -> Self {
        Self {
            is_repeat: true,
            ..Self::new(reset, read_lasting)
        }
    }

    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        let request = match self.request.as_str() {
            "" => stamp.id.text(),
            request => request.to_owned(),
        };
        serde_json::from_str(&self.reset.params(&request)).unwrap_or_default()
    }

    /// Only whether the computer has said what became of it. The page reads the answer itself.
    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        match SavedResetReply::read(raw.get().as_bytes(), self.reset.person.as_deref()).settles() {
            Settles::Not => Read::Unclear(None),
            Settles::Everywhere | Settles::ThisComputer => Read::Done(Done::Plain),
        }
    }
}

/// A use of a saved reset that isn't settled, for the pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenReset {
    /// Which one.
    pub reset: SavedReset,
    /// The computer that it went to. `None` if nobody can ask that one any more: it isn't paired, or the request is too old.
    pub computer: Option<ComputerId>,
    /// How it stands.
    pub state: ResetState,
}

/// How a use of a saved reset stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResetState {
    /// It's on its way.
    Running,
    /// Nobody knows whether it was done. A repeat to the same computer finds out and can't use a second one.
    InDoubt {
        /// From this moment on it isn't repeated any more, in Unix milliseconds.
        repeat_until: Millis,
    },
    /// Nobody can find out any more whether it was done. [`OpenReset::computer`] is free again, and all others have to wait.
    Guarded {
        /// When it was sent last, in Unix milliseconds. That send may have used one, too.
        last_sent_at: Millis,
        /// When the send left on the clock that a change to the phone's date cannot move.
        last_sent_lasting: Millis,
        /// The person has to be told that nobody knows whether it was used. [`Event::ResetIsRead`](crate::Event::ResetIsRead) ends it.
        is_untold: bool,
    },
}

/// Every use of a saved reset that isn't settled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenResets(pub Vec<OpenReset>);

/// Whether a saved reset may be used now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MayUse<'a> {
    /// It would be a new request.
    New,
    /// It would be a repeat of an open one.
    Again,
    /// Another one stands in the way.
    No(&'a OpenReset),
}

impl OpenResets {
    /// Whether this one may be used beside numbers read at `read_lasting`, on the lasting clock.
    ///
    /// The page asks here for its buttons, and [`Changes`](crate::Changes) before it sends anything.
    pub fn may_use(
        &self,
        computer: ComputerId,
        reset: &SavedReset,
        read_lasting: Option<Millis>,
        now: Now,
    ) -> MayUse<'_> {
        let its = || (self.0.iter()).filter(|open| open.reset.may_be_of_one_account(reset));
        let is_it = |open: &OpenReset| open.computer == Some(computer) && open.reset == *reset;
        let mut same = None;
        for open in its() {
            match open.state {
                ResetState::InDoubt { repeat_until } if is_it(open) && now.real < repeat_until => {
                    same = Some(open);
                }
                ResetState::Running | ResetState::InDoubt { .. } => return MayUse::No(open),
                ResetState::Guarded { .. } => {}
            }
        }
        if same.is_some() {
            return MayUse::Again;
        }
        let blocks = |open: &&OpenReset| match open.state {
            ResetState::Guarded {
                last_sent_lasting, ..
            } => {
                let is_over = now.lasting >= last_sent_lasting.saturating_add(GUARD)
                    && read_lasting.is_some_and(|read| read > last_sent_lasting);
                open.computer != Some(computer) && !is_over
            }
            ResetState::Running | ResetState::InDoubt { .. } => false,
        };
        its().find(blocks).map_or(MayUse::New, MayUse::No)
    }
}

/// The bound for a reading that is newer than the answer to this question. The question must come after the guard's wait.
pub fn reading_after_question(asked_at: Millis) -> Millis {
    asked_at.saturating_sub(GUARD)
}

impl ResetState {
    /// When a [`Guarded`](Self::Guarded) one stops standing in the way, if the numbers are newer than it by then.
    pub fn guarded_until(self, now: Now) -> Option<Millis> {
        match self {
            Self::Guarded {
                last_sent_lasting, ..
            } => {
                let left = last_sent_lasting
                    .saturating_add(GUARD)
                    .saturating_sub(now.lasting);
                Some(now.real.saturating_add(left))
            }
            Self::Running | Self::InDoubt { .. } => None,
        }
    }
}

/// What the line of a request holds, beside the moment of its last send.
#[derive(Serialize, Deserialize)]
struct Content {
    request: String,
    reset: SavedReset,
    first_held_at: Millis,
    /// Nobody can ask about it any more, and only the wait for the next one is left.
    guard: bool,
    is_untold: bool,
    /// The computer of the line is the one that can be asked about the request.
    is_its: bool,
    #[serde(default)]
    last_sent_lasting: Option<Millis>,
}

/// A request whose end isn't known.
#[derive(Debug)]
struct Request {
    id: String,
    open: OpenReset,
    /// The hold that brings it to its computer now.
    command: Option<CommandId>,
    first_held_at: Millis,
    /// The same day as after [`first_held_at`](Self::first_held_at), on the steady clock. Somebody can set the other one back.
    repeat_until: Millis,
    /// The last send that has left.
    last_sent_at: Millis,
    last_sent_lasting: Millis,
    /// The computers under which it has a line.
    lines: BTreeSet<ComputerId>,
    /// Its lines have moments that are still to come. They are written anew, or each start would count from the beginning.
    is_ahead: bool,
}

/// How a hold has ended.
#[derive(Debug)]
pub(crate) struct HoldEnd {
    pub command: CommandId,
    pub end: End,
    /// When this hold was sent last, on both clocks.
    pub sent_at: Option<Now>,
    /// Its request has got its line.
    pub has_line: bool,
}

/// All requests whose end isn't known.
#[derive(Debug, Default)]
pub(crate) struct Resets {
    list: Vec<Request>,
}

impl Resets {
    pub fn open(&self) -> OpenResets {
        OpenResets(self.list.iter().map(|it| it.open.clone()).collect())
    }

    /// The person has held the button. Gives the line that has to be on the storage first, for a repeat too. An error says that
    /// nothing may go.
    pub fn begin(
        &mut self,
        command: CommandId,
        computer: ComputerId,
        tap: &mut UseSavedReset,
        turn: &Turn,
    ) -> Result<OwedLine, ()> {
        let now = turn.now.real;
        let open = self.open();
        match open.may_use(computer, &tap.reset, tap.read_lasting, turn.now) {
            MayUse::No(_) => Err(()),
            MayUse::Again => {
                let same = self.list.iter_mut().find(|it| {
                    it.open.computer == Some(computer)
                        && it.open.reset == tap.reset
                        && matches!(it.open.state, ResetState::InDoubt { .. })
                });
                let same = same.ok_or(())?;
                same.open.state = ResetState::Running;
                same.command = Some(command);
                tap.request.clone_from(&same.id);
                Ok(same.line(true))
            }
            // The one that the person wanted to ask about has been dropped a moment ago.
            MayUse::New if tap.is_repeat => Err(()),
            MayUse::New => {
                let request = Request {
                    id: command.text(),
                    open: OpenReset {
                        reset: tap.reset.clone(),
                        computer: Some(computer),
                        state: ResetState::Running,
                    },
                    command: Some(command),
                    first_held_at: now,
                    repeat_until: turn.after(REPEATED),
                    last_sent_at: now,
                    last_sent_lasting: turn.now.lasting,
                    lines: BTreeSet::new(),
                    is_ahead: false,
                };
                tap.request.clone_from(&request.id);
                let line = request.line(true);
                self.list.push(request);
                Ok(line)
            }
        }
    }

    /// Takes over a line from before the start. What was on its way then may have arrived.
    pub fn found(&mut self, computer: ComputerId, line: OwedLine, turn: &mut Turn) {
        let Ok(content) = serde_json::from_str::<Content>(&line.content) else {
            turn.act(Action::DeleteOwed {
                computer,
                key: line.key,
                gone: Gone::Unreadable,
            });
            return;
        };
        // Somebody may have set the clock back meanwhile, and no wait must last longer for that.
        let now = turn.now.real;
        let is_ahead = line.since > now || content.first_held_at > now;
        let last_sent_at = line.since.min(now);
        let last_sent_lasting = content.last_sent_lasting.map_or_else(
            || {
                turn.now
                    .lasting
                    .saturating_sub(now.saturating_sub(last_sent_at))
            },
            |sent| sent.min(turn.now.lasting),
        );
        let first_held_at = content.first_held_at.min(last_sent_at);
        let its = content.is_its.then_some(computer);
        let known = self.list.iter_mut().find(|it| it.id == content.request);
        if let Some(known) = known {
            known.lines.insert(computer);
            known.is_ahead |= is_ahead;
            known.open.computer = known.open.computer.or(its);
            return;
        }
        self.list.push(Request {
            id: content.request,
            open: OpenReset {
                reset: content.reset,
                computer: its,
                state: match content.guard {
                    true => ResetState::Guarded {
                        last_sent_at,
                        last_sent_lasting,
                        is_untold: content.is_untold,
                    },
                    false => in_doubt(first_held_at),
                },
            },
            command: None,
            first_held_at,
            repeat_until: turn.after(first_held_at.saturating_add(REPEATED) - now),
            last_sent_at,
            last_sent_lasting,
            lines: [computer].into(),
            is_ahead,
        });
    }

    /// Hears how the holds of this moment have ended.
    pub fn hear(&mut self, turn: &mut Turn) {
        for hold in std::mem::take(&mut turn.holds) {
            let of_this = |it: &Request| it.command == Some(hold.command);
            if let Some(place) = self.list.iter().position(of_this) {
                self.ended(place, hold, turn);
            }
        }
    }

    fn ended(&mut self, place: usize, hold: HoldEnd, turn: &mut Turn) {
        let it = &mut self.list[place];
        it.command = None;
        let was_in_doubt = !it.lines.is_empty();
        if hold.has_line && !was_in_doubt {
            it.lines.extend(it.open.computer);
        }
        let refusal = |refused: &Refused| {
            let reply = SavedResetReply::refused(refused.code()?, None);
            Some(reply.settles())
        };
        let has_left = match &hold.end {
            End::Done(_) | End::MaybeArrived { .. } => true,
            End::NotSent | End::Restoring | End::TakenBack => false,
            End::Refused(refused) => refusal(refused).is_some(),
        };
        if let Some(sent_at) = hold.sent_at.filter(|_| has_left) {
            it.last_sent_at = sent_at.real;
            it.last_sent_lasting = sent_at.lasting;
        }
        let nothing_happened = match was_in_doubt {
            // This repeat hasn't left, and that says nothing about the tries before it.
            true => Settles::Not,
            false => Settles::Everywhere,
        };
        let settles = match &hold.end {
            End::Done(_) => Settles::Everywhere,
            End::MaybeArrived { .. } => Settles::Not,
            End::NotSent | End::Restoring | End::TakenBack => nothing_happened,
            End::Refused(refused) => match refusal(refused) {
                // Without an earlier try, a refusal says all that there is to know.
                Some(Settles::ThisComputer) if !was_in_doubt => Settles::Everywhere,
                Some(settles) => settles,
                None => nothing_happened,
            },
        };
        match settles {
            Settles::Not => it.open.state = in_doubt(it.first_held_at),
            Settles::ThisComputer => it.is_guarded(false, turn),
            Settles::Everywhere => {
                let settled = self.list.remove(place);
                settled.delete_lines(turn);
            }
        }
    }

    /// Nobody can ask this computer any more.
    pub fn unpaired(&mut self, computer: ComputerId, turn: &mut Turn) {
        for it in &mut self.list {
            if it.lines.remove(&computer) {
                turn.act(Action::DeleteOwed {
                    computer,
                    key: it.key(),
                    gone: Gone::ResetSettled,
                });
            }
            if it.open.computer == Some(computer) {
                it.open.computer = None;
                // One that was dropped before stays as it is.
                if !matches!(it.open.state, ResetState::Guarded { .. }) {
                    it.is_guarded(false, turn);
                }
            }
        }
    }

    /// Drops the ids that are a day old. What is on its way keeps its id until it has ended.
    pub fn drop_the_old(&mut self, turn: &mut Turn) {
        for it in &mut self.list {
            if !matches!(it.open.state, ResetState::InDoubt { .. }) {
                continue;
            }
            // One of the two clocks is enough. The steady one has begun anew if the phone was off, and the other one can be set.
            let left = it.first_held_at.saturating_add(REPEATED) - turn.now.real;
            if turn.has_come(it.repeat_until.min(turn.after(left))) {
                it.open.computer = None;
                it.last_sent_at = it.last_sent_at.min(turn.now.real);
                it.is_guarded(true, turn);
            }
        }
    }

    /// The person has read that nobody knows whether this one was used.
    pub fn is_read(&mut self, reset: &SavedReset, turn: &mut Turn) {
        for it in self.list.iter_mut().filter(|it| it.open.reset == *reset) {
            if let ResetState::Guarded { is_untold, .. } = &mut it.open.state
                && std::mem::take(is_untold)
            {
                it.write_lines(turn);
            }
        }
    }

    /// Writes each guard also under the other computers, because the lines of a computer go when it's unpaired. And one that is so
    /// old that no numbers can be older ends, unless the person still has to hear of it.
    pub fn go_on(&mut self, computers: impl Iterator<Item = ComputerId> + Clone, turn: &mut Turn) {
        self.drop_the_old(turn);
        let now = turn.now.lasting;
        let old = self.list.extract_if(.., |it| {
            let is_told = matches!(
                it.open.state,
                ResetState::Guarded {
                    is_untold: false,
                    ..
                }
            );
            is_told && now >= it.last_sent_lasting.saturating_add(OWED_LIFE)
        });
        for it in old {
            it.delete_lines(turn);
        }
        for it in &mut self.list {
            if std::mem::take(&mut it.is_ahead) {
                it.write_lines(turn);
            }
            if !matches!(it.open.state, ResetState::Guarded { .. }) {
                continue;
            }
            for computer in computers.clone() {
                if it.lines.insert(computer) {
                    let is_its = it.open.computer == Some(computer);
                    turn.act(Action::StoreOwed(computer, it.line(is_its)));
                }
            }
        }
    }
}

/// The state of a request that was held at this moment for the first time, and whose end nobody knows.
fn in_doubt(first_held_at: Millis) -> ResetState {
    ResetState::InDoubt {
        repeat_until: first_held_at.saturating_add(REPEATED),
    }
}

impl Request {
    fn key(&self) -> String {
        format!("{KEY}{}", self.id)
    }

    fn line(&self, is_its: bool) -> OwedLine {
        let content = Content {
            request: self.id.clone(),
            reset: self.open.reset.clone(),
            first_held_at: self.first_held_at,
            guard: matches!(self.open.state, ResetState::Guarded { .. }),
            is_untold: matches!(
                self.open.state,
                ResetState::Guarded {
                    is_untold: true,
                    ..
                }
            ),
            is_its,
            last_sent_lasting: Some(self.last_sent_lasting),
        };
        OwedLine {
            key: self.key(),
            // It has only texts, so it can always be written.
            content: serde_json::to_string(&content).unwrap_or_default(),
            since: self.last_sent_at,
        }
    }

    /// From now on it only keeps other requests waiting. The old lines are written anew.
    fn is_guarded(&mut self, is_untold: bool, turn: &mut Turn) {
        self.open.state = ResetState::Guarded {
            last_sent_at: self.last_sent_at,
            last_sent_lasting: self.last_sent_lasting,
            is_untold,
        };
        if let Some(computer) = self.open.computer {
            self.lines.insert(computer);
        }
        self.write_lines(turn);
    }

    fn write_lines(&self, turn: &mut Turn) {
        for computer in &self.lines {
            let is_its = self.open.computer == Some(*computer);
            turn.act(Action::StoreOwed(*computer, self.line(is_its)));
        }
    }

    fn delete_lines(self, turn: &mut Turn) {
        for computer in &self.lines {
            turn.act(Action::DeleteOwed {
                computer: *computer,
                key: self.key(),
                gone: Gone::ResetSettled,
            });
        }
    }
}

/// The store writes this just before the command can go. A crash then has to count it as sent.
pub(crate) fn at_write(line: &mut OwedLine, now: Now) {
    if let Ok(mut content) = serde_json::from_str::<Content>(&line.content) {
        content.last_sent_lasting = Some(now.lasting);
        if let Ok(written) = serde_json::to_string(&content) {
            line.content = written;
        }
    }
    line.since = now.real;
}
