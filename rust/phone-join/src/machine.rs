//! The state machine: takes an event, applies it, and then looks at what is due.

use crate::entering::{self, Call, CallResult, Entering, Waiting};
use crate::events::{Action, AskId, Event, JoinFailure, JoinId, Millis, Now, Unfinished};
use crate::limits::SECOND;
use crate::name;
use crate::offers::{Offers, Stage};
use crate::page::{OfferSheet, Page, Trouble};
use crate::pairing::Pairing;
use crate::record::{Kept, Record};
use crate::service::{self, Purpose, Reply};
use crate::signing::{self, EmailCode, SignIn};
use crate::turn::{Ending, Open, Turn};

/// What the caller finds when the app starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The record that was kept last, opened, if there is one.
    pub record: Option<Record>,
    /// What the library knows, after it has looked whether a lost answer had been a yes.
    pub account: Account,
    /// What the phone is called: the name that was [kept](Action::KeepName), or else [the one that Android gives](crate::GivenNames::name).
    pub phone_name: String,
}

/// How the phone stands with an account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Account {
    /// It belongs to none.
    None,
    /// It belongs to none, and the library has just given up what was left of a joining, for this reason: the key of a half-saved
    /// sign-in is gone ([`SignInLost`](JoinFailure::SignInLost)), or the saved request can't be read any more
    /// ([`Unconfirmed`](crate::Refusal::Unconfirmed)).
    GivenUp(JoinFailure),
    /// Its request waits for another device.
    Waiting {
        /// The code to compare.
        code: String,
        /// When the request was made, as the time of day in Unix milliseconds.
        since: Millis,
    },
    /// It belongs to one.
    Joined {
        /// At least one computer is paired.
        has_computers: bool,
    },
}

/// Signing in, joining the account and pairing a computer. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Joining {
    state: State,
    world: World,
    offers: Offers,
    /// The record that the caller holds.
    kept: Option<Record>,
}

/// What is true whatever the page shows.
#[derive(Debug)]
pub(crate) struct World {
    pub turn: Turn,
    pub front: bool,
    pub call: Option<Call>,
    pub list_there: bool,
    pub has_computers: bool,
    /// The phone was let into the account although the person had stopped waiting, and they haven't closed the page that says so. A
    /// start still remembers it until this moment.
    pub after_all: Option<Ending>,
    /// How far the account service's clock is ahead of the phone's, as soon as an answer has said it.
    pub clock_ahead: Option<Millis>,
    clock_sampled_at: Option<Now>,
    pub name: PhoneName,
    /// The computers whose answer is missing.
    pub unfinished: Vec<Unfinished>,
    /// The caller listens for offers.
    pub listens: bool,
}

/// What the phone is called.
#[derive(Debug)]
pub(crate) struct PhoneName {
    pub shown: String,
    /// The last try to change it had nothing in it to read.
    pub is_empty: bool,
}

#[derive(Debug)]
pub(crate) enum State {
    SignIn(SignIn),
    EmailCode(EmailCode),
    Entering(Entering),
    Waiting(Waiting),
    SignedIn(Pairing),
}

impl From<SignIn> for State {
    fn from(state: SignIn) -> Self {
        Self::SignIn(state)
    }
}

impl From<EmailCode> for State {
    fn from(state: EmailCode) -> Self {
        Self::EmailCode(state)
    }
}

impl State {
    /// Signing in goes on, or the phone joins the account with what has come out of it.
    fn after(step: signing::Step, turn: &mut Turn) -> Self {
        match step {
            signing::Step::SignIn(state) => state.into(),
            signing::Step::EmailCode(state) => state.into(),
            signing::Step::Done(pass, address) => Entering::new(pass, address, turn).into(),
        }
    }
}

impl From<Entering> for State {
    fn from(state: Entering) -> Self {
        Self::Entering(state)
    }
}

impl From<Waiting> for State {
    fn from(state: Waiting) -> Self {
        Self::Waiting(state)
    }
}

impl Joining {
    /// What language the app uses for sign-ins begun from now on.
    pub fn set_language(&mut self, language: Option<crate::Language>) {
        self.world.turn.language = language;
    }

    /// Goes on where the app was when it ended, as far as that is possible, and says what to do first.
    ///
    /// The app counts as in the back until the first [`Event::Front`].
    pub fn start(found: Found, now: Now) -> (Self, Vec<Action>) {
        let kept = found
            .record
            .as_ref()
            .and_then(|record| Kept::read(record, now));
        let mut world = World {
            turn: Turn::new(now, Purpose::SignIn),
            front: false,
            call: None,
            list_there: false,
            has_computers: false,
            after_all: None,
            clock_ahead: None,
            clock_sampled_at: None,
            name: PhoneName {
                shown: found.phone_name,
                is_empty: false,
            },
            unfinished: Vec::new(),
            listens: false,
        };
        let state = match (found.account, kept) {
            (Account::Joined { has_computers }, kept) => {
                world.has_computers = has_computers;
                State::SignedIn(match kept {
                    // It may well have been saved. With a computer there, nothing is worse than a wrong "didn't finish".
                    Some(Kept::PairingUsed { accepted: true, .. }) if has_computers => {
                        Pairing::None
                    }
                    Some(Kept::PairingUsed { name, .. }) => Pairing::interrupted(name),
                    // The library may have finished the joining only now.
                    Some(Kept::StoppedWaiting { ends }) => {
                        world.after_all = Some(ends);
                        Pairing::None
                    }
                    _ => Pairing::None,
                })
            }
            (Account::Waiting { code, since }, kept) => {
                let stopped = match kept {
                    Some(Kept::StoppedWaiting { ends }) => Some(ends),
                    _ => None,
                };
                Waiting::found(code, since, stopped, &world.turn).into()
            }
            // Whoever has begun to sign in anew goes on with that, whatever was given up before.
            (
                Account::None | Account::GivenUp(_),
                Some(Kept::Email {
                    address,
                    handle,
                    ends,
                    again,
                }),
            ) => EmailCode::new(address, handle, ends, again).into(),
            (
                Account::None | Account::GivenUp(_),
                Some(Kept::Browser {
                    way,
                    handle,
                    verifier,
                    ends,
                }),
            ) => SignIn::in_the_browser(way, handle, verifier, ends).into(),
            (Account::GivenUp(failure), _) => SignIn::because(entering::trouble(failure)).into(),
            (Account::None, Some(Kept::SignInUsed { .. })) => {
                SignIn::because(Trouble::Interrupted).into()
            }
            (
                Account::None,
                Some(Kept::PairingUsed { .. } | Kept::StoppedWaiting { .. }) | None,
            ) => SignIn::default().into(),
        };
        let mut joining = Self {
            state,
            world,
            offers: Offers::default(),
            kept: found.record,
        };
        let actions = joining.finish();
        (joining, actions)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        let turn = &mut self.world.turn;
        turn.now = Now {
            steady: turn.now.steady.max(now.steady),
            real: now.real,
        };
        if self.world.clock_sampled_at.is_some_and(|sampled| {
            let wall = turn.now.real.saturating_sub(sampled.real);
            let elapsed = turn.now.steady.saturating_sub(sampled.steady);
            wall.abs_diff(elapsed) >= SECOND as u64
        }) {
            self.world.clock_ahead = None;
            self.world.clock_sampled_at = None;
        }
        turn.is_tick = matches!(event, Event::Tick);
        self.take(event);
        self.finish()
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait
    /// for. Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.world.turn.wake
    }

    /// What the page shows now.
    pub fn page(&self) -> Page {
        match &self.state {
            State::SignIn(state) => state.page(&self.world.name),
            State::EmailCode(state) => state.page(),
            State::Entering(state) => state.page(),
            State::Waiting(state) => state.page(),
            State::SignedIn(pairing) => {
                let after_all = self.world.after_all.is_some();
                pairing.page(
                    self.world.has_computers,
                    after_all,
                    self.world.turn.language,
                )
            }
        }
    }

    /// The offer of a computer that has to be on the screen now, over whatever else is there.
    pub fn offer(&self) -> Option<OfferSheet> {
        self.offers.sheet(self.stage(), self.world.turn.language)
    }

    /// The computers that may have added this phone although their answer never came.
    pub fn unfinished(&self) -> &[Unfinished] {
        &self.world.unfinished
    }

    /// Whether something runs that needs the connections, also while the app is in the back for a moment: a pairing up to the first
    /// session with the computer, or an offer with the person's yes.
    pub fn is_pairing(&self) -> bool {
        self.offers.is_running()
            || matches!(self.page(), Page::Pairing { .. } | Page::Confirming { .. })
    }

    fn stage(&self) -> Stage {
        let is_open = match &self.state {
            State::SignedIn(pairing) => !matches!(pairing, Pairing::None),
            _ => true,
        };
        Stage {
            front: self.world.front,
            pairing_is_open: is_open,
        }
    }

    /// Whether the phone finished joining and can work with the account.
    pub fn has_joined(&self) -> bool {
        matches!(self.state, State::SignedIn(_))
    }

    /// Whether there is a device to remove, rather than a request to withdraw.
    pub fn can_leave(&self) -> bool {
        self.has_joined()
            || matches!(&self.state, State::Waiting(waiting) if waiting.was_approved())
    }

    /// The question to Android whose answer still counts. There is never more than one. Whatever Android shows for an earlier
    /// one can be closed.
    pub fn open_ask(&self) -> Option<AskId> {
        match &self.state {
            State::SignIn(state) => state.open_ask(),
            _ => None,
        }
    }

    fn take(&mut self, event: Event) {
        let stage = self.stage();
        // The library pairs with several computers now. Nobody can want another one: the sheet lies over everything.
        let is_free = !self.offers.is_running();
        let world = &mut self.world;
        match event {
            // What the person does.
            Event::SignIn(with) => {
                world.name.is_empty = false;
                if let State::EmailCode(_) = self.state {
                    self.state = SignIn::default().into();
                }
                if let State::SignIn(state) = &mut self.state {
                    state.begin(with, &mut world.turn);
                }
            }
            Event::SecondAccount(random) => {
                world.name.is_empty = false;
                if let State::SignIn(state) = &mut self.state {
                    state.begin_a_second_account(random, &mut world.turn);
                }
            }
            Event::EnterCode(code) => {
                if let State::EmailCode(state) = &mut self.state {
                    state.enter(&code, &mut world.turn);
                }
            }
            Event::SendAgain => {
                if let State::EmailCode(state) = &mut self.state {
                    state.send_again(&mut world.turn);
                }
            }
            Event::TryAgain => {
                if let State::Entering(state) = &mut self.state {
                    state.try_again(&world.turn);
                }
            }
            Event::StopWaiting => {
                if let State::Waiting(state) = &mut self.state {
                    state.stop(&world.turn);
                }
            }
            Event::Rename(typed) => {
                if let State::SignIn(_) = &self.state {
                    let cleaned = name::cleaned(&typed);
                    world.name.is_empty = cleaned.is_none();
                    if let Some(name) = cleaned.filter(|name| *name != world.name.shown) {
                        world.turn.act(Action::KeepName(name.clone()));
                        world.name.shown = name;
                    }
                }
            }
            Event::Scanned(text) => {
                if let State::SignedIn(pairing) = &mut self.state
                    && is_free
                {
                    // Whoever pairs the phone wants to have it in the account.
                    world.after_all = None;
                    pairing.scanned(text, &mut world.turn);
                }
            }
            Event::Confirm { computer, name } => {
                if let State::SignedIn(pairing) = &mut self.state
                    && is_free
                    && pairing.is_free()
                {
                    // The library has one place for both. An offer that nobody has answered comes again when this is over.
                    self.offers.drop_the_open(&mut world.turn);
                    world.after_all = None;
                    pairing.confirm(computer, name, &mut world.turn);
                }
            }
            Event::Compared { code, same } => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.compared(&code, same, &mut world.turn);
                }
            }
            Event::Stop => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.stop(&mut world.turn);
                }
            }
            Event::LookAgain(computer) => {
                if let State::SignedIn(pairing) = &mut self.state
                    && is_free
                {
                    let known = world.unfinished.iter().find(|its| its.computer == computer);
                    let name = known.map(|its| its.name.clone());
                    pairing.look_again(&computer, name, &mut world.turn);
                }
            }
            Event::AcceptOffer { offer, computers } => {
                (self.offers).accepted(offer, &computers, stage, &mut world.turn);
            }
            Event::CloseOffer(offer) => self.offers.closed(offer, stage, &mut world.turn),
            Event::PairItToo => {
                if let State::SignedIn(pairing) = &mut self.state
                    && is_free
                {
                    pairing.pair_it_too(&world.turn);
                }
            }
            Event::Accepted(yes) => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.accepted(yes, &mut world.turn);
                }
            }
            // Only the field for the name is closed.
            Event::Close if world.name.is_empty && matches!(self.state, State::SignIn(_)) => {
                world.name.is_empty = false;
            }
            Event::Close => self.change(|state, world| match state {
                State::SignIn(mut state) => {
                    state.close();
                    state.into()
                }
                State::EmailCode(state) => state.close().into(),
                State::Entering(state) => state.close(),
                // A request that is only forgotten here would still wait on the other devices.
                State::Waiting(state) => state.into(),
                State::SignedIn(mut pairing) => {
                    world.after_all = None;
                    pairing.close(&mut world.turn);
                    State::SignedIn(pairing)
                }
            }),

            Event::TookTooLong => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.took_too_long(&mut world.turn);
                }
                self.offers.took_too_long(&mut world.turn);
            }

            // Android and the account service.
            Event::Android(number, answer) => {
                if let State::SignIn(state) = &mut self.state {
                    state.android(number, answer, &mut world.turn);
                }
            }
            Event::Returned(address) => {
                if let State::SignIn(state) = &mut self.state {
                    state.returned(&address, &mut world.turn);
                }
            }
            Event::Answered(number, answer) => {
                // The time is right even in an answer that nobody waits for any more.
                if let Some(ahead) = answer.clock_ahead {
                    world.clock_ahead = Some(ahead);
                    world.clock_sampled_at = Some(world.turn.now);
                }
                if let Some(open) = self.open().filter(|open| open.number == number) {
                    let reply = service::read(open.route, &answer);
                    self.answered(reply);
                }
            }
            Event::NotAnswered(number) => {
                if self.open().is_some_and(|open| open.number == number) {
                    self.answered(Reply::Unanswered);
                }
            }
            Event::BlockedByProxy(number, why) => {
                if self.open().is_some_and(|open| open.number == number) {
                    self.answered(Reply::Proxy(why));
                }
            }

            // The library's joining.
            Event::Joined(number) => self.call_ended(number, CallResult::Joined),
            Event::Pending(number, pending) => {
                self.call_ended(number, CallResult::Pending(pending));
            }
            Event::NotJoined(number, failure) => {
                self.call_ended(number, CallResult::Not(failure));
            }
            Event::Withdrawn(number) => self.call_ended(number, CallResult::Withdrawn),
            Event::SignedOut(reason) => self.signed_out(reason.map(Trouble::Refused)),

            // The library's pairing, and the computers.
            Event::ListThere => world.list_there = true,
            Event::Computers { any } => world.has_computers = any,
            Event::CodeRead(number, read) => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.read(number, read, world);
                }
            }
            Event::Pairing(number, progress) => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.goes_on(number, progress, &mut world.turn);
                }
            }
            Event::PairingEnded(number, result) => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.result(number, result, world);
                }
            }
            Event::Confirming(number, progress) => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.confirming_goes_on(number, progress);
                }
            }
            Event::ConfirmingEnded(number, result) => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.confirming_ended(number, result, world);
                }
            }
            Event::LookedAgain(number, looked) => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.looked_again(number, looked, world);
                }
            }
            Event::Unfinished(all) => world.unfinished = all,
            Event::Offered(offer, what) => {
                if let State::SignedIn(_) = &self.state {
                    self.offers.came(offer, what, stage, &mut world.turn);
                } else {
                    world.turn.act(Action::DropOffer(offer));
                }
            }
            Event::OfferGoesOn(offer, news) => self.offers.goes_on(offer, &news),
            Event::OfferEnded(offer, news) => self.offers.ended(offer, &news, stage),
            Event::ProofRead(number, proof) => {
                if let State::SignedIn(pairing) = &mut self.state {
                    pairing.proof_read(number, proof);
                }
            }

            Event::Front => {
                if !std::mem::replace(&mut world.front, true)
                    && let State::Waiting(state) = &mut self.state
                {
                    state.came_back(&world.turn);
                }
            }
            Event::Back => {
                world.front = false;
                // Nobody reads it any more. Whatever has their yes goes on.
                self.offers.drop_the_open(&mut world.turn);
            }
            Event::Tick => {}
        }
    }

    /// Exchanges the state for the one that follows from it.
    fn change(&mut self, next: impl FnOnce(State, &mut World) -> State) {
        let state = std::mem::replace(&mut self.state, SignIn::default().into());
        self.state = next(state, &mut self.world);
    }

    /// The request that the account service hasn't answered yet. There is never more than one that counts.
    fn open(&self) -> Option<&Open> {
        match &self.state {
            State::SignIn(state) => state.open(),
            State::EmailCode(state) => state.open(),
            _ => None,
        }
    }

    fn answered(&mut self, reply: Reply) {
        self.change(|state, world| match state {
            State::SignIn(state) => {
                let step = state.answered(reply, &mut world.turn);
                State::after(step, &mut world.turn)
            }
            State::EmailCode(state) => {
                let step = state.answered(reply, &mut world.turn);
                State::after(step, &mut world.turn)
            }
            state => state,
        });
    }

    fn call_ended(&mut self, number: JoinId, result: CallResult) {
        let is_newest = self.world.call.as_ref();
        if is_newest.is_some_and(|call| call.number == number) {
            self.change(|state, world| entering::result(state, result, world));
        }
    }

    /// Says nothing new while the person is signing in anyway.
    fn signed_out(&mut self, why: Option<Trouble>) {
        match &mut self.state {
            State::SignedIn(pairing) => pairing.drop_all(&mut self.world.turn),
            State::Waiting(_) => {}
            State::SignIn(_) | State::EmailCode(_) | State::Entering(_) => return,
        }
        self.offers.drop_all(&mut self.world.turn);
        self.world.unfinished.clear();
        self.world.call = None;
        self.world.list_there = false;
        self.world.has_computers = false;
        self.world.after_all = None;
        self.state = why.map_or_else(SignIn::default, SignIn::because).into();
    }

    /// Does everything that is due, and sees that the record fits what is true now.
    fn finish(&mut self) -> Vec<Action> {
        // One thing that is due can lead to the next. The last look changes nothing, so its moment to wake up is right.
        loop {
            self.world.turn.wake = None;
            let mut has_changed = false;
            self.change(|state, world| {
                let (state, changed) = match state {
                    State::SignIn(state) => {
                        let (step, changed) = state.settle(&mut world.turn);
                        (State::after(step, &mut world.turn), changed)
                    }
                    State::EmailCode(state) => {
                        let (step, changed) = state.settle(&mut world.turn);
                        (State::after(step, &mut world.turn), changed)
                    }
                    State::Entering(state) => state.settle(world),
                    State::Waiting(state) => state.settle(world),
                    State::SignedIn(mut pairing) => {
                        let changed = pairing.settle(world);
                        (State::SignedIn(pairing), changed)
                    }
                };
                has_changed = changed;
                state
            });
            let stage = self.stage();
            has_changed |= self.offers.settle(stage, &mut self.world.turn);
            if !has_changed {
                break;
            }
        }
        // Only a paired computer can offer anything.
        let listens = self.has_joined() && self.world.has_computers && self.world.front;
        if std::mem::replace(&mut self.world.listens, listens) != listens {
            self.world.turn.act(Action::ListenForOffers(listens));
        }
        let mut actions = std::mem::take(&mut self.world.turn.actions);
        let kept = match &self.state {
            State::SignIn(state) => state.kept(),
            State::EmailCode(state) => Some(state.kept()),
            State::Entering(state) => Some(state.kept()),
            State::Waiting(state) => state.kept(),
            State::SignedIn(pairing) => pairing.kept().or_else(|| {
                let ends = self.world.after_all?;
                Some(Kept::StoppedWaiting { ends })
            }),
        }
        .map(|kept| kept.write());
        if kept != self.kept {
            // It comes first: as soon as the browser opens, the app may be gone.
            let action = kept.clone().map_or(Action::Forget, Action::Keep);
            actions.insert(0, action);
            self.kept = kept;
        }
        actions
    }
}
