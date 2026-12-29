//! Signing in once more on a phone that is in its account already, for something that needs a proof that it's the same person.
//!
//! It goes the same ways as the first sign-in, and touches nothing of it: it has a record of its own, numbers of its own, and what comes
//! out of it goes to the caller and not into the store. **The proof is only in [`Fresh`],** never in a record and never in a page.

use crate::events::{Action, AskId, Event, Millis, Now};
use crate::machine::PhoneName;
use crate::page::{AccountWays, Page, Trouble, Way};
use crate::record::{Kept, Record};
use crate::secret::{Address, Secret};
use crate::service::{self, Purpose, Reply};
use crate::signing::{EmailCode, SignIn, Step};
use crate::turn::{Open, Turn};

/// A finished sign-in, once more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fresh {
    /// The account that the person has signed in to. It can be another one than the phone's.
    pub account_id: String,
    /// The token of this sign-in. It's good for a quarter of an hour.
    pub token: Secret,
    /// The proof for what the sign-in was for. It's good once, and for five minutes.
    pub proof: Secret,
    /// How the person has signed in.
    pub way: Way,
}

/// How a sign-in ends that isn't only another try.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgainEnd {
    /// The person has signed in.
    Fresh(Fresh),
    /// They have proven an address by a way that would have opened a new account, and the address has one already. These ways lead to it.
    /// **There's no second account here,** other than in the [first sign-in](crate::Event::SecondAccount): it would be the new one that is
    /// deleted.
    AddressHasAccount(AccountWays),
}

/// What the page shows. The meaning of each fact stands at the page of the same name in [`Page`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgainPage {
    /// The person chooses a way to sign in.
    SignIn {
        /// The way that was chosen, while it's under way.
        under_way: Option<Way>,
        /// The address that was typed last, for its field.
        address: Option<Address>,
        /// Why the last try came to nothing. Never that the address has an account, because that is an [end](AgainEnd).
        trouble: Option<Trouble>,
    },
    /// The person types the code from the mail.
    EmailCode {
        /// Where the mail went.
        address: Address,
        /// When another mail can be asked for, on the steady clock. It can be over already.
        send_again_at: Millis,
        /// Another mail is being asked for. A code can't be checked meanwhile.
        sending: bool,
        /// A code is being checked.
        checking: bool,
        /// Why the last code or the last mail came to nothing.
        trouble: Option<Trouble>,
    },
}

/// Signing in once more. Its caller does with the actions and the events what it does with those of
/// [`Joining`](crate::Joining), but **the numbers of the two are counted for themselves and can be the same.**
#[derive(Debug)]
pub struct SignInAgain {
    /// Never [`Step::Done`].
    state: Step,
    turn: Turn,
    /// The way of the attempt that is open, for what comes out of it.
    way: Way,
    kept: Option<Record>,
}

impl SignInAgain {
    /// What language the app uses for sign-ins begun from now on.
    pub fn set_language(&mut self, language: Option<crate::Language>) {
        self.turn.language = language;
    }

    /// To ask for the deletion of the account.
    pub fn to_delete_the_account(now: Now) -> Self {
        Self::with(SignIn::default().into(), now, Way::Email, None)
    }

    /// Goes on with what the last run of the app has [kept](Action::Keep). `None` if there's nothing to go on with, for example because
    /// its time is over. Then the record can go.
    pub fn found(record: Record, now: Now) -> Option<Self> {
        let (state, way) = match Kept::read(&record, now)? {
            Kept::Email {
                address,
                handle,
                ends,
                again,
            } => {
                let state = EmailCode::new(address, handle, ends, again);
                (state.into(), Way::Email)
            }
            Kept::Browser {
                way,
                handle,
                verifier,
                ends,
            } => {
                let state = SignIn::in_the_browser(way, handle, verifier, ends);
                (state.into(), way)
            }
            Kept::SignInUsed { .. } => (SignIn::because(Trouble::Interrupted).into(), Way::Email),
            Kept::StoppedWaiting { .. } | Kept::PairingUsed { .. } => return None,
        };
        let mut again = Self::with(state, now, way, Some(record));
        // Only for the moment at which it wants to be woken. Nothing is sent before something happens.
        again.settle();
        Some(again)
    }

    fn with(state: Step, now: Now, way: Way, kept: Option<Record>) -> Self {
        Self {
            state,
            turn: Turn::new(now, Purpose::DeleteAccount),
            way,
            kept,
        }
    }

    /// Takes one event and says what to do now, in this order. It knows `SignIn`, `EnterCode`, `SendAgain`, `Close`, `Android`,
    /// `Returned`, `Answered`, `NotAnswered` and `Tick`. All others do nothing.
    ///
    /// With an [`AgainEnd`] it's over, and the caller drops it.
    pub fn handle(&mut self, event: Event, now: Now) -> (Vec<Action>, Option<AgainEnd>) {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.is_tick = matches!(event, Event::Tick);
        let done = self.take(event).or_else(|| self.settle());
        let mut actions = std::mem::take(&mut self.turn.actions);
        let kept = match &self.state {
            _ if done.is_some() => None,
            Step::SignIn(state) => state.kept(),
            Step::EmailCode(state) => Some(state.kept()),
            Step::Done(..) => None,
        };
        let kept = kept.map(|kept| kept.write());
        if kept != self.kept {
            // It comes first: as soon as the browser opens, the app may be gone.
            actions.insert(0, kept.clone().map_or(Action::Forget, Action::Keep));
            self.kept = kept;
        }
        (actions, done)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// The question to Android whose answer still counts.
    pub fn open_ask(&self) -> Option<AskId> {
        match &self.state {
            Step::SignIn(state) => state.open_ask(),
            _ => None,
        }
    }

    /// Something is kept of it, which has to go when it's given up.
    pub fn is_kept(&self) -> bool {
        self.kept.is_some()
    }

    /// The person can go back a step here: from the code to the ways, or from a way that is under way.
    pub fn has_a_step_back(&self) -> bool {
        match &self.state {
            Step::EmailCode(_) => true,
            _ => matches!(
                self.page(),
                AgainPage::SignIn {
                    under_way: Some(_),
                    ..
                }
            ),
        }
    }

    /// What the page shows now.
    pub fn page(&self) -> AgainPage {
        let nobody = PhoneName {
            shown: String::new(),
            is_empty: false,
        };
        let page = match &self.state {
            Step::SignIn(state) => state.page(&nobody),
            Step::EmailCode(state) => state.page(),
            Step::Done(..) => SignIn::default().page(&nobody),
        };
        match page {
            Page::EmailCode {
                address,
                send_again_at,
                sending,
                checking,
                trouble,
            } => AgainPage::EmailCode {
                address,
                send_again_at,
                sending,
                checking,
                trouble,
            },
            Page::SignIn {
                under_way,
                address,
                trouble,
                ..
            } => AgainPage::SignIn {
                under_way,
                address,
                trouble,
            },
            _ => AgainPage::SignIn {
                under_way: None,
                address: None,
                trouble: None,
            },
        }
    }

    fn take(&mut self, event: Event) -> Option<AgainEnd> {
        match event {
            Event::SignIn(with) => {
                if let Step::EmailCode(_) = self.state {
                    self.state = SignIn::default().into();
                }
                if let Step::SignIn(state) = &mut self.state {
                    state.begin(with, &mut self.turn);
                }
            }
            Event::EnterCode(code) => {
                if let Step::EmailCode(state) = &mut self.state {
                    state.enter(&code, &mut self.turn);
                }
            }
            Event::SendAgain => {
                if let Step::EmailCode(state) = &mut self.state {
                    state.send_again(&mut self.turn);
                }
            }
            Event::Close => match self.takes_state() {
                Step::EmailCode(state) => self.state = state.close().into(),
                Step::SignIn(mut state) => {
                    state.close();
                    self.state = state.into();
                }
                Step::Done(..) => {}
            },
            Event::Android(number, answer) => {
                if let Step::SignIn(state) = &mut self.state {
                    state.android(number, answer, &mut self.turn);
                }
            }
            Event::Returned(address) => {
                if let Step::SignIn(state) = &mut self.state {
                    state.returned(&address, &mut self.turn);
                }
            }
            Event::Answered(number, answer) => {
                let open = self.open().filter(|open| open.number == number);
                if let Some(route) = open.map(|open| open.route) {
                    return self.answered(service::read(route, &answer));
                }
            }
            Event::NotAnswered(number) if self.open().is_some_and(|its| its.number == number) => {
                return self.answered(Reply::Unanswered);
            }
            Event::BlockedByProxy(number, why)
                if self.open().is_some_and(|its| its.number == number) =>
            {
                return self.answered(Reply::Proxy(why));
            }
            _ => {}
        }
        None
    }

    fn takes_state(&mut self) -> Step {
        std::mem::replace(&mut self.state, SignIn::default().into())
    }

    fn open(&self) -> Option<&Open> {
        match &self.state {
            Step::SignIn(state) => state.open(),
            Step::EmailCode(state) => state.open(),
            Step::Done(..) => None,
        }
    }

    fn answered(&mut self, reply: Reply) -> Option<AgainEnd> {
        self.notes_the_way();
        let step = match self.takes_state() {
            Step::SignIn(state) => state.answered(reply, &mut self.turn),
            Step::EmailCode(state) => state.answered(reply, &mut self.turn),
            done => done,
        };
        self.goes_to(step)
    }

    /// Does what is due.
    fn settle(&mut self) -> Option<AgainEnd> {
        loop {
            self.turn.wake = None;
            self.notes_the_way();
            let (step, has_changed) = match self.takes_state() {
                Step::SignIn(state) => state.settle(&mut self.turn),
                Step::EmailCode(state) => state.settle(&mut self.turn),
                done => (done, false),
            };
            let done = self.goes_to(step);
            if done.is_some() || !has_changed {
                return done;
            }
        }
    }

    fn notes_the_way(&mut self) {
        match self.page() {
            AgainPage::SignIn {
                under_way: Some(way),
                ..
            } => self.way = way,
            AgainPage::EmailCode { .. } => self.way = Way::Email,
            AgainPage::SignIn { .. } => {}
        }
    }

    fn goes_to(&mut self, step: Step) -> Option<AgainEnd> {
        let pass = match step {
            Step::Done(pass, _) => pass,
            step => {
                let ways = match &step {
                    Step::SignIn(state) => state.account_ways().cloned(),
                    _ => None,
                };
                self.state = match ways {
                    Some(_) => SignIn::default().into(),
                    None => step,
                };
                return ways.map(AgainEnd::AddressHasAccount);
            }
        };
        // Without the proof the sign-in is good for nothing here.
        let Some(proof) = pass.proof else {
            self.state = SignIn::because(Trouble::DidntWork).into();
            return None;
        };
        self.state = SignIn::default().into();
        Some(AgainEnd::Fresh(Fresh {
            account_id: pass.account_id,
            token: pass.token,
            proof,
            way: self.way,
        }))
    }
}
