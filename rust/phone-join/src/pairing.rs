//! Pairing with a computer by its code. The library does the protocol, and these are the rules around it.
//!
//! **A code proves nothing about who made it.** A faked one leads to the faker's computer, and that one accepts anything.
//! Only the person knows whether their own computer asked for the words. So nothing but their yes, given on the page with
//! that question, leads to `AnswerPairing(…, true)`. Everything else ends with nothing saved.

use std::fmt;

use phone_merge::ComputerKey;

use crate::confirming::{Confirming, Target, Then};
use crate::events::{
    Action, CodeDigest, CodeRead, ConfirmProgress, ConfirmResult, LookId, Looked, Millis,
    PairedAlready, PairingId, PairingResult, Progress,
};
use crate::limits::{
    CLOCK_IS_WRONG, CONNECTING, FIRST_LIST, FIRST_SESSION, GETTING_READY, LOOKING, SAVING,
    UNFINISHED, WORDS,
};
use crate::machine::World;
use crate::page::{Page, PairingEnd, Phase, PhoneClock, Proof};
use crate::record::Kept;
use crate::secret::Secret;
use crate::turn::{Ending, Turn};

/// What a phone does that belongs to the account.
#[derive(Debug, Default)]
pub(crate) enum Pairing {
    /// No pairing is open.
    #[default]
    None,
    /// The phone finds out what it knows about the code.
    Looking {
        look: LookId,
        code: Secret,
        until: Millis,
    },
    /// The code is good so far, but the account's list of devices isn't there yet.
    AwaitingList {
        code: Code,
        until: Millis,
    },
    Running(Running),
    /// The other way: a code is compared with another computer. It stands here so that never both of them run.
    Confirming(Confirming),
    /// The computer is saved or has its new proof, and its first session is on the way.
    AwaitingSession {
        pairing: PairingId,
        name: String,
        proves_again: bool,
        until: Millis,
    },
    Paired {
        pairing: PairingId,
        name: String,
        proof: Proof,
    },
    Ended {
        name: Option<String>,
        why: PairingEnd,
        /// The code of another computer with the name of a paired one, in case the person wants it, too.
        code: Option<Code>,
        /// The library still saves this one. The page has given up, but the person's yes still counts.
        saves: Option<PairingId>,
    },
}

#[derive(Debug)]
pub(crate) struct Code {
    text: Secret,
    digest: CodeDigest,
    proves_again: bool,
}

/// The library is pairing.
#[derive(Debug)]
pub(crate) struct Running {
    pairing: PairingId,
    /// Until it's noted as used.
    digest: Option<CodeDigest>,
    /// Since the code is used up, a start can only say that the pairing wasn't finished.
    used: Option<Ending>,
    name: Option<String>,
    proves_again: bool,
    step: Step,
    /// The limit of this step. `None` for the question, which only the person ends.
    until: Option<Millis>,
}

/// In the order in which they come.
enum Step {
    Connecting,
    GettingReady,
    Words([String; 4]),
    Question,
    Saving,
}

/// Without the words, as in [`Progress`].
impl fmt::Debug for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Step({})", self.place())
    }
}

impl Step {
    fn place(&self) -> u8 {
        match self {
            Self::Connecting => 0,
            Self::GettingReady => 1,
            Self::Words(_) => 2,
            Self::Question => 3,
            Self::Saving => 4,
        }
    }
}

impl Pairing {
    /// After a start of the app that ended a pairing whose code was used up already.
    pub fn interrupted(name: Option<String>) -> Self {
        Self::ended(name, PairingEnd::DidntFinish)
    }

    fn ended(name: Option<String>, why: PairingEnd) -> Self {
        Self::Ended {
            name,
            why,
            code: None,
            saves: None,
        }
    }

    pub fn page(&self, has_computers: bool, after_all: bool) -> Page {
        match self {
            Self::None if has_computers => Page::Done,
            Self::None => Page::NoComputer { after_all },
            Self::Looking { .. } => Page::Pairing {
                name: None,
                proves_again: false,
                phase: Phase::LookingAtTheCode,
            },
            Self::AwaitingList { code, .. } => Page::Pairing {
                name: None,
                proves_again: code.proves_again,
                phase: Phase::LookingAtTheCode,
            },
            Self::Running(running) => Page::Pairing {
                name: running.name.clone(),
                proves_again: running.proves_again,
                phase: match &running.step {
                    Step::Connecting => Phase::Connecting,
                    Step::GettingReady => Phase::GettingReady,
                    Step::Words(words) => Phase::Words(words.clone()),
                    Step::Question => Phase::DidItAccept,
                    Step::Saving => Phase::ConnectingAgain,
                },
            },
            Self::Confirming(confirming) => confirming.page(),
            Self::AwaitingSession {
                name, proves_again, ..
            } => Page::Pairing {
                name: Some(name.clone()),
                proves_again: *proves_again,
                phase: Phase::ConnectingAgain,
            },
            Self::Paired { name, proof, .. } => Page::Paired {
                name: name.clone(),
                proof: *proof,
            },
            Self::Ended { name, why, .. } => Page::PairingEnded {
                name: name.clone(),
                why: *why,
                again: why.again(),
            },
        }
    }

    pub fn kept(&self) -> Option<Kept> {
        let Self::Running(running) = self else {
            return None;
        };
        running.used.map(|ends| Kept::PairingUsed {
            name: running.name.clone(),
            accepted: matches!(running.step, Step::Saving),
            ends,
        })
    }

    /// Whether another pairing can begin, whichever way. The page of a computer that is being asked again is no pairing.
    pub fn is_free(&self) -> bool {
        match self {
            Self::None | Self::Paired { .. } | Self::Ended { .. } => true,
            Self::Confirming(confirming) => !confirming.is_running(),
            _ => false,
        }
    }

    /// The person wants to compare a code. Without a name, the computer isn't in the account's list any more, and then only the page
    /// that is open can still say whom they mean. The library looks into the list once more.
    pub fn confirm(&mut self, computer: ComputerKey, name: Option<String>, turn: &mut Turn) {
        if !self.is_free() {
            return;
        }
        let known = match self {
            Self::Confirming(page) if page.target().computer == computer => {
                Some(page.target().name.clone())
            }
            _ => None,
        };
        if let Some(name) = name.or(known) {
            *self = Self::Confirming(Confirming::begin(Target { computer, name }, turn));
        }
    }

    pub fn compared(&mut self, code: &str, same: bool, turn: &mut Turn) {
        if let Self::Confirming(confirming) = self {
            confirming.says(code, same, turn);
        }
    }

    pub fn stop(&mut self, turn: &mut Turn) {
        if let Self::Confirming(confirming) = self {
            confirming.stop(turn);
        }
    }

    /// The person wants to know what has become of a pairing without an answer. From another page than its own, the computer has to be
    /// among those that aren't finished.
    pub fn look_again(&mut self, computer: &ComputerKey, name: Option<String>, turn: &mut Turn) {
        match self {
            Self::Confirming(page) if page.target().computer == *computer => page.looks(turn),
            _ if self.is_free() => {
                if let Some(name) = name {
                    let computer = computer.clone();
                    let target = Target { computer, name };
                    *self = Self::Confirming(Confirming::look_again(target, turn));
                }
            }
            _ => {}
        }
    }

    pub fn confirming_goes_on(&mut self, number: PairingId, progress: ConfirmProgress) {
        if let Self::Confirming(confirming) = self {
            confirming.goes_on(number, progress);
        }
    }

    pub fn confirming_ended(
        &mut self,
        number: PairingId,
        result: ConfirmResult,
        world: &mut World,
    ) {
        if let Self::Confirming(confirming) = self {
            let then = confirming.result(number, result);
            self.follows(then, world);
        }
    }

    pub fn looked_again(&mut self, number: PairingId, looked: Looked, world: &mut World) {
        if let Self::Confirming(confirming) = self {
            let then = confirming.looked(number, looked);
            self.follows(then, world);
        }
    }

    fn follows(&mut self, then: Then, world: &mut World) {
        if let Then::Paired(pairing, target) = then {
            *self = Self::connected(pairing, Some(target.name), false, world);
        }
    }

    /// The person has scanned or pasted a text. Only one pairing at a time, so while one runs it's ignored.
    pub fn scanned(&mut self, text: Secret, turn: &mut Turn) {
        if !self.is_free() {
            return;
        }
        let look = turn.look_number();
        turn.act(Action::LookAt(look, text.clone()));
        *self = Self::Looking {
            look,
            code: text,
            until: turn.after(LOOKING),
        };
    }

    /// The phone has looked at the code. Nothing was dialled yet.
    pub fn read(&mut self, number: LookId, read: CodeRead, world: &mut World) {
        let text = match self {
            Self::Looking { look, code, .. } if *look == number => code.clone(),
            _ => return,
        };
        *self = match read {
            CodeRead::NotAPairingCode => Self::ended(None, PairingEnd::NotAPairingCode),
            CodeRead::NewerVersion => Self::ended(None, PairingEnd::NewerVersion),
            CodeRead::Expired => Self::ended(None, world.expired_before_words()),
            CodeRead::Code { used: true, .. } => Self::ended(None, PairingEnd::AlreadyUsed),
            CodeRead::Code { digest, paired, .. } => {
                let code = Code {
                    text,
                    digest,
                    proves_again: paired == PairedAlready::SameComputer,
                };
                match paired {
                    PairedAlready::SameName(name) => Self::Ended {
                        name: Some(name),
                        why: PairingEnd::SameName,
                        code: Some(code),
                        saves: None,
                    },
                    PairedAlready::No | PairedAlready::SameComputer => {
                        Self::await_list(code, &world.turn)
                    }
                }
            }
        };
    }

    fn await_list(code: Code, turn: &Turn) -> Self {
        Self::AwaitingList {
            code,
            until: turn.after(FIRST_LIST),
        }
    }

    /// The person knows that it's another computer.
    pub fn pair_it_too(&mut self, turn: &Turn) {
        if let Self::Ended { code, .. } = self
            && let Some(code) = code.take()
        {
            *self = Self::await_list(code, turn);
        }
    }

    /// The library goes on. A step back can't happen and is ignored.
    pub fn goes_on(&mut self, number: PairingId, progress: Progress, turn: &mut Turn) {
        let Self::Running(running) = self else {
            return;
        };
        if running.pairing != number {
            return;
        }
        let (step, limit) = match progress {
            Progress::Connecting { name } => {
                if let Step::Connecting = running.step {
                    running.name = Some(name);
                }
                return;
            }
            Progress::GettingReady => (Step::GettingReady, Some(GETTING_READY)),
            Progress::Words(words) => (Step::Words(words), Some(WORDS)),
            Progress::Granted => (Step::Question, None),
        };
        if step.place() <= running.step.place() {
            return;
        }
        running.is_used(turn);
        if let Step::Question = step {
            // The library asks only for a computer that isn't saved. So the phone was wrong if it thought otherwise.
            running.proves_again = false;
        }
        running.step = step;
        running.until = limit.map(|limit| turn.after(limit));
    }

    /// The person says whether their computer accepted the words. It counts only on the page that asks for it.
    pub fn accepted(&mut self, yes: bool, turn: &mut Turn) {
        let Self::Running(running) = self else {
            return;
        };
        if !matches!(running.step, Step::Question) {
            return;
        }
        turn.act(Action::AnswerPairing(running.pairing, yes));
        if yes {
            running.step = Step::Saving;
            running.until = Some(turn.after(SAVING));
        } else {
            *self = Self::ended(running.name.take(), PairingEnd::NotConfirmed);
        }
    }

    /// The library has ended.
    pub fn result(&mut self, number: PairingId, result: PairingResult, world: &mut World) {
        if let Self::Ended { name, saves, .. } = self
            && *saves == Some(number)
        {
            if matches!(result, PairingResult::Paired) {
                world.has_computers = true;
                // Not the way over `AwaitingSession`: a scanner may be open by now, and its code must not be refused.
                *self = Self::Paired {
                    pairing: number,
                    name: name.take().unwrap_or_default(),
                    proof: Proof::NotKnownYet,
                };
            }
            return;
        }
        let Self::Running(running) = self else {
            return;
        };
        if running.pairing != number {
            return;
        }
        let had_words = running.step.place() >= 2;
        let was_accepted = matches!(running.step, Step::Saving);
        if had_words || matches!(result, PairingResult::Declined | PairingResult::Proved) {
            running.is_used(&mut world.turn);
        }
        let name = running.name.take();
        let why = match result {
            PairingResult::Paired if was_accepted => {
                *self = Self::connected(number, name, false, world);
                return;
            }
            PairingResult::Proved => {
                world.turn.act(Action::ConnectAnew(number));
                *self = Self::connected(number, name, true, world);
                return;
            }
            // Without the person's yes this can't be, so nothing here may call it a success.
            PairingResult::Paired => PairingEnd::DidntFinish,
            PairingResult::NotConfirmed => PairingEnd::NotConfirmed,
            PairingResult::NotInAccount => PairingEnd::NotInAccount,
            PairingResult::NotReady => PairingEnd::NotReady,
            PairingResult::Declined => PairingEnd::Declined,
            PairingResult::Expired if had_words => PairingEnd::ExpiredAfterWords,
            PairingResult::Expired => world.expired_before_words(),
            PairingResult::NoAnswer | PairingResult::Failed => PairingEnd::DidntFinish,
            PairingResult::ComputerOffline => PairingEnd::ComputerOffline,
            // With internet the relay was there, too, and it doesn't need the local network. So Android's "no" is the reason only
            // without internet.
            PairingResult::NoNetworkPath {
                local_network_allowed: false,
                account_reached: false,
            } => PairingEnd::LocalNetworkNotAllowed,
            PairingResult::NoNetworkPath { .. } => PairingEnd::NoNetworkPath,
            PairingResult::NotAPairingCode => PairingEnd::NotAPairingCode,
            PairingResult::NewerVersion => PairingEnd::NewerVersion,
        };
        *self = Self::ended(name, why);
    }

    fn connected(
        pairing: PairingId,
        name: Option<String>,
        proves_again: bool,
        world: &mut World,
    ) -> Self {
        world.has_computers = true;
        Self::AwaitingSession {
            pairing,
            // The library says the name before anything else.
            name: name.unwrap_or_default(),
            proves_again,
            until: world.turn.after(FIRST_SESSION),
        }
    }

    /// The computer has said what it thinks of the proof.
    pub fn proof_read(&mut self, number: PairingId, read: Proof) {
        match self {
            Self::AwaitingSession { pairing, name, .. } if *pairing == number => {
                *self = Self::Paired {
                    pairing: number,
                    name: std::mem::take(name),
                    proof: read,
                };
            }
            Self::Paired { pairing, proof, .. } if *pairing == number => *proof = read,
            _ => {}
        }
    }

    /// The person closes the page.
    pub fn close(&mut self, turn: &mut Turn) {
        if let Self::Running(running) = self {
            match running.step {
                // The yes was given and can't be taken back. This ends in a moment.
                Step::Saving => return,
                Step::Question => turn.act(Action::AnswerPairing(running.pairing, false)),
                _ => turn.act(Action::CancelPairing(running.pairing)),
            }
        }
        if let Self::Confirming(confirming) = self {
            confirming.is_left(turn);
        }
        *self = Self::None;
    }

    /// The connections are closed now, and nothing more could come of the pairing.
    pub fn took_too_long(&mut self, turn: &mut Turn) {
        let name = match self {
            Self::Looking { .. } | Self::AwaitingList { .. } => None,
            // Only a file has to be written for it.
            Self::Running(running) if matches!(running.step, Step::Saving) => return,
            Self::Running(running) => {
                turn.act(Action::CancelPairing(running.pairing));
                running.name.take()
            }
            Self::Confirming(confirming) => return confirming.took_too_long(turn),
            // The computer is saved, or nothing runs.
            Self::None
            | Self::AwaitingSession { .. }
            | Self::Paired { .. }
            | Self::Ended { .. } => {
                return;
            }
        };
        *self = Self::ended(name, PairingEnd::TookTooLong);
    }

    /// Ends whatever runs, because the phone doesn't belong to the account any more.
    pub fn drop_all(&mut self, turn: &mut Turn) {
        if let Self::Running(running) = self {
            turn.act(Action::CancelPairing(running.pairing));
        }
        if let Self::Confirming(confirming) = self {
            confirming.is_left(turn);
        }
        *self = Self::None;
    }

    /// Does what is due. Says whether anything has changed.
    pub fn settle(&mut self, world: &mut World) -> bool {
        match self {
            Self::None | Self::Paired { .. } | Self::Ended { .. } => false,
            Self::Confirming(confirming) => confirming.settle(world),
            Self::Looking { until, .. } => {
                let is_over = world.turn.is_overdue(*until);
                if is_over {
                    *self = Self::ended(None, PairingEnd::DidntFinish);
                }
                is_over
            }
            Self::AwaitingList { code, until } => {
                if world.list_there {
                    let pairing = world.turn.pairing_number();
                    world.turn.act(Action::Pair {
                        pairing,
                        code: code.text.clone(),
                    });
                    *self = Self::Running(Running {
                        pairing,
                        digest: Some(code.digest),
                        used: None,
                        name: None,
                        proves_again: code.proves_again,
                        step: Step::Connecting,
                        until: Some(world.turn.after(CONNECTING)),
                    });
                    return true;
                }
                let is_over = world.turn.is_overdue(*until);
                if is_over {
                    *self = Self::ended(None, PairingEnd::NotReady);
                }
                is_over
            }
            Self::Running(running) => {
                let is_over = running.until.is_some_and(|at| world.turn.is_overdue(at));
                if is_over {
                    world.turn.act(Action::CancelPairing(running.pairing));
                    *self = Self::Ended {
                        name: running.name.take(),
                        why: PairingEnd::DidntFinish,
                        code: None,
                        saves: matches!(running.step, Step::Saving).then_some(running.pairing),
                    };
                }
                is_over
            }
            Self::AwaitingSession {
                pairing,
                name,
                until,
                ..
            } => {
                let is_over = world.turn.is_overdue(*until);
                if is_over {
                    *self = Self::Paired {
                        pairing: *pairing,
                        name: std::mem::take(name),
                        proof: Proof::NotKnownYet,
                    };
                }
                is_over
            }
        }
    }
}

impl Running {
    /// From "getting ready" on a computer has seen the code, and takes it only once.
    fn is_used(&mut self, turn: &mut Turn) {
        if let Some(digest) = self.digest.take() {
            turn.act(Action::NoteUsed(digest));
            self.used = Some(Ending::after(UNFINISHED, turn.now));
        }
    }
}

impl World {
    fn expired_before_words(&self) -> PairingEnd {
        PairingEnd::ExpiredBeforeWords {
            clock: match self.clock_ahead {
                None => PhoneClock::NotKnown,
                Some(ahead) if ahead.unsigned_abs() > CLOCK_IS_WRONG.unsigned_abs() => {
                    PhoneClock::Wrong
                }
                Some(_) => PhoneClock::Right,
            },
        }
    }
}
