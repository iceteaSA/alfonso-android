//! Pairing with a computer by comparing a code on another one, which is paired with it already. The library does the protocol, and
//! these are the rules around it.
//!
//! **Only the person's word that both screens show the same code leads to a yes,** and it counts only for the code that stands on the
//! page. It's the one that this phone has computed itself. Leaving the page is a no.
//!
//! **After that word the computer may have added this phone although its answer is missing.** So from then on nothing here says that
//! nothing was paired, unless the computer has said so itself. The library keeps a receipt for a day, and the person can check again.

use phone_causes::Reasons;
use phone_merge::ComputerKey;

use crate::events::{Action, ConfirmProgress, ConfirmResult, Looked, Millis, PairingId};
use crate::limits::{COMPARING, LOOKING_AGAIN};
use crate::machine::World;
use crate::page::{ConfirmEnd, ConfirmPhase, Page, explained};
use crate::turn::Turn;

/// The computer that the person wants, by the account's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Target {
    pub computer: ComputerKey,
    pub name: String,
}

#[derive(Debug)]
pub(crate) enum Confirming {
    /// The library is at it.
    Running {
        pairing: PairingId,
        target: Target,
        step: Step,
        /// The library itself gives up after two minutes.
        until: Millis,
    },
    /// It's over, or the person has left it.
    Ended {
        target: Target,
        /// The computer on which the code was to be confirmed, once its name was known.
        confirmer: Option<String>,
        why: ConfirmEnd,
        /// What the library knows about a [`ConfirmEnd::Failed`].
        reasons: Option<Reasons>,
        /// The library's own end is still on its way. After the person's word it can still be a yes.
        still: Option<PairingId>,
        /// The computer is being asked what has become of it.
        looking: Option<(PairingId, Millis)>,
    },
}

#[derive(Debug)]
pub(crate) enum Step {
    Connecting,
    GettingReady,
    Compare { code: String, confirmer: String },
    Waiting { confirmer: String },
}

impl Step {
    /// The person has said that the codes are the same.
    fn has_match(&self) -> bool {
        matches!(self, Self::Waiting { .. })
    }

    fn confirmer(self) -> Option<String> {
        match self {
            Self::Connecting | Self::GettingReady => None,
            Self::Compare { confirmer, .. } | Self::Waiting { confirmer } => Some(confirmer),
        }
    }
}

/// What comes of something that the library has said.
pub(crate) enum Then {
    /// Nothing but what stands here now.
    Stays,
    /// The computer is saved.
    Paired(PairingId, Target),
}

impl Confirming {
    pub fn begin(target: Target, turn: &mut Turn) -> Self {
        let pairing = turn.pairing_number();
        turn.act(Action::Confirm {
            pairing,
            computer: target.computer.clone(),
        });
        Self::Running {
            pairing,
            target,
            step: Step::Connecting,
            until: turn.after(COMPARING),
        }
    }

    /// Asks a computer whose answer is missing. Its page is there while it does.
    pub fn look_again(target: Target, turn: &mut Turn) -> Self {
        let mut page = Self::Ended {
            target,
            confirmer: None,
            why: ConfirmEnd::NoAnswer,
            reasons: None,
            still: None,
            looking: None,
        };
        page.looks(turn);
        page
    }

    /// The same from the page of its end. Only an end without an answer can be checked.
    pub fn looks(&mut self, turn: &mut Turn) {
        if let Self::Ended {
            target,
            why: ConfirmEnd::NoAnswer | ConfirmEnd::Stopped,
            looking: looking @ None,
            ..
        } = self
        {
            let pairing = turn.pairing_number();
            turn.act(Action::LookAgain(pairing, target.computer.clone()));
            *looking = Some((pairing, turn.after(LOOKING_AGAIN)));
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running { .. })
    }

    /// The computer whose page this is.
    pub fn target(&self) -> &Target {
        match self {
            Self::Running { target, .. } | Self::Ended { target, .. } => target,
        }
    }

    pub fn page(&self, language: Option<crate::Language>) -> Page {
        match self {
            Self::Running { target, step, .. } => Page::Confirming {
                computer: target.computer.clone(),
                name: target.name.clone(),
                phase: match step {
                    Step::Connecting => ConfirmPhase::Connecting,
                    Step::GettingReady => ConfirmPhase::GettingReady,
                    Step::Compare { code, confirmer } => ConfirmPhase::Compare {
                        code: code.clone(),
                        confirmer: confirmer.clone(),
                    },
                    Step::Waiting { confirmer } => ConfirmPhase::Waiting {
                        confirmer: confirmer.clone(),
                    },
                },
            },
            Self::Ended {
                target,
                confirmer,
                why,
                reasons,
                looking,
                ..
            } => Page::ConfirmingEnded {
                computer: target.computer.clone(),
                name: target.name.clone(),
                confirmer: confirmer.clone(),
                why: *why,
                again: why.again(),
                is_checking: looking.is_some(),
                trouble: (reasons.as_ref())
                    .and_then(|its| explained(its, &target.computer, &target.name, language))
                    .map(Box::new),
            },
        }
    }

    /// The library goes on. A step back can't happen and is ignored.
    pub fn goes_on(&mut self, number: PairingId, progress: ConfirmProgress) {
        let Self::Running { pairing, step, .. } = self else {
            return;
        };
        if *pairing != number {
            return;
        }
        match (progress, &step) {
            (ConfirmProgress::GettingReady, Step::Connecting) => *step = Step::GettingReady,
            (
                ConfirmProgress::Compare { code, confirmer },
                Step::Connecting | Step::GettingReady,
            ) => *step = Step::Compare { code, confirmer },
            _ => {}
        }
    }

    /// The person says whether both screens show this code.
    pub fn says(&mut self, code: &str, yes: bool, turn: &mut Turn) {
        let Self::Running { pairing, step, .. } = self else {
            return;
        };
        let Step::Compare {
            code: shown,
            confirmer,
        } = step
        else {
            return;
        };
        // A tap that was on its way when the page changed is about another code.
        if shown != code {
            return;
        }
        turn.act(Action::AnswerPairing(*pairing, yes));
        if yes {
            let confirmer = std::mem::take(confirmer);
            *step = Step::Waiting { confirmer };
        } else {
            self.ends(ConfirmEnd::DidntMatch);
        }
    }

    fn ends(&mut self, end: ConfirmEnd) {
        if let Self::Running {
            pairing,
            target,
            step,
            ..
        } = self
        {
            let step = std::mem::replace(step, Step::Connecting);
            *self = Self::Ended {
                target: target.clone(),
                still: step.has_match().then_some(*pairing),
                confirmer: step.confirmer(),
                why: end,
                reasons: None,
                looking: None,
            };
        }
    }

    /// Gives it up in the library.
    pub fn is_left(&self, turn: &mut Turn) {
        if let Self::Running { pairing, step, .. } = self {
            turn.act(match step {
                // The other computer hears at once that it was a no.
                Step::Compare { .. } => Action::AnswerPairing(*pairing, false),
                _ => Action::CancelPairing(*pairing),
            });
        }
    }

    /// "Cancel". The page stays and says what it means.
    pub fn stop(&mut self, turn: &mut Turn) {
        if let Self::Running { step, .. } = self {
            let end = if step.has_match() {
                ConfirmEnd::Stopped
            } else {
                ConfirmEnd::Cancelled
            };
            self.is_left(turn);
            self.ends(end);
        }
    }

    /// The library has ended.
    pub fn result(&mut self, number: PairingId, result: ConfirmResult) -> Then {
        match self {
            Self::Running { pairing, step, .. } if *pairing == number => {
                let has_match = step.has_match();
                let is_connecting = matches!(step, Step::Connecting);
                let mut known = None;
                let end = match result {
                    ConfirmResult::Paired if has_match => {
                        return Then::Paired(number, self.target().clone());
                    }
                    // Without the person's word this can't be, so nothing here may call it a success.
                    ConfirmResult::Paired => ConfirmEnd::Failed,
                    // Only the computer itself can say after the person's word that it was a no.
                    ConfirmResult::NoAnswer => ConfirmEnd::NoAnswer,
                    // The library doesn't tell a computer that has declined from one that has refused. After the person's word nearly
                    // always somebody has declined on the other computer.
                    ConfirmResult::Refused if has_match => ConfirmEnd::NotAdded,
                    ConfirmResult::Refused => ConfirmEnd::Refused,
                    // The library dials until its time is over, so this is the only sign of a computer that never answers.
                    ConfirmResult::Expired | ConfirmResult::NoConnection if is_connecting => {
                        ConfirmEnd::NoConnection
                    }
                    ConfirmResult::Expired | ConfirmResult::Declined => ConfirmEnd::NotAdded,
                    ConfirmResult::NoConnection => ConfirmEnd::NoConnection,
                    ConfirmResult::PhonesNotAccepted => ConfirmEnd::PhonesNotAccepted,
                    ConfirmResult::NotSaved => ConfirmEnd::NotSaved,
                    ConfirmResult::Cancelled => ConfirmEnd::Cancelled,
                    ConfirmResult::Failed(why) => {
                        known = why;
                        ConfirmEnd::Failed
                    }
                };
                self.ends(end);
                if let Self::Ended { still, reasons, .. } = self {
                    (*still, *reasons) = (None, known);
                }
                Then::Stays
            }
            // The person has stopped waiting after their word, or it has taken too long. What the library says now is the truth.
            Self::Ended {
                still, why, target, ..
            } if *still == Some(number) => {
                *still = None;
                match result {
                    ConfirmResult::Paired => return Then::Paired(number, target.clone()),
                    ConfirmResult::NoAnswer => {}
                    ConfirmResult::Cancelled => *why = ConfirmEnd::Cancelled,
                    _ => *why = ConfirmEnd::NotAdded,
                }
                Then::Stays
            }
            _ => Then::Stays,
        }
    }

    /// The computer has said what has become of it, or it couldn't be asked.
    pub fn looked(&mut self, number: PairingId, looked: Looked) -> Then {
        let Self::Ended {
            target,
            why,
            looking,
            ..
        } = self
        else {
            return Then::Stays;
        };
        if looking.is_none_or(|(pairing, _)| pairing != number) {
            return Then::Stays;
        }
        *looking = None;
        match looked {
            Looked::Paired => return Then::Paired(number, target.clone()),
            Looked::NotAdded => *why = ConfirmEnd::NotAdded,
            Looked::NothingLeft => *why = ConfirmEnd::NothingLeft,
            Looked::NotKnown => {}
        }
        Then::Stays
    }

    /// The library has never ended, or the connections are closed now.
    pub fn took_too_long(&mut self, turn: &mut Turn) {
        if let Self::Running { step, .. } = self {
            let end = if step.has_match() {
                ConfirmEnd::NoAnswer
            } else {
                ConfirmEnd::Failed
            };
            self.is_left(turn);
            self.ends(end);
        }
    }

    /// Does what is due. Says whether anything has changed.
    pub fn settle(&mut self, world: &mut World) -> bool {
        match self {
            Self::Running { until, .. } => {
                let is_over = world.turn.is_overdue(*until);
                if is_over {
                    self.took_too_long(&mut world.turn);
                }
                is_over
            }
            Self::Ended {
                looking: looking @ Some(_),
                ..
            } => {
                let is_over = looking.is_some_and(|(_, until)| world.turn.is_overdue(until));
                if is_over {
                    *looking = None;
                }
                is_over
            }
            Self::Ended { .. } => false,
        }
    }
}
