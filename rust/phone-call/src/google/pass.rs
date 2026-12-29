//! The pass: the computer's permission to be connected with Google, for about a minute.
//!
//! The question that has begun the call brings a new one each time it's asked again, and no second call. A new pass changes nothing
//! about the connection that stands. The newest address is kept for the next connection, and **each address is used once.**

use crate::errand::Errand;
use crate::events::{Address, Answer, AskId, ComputerId, How, Millis, Outcome, Request};
use crate::limits::{PASS, PASS_AGAIN};
use crate::page::{Failure, Why};
use crate::turn::Turn;
use crate::wire::{self, Refusal};

#[derive(Debug)]
pub(super) struct Pass {
    /// The same to the last byte each time.
    request: Request,
    errand: Errand,
    /// When it ends, by the computer's time of day.
    expires_at: Millis,
    /// When its request left, and when its answer came.
    sent: Millis,
    answered: Millis,
    /// How far the computer's clock is ahead of the phone's steady one.
    ahead: Option<Millis>,
    /// Where the next connection can go. `None` when the newest one is used up.
    address: Option<Address>,
    used: Vec<Address>,
}

impl Pass {
    pub fn new(request: Request, first: wire::Pass, sent: Millis, turn: &Turn) -> Self {
        Self {
            request,
            errand: Errand::default(),
            expires_at: first.expires_at,
            sent,
            answered: turn.now.steady,
            ahead: None,
            address: first.address,
            used: Vec::new(),
        }
    }

    pub fn clock(&mut self, ahead: Millis) {
        self.ahead = Some(ahead);
    }

    /// The end of the newest pass on the phone's steady clock. The phone's own time of day isn't asked: it can be wrong.
    pub fn until(&self) -> Millis {
        match self.ahead {
            Some(ahead) => self.expires_at.saturating_sub(ahead),
            None => self.sent.saturating_add(PASS),
        }
    }

    pub fn holds(&self, turn: &Turn) -> bool {
        turn.now.steady < self.until()
    }

    pub fn is_over(&self, turn: &mut Turn) -> bool {
        turn.is_overdue(self.until())
    }

    /// Asks for the next one: when it's time, or at once when a connection waits for an address.
    pub fn go_on(&mut self, computer: ComputerId, is_here: bool, is_needed: bool, turn: &mut Turn) {
        if !self.holds(turn) || !self.errand.is_due(turn) {
            return;
        }
        let half = self.until().saturating_sub(self.answered) / 2;
        let next = self.answered.saturating_add(half.max(PASS_AGAIN));
        let is_time = (is_needed && self.address.is_none()) || turn.has_come(next);
        if is_time && is_here {
            let request = self.request.clone();
            self.errand
                .send(computer, request, How::Question, PASS_AGAIN, turn);
        }
    }

    pub fn is_lost(&mut self, turn: &mut Turn) -> Option<AskId> {
        self.errand.is_lost(turn)
    }

    pub fn try_again(&mut self) {
        self.errand.needs_no_pause();
    }

    pub fn give_up(&mut self) -> Option<AskId> {
        self.errand.give_up()
    }

    /// Takes the end of a request. `None` if it isn't one of these. Otherwise, why the call is over if it is.
    pub fn ended(
        &mut self,
        ask: AskId,
        outcome: &Outcome,
        model: &str,
        interaction: &str,
        turn: &Turn,
    ) -> Option<Option<Failure>> {
        let sent = self.errand.ended(ask)?;
        self.errand.rests_until(sent.saturating_add(PASS_AGAIN));
        match outcome {
            Outcome::Ran(Answer::Body(bytes)) => {
                let pass = wire::read_pass(bytes, model);
                // One for another call of Google's would connect the person with it.
                if let Some(pass) = pass.filter(|pass| pass.interaction == interaction) {
                    self.expires_at = pass.expires_at;
                    self.sent = sent;
                    self.answered = turn.now.steady;
                    self.address = pass.address.filter(|it| !self.used.contains(it));
                    if self.address.is_some() {
                        self.errand.needs_no_pause();
                    }
                }
            }
            Outcome::Ran(Answer::Refused { code, detail }) => {
                let refusal = Refusal::read(code.clone(), detail.as_deref());
                // Each request is the same as the first one, so a used up id only says that the call is over at the computer.
                let is_over = matches!(&**code, "admission_lapsed" | "call_id_reuse");
                let why = (refusal.why_ended()).or(is_over.then_some(Why::PermissionOver));
                // Any other refusal leaves the pass that there is, and the next try may work.
                return Some(why.map(|why| Failure {
                    why,
                    causes: refusal.causes,
                }));
            }
            Outcome::DidNotRun | Outcome::Unknown | Outcome::LeftOut => {}
        }
        Some(None)
    }

    pub fn has_address(&self) -> bool {
        self.address.is_some()
    }

    /// The address for one connection. Nobody gets it again.
    pub fn take_address(&mut self) -> Option<Address> {
        let address = self.address.take()?;
        self.used.push(address.clone());
        Some(address)
    }
}
