//! Joining the account, and waiting until another device has approved this phone.
//!
//! The library does both. It makes one call at a time, and it keeps what has to outlive the app.

use crate::events::{Action, JoinFailure, JoinId, Millis, Pending};
use crate::limits::{
    CONTEXT_LIFE, JOIN_AGAIN, JOIN_TRIES, LEAST_WAIT, LIBRARY, SECOND, TOKEN_LIFE, UNFINISHED,
};
use crate::machine::{State, World};
use crate::page::{Page, Refusal, Stopping, Trouble};
use crate::pairing::Pairing;
use crate::record::Kept;
use crate::secret::Address;
use crate::service::{Pass, seconds};
use crate::signing::SignIn;
use crate::turn::{Ending, Turn};

/// The last call of the library that has no result yet.
#[derive(Debug)]
pub(crate) struct Call {
    pub number: JoinId,
    kind: CallKind,
    /// When nobody waits for it any more. `None` afterwards. Its result still counts then, because the phone may really
    /// have joined.
    until: Option<Millis>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum CallKind {
    Join,
    Ask,
    Withdraw,
}

/// What the library has said about a call.
#[derive(Debug)]
pub(crate) enum CallResult {
    Joined,
    Pending(Pending),
    Withdrawn,
    Not(JoinFailure),
}

impl World {
    fn call(&mut self, kind: CallKind, action: impl FnOnce(JoinId) -> Action) {
        let number = self.turn.join_number();
        self.turn.act(action(number));
        self.call = Some(Call {
            number,
            kind,
            until: Some(self.turn.after(LIBRARY)),
        });
    }

    /// Whether a call is waited for, and which kind of call has just been given up.
    fn look_at_call(&mut self) -> Waited {
        let Some(call) = &mut self.call else {
            return Waited::ForNothing;
        };
        match call.until {
            None => Waited::ForNothing,
            Some(until) if self.turn.is_overdue(until) => {
                call.until = None;
                Waited::TooLong(call.kind)
            }
            Some(_) => Waited::Still,
        }
    }
}

enum Waited {
    ForNothing,
    Still,
    TooLong(CallKind),
}

/// The sign-in is done, and the phone joins the account.
#[derive(Debug)]
pub(crate) struct Entering {
    /// It's only here, never in a record. When it's too old, it's dropped and wiped.
    pass: Pass,
    good_until: Millis,
    /// The sign-in is used up, so a start can only say that it wasn't finished.
    used: Ending,
    began: Millis,
    tries: usize,
    next: Next,
}

#[derive(Debug)]
enum Next {
    /// A call is under way.
    Result,
    Try(Millis),
    /// The service has named this moment for the next try.
    Service(Millis),
    /// The person decides.
    Person(Trouble),
}

impl Entering {
    /// `address` is the one from whose mail the person has typed the code.
    pub fn new(pass: Pass, address: Option<Address>, turn: &mut Turn) -> Self {
        turn.act(Action::KeepAddress {
            account_id: pass.account_id.clone(),
            address,
        });
        // The context is the shorter one. An account that wants it refuses the phone without it.
        let life = match pass.context {
            Some(_) => CONTEXT_LIFE,
            None => TOKEN_LIFE,
        };
        Self {
            pass,
            good_until: turn.after(life),
            used: Ending::after(UNFINISHED, turn.now),
            began: turn.now.steady,
            tries: 0,
            next: Next::Try(turn.now.steady),
        }
    }

    pub fn page(&self) -> Page {
        Page::Joining {
            trouble: match &self.next {
                Next::Person(why) => Some(why.clone()),
                _ => None,
            },
        }
    }

    pub fn kept(&self) -> Kept {
        Kept::SignInUsed { ends: self.used }
    }

    /// The person wants another try.
    pub fn try_again(&mut self, turn: &Turn) {
        if let Next::Person(_) = self.next {
            self.began = turn.now.steady;
            self.tries = 0;
            self.next = Next::Try(turn.now.steady);
        }
    }

    /// The person goes back. Not while a try is under way: it ends soon, and may have worked.
    pub fn close(self) -> State {
        match self.next {
            Next::Person(_) => SignIn::default().into(),
            _ => self.into(),
        }
    }

    fn failed(&mut self, now: Millis) {
        let at = JOIN_AGAIN
            .get(self.tries.saturating_sub(1))
            .map(|wait| now.saturating_add(*wait))
            .filter(|at| self.may_try(*at));
        self.next = at.map_or(Next::Person(Trouble::NoConnection), Next::Try);
    }

    fn may_try(&self, at: Millis) -> bool {
        at <= self.began.saturating_add(JOIN_TRIES)
    }

    /// Does what is due. Says whether anything has changed.
    pub fn settle(mut self, world: &mut World) -> (State, bool) {
        match world.look_at_call() {
            Waited::Still => return (self.into(), false),
            Waited::TooLong(_) => {
                self.failed(world.turn.now.steady);
                return (self.into(), true);
            }
            Waited::ForNothing => {}
        }
        if world.turn.has_come(self.good_until) {
            return (SignIn::because(Trouble::Expired).into(), true);
        }
        if let Next::Service(at) = self.next {
            if !world.turn.has_come(at) {
                return (self.into(), false);
            }
            // The wait was the service's wish, so it doesn't count as time in which the tries have failed.
            self.began = world.turn.now.steady;
            self.tries = 0;
            self.next = Next::Try(self.began);
        }
        if let Next::Try(at) = self.next
            && world.turn.has_come(at)
        {
            let now = world.turn.now.steady;
            if !self.may_try(now) {
                // Android had stopped the app. Nobody expects a try now that nobody has asked for.
                self.next = Next::Person(Trouble::NoConnection);
                return (self.into(), true);
            }
            self.tries += 1;
            self.next = Next::Result;
            world.call(CallKind::Join, |join| Action::Join {
                join,
                account_id: self.pass.account_id.clone(),
                token: self.pass.token.clone(),
                context: self.pass.context.clone(),
            });
            return (self.into(), true);
        }
        (self.into(), false)
    }
}

/// Another device has to approve this phone.
#[derive(Debug)]
pub(crate) struct Waiting {
    code: String,
    since: Millis,
    errors: u32,
    /// The wait that the library wants between two questions.
    wait: Millis,
    ask_at: Millis,
    stopping: Stopping,
    account_key_unproven: bool,
    /// The person has stopped it, and until when a start still remembers that. Whatever comes of the request, they didn't want it any
    /// more.
    stopped: Option<Ending>,
}

impl Waiting {
    /// After a start of the app. It asks at once when it's in front.
    ///
    /// With `stopped` the app has ended before the person's stop was done. It isn't done again by itself: the page says that it
    /// hasn't worked, and the person decides once more.
    pub fn found(code: String, since: Millis, stopped: Option<Ending>, turn: &Turn) -> Self {
        Self {
            code,
            since,
            errors: 0,
            wait: 5 * SECOND,
            ask_at: turn.now.steady,
            stopping: match stopped {
                Some(_) => Stopping::Failed,
                None => Stopping::No,
            },
            stopped,
            account_key_unproven: false,
        }
    }

    pub fn kept(&self) -> Option<Kept> {
        self.stopped.map(|ends| Kept::StoppedWaiting { ends })
    }

    pub fn was_approved(&self) -> bool {
        self.stopping == Stopping::AlreadyIn
    }

    /// The library says that the request waits. `kind` is the call that has brought it.
    fn new(pending: Pending, kind: CallKind, before: Option<Self>, turn: &Turn) -> Self {
        let wait = seconds(pending.retry_after_s).max(LEAST_WAIT);
        Self {
            code: pending.code,
            since: pending.since,
            errors: pending.errors,
            wait,
            ask_at: turn.after(wait),
            stopping: match before.as_ref().map(|before| before.stopping) {
                // The service says that it still waits, so nobody has approved it.
                Some(Stopping::AlreadyIn) => Stopping::Failed,
                // Somebody has approved it, and the service or the connection isn't ready to finish the joining yet. The app asks
                // again after its ordinary wait, and that finishes it. Another withdrawal would only be refused again, and at once.
                Some(Stopping::UnderWay) if kind == CallKind::Withdraw => Stopping::Failed,
                stopping => stopping.unwrap_or(Stopping::No),
            },
            stopped: before.and_then(|before| before.stopped),
            account_key_unproven: false,
        }
    }

    pub fn page(&self) -> Page {
        Page::WaitingForApproval {
            code: self.code.clone(),
            since: self.since,
            stopping: self.stopping,
            account_key_unproven: self.account_key_unproven,
        }
    }

    /// The person doesn't want to wait any longer.
    pub fn stop(&mut self, turn: &Turn) {
        self.stopping = Stopping::UnderWay;
        self.stopped = Some(Ending::after(UNFINISHED, turn.now));
    }

    /// The person has come back, perhaps from the other device.
    pub fn came_back(&mut self, turn: &Turn) {
        self.ask_at = turn.now.steady;
    }

    fn failed(&mut self, kind: CallKind, turn: &Turn) {
        if kind == CallKind::Withdraw {
            self.stopping = Stopping::Failed;
        } else {
            self.errors = self.errors.saturating_add(1);
        }
        self.ask_at = turn.after(self.wait);
    }

    /// Does what is due. Says whether anything has changed.
    pub fn settle(mut self, world: &mut World) -> (State, bool) {
        match world.look_at_call() {
            Waited::Still => return (self.into(), false),
            Waited::TooLong(kind) => {
                self.account_key_unproven = false;
                self.failed(kind, &world.turn);
                return (self.into(), true);
            }
            Waited::ForNothing => {}
        }
        if self.stopping == Stopping::UnderWay {
            // A question that was open has ended by now. Had it said that the phone has joined, this page would be over.
            world.call(CallKind::Withdraw, Action::Withdraw);
            return (self.into(), true);
        }
        if world.front && world.turn.has_come(self.ask_at) {
            let errors = self.errors;
            world.call(CallKind::Ask, |join| Action::AskAgain { join, errors });
            return (self.into(), true);
        }
        (self.into(), false)
    }
}

/// Takes the result of the newest call. Whether the phone has joined, or waits, is a fact, whatever the page shows
/// meanwhile.
pub(crate) fn result(state: State, result: CallResult, world: &mut World) -> State {
    let Some(call) = world.call.take() else {
        return state;
    };
    if matches!(state, State::SignedIn(_)) {
        return state;
    }
    let is_late = call.until.is_none();
    match (result, state) {
        (CallResult::Joined, state) => {
            // Somebody was faster than the person who has stopped it. The page has to say so, whichever call has found it out.
            if let State::Waiting(waiting) = state {
                world.after_all = waiting.stopped;
            }
            State::SignedIn(Pairing::None)
        }
        (CallResult::Pending(pending), state) => {
            let before = match state {
                State::Waiting(waiting) => Some(waiting),
                _ => None,
            };
            Waiting::new(pending, call.kind, before, &world.turn).into()
        }
        (CallResult::Withdrawn, State::Waiting(_)) => SignIn::default().into(),
        (CallResult::Not(failure), State::Entering(entering)) => {
            entering_failed(entering, failure, is_late, &world.turn)
        }
        (CallResult::Not(failure), State::Waiting(waiting)) => {
            waiting_failed(waiting, failure, call.kind, is_late, &world.turn)
        }
        (CallResult::Withdrawn | CallResult::Not(_), state) => state,
    }
}

fn entering_failed(
    mut entering: Entering,
    failure: JoinFailure,
    is_late: bool,
    turn: &Turn,
) -> State {
    match failure {
        JoinFailure::Refused(_) => {}
        // The page has long gone on without it.
        _ if is_late => return entering.into(),
        JoinFailure::Proxy(_) | JoinFailure::AccountKeyUnproven => {
            entering.next = Next::Person(trouble(failure));
            return entering.into();
        }
        JoinFailure::NoConnection => {
            entering.failed(turn.now.steady);
            return entering.into();
        }
        JoinFailure::ServiceBusy { wait } => {
            // While the phone waits by itself, the page has no way back. So a longer wait is for the person to decide.
            entering.next = if wait <= JOIN_TRIES {
                Next::Service(turn.after(wait))
            } else {
                Next::Person(Trouble::NoConnection)
            };
            return entering.into();
        }
        _ => {}
    }
    SignIn::because(trouble(failure)).into()
}

/// What the person hears of a joining that has ended with nothing and that nobody goes on with.
pub(crate) fn trouble(failure: JoinFailure) -> Trouble {
    match failure {
        JoinFailure::NoConnection | JoinFailure::ServiceBusy { .. } => Trouble::NoConnection,
        JoinFailure::AccountKeyUnproven => Trouble::AccountKeyUnproven,
        JoinFailure::Proxy(why) => Trouble::Proxy(why),
        JoinFailure::AppTooOld => Trouble::AppTooOld,
        JoinFailure::Refused(refusal) => Trouble::Refused(refusal),
        // The second one comes only after a request that has waited, and that one has a page of its own.
        JoinFailure::Broken | JoinFailure::AlreadyIn => Trouble::DidntWork,
        // Nobody has refused anything. The sign-in was used up and has led nowhere.
        JoinFailure::SignInLost => Trouble::Interrupted,
    }
}

fn waiting_failed(
    mut waiting: Waiting,
    failure: JoinFailure,
    kind: CallKind,
    is_late: bool,
    turn: &Turn,
) -> State {
    match failure {
        // The person has stopped it, and only the answer to that was lost.
        JoinFailure::Refused(Refusal::Declined | Refusal::RequestNotFound)
            if waiting.stopping != Stopping::No =>
        {
            SignIn::default().into()
        }
        // The library keeps the request then, and it still waits on the other devices.
        JoinFailure::Refused(Refusal::Refused) if kind == CallKind::Withdraw => {
            waiting.account_key_unproven = false;
            waiting.failed(kind, turn);
            waiting.into()
        }
        // The library has given up what it had, and the person didn't want it any more anyway. But the account may have the phone.
        JoinFailure::SignInLost if waiting.stopped.is_some() => {
            SignIn::because(Trouble::Refused(Refusal::Unconfirmed)).into()
        }
        JoinFailure::SignInLost => SignIn::because(trouble(failure)).into(),
        // Also when it's late: it's a fact about the account.
        JoinFailure::AlreadyIn => {
            waiting.failed(kind, turn);
            waiting.stopping = Stopping::AlreadyIn;
            waiting.account_key_unproven = false;
            waiting.into()
        }
        JoinFailure::Refused(refusal) => SignIn::because(Trouble::Refused(refusal)).into(),
        _ if is_late => waiting.into(),
        JoinFailure::ServiceBusy { wait } => {
            waiting.account_key_unproven = false;
            waiting.failed(kind, turn);
            waiting.ask_at = waiting.ask_at.max(turn.after(wait));
            waiting.into()
        }
        // The library can't work with its own request any more. Without this the person could never leave this page.
        JoinFailure::Broken if kind == CallKind::Withdraw => {
            SignIn::because(Trouble::DidntWork).into()
        }
        // An app that is too old goes on waiting, too. The bar above every page says why nothing happens.
        JoinFailure::Broken
        | JoinFailure::NoConnection
        | JoinFailure::AccountKeyUnproven
        | JoinFailure::Proxy(_)
        | JoinFailure::AppTooOld => {
            waiting.account_key_unproven = failure == JoinFailure::AccountKeyUnproven;
            waiting.failed(kind, turn);
            waiting.into()
        }
    }
}
