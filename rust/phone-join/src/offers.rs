//! The offer of a computer to pair this phone with others, too. Its own person has ticked them there, and here one yes counts for all
//! that stand on the sheet.
//!
//! - **The yes counts only while the sheet shows, and only with exactly the computers that stand on it.**
//! - One sheet at a time. A second offer waits behind it, and each one waits behind the page of a pairing.
//! - An offer that nobody has answered is over after two minutes, and when the app leaves the front.
//! - **A match whose answer is missing isn't "not paired".** It has a state of its own, and the person can ask that computer again.

use phone_merge::ComputerKey;

use crate::events::{Action, Millis, Offer, OfferId, OfferState, WhyNotPaired};
use crate::limits::{OFFER, OFFER_RUNS};
use crate::page::{OfferRow, OfferSheet, OfferStep, explained};
use crate::turn::Turn;

/// All offers that aren't over, in the order in which they came. Only the first one can have a sheet.
#[derive(Debug, Default)]
pub(crate) struct Offers(Vec<One>);

#[derive(Debug)]
struct One {
    id: OfferId,
    offer: Offer,
    step: Step,
}

#[derive(Debug)]
enum Step {
    /// Nobody has said anything yet.
    Asks {
        until: Millis,
    },
    /// The person has said yes, and the library pairs. The states are in the order of the computers.
    Runs {
        states: Vec<OfferState>,
        until: Millis,
    },
    Over(Vec<OfferState>),
    /// It ended before the person had said anything, while they saw it.
    Ended,
    /// None of the offered computers can be paired, so the computer has got an empty answer. The sheet stays for the warning about a key
    /// that the account's list doesn't have.
    NothingToPair,
}

/// Whether a sheet can show now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stage {
    pub front: bool,
    /// The page of a pairing is open, by a code or by comparing.
    pub pairing_is_open: bool,
}

impl Stage {
    fn shows(self) -> bool {
        self.front && !self.pairing_is_open
    }
}

impl Offers {
    /// A computer offers others.
    pub fn came(&mut self, id: OfferId, offer: Offer, stage: Stage, turn: &mut Turn) {
        if self.0.iter().any(|one| one.id == id) {
            return;
        }
        if !stage.front {
            return turn.act(Action::DropOffer(id));
        }
        let step = if offer.computers.is_empty() {
            turn.act(Action::AnswerOffer(id, Vec::new()));
            if offer.left_out.is_empty() {
                // The phone has them all already.
                return;
            }
            Step::NothingToPair
        } else {
            Step::Asks {
                until: turn.after(OFFER),
            }
        };
        self.0.push(One { id, offer, step });
    }

    /// The sheet, if there is one now.
    pub fn sheet(&self, stage: Stage, language: Option<crate::Language>) -> Option<OfferSheet> {
        let one = self.shown(stage)?;
        let row = |(at, (computer, name)): (usize, &(ComputerKey, String))| {
            let state = match &one.step {
                Step::Runs { states, .. } | Step::Over(states) => states[at].clone(),
                _ => OfferState::Waiting,
            };
            let reasons = match &state {
                OfferState::NotPaired(WhyNotPaired::Failed(reasons)) => reasons.as_ref(),
                _ => None,
            };
            OfferRow {
                trouble: reasons.and_then(|its| explained(its, computer, name, language)),
                computer: computer.clone(),
                name: name.clone(),
                state,
            }
        };
        Some(OfferSheet {
            id: one.id,
            from: one.offer.from.clone(),
            step: match &one.step {
                Step::Asks { .. } => OfferStep::Asks,
                Step::Runs { .. } => OfferStep::Pairs,
                Step::Over(states) => {
                    let is_paired = |state: &&OfferState| **state == OfferState::Paired;
                    let paired = states.iter().filter(is_paired).count();
                    OfferStep::Over { paired }
                }
                Step::Ended => OfferStep::Ended,
                Step::NothingToPair => OfferStep::NothingToPair,
            },
            computers: (one.offer.computers.iter().enumerate()).map(row).collect(),
            left_out: one.offer.left_out.clone(),
        })
    }

    fn shown(&self, stage: Stage) -> Option<&One> {
        self.0.first().filter(|_| stage.shows())
    }

    fn is_shown(&self, id: OfferId, stage: Stage) -> bool {
        self.shown(stage).is_some_and(|one| one.id == id)
    }

    /// Whether the library pairs with several computers now. Nothing else may be paired meanwhile.
    pub fn is_running(&self) -> bool {
        let runs = |one: &One| matches!(one.step, Step::Runs { .. });
        self.0.first().is_some_and(runs)
    }

    /// The person wants to pair with these computers, which stood on the sheet.
    pub fn accepted(
        &mut self,
        id: OfferId,
        computers: &[ComputerKey],
        stage: Stage,
        turn: &mut Turn,
    ) {
        if !self.is_shown(id, stage) {
            return;
        }
        let one = &mut self.0[0];
        let offered = one.offer.computers.iter().map(|(computer, _)| computer);
        if !matches!(one.step, Step::Asks { .. }) || !offered.eq(computers) {
            return;
        }
        turn.act(Action::AnswerOffer(id, computers.to_vec()));
        one.step = Step::Runs {
            states: vec![OfferState::Waiting; computers.len()],
            until: turn.after(OFFER_RUNS),
        };
    }

    /// "Not now", "Done", or the sheet was closed. One that runs stays until it's over.
    pub fn closed(&mut self, id: OfferId, stage: Stage, turn: &mut Turn) {
        if !self.is_shown(id, stage) || self.is_running() {
            return;
        }
        if let Step::Asks { .. } = self.0.remove(0).step {
            turn.act(Action::AnswerOffer(id, Vec::new()));
        }
    }

    /// The library goes on with one that has the person's yes.
    pub fn goes_on(&mut self, id: OfferId, news: &[(ComputerKey, OfferState)]) {
        if let Some(one) = self.0.iter_mut().find(|one| one.id == id)
            && let Step::Runs { states, .. } = &mut one.step
        {
            take_in(states, &one.offer, news);
        }
    }

    /// The library has ended.
    pub fn ended(&mut self, id: OfferId, news: &[(ComputerKey, OfferState)], stage: Stage) {
        let is_shown = self.is_shown(id, stage);
        let Some(at) = self.0.iter().position(|one| one.id == id) else {
            return;
        };
        let one = &mut self.0[at];
        match &mut one.step {
            Step::Asks { .. } if is_shown => one.step = Step::Ended,
            Step::Asks { .. } => {
                self.0.remove(at);
            }
            Step::Runs { states, .. } => {
                take_in(states, &one.offer, news);
                one.step = Step::Over(finished(states));
            }
            Step::Over(_) | Step::Ended | Step::NothingToPair => {}
        }
    }

    /// Gives up every offer that nobody has answered, without an answer: the computer may offer it once more.
    pub fn drop_the_open(&mut self, turn: &mut Turn) {
        self.0.retain(|one| {
            let is_open = matches!(one.step, Step::Asks { .. });
            if is_open {
                turn.act(Action::DropOffer(one.id));
            }
            !is_open
        });
    }

    /// The connections are closed now, so nothing more comes of what runs. The library says how far it was.
    pub fn took_too_long(&self, turn: &mut Turn) {
        for one in &self.0 {
            if let Step::Runs { .. } = one.step {
                turn.act(Action::DropOffer(one.id));
            }
        }
    }

    /// The phone doesn't belong to the account any more.
    pub fn drop_all(&mut self, turn: &mut Turn) {
        for one in std::mem::take(&mut self.0) {
            if let Step::Asks { .. } | Step::Runs { .. } = one.step {
                turn.act(Action::DropOffer(one.id));
            }
        }
    }

    /// Does what is due. Says whether anything has changed.
    pub fn settle(&mut self, stage: Stage, turn: &mut Turn) -> bool {
        let shown = self.shown(stage).map(|one| one.id);
        let mut has_changed = false;
        self.0.retain_mut(|one| match &one.step {
            Step::Asks { until } if turn.is_overdue(*until) => {
                turn.act(Action::DropOffer(one.id));
                has_changed = true;
                one.step = Step::Ended;
                shown == Some(one.id)
            }
            Step::Runs { states, until } if turn.is_overdue(*until) => {
                turn.act(Action::DropOffer(one.id));
                has_changed = true;
                one.step = Step::Over(finished(states));
                true
            }
            _ => true,
        });
        has_changed
    }
}

/// What the library says about the computers, each in its place.
fn take_in(states: &mut [OfferState], offer: &Offer, news: &[(ComputerKey, OfferState)]) {
    for (state, (computer, _)) in states.iter_mut().zip(&offer.computers) {
        if let Some((_, new)) = news.iter().find(|(key, _)| key == computer) {
            state.clone_from(new);
        }
    }
}

/// Nothing goes on any more. Of a computer that was still being paired nobody here knows how far it was, so it isn't called unpaired.
fn finished(states: &[OfferState]) -> Vec<OfferState> {
    let end = |state: &OfferState| match state {
        OfferState::Waiting | OfferState::Pairing => OfferState::NoAnswer,
        state => state.clone(),
    };
    states.iter().map(end).collect()
}
