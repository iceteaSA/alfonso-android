//! The state machine: takes an event, applies it, and then looks at what is due.

use phone_devices::{
    AppleRevocation, DeletionError, DeletionReadReply, DeletionRequestReply, DeletionRequestStatus,
    DeletionState,
};
use phone_join::{
    Action as SignInAction, AgainEnd, AskId, Event as SignInEvent, Fresh, Millis, Now, Record,
    Secret, SignInAgain, SignInWith, Way,
};

use crate::events::{Action, CallId, Event, HoldId, Pass, Target};
use crate::limits::{AGAIN, CALL, PROOF, SECOND, TOKEN};
use crate::page::{Apple, For, Line, Page, Step};

/// Asking for the deletion of the account. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Asking {
    /// The account of this phone. Nothing is ever asked for another one.
    account: String,
    language: Option<phone_join::Language>,
    state: State,
    line: Option<Line>,
    /// A deletion waits, as far as the phone knows.
    is_pending: bool,
    /// The store has a record of an open sign-in.
    is_kept: bool,
    now: Now,
    wake: Option<Millis>,
    last_number: u64,
    actions: Vec<Action>,
}

#[derive(Debug, Default)]
enum State {
    #[default]
    Closed,
    Overview,
    SignIn {
        again: Box<SignInAgain>,
        first: Option<ApplePass>,
    },
    Hold {
        hold: HoldId,
        ready: Ready,
    },
    Sending {
        ready: Ready,
        stage: Stage,
        is_second: bool,
        /// The person has left the page. The end is still told.
        is_left: bool,
    },
    Looking {
        ready: Ready,
        /// The call under way. `None` when the last one has failed, and the person decides.
        call: Option<(CallId, Millis)>,
        is_left: bool,
    },
    OnlyAdmin,
    Finished,
    Asked {
        apple: AppleStep,
        token: Token,
    },
}

/// The token of a sign-in, and until when it's good.
#[derive(Clone, Debug)]
struct Token {
    secret: Secret,
    until: Millis,
}

/// A pending deletion's identity and the sign-in that can still look it up.
#[derive(Clone, Debug)]
struct ApplePass {
    token: Token,
    id: String,
}

#[derive(Debug)]
enum AppleStep {
    Nothing,
    Offered(String),
    Ready,
}

impl AppleStep {
    fn shown(&self) -> Apple {
        match self {
            Self::Nothing => Apple::Nothing,
            Self::Offered(_) => Apple::Offered,
            Self::Ready => Apple::Ready,
        }
    }
}

/// Everything that a request needs. The one place where the proof lies.
#[derive(Clone, Debug)]
struct Ready {
    token: Token,
    proof: Secret,
    /// The proof is good until then.
    until: Millis,
    way: Way,
    target: Target,
}

impl Ready {
    fn what(&self) -> For {
        match self.target {
            Target::New => For::Deletion,
            Target::Apple(_) => For::Apple,
        }
    }

    fn first(&self) -> Option<ApplePass> {
        match &self.target {
            Target::New => None,
            Target::Apple(id) => Some(ApplePass {
                token: self.token.clone(),
                id: id.clone(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Stage {
    Out(CallId, Millis),
    Again(Millis),
}

impl Asking {
    /// For the account that this phone belongs to. With the record of a sign-in that the last run of the app has kept, it goes on there.
    ///
    /// The actions are to be done at once: a record whose time is over goes.
    pub fn new(account: String, record: Option<Record>, now: Now) -> (Self, Vec<Action>) {
        let is_kept = record.is_some();
        let again = record.and_then(|record| SignInAgain::found(record, now));
        let state = again.map_or(State::Closed, |again| State::SignIn {
            again: Box::new(again),
            first: None,
        });
        let mut its = Self {
            account,
            language: None,
            state,
            line: None,
            is_pending: false,
            is_kept,
            now,
            wake: None,
            last_number: 0,
            actions: Vec::new(),
        };
        its.finish();
        let actions = std::mem::take(&mut its.actions);
        (its, actions)
    }

    /// Updates both the current sign-in and the next one, if it hasn't begun yet.
    pub fn set_language(&mut self, language: Option<phone_join::Language>) {
        self.language = language;
        if let State::SignIn { again, .. } = &mut self.state {
            again.set_language(language);
        }
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled. A steady time earlier than the last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.now = Now {
            steady: self.now.steady.max(now.steady),
            real: now.real,
        };
        let is_tick = event == Event::Tick;
        self.take(event);
        self.settle(is_tick);
        self.finish();
        std::mem::take(&mut self.actions)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before.
    pub fn wake_at(&self) -> Option<Millis> {
        self.wake
    }

    /// What the page shows. `None` while it isn't open.
    pub fn page(&self) -> Option<Page> {
        let step = match &self.state {
            State::Closed
            | State::Sending { is_left: true, .. }
            | State::Looking { is_left: true, .. } => return None,
            State::Overview => Step::Overview,
            State::SignIn { again, first } => Step::SignIn {
                page: again.page(),
                what: if first.is_some() {
                    For::Apple
                } else {
                    For::Deletion
                },
            },
            State::Hold { hold, ready } => Step::Hold {
                hold: *hold,
                way: ready.way,
                until: ready.until,
                what: ready.what(),
            },
            State::Sending { ready, .. } => Step::Sending { what: ready.what() },
            State::Looking { call, .. } => Step::Unsure {
                is_checking: call.is_some(),
            },
            State::OnlyAdmin => Step::OnlyAdmin,
            State::Finished => Step::Finished,
            State::Asked { apple, .. } => Step::Asked {
                apple: apple.shown(),
            },
        };
        Some(Page {
            step,
            line: self.line.clone(),
        })
    }

    /// The question to Android whose answer still counts. There is never more than one.
    pub fn open_ask(&self) -> Option<AskId> {
        match &self.state {
            State::SignIn { again, .. } => again.open_ask(),
            _ => None,
        }
    }

    fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }

    fn after(&self, span: Millis) -> Millis {
        self.now.steady.saturating_add(span)
    }

    fn goes_to(&mut self, state: State, line: Option<Line>) {
        self.state = state;
        self.line = line;
    }

    fn signs_in(&mut self, first: Option<ApplePass>, line: Option<Line>) {
        let mut again = SignInAgain::to_delete_the_account(self.now);
        again.set_language(self.language);
        self.goes_to(
            State::SignIn {
                again: Box::new(again),
                first,
            },
            line,
        );
    }

    // ---- What happens ----

    fn take(&mut self, event: Event) {
        match event {
            // There's nothing to ask for while one waits.
            Event::Open if matches!(self.state, State::Closed) && !self.is_pending => {
                self.goes_to(State::Overview, None);
            }
            Event::Open => {}
            Event::Continue => {
                if let State::Overview = self.state {
                    self.signs_in(None, None);
                }
            }
            Event::SignIn(with) => self.begins(with),
            Event::EnterCode(code) => self.tells_the_sign_in(SignInEvent::EnterCode(code)),
            Event::SendAgain => self.tells_the_sign_in(SignInEvent::SendAgain),
            Event::Android(number, answer) => {
                self.tells_the_sign_in(SignInEvent::Android(number, answer));
            }
            Event::Returned(address) => self.tells_the_sign_in(SignInEvent::Returned(address)),
            Event::Answered(number, answer) => {
                self.tells_the_sign_in(SignInEvent::Answered(number, answer));
            }
            Event::NotAnswered(number) => {
                self.tells_the_sign_in(SignInEvent::NotAnswered(number));
            }
            Event::Held(hold) => self.was_held(hold),
            Event::LookAgain => {
                if let State::Looking {
                    call: None,
                    is_left: false,
                    ..
                } = self.state
                {
                    self.looks();
                }
            }
            Event::Back => self.goes_back(),
            Event::Leave => match &mut self.state {
                State::Sending { is_left, .. } => *is_left = true,
                State::Looking {
                    ready,
                    call: Some(_),
                    is_left,
                } if ready.what() == For::Apple => *is_left = true,
                _ => self.goes_to(State::Closed, None),
            },
            Event::Pending(is_pending) => self.hears_that_it_waits(is_pending),
            Event::SignedOut => {
                self.is_pending = false;
                self.goes_to(State::Closed, None);
            }
            Event::Requested(number, end) => self.was_requested(number, end),
            Event::Looked(number, end) => self.has_looked(number, end),
            Event::Tick => {}
        }
    }

    fn begins(&mut self, with: SignInWith) {
        if let State::Asked {
            apple: AppleStep::Offered(id),
            token,
        } = &self.state
            && matches!(with, SignInWith::Apple(_))
        {
            let first = ApplePass {
                token: token.clone(),
                id: id.clone(),
            };
            self.signs_in(Some(first), None);
        }
        let is_for_apple = matches!(self.state, State::SignIn { first: Some(_), .. });
        // The proof of any other way wouldn't do for the second step.
        if !is_for_apple || matches!(with, SignInWith::Apple(_)) {
            self.line = None;
            self.tells_the_sign_in(SignInEvent::SignIn(with));
        }
    }

    fn tells_the_sign_in(&mut self, event: SignInEvent) {
        let State::SignIn { again, first } = &mut self.state else {
            return;
        };
        let (actions, end) = again.handle(event, self.now);
        for action in actions {
            match action {
                SignInAction::Send(request) => self.actions.push(Action::Send(request)),
                SignInAction::Ask(number, ask) => self.actions.push(Action::Ask(number, ask)),
                // The token of the first request isn't kept, so the second step can't go on after an end of the app. And as a first
                // sign-in it must not go on.
                SignInAction::Keep(record) if first.is_none() => {
                    self.is_kept = true;
                    self.actions.push(Action::Keep(record));
                }
                // That nothing is open is seen to at the end of each event.
                _ => {}
            }
        }
        if let Some(end) = end {
            let first = first.take();
            match end {
                AgainEnd::Fresh(fresh) => self.has_signed_in(fresh, first),
                AgainEnd::AddressHasAccount(ways) => {
                    self.signs_in(first, Some(Line::AddressHasAccount(ways)));
                }
            }
        }
    }

    fn has_signed_in(&mut self, fresh: Fresh, first: Option<ApplePass>) {
        if fresh.account_id != self.account {
            // Whatever has come out of it is dropped here, and nothing was sent.
            return self.signs_in(first, Some(Line::OtherAccount));
        }
        let token = Token {
            secret: fresh.token,
            until: self.after(TOKEN),
        };
        // The account wants the original token together with Apple's proof, for the deletion that offered the step.
        let (token, target) = match first {
            Some(first) => (first.token, Target::Apple(first.id)),
            None => (token, Target::New),
        };
        let ready = Ready {
            token,
            proof: fresh.proof,
            until: self.after(PROOF),
            way: fresh.way,
            target,
        };
        self.can_be_held(ready, None);
    }

    fn can_be_held(&mut self, ready: Ready, line: Option<Line>) {
        let hold = HoldId(self.number());
        self.goes_to(State::Hold { hold, ready }, line);
    }

    /// The person has held the button. **The one place from which a request goes out for the first time.**
    fn was_held(&mut self, number: HoldId) {
        let State::Hold { hold, ready } = &self.state else {
            return;
        };
        if *hold != number {
            return;
        }
        let ready = ready.clone();
        if ready.until <= self.now.steady {
            return self.proof_is_over(&ready);
        }
        self.line = None;
        self.sends(ready, false, false);
    }

    fn sends(&mut self, ready: Ready, is_second: bool, is_left: bool) {
        let call = CallId(self.number());
        self.actions.push(Action::Request(
            call,
            Pass {
                token: ready.token.secret.clone(),
                proof: ready.proof.clone(),
                target: ready.target.clone(),
            },
        ));
        self.state = State::Sending {
            stage: Stage::Out(call, self.after(CALL)),
            ready,
            is_second,
            is_left,
        };
    }

    /// The one repeat, by the same hold. When the proof is over by now, the account would only refuse it, and that would say nothing about
    /// the first one. Then it's asked how it stands instead.
    fn sends_again(&mut self, ready: Ready, is_left: bool) {
        if ready.until > self.now.steady {
            return self.sends(ready, true, is_left);
        }
        self.was_lost(ready, is_left);
    }

    /// Nobody knows what has become of the request.
    fn was_lost(&mut self, ready: Ready, is_left: bool) {
        // Nobody looks at the page any more. If the deletion waits, its own notice says so.
        if is_left {
            return self.goes_to(State::Closed, None);
        }
        self.looks_after(ready, false);
    }

    fn looks_after(&mut self, ready: Ready, is_left: bool) {
        self.state = State::Looking {
            ready,
            call: None,
            is_left,
        };
        self.looks();
    }

    fn proof_is_over(&mut self, ready: &Ready) {
        self.signs_in(ready.first(), Some(Line::TookTooLong));
    }

    fn goes_back(&mut self) {
        match &mut self.state {
            State::Closed | State::Sending { .. } => {}
            State::SignIn { again, first } => {
                if again.has_a_step_back() {
                    self.tells_the_sign_in(SignInEvent::Close);
                } else if let Some(first) = first.clone() {
                    self.was_asked_for(AppleStep::Offered(first.id), first.token);
                } else {
                    self.goes_to(State::Overview, None);
                }
            }
            State::Hold { ready, .. } => match ready.first() {
                Some(first) => self.was_asked_for(AppleStep::Offered(first.id), first.token),
                None => self.goes_to(State::Overview, None),
            },
            State::Looking {
                ready,
                call: Some(_),
                is_left,
            } if ready.what() == For::Apple => {
                *is_left = true;
            }
            State::Overview
            | State::Looking { .. }
            | State::OnlyAdmin
            | State::Finished
            | State::Asked { .. } => self.goes_to(State::Closed, None),
        }
    }

    /// Somebody has asked for it, here or elsewhere, or it was cancelled.
    fn hears_that_it_waits(&mut self, is_pending: bool) {
        if std::mem::replace(&mut self.is_pending, is_pending) == is_pending {
            return;
        }
        let is_for_apple = match &self.state {
            State::SignIn { first, .. } => first.is_some(),
            State::Hold { ready, .. } | State::Looking { ready, .. } => ready.what() == For::Apple,
            State::Asked { .. } => true,
            // Its answer says what has become of it.
            State::Sending { .. } => return,
            _ => false,
        };
        match &self.state {
            State::Looking { ready, .. } if is_pending && !is_for_apple => {
                let token = ready.token.clone();
                self.was_asked_for(AppleStep::Nothing, token);
            }
            // The lookup tells whether the old deletion was cancelled or replaced while its Apple step was open.
            State::Looking { .. } if is_for_apple => {}
            // What is about a deletion that waits ends with it, and what asks for one ends when there is one.
            State::OnlyAdmin | State::Closed | State::Finished => {}
            _ if is_pending != is_for_apple => self.goes_to(State::Closed, None),
            _ => {}
        }
    }

    // ---- What the account says ----

    fn was_asked_for(&mut self, apple: AppleStep, token: Token) {
        self.goes_to(State::Asked { apple, token }, None);
    }

    fn was_requested(&mut self, number: CallId, end: Result<DeletionRequestReply, DeletionError>) {
        let State::Sending {
            stage: Stage::Out(call, _),
            is_left,
            ..
        } = &self.state
        else {
            return;
        };
        if *call != number {
            return;
        }
        let is_left = *is_left;
        let State::Sending {
            ready, is_second, ..
        } = std::mem::take(&mut self.state)
        else {
            return;
        };
        match end {
            Ok(reply) if reply.status == DeletionRequestStatus::Erasing => {
                self.actions.push(Action::AccountEnded);
            }
            Ok(reply) => {
                let apple = apple(reply.apple_revocation, &reply.deletion.deletion_id);
                self.actions.push(Action::Pending(Box::new(reply.deletion)));
                self.was_asked_for(apple, ready.token);
            }
            Err(DeletionError::Terminal(_)) => self.actions.push(Action::AccountEnded),
            Err(error) => self.was_refused(error, ready, is_second, is_left),
        }
        if is_left && !matches!(self.state, State::Sending { .. } | State::Looking { .. }) {
            self.goes_to(State::Closed, None);
        }
    }

    fn was_refused(&mut self, error: DeletionError, ready: Ready, is_second: bool, is_left: bool) {
        let first = ready.first();
        let line = match error {
            DeletionError::DeletionNotPending if first.is_some() => {
                return self.looks_after(ready, is_left);
            }
            DeletionError::DeletionNotPending => Line::Refused,
            DeletionError::StepUpRequired | DeletionError::Refused { status: 401 } => {
                // For Apple's step it can also be the first token that is over. Then there's no way on, and none is needed.
                let first = first.filter(|first| first.token.until > self.now.steady);
                if ready.what() == For::Apple && first.is_none() {
                    return self.was_asked_for(AppleStep::Nothing, ready.token);
                }
                return self.signs_in(first, Some(Line::SignInAgain));
            }
            DeletionError::OrgAdminRequired { .. } => return self.goes_to(State::OnlyAdmin, None),
            DeletionError::ApprovalUnavailable { retry_after_s } => {
                let wait_s = u32::try_from(retry_after_s).unwrap_or(u32::MAX);
                return self.can_be_held(ready, Some(Line::NotNow { wait_s }));
            }
            DeletionError::RateLimited { retry_after_s } => {
                let wait = Millis::try_from(retry_after_s).unwrap_or(Millis::MAX);
                Line::TooManyRequests {
                    again_at: (self.now.real).saturating_add(wait.saturating_mul(SECOND)),
                }
            }
            DeletionError::Unavailable => Line::NotAvailable,
            DeletionError::AppTooOld => Line::AppTooOld,
            DeletionError::Refused { status: 400..=499 } => Line::Refused,
            // Nobody has said anything about it, so it may have arrived. The account takes the same proof once more for the same wish.
            _ => {
                if is_second {
                    return self.was_lost(ready, is_left);
                }
                self.state = State::Sending {
                    stage: Stage::Again(self.after(AGAIN)),
                    ready,
                    is_second,
                    is_left,
                };
                return;
            }
        };
        match first {
            // The deletion waits all the same.
            Some(first) => {
                self.was_asked_for(AppleStep::Offered(first.id), first.token);
                self.line = Some(line);
            }
            None => self.goes_to(State::Overview, Some(line)),
        }
    }

    fn looks(&mut self) {
        let number = CallId(self.number());
        let until = self.after(CALL);
        if let State::Looking { ready, call, .. } = &mut self.state {
            self.actions
                .push(Action::Look(number, ready.token.secret.clone()));
            *call = Some((number, until));
        }
    }

    fn has_looked(&mut self, number: CallId, end: Result<DeletionReadReply, DeletionError>) {
        let State::Looking {
            ready,
            call,
            is_left,
        } = &mut self.state
        else {
            return;
        };
        if call.is_none_or(|(its, _)| its != number) {
            return;
        }
        *call = None;
        let is_left = *is_left;
        match end {
            Ok(DeletionReadReply {
                deletion: Some(view),
                ..
            }) if view.state == DeletionState::Erasing => {
                self.goes_to(State::Closed, None);
                self.actions.push(Action::AccountEnded);
            }
            Ok(DeletionReadReply {
                deletion: Some(view),
                apple_revocation,
            }) if view.state == DeletionState::Pending => {
                let token = ready.token.clone();
                let apple = apple(apple_revocation, &view.deletion_id);
                self.actions.push(Action::Pending(Box::new(view)));
                if is_left {
                    self.goes_to(State::Closed, None);
                } else {
                    self.was_asked_for(apple, token);
                }
            }
            // It isn't there, so it can be asked for once more, by another hold.
            Ok(reply) => {
                let ready = ready.clone();
                if let Target::Apple(id) = ready.target {
                    self.actions
                        .push(Action::NoLongerPending(id, reply.deletion.map(Box::new)));
                    if is_left {
                        self.goes_to(State::Closed, None);
                    } else {
                        self.goes_to(State::Finished, Some(Line::CancelledMeanwhile));
                    }
                } else if ready.until > self.now.steady {
                    self.can_be_held(ready, Some(Line::NotArrived));
                } else {
                    self.signs_in(None, Some(Line::NotArrived));
                }
            }
            Err(DeletionError::Terminal(_)) => {
                self.goes_to(State::Closed, None);
                self.actions.push(Action::AccountEnded);
            }
            Err(_) if is_left => self.goes_to(State::Closed, None),
            Err(_) => {}
        }
    }

    // ---- Time ----

    /// Whether this moment has come. If it hasn't, the machine wants to be woken then.
    fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// The same for something that is waited for. Android can stop the app for a minute, and then the answer waits together with the return
    /// of the person. So only a tick, which comes last, ends the wait.
    fn is_overdue(&mut self, until: Millis, is_tick: bool) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !is_tick {
            self.wake = Some(self.wake.map_or(until, |wake| wake.min(until)));
        }
        is_tick
    }

    /// Does what is due.
    fn settle(&mut self, is_tick: bool) {
        self.wake = None;
        if is_tick {
            self.tells_the_sign_in(SignInEvent::Tick);
        }
        match &self.state {
            State::Hold { ready, .. } => {
                let ready = ready.clone();
                if self.has_come(ready.until) {
                    self.proof_is_over(&ready);
                }
            }
            State::Sending { stage, .. } => match *stage {
                Stage::Out(call, until) => {
                    if self.is_overdue(until, is_tick) {
                        self.was_requested(call, Err(DeletionError::Transport));
                        self.settle(false);
                    }
                }
                Stage::Again(at) => {
                    if self.has_come(at)
                        && let State::Sending { ready, is_left, .. } =
                            std::mem::take(&mut self.state)
                    {
                        self.sends_again(ready, is_left);
                        self.settle(false);
                    }
                }
            },
            State::Looking { ready, call, .. } => {
                let (over, call) = (ready.token.until, *call);
                if let Some((number, until)) = call {
                    if self.is_overdue(until, is_tick) {
                        self.has_looked(number, Err(DeletionError::Transport));
                        self.settle(false);
                    }
                } else if self.has_come(over) {
                    // Nothing can be asked any more with this sign-in. If it waits, every device hears of it.
                    self.goes_to(State::Closed, None);
                }
            }
            State::Asked {
                apple: AppleStep::Offered(_),
                token,
            } => {
                let token = token.clone();
                if self.has_come(token.until) {
                    self.was_asked_for(AppleStep::Nothing, token);
                }
            }
            _ => {}
        }
    }

    /// Sees that the store has a record only as long as a sign-in is open, and when the machine wants to be woken.
    fn finish(&mut self) {
        let open = match &self.state {
            State::SignIn { again, first: None } => {
                if let Some(at) = again.wake_at() {
                    self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
                }
                again.is_kept()
            }
            State::SignIn { again, .. } => {
                if let Some(at) = again.wake_at() {
                    self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
                }
                false
            }
            _ => false,
        };
        if self.is_kept && !open {
            self.is_kept = false;
            // Whatever was to be kept in the same moment is over already.
            self.actions
                .retain(|action| !matches!(action, Action::Keep(_)));
            self.actions.insert(0, Action::Forget);
        }
    }
}

fn apple(said: AppleRevocation, id: &str) -> AppleStep {
    match said {
        AppleRevocation::Offered if !id.is_empty() => AppleStep::Offered(id.to_owned()),
        AppleRevocation::Ready => AppleStep::Ready,
        _ => AppleStep::Nothing,
    }
}
