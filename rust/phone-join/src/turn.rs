//! What every rule needs while one event is handled: the time, new numbers, and the list of actions.

use crate::events::{Action, Ask, AskId, JoinId, LookId, Millis, Now, PairingId, RequestId};
use crate::limits::REQUEST;
use crate::secret::Secret;
use crate::service::{Purpose, Request, Route};

/// One call of the machine.
#[derive(Debug)]
pub(crate) struct Turn {
    pub now: Now,
    pub wake: Option<Millis>,
    pub actions: Vec<Action>,
    /// Nothing else has happened, so nothing is known to wait in the caller's queue.
    pub is_tick: bool,
    /// What a sign-in that is begun is for.
    pub purpose: Purpose,
    pub language: Option<crate::Language>,
    last_number: u64,
}

/// A request that the account service hasn't answered yet.
#[derive(Debug)]
pub(crate) struct Open {
    pub number: RequestId,
    pub route: Route,
    pub until: Millis,
}

impl Turn {
    pub fn new(now: Now, purpose: Purpose) -> Self {
        Self {
            now,
            wake: None,
            actions: Vec::new(),
            is_tick: false,
            purpose,
            language: None,
            last_number: 0,
        }
    }

    /// Whether this moment has come. If it hasn't, the machine wants to be woken then.
    ///
    /// Every rule with a wait asks here. So nothing can wait without a moment at which it ends.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// Whether something that is waited for hasn't come in time.
    ///
    /// Android can stop the app for a minute, and then the answer and the return of the person are in the queue
    /// together. So only a [`Tick`](crate::Event::Tick), which comes last, ends the wait for an answer. Otherwise a code
    /// that was accepted long ago would count as lost.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            // It's over, and the next tick says so.
            self.wake = Some(self.wake.map_or(until, |wake| wake.min(until)));
        }
        self.is_tick
    }

    /// The moment after this span.
    pub fn after(&self, span: Millis) -> Millis {
        self.now.steady.saturating_add(span)
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }

    pub fn send(&mut self, route: Route, body: Secret) -> Open {
        let number = RequestId(self.number());
        self.act(Action::Send(Request {
            number,
            route,
            body,
        }));
        Open {
            number,
            route,
            until: self.after(REQUEST),
        }
    }

    pub fn ask(&mut self, ask: Ask) -> AskId {
        let number = AskId(self.number());
        self.act(Action::Ask(number, ask));
        number
    }

    pub fn join_number(&mut self) -> JoinId {
        JoinId(self.number())
    }

    pub fn look_number(&mut self) -> LookId {
        LookId(self.number())
    }

    pub fn pairing_number(&mut self) -> PairingId {
        PairingId(self.number())
    }

    /// A number that was never used before. Requests, questions, calls and pairings all count together, so
    /// two of them never have the same number, and a mix-up shows.
    fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }
}

/// The moment at which something isn't valid any more, on both clocks.
///
/// While the app runs, the steady clock decides, because the time of day can jump. But a restart of the phone sets the
/// steady clock back to nothing, so what is kept carries the time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ending {
    pub steady: Millis,
    pub real: Millis,
    /// The whole life that it had at first.
    pub given: Millis,
}

impl Ending {
    pub fn after(span: Millis, now: Now) -> Self {
        Self {
            steady: now.steady.saturating_add(span),
            real: now.real.saturating_add(span),
            given: span,
        }
    }

    /// The same moment after a start, or `None` if it's over.
    ///
    /// Somebody may have set the clock back meanwhile. So what is left is never more than there was at first.
    pub fn restored(real: Millis, given: Millis, now: Now) -> Option<Self> {
        let left = real.saturating_sub(now.real).min(given);
        (left > 0).then(|| Self {
            steady: now.steady.saturating_add(left),
            real: now.real.saturating_add(left),
            given,
        })
    }
}
