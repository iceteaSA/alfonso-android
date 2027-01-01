//! One tap, from the command to its reply.

mod moves;
mod photos;

use phone_wire::OnAMove;

use crate::ends::{End, Refused, Why};
use crate::events::{
    Action, Answer, ChangeId, Command, CommandId, ComputerId, LookId, Millis, NotBrought, Outcome,
    Progress, StorageTrouble, WhyNot,
};
use crate::lanes::Order;
use crate::limits::{
    ASKED_AGAIN, ASKING_AGAIN, FIRST_PAUSE, LEAST, LEAST_WAIT, LONGEST_PAUSE,
    LONGEST_PAUSE_IN_DOUBT, LOOK, REPORT, RUNNING, WHILE_UPDATING, growing,
};
use crate::owed::OwedLine;
use crate::reading::{Read, Seen};
use crate::resets::HoldEnd;
use crate::table::{AfterADoubt, Kind, NotDone, Rules, Stamp, Tap};
use crate::turn::Turn;
use moves::{Asks, Journey};
use photos::Uploads;

/// A tap without a reply.
#[derive(Debug)]
pub(crate) struct OpenTap {
    pub id: CommandId,
    /// It can become another one, see [`moves`].
    computer: ComputerId,
    tap: Tap,
    rules: Rules,
    stamp: Stamp,
    /// When its time has begun: with the tap, or when its photos were there.
    counts_from: Millis,
    /// Nothing begins after this moment, except one look or one send that is due just then.
    until: Millis,
    /// See [`Command::until`]. Nothing moves it, and nothing is due just then.
    last: Option<Millis>,
    /// For a kind that is repeated under its id: until then it's found out what became of it. It counts from the first send.
    window: Option<Millis>,
    line: Line,
    /// Another line that has to be on the storage together with it, until it's given out.
    goes_with: Option<OwedLine>,
    step: Step,
    /// The time of day of the last send.
    sent_at: Option<crate::Now>,
    /// How often it was sent.
    sends: u32,
    /// How often in a row it wasn't done, or a look brought nothing.
    vain: u32,
    /// The end of one of the sends isn't known. No later one can unsay that.
    doubt: bool,
    /// One of the sends has run, and its answer can't come. So nothing of it goes a second time, whatever a look shows: what isn't
    /// done then was refused.
    has_run: bool,
    /// A look after the last send has shown that it isn't done.
    looked: bool,
    /// It was sent once more because of a look.
    once_more: bool,
    /// See [`Read::AskAgain`].
    asking: Option<Asking>,
    /// See [`End::MaybeArrived`].
    word: Option<String>,
    /// The computer has refused and named a wait. This is the end if the time is over before that.
    refused: Option<Refused>,
    journey: Option<Journey>,
    uploads: Uploads,
    /// What was said last of how far it is.
    told: Progress,
}

/// The service can know more in a moment, and is asked again.
#[derive(Debug)]
struct Asking {
    /// None of the repeats begins after this moment.
    until: Millis,
    times: u32,
    /// Its answers come, so nothing is said of a doubt. That ends with the connection, or with an answer that is lost.
    is_calm: bool,
}

/// Whether the line of the command is on the storage. A tap can only be sent while it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    None,
    Asked,
    Stored,
}

#[derive(Debug, PartialEq)]
enum Step {
    /// It waits for a session, and for its line before the first send.
    Ready,
    /// It's out, which includes waiting for its turn in the library. After this moment it counts as lost, whatever is
    /// reported.
    Out(ChangeId, Millis),
    /// It waits for a session, to look whether it's done.
    ReadyToLook,
    /// The look is out.
    Looking(LookId, Millis),
    /// It waits for this moment, and goes on with this.
    Pause(Millis, Next),
    /// It waits for the word where its Fonso runs.
    AsksWhere(Asks),
    /// Its photos are on their way to the computer.
    Brings {
        since: Millis,
        until: Millis,
    },
    Over(End),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Send,
    Look,
    /// Ask where the Fonso runs, to send there.
    AskToSend,
    /// The same, to look there.
    AskToLook,
}

impl Next {
    fn step(self) -> Step {
        let asks = |then| {
            Step::AsksWhere(Asks {
                then,
                is_asked: false,
            })
        };
        match self {
            Self::Send => Step::Ready,
            Self::Look => Step::ReadyToLook,
            Self::AskToSend => asks(Self::Send),
            Self::AskToLook => asks(Self::Look),
        }
    }
}

/// The code for something that a look hasn't found.
const NOT_FOUND: &str = "not_found";

impl OpenTap {
    pub fn new(command: Command, turn: &Turn) -> Self {
        let rules = Rules {
            time: command.tap.time(),
            ..command.tap.kind().rules()
        };
        Self {
            id: command.id,
            computer: command.computer,
            tap: command.tap,
            rules,
            stamp: Stamp {
                id: command.id,
                at: turn.now.real,
                uploads: Vec::new(),
            },
            counts_from: turn.now.steady,
            until: turn.after(rules.time.whole),
            last: command.until,
            window: None,
            line: Line::None,
            goes_with: None,
            step: Step::Ready,
            sent_at: None,
            sends: 0,
            vain: 0,
            doubt: false,
            has_run: false,
            looked: false,
            once_more: false,
            asking: None,
            word: None,
            refused: None,
            journey: None,
            uploads: Uploads::default(),
            told: Progress::default(),
        }
    }

    /// Writes this line together with its own.
    pub fn with_line(mut self, line: Option<OwedLine>) -> Self {
        self.goes_with = line;
        self
    }

    /// For a hold for a saved reset that is over, what has to be known of it.
    pub fn hold_end(&self) -> Option<HoldEnd> {
        let is_one = self.tap.kind() == Kind::UseSavedReset;
        let end = self.end().filter(|_| is_one)?.clone();
        Some(HoldEnd {
            command: self.id,
            end,
            sent_at: self.sent_at,
            has_line: self.goes_with.is_none(),
        })
    }

    pub fn computer(&self) -> ComputerId {
        self.computer
    }

    /// The end, once there is one.
    pub fn end(&self) -> Option<&End> {
        match &self.step {
            Step::Over(end) => Some(end),
            _ => None,
        }
    }

    pub fn is_out_as(&self, change: ChangeId) -> bool {
        matches!(self.step, Step::Out(number, _) if number == change)
    }

    /// Whether it has to wait here until this other one has ended. The library keeps the order of all taps, but it counts the
    /// wait against the time for the answer, and that's wrong for those whose time is their own.
    pub fn waits_for(&self, other: &Self) -> bool {
        self.rules.time.send_is_its_own
            && self.tap.order() != Order::Now
            && matches!(other.step, Step::Out(..))
            && self.id != other.id
            && self.tap.order() == other.tap.order()
    }

    pub fn looks_as(&self, look: LookId) -> bool {
        matches!(self.step, Step::Looking(number, _) if number == look)
    }

    // What has happened

    pub fn line_stored(&mut self) {
        if self.line == Line::Asked {
            self.line = Line::Stored;
        }
    }

    pub fn line_not_stored(&mut self, trouble: StorageTrouble) {
        if self.line == Line::Asked && self.step == Step::Ready {
            self.line = Line::None;
            let why = match trouble {
                StorageTrouble::Full => Why::StorageFull,
                StorageTrouble::Other => Why::Storage,
            };
            self.step = Step::Over(End::Refused(why.into()));
        }
    }

    /// The session is gone. A send goes on, and the library reports its end.
    pub fn session_down(&mut self, turn: &Turn) {
        match self.step {
            Step::Looking(..) if self.has_time(turn) => self.step = Step::ReadyToLook,
            Step::Looking(..) => self.give_up(),
            _ => {}
        }
    }

    /// The computer isn't paired any more.
    pub fn unpaired(&mut self, turn: &mut Turn) {
        match self.step {
            Step::Out(..) => self.doubt = true,
            Step::Looking(look, _) => turn.act(Action::ForgetLook(look)),
            Step::Over(_) => return,
            _ => {}
        }
        self.give_up();
    }

    /// Don't try an answer after an explicit refusal. An answer already out can still have arrived.
    fn phone_was_refused(&mut self, turn: &mut Turn) {
        if !matches!(
            self.tap.kind(),
            Kind::Answer
                | Kind::Clarify
                | Kind::Dismiss
                | Kind::Approve
                | Kind::OpenAgain
                | Kind::ParkClosed
        ) {
            return;
        }
        match self.step {
            Step::Over(_) | Step::Out(..) => return,
            Step::Looking(look, _) => turn.act(Action::ForgetLook(look)),
            _ => {}
        }
        if self.doubt {
            self.give_up();
        } else {
            self.step = Step::Over(End::Refused(Why::NotPaired.into()));
        }
    }

    /// The person doesn't want it any more. If something of it is out or in doubt, nobody can promise that.
    pub fn taken_back(&mut self) {
        if self.can_be_taken_back() {
            self.step = Step::Over(End::TakenBack);
        }
    }

    fn can_be_taken_back(&self) -> bool {
        let is_out = matches!(self.step, Step::Out(..) | Step::Over(_));
        (self.rules.can_be_taken_back || self.tap.is_one_attempt()) && !is_out && !self.doubt
    }

    /// Says how far it is, if that's another thing than before.
    pub fn tells(&mut self, turn: &mut Turn) {
        // Its line is written in a moment, and nobody has to hear of that.
        if self.end().is_some() || self.line == Line::Asked {
            return;
        }
        let progress = Progress {
            is_moving: (self.journey.as_ref()).is_some_and(|journey| journey.is_moving),
            brings_photos: matches!(self.step, Step::Brings { .. }),
            can_be_taken_back: self.can_be_taken_back(),
            is_in_doubt: self.doubt
                && self.is_repeated()
                && !self.asking.as_ref().is_some_and(|asking| asking.is_calm),
        };
        if progress != self.told {
            self.told = progress;
            turn.act(Action::Progress(self.id, progress));
        }
    }

    /// See [`AfterADoubt::Repeat`].
    fn is_repeated(&self) -> bool {
        self.rules.doubt == AfterADoubt::Repeat
    }

    pub fn ended(&mut self, outcome: &Outcome, turn: &Turn) {
        match outcome {
            Outcome::Unknown => self.doubts(turn),
            Outcome::LeftOut => {
                self.has_run = true;
                self.doubts(turn);
            }
            Outcome::DidNotRun(why) => {
                match why {
                    // A restore takes hours, and a tap isn't kept for so long. So the person hears it at once. An earlier send in doubt
                    // may have arrived, though, and then the tap ends as it does with any other service that isn't there.
                    WhyNot::Restoring if !self.doubt => {
                        self.step = Step::Over(End::Restoring);
                        return;
                    }
                    WhyNot::Updating => self.waits_for_an_update(),
                    // This call is no longer valid. End it without another attempt, preserving any earlier uncertainty.
                    WhyNot::NotDispatched => return self.give_up(),
                    WhyNot::Restoring | WhyNot::NotReady => {}
                }
                self.tries_again(None, turn);
            }
            Outcome::Ran(answer) => self.answered(answer, turn),
        }
    }

    fn answered(&mut self, answer: &Answer, turn: &Turn) {
        let read = match self.tap.read(answer) {
            Read::AskAgain(_) if self.asks_again(turn) => return,
            Read::AskAgain(at_last) => *at_last,
            read => read,
        };
        match read {
            Read::Done(done) => self.step = Step::Over(End::Done(done)),
            Read::DidNotRun => self.tries_again(None, turn),
            Read::OnAMove(word, refused) => self.meets_a_move(word, refused, Next::Send, turn),
            Read::WithoutPhotos(refused) => self.has_lost_its_photos(refused),
            // What such an answer means at last is never another `AskAgain`. If it ever were, the end would count as unknown.
            Read::Lost | Read::AskAgain(_) => self.doubts(turn),
            Read::Unclear(word) => {
                self.word = word;
                if self.is_repeated() {
                    // The service keeps this answer, and would give the same one again.
                    self.doubt = true;
                    self.give_up();
                } else {
                    self.doubts(turn);
                }
            }
            // What can't be looked at mustn't go twice, however sure a refusal sounds.
            Read::Refused {
                refused,
                wait: Some(wait),
                ..
            } if !matches!(
                self.rules.doubt,
                AfterADoubt::Repeat
                    | AfterADoubt::SaySo
                    | AfterADoubt::ItsPageReads
                    | AfterADoubt::TheyRepeat
            ) =>
            {
                self.word = refused.code().map(Into::into);
                self.refused = Some(refused);
                self.tries_again(Some(wait), turn);
            }
            Read::Refused {
                refused, settles, ..
            } => {
                if self.doubt && !settles {
                    self.word = refused.code().map(Into::into);
                    self.give_up();
                } else {
                    self.step = Step::Over(End::Refused(refused));
                }
            }
        }
    }

    /// Asks for the same once more, under its id. False when that was done often enough, or for long enough.
    fn asks_again(&mut self, turn: &Turn) -> bool {
        if self.tap.is_one_attempt() {
            return false;
        }
        let until = self.window.unwrap_or(self.until);
        let asking = self.asking.get_or_insert(Asking {
            until: turn.after(ASKING_AGAIN),
            times: 0,
            is_calm: true,
        });
        if asking.times == ASKED_AGAIN || turn.now.steady >= asking.until {
            return false;
        }
        let pause = growing(FIRST_PAUSE, LONGEST_PAUSE, asking.times + 1);
        let at = turn.after(pause).min(asking.until);
        if at >= until {
            return false;
        }
        asking.times += 1;
        asking.is_calm = true;
        // The first one has arrived, so whatever becomes of the others, it's never "not sent".
        self.doubt = true;
        self.vain = 0;
        self.until = until;
        self.step = Step::Pause(at, Next::Send);
        true
    }

    /// The service doesn't answer any more, and what holds for every lost answer holds for this one.
    fn is_calm_no_more(&mut self) {
        if let Some(asking) = &mut self.asking {
            asking.is_calm = false;
        }
    }

    /// Nobody knows whether the last send has done it.
    fn doubts(&mut self, turn: &Turn) {
        let is_the_first = !std::mem::replace(&mut self.doubt, true);
        match self.rules.doubt {
            AfterADoubt::SaySo | AfterADoubt::ItsPageReads | AfterADoubt::TheyRepeat => {
                self.give_up();
            }
            AfterADoubt::Again | AfterADoubt::Repeat if self.has_run => self.give_up(),
            AfterADoubt::Repeat => {
                if is_the_first {
                    self.vain = 0;
                }
                self.until = self.window.unwrap_or(self.until);
                self.tries_again(None, turn);
            }
            AfterADoubt::Again => self.tries_again(None, turn),
            AfterADoubt::Look(_) => {
                self.vain = 0;
                self.step = Step::ReadyToLook;
            }
        }
    }

    pub fn has_looked(&mut self, answer: Option<&Answer>, turn: &Turn) {
        let seen = match answer {
            Some(Answer::Body(body)) => self.tap.see(&self.stamp, body),
            Some(Answer::Refused { code, .. }) => match OnAMove::of(code) {
                Some(OnAMove::NotHere | OnAMove::Released) => Seen::NotHere,
                _ => Seen::Unclear,
            },
            None => Seen::Unclear,
        };
        match seen {
            Seen::Settled(end) => self.step = Step::Over(end),
            Seen::NotHere if self.tap.goes_along() => {
                let refused = Refused::with_code(NOT_FOUND);
                self.meets_a_move(OnAMove::NotHere, refused, Next::Look, turn);
            }
            Seen::NotHere | Seen::Unclear => self.looks_again(turn),
            Seen::NotDone => {
                self.looked = true;
                let goes = self.rules.doubt == AfterADoubt::Look(NotDone::OnceMore);
                if goes && !self.has_run && !self.once_more && self.has_time(turn) {
                    self.once_more = true;
                    self.vain = 0;
                    self.step = Step::Ready;
                } else {
                    self.give_up();
                }
            }
        }
    }

    // What follows from it

    fn has_time(&self, turn: &Turn) -> bool {
        turn.now.steady < self.until
    }

    fn waits_for_an_update(&mut self) {
        let until = self.counts_from.saturating_add(WHILE_UPDATING);
        self.until = self.until.max(until);
    }

    /// Sends it once more after a pause, or after the wait that the computer has named.
    fn tries_again(&mut self, wait: Option<Millis>, turn: &Turn) {
        self.is_calm_no_more();
        self.vain += 1;
        // In doubt, "it did nothing" is no end. The first one can still wait for its approval, and then only a later repeat brings
        // its answer.
        let finds_out = self.doubt && self.is_repeated();
        let longest = if finds_out {
            LONGEST_PAUSE_IN_DOUBT
        } else {
            LONGEST_PAUSE
        };
        let growing = || growing(FIRST_PAUSE, longest, self.vain);
        let pause = match wait {
            Some(wait) => wait.max(LEAST_WAIT),
            None => self.rules.time.pause.unwrap_or_else(growing),
        };
        if finds_out || self.sends < self.rules.time.sends {
            self.pauses(pause, Next::Send, turn);
        } else {
            self.give_up();
        }
    }

    fn looks_again(&mut self, turn: &Turn) {
        self.vain += 1;
        let pause = growing(FIRST_PAUSE, LONGEST_PAUSE, self.vain);
        self.pauses(pause, Next::Look, turn);
    }

    fn pauses(&mut self, pause: Millis, next: Next, turn: &Turn) {
        let at = turn.after(pause);
        if at < self.until {
            self.step = Step::Pause(at, next);
        } else {
            self.give_up();
        }
    }

    /// The end when nothing more is tried.
    fn give_up(&mut self) {
        let end = if self.doubt {
            End::MaybeArrived {
                looked: self.looked,
                word: self.word.take(),
            }
        } else if self.journey.as_ref().is_some_and(|its| its.is_moving) {
            End::Refused(Why::Moving.into())
        } else if let Some(refused) = self.refused.take() {
            End::Refused(refused)
        } else {
            End::NotSent
        };
        self.step = Step::Over(end);
    }

    /// Does everything that can be done now. A second call at the same moment finds nothing.
    ///
    /// `is_here` says that there's a session, `is_updating` that the computer or one of its services is being updated, and
    /// `is_free` that it may go as soon as there's a session, see [`waits_for`](Self::waits_for).
    pub fn go_on(
        &mut self,
        is_here: bool,
        is_updating: bool,
        refuses_phone: bool,
        is_free: bool,
        turn: &mut Turn,
    ) {
        if refuses_phone {
            self.phone_was_refused(turn);
        }
        if is_updating {
            self.waits_for_an_update();
        }
        if !is_here {
            self.is_calm_no_more();
        }
        if self.may_not_begin(turn) {
            return self.give_up();
        }
        if !is_here && self.needs_no_session_here() {
            return;
        }
        loop {
            match &self.step {
                Step::Ready if is_here && is_free && self.line == Line::Stored => {
                    if self.has_its_photos(turn) {
                        self.send(turn);
                    }
                }
                Step::Ready => {
                    if is_here && self.line == Line::None {
                        self.line = Line::Asked;
                        // The store writes what is owed along with the next write, and that's the one of the command.
                        if let Some(mut line) = self.goes_with.take() {
                            crate::resets::at_write(&mut line, turn.now);
                            turn.act(Action::StoreOwed(self.computer, line));
                        }
                        turn.act(Action::StoreLine {
                            id: self.id,
                            kind: self.tap.kind(),
                            computer: self.computer,
                        });
                    }
                    if turn.is_overdue(self.until) {
                        self.give_up();
                    }
                    return;
                }
                Step::AsksWhere(asks) => {
                    if !asks.is_asked {
                        let then = asks.then;
                        turn.act(Action::WhereIs(self.id));
                        self.step = Step::AsksWhere(Asks {
                            then,
                            is_asked: true,
                        });
                    }
                    if turn.is_overdue(self.until) {
                        self.give_up();
                    }
                    return;
                }
                Step::Brings { until, .. } => {
                    if turn.is_overdue(*until) {
                        self.cannot_bring(NotBrought::TookTooLong);
                    }
                    return;
                }
                Step::Out(_, until) => {
                    if !turn.is_overdue(*until) {
                        return;
                    }
                    self.ended(&Outcome::Unknown, turn);
                    if refuses_phone {
                        self.phone_was_refused(turn);
                    }
                }
                Step::ReadyToLook if is_here => {
                    // Every kind that looks has a call for it.
                    let Some(call) = self.tap.look() else {
                        return self.give_up();
                    };
                    let look = turn.look_number();
                    let time = self.time_for(LOOK, turn);
                    turn.act(Action::Look {
                        look,
                        computer: self.computer,
                        call,
                        time,
                    });
                    self.step = Step::Looking(look, turn.after(time));
                }
                Step::ReadyToLook => {
                    if turn.is_overdue(self.until) {
                        self.give_up();
                    }
                    return;
                }
                Step::Looking(look, until) => {
                    if !turn.is_overdue(*until) {
                        return;
                    }
                    turn.act(Action::ForgetLook(*look));
                    self.looks_again(turn);
                }
                Step::Pause(until, next) => {
                    if !turn.has_come(*until) {
                        return;
                    }
                    self.step = next.step();
                }
                Step::Over(_) => return,
            }
        }
    }

    /// It isn't out, only another send could follow, and its last moment has come. Unlike the end of an ordinary wait,
    /// this doesn't wait for a tick: no news that comes together with it can make a late send right.
    fn may_not_begin(&self, turn: &mut Turn) -> bool {
        let would_send = matches!(self.step, Step::Ready | Step::Pause(_, Next::Send));
        would_send && self.last.is_some_and(|last| turn.has_come(last))
    }

    /// How long something may take that begins now.
    fn time_for(&self, longest: Millis, turn: &Turn) -> Millis {
        let left = self.until.saturating_sub(turn.now.steady);
        longest.min(left).max(LEAST)
    }

    /// Gives it to the library, which sends it when its turn has come.
    fn send(&mut self, turn: &mut Turn) {
        if self.rules.time.from_the_first_send && self.sends == 0 {
            self.until = self.until.max(turn.after(self.rules.time.whole));
        }
        if self.is_repeated() && self.window.is_none() {
            self.window = Some(turn.after(RUNNING));
        }
        let mut time = match (self.window, self.rules.time.send_is_its_own) {
            // Each send gets what is left until the end is known, or nobody finds it out.
            (Some(window), _) => window.saturating_sub(turn.now.steady).max(LEAST),
            (None, true) => self.rules.time.send,
            (None, false) => self.time_for(self.rules.time.send, turn),
        };
        if let Some(last) = self.last.filter(|_| !self.rules.time.send_is_its_own) {
            // The library may let it wait for a free place, and never sends anything after its time. So nothing leaves after
            // the last moment. The price is that an answer which comes later than that is a doubt. One whose time is its own can take
            // minutes for its answer, so it begins before the last moment and isn't cut short.
            time = time.min(last.saturating_sub(turn.now.steady));
        }
        self.sent_at = Some(turn.now);
        let change = turn.change_number();
        turn.act(Action::Send {
            change,
            command: Some(self.id),
            computer: self.computer,
            order: self.tap.order(),
            call: self.tap.call(&self.stamp),
            time,
        });
        self.sends += 1;
        self.looked = false;
        self.refused = None;
        self.word = None;
        self.step = Step::Out(change, turn.after(time.saturating_add(REPORT)));
    }
}
