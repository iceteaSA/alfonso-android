//! Calls with a Fonso: from the tap on the phone beside its name until the computer knows that the call is over.
//!
//! `phone_call` decides everything, and there's one [`Calls`] for the life of a core. This module carries between it and the rest of the
//! loop, as `voicing` does for what the person says into a field. A call isn't bound to a page: it goes on while the person reads another
//! chat, so every page can show the way back to it, see [`CallsFacts`].
//!
//! | From | To | Rule |
//! |---|---|---|
//! | the person | `phone_call` | as [`OnCall`], with a reply. A call that an earlier core has heard of doesn't begin any more |
//! | the storage | `phone_call` | the companies to which the person has agreed. A call that goes to another one waits for the yes to `consent` |
//! | Android | `phone_call` | as [`CallReport`], without a reply. No other core ever gets it, because the call ends with its core |
//! | `phone_call`: what Android does | Android | as [`CallOrder`], each once and in their order |
//! | the start of a core | Android | [`CallOrder::HangUpAll`], before anything else |
//! | `phone_call`: `Ask` as a question | the driver, as a look | sent once. Whoever asks again is `phone_call` |
//! | `Ask` as a change | the driver | the permissions of one Fonso one after the other, everything else at once |
//! | `Post` | the driver | once, to an address that nobody else hears of |
//! | `OpenWatch` | the driver, as a watch of a chat | one for the session that is there |
//! | `StoreLine`, `DeleteLine` | the storage | in the order given |
//! | sessions, what a computer offers, its clock | `phone_call` | each when it's new |
//! | `talks_over`, `owes` | `doing` | which computers stay connected when the app goes to the back |
//! | a call that begins | `voicing` | a recording that runs is cut off, and Android gets the call when the recorder is off |
//!
//! **Nothing of what is said on a call gets into a file or a record.** What is on its way to the page, the driver or Android is in types
//! whose `Debug` leaves it out.
//!
//! `border` has what goes between the core and Kotlin, `consent` the question before the first call with a provider, `storing` the storage's part, and `carrying` the loop's.

mod border;
pub(crate) mod carrying;
pub(crate) mod consent;
pub(crate) mod storing;

use std::collections::BTreeMap;

use phone_call::{
    Action, Answer as Theirs, AskId, CallNumber as Number, Calls, ComputerId, EndLine, Event, How,
    Now, Outcome, PostId, Request, State, WatchId, Why,
};
use phone_changes::{Answer, Order as Sequence};
use phone_devices::Private;
use phone_feature::Facts;
use phone_feature::causes::{KnownNames, Language};
use phone_store::KeptCallEnd;
use phone_views::{ApprovalKey, ComputerKey, FonsoId, Millis};
use serde::Serialize;

use crate::calls::Call;
use crate::chatting::{ChatOrder, ChatRefusal, ChatReport};
use crate::driver::{
    ChangeEnd, ChangeNumber, LookNumber, Order, PostNumber, SessionId, UnknownCause,
};
use crate::kotlin::Note;

pub use border::{CallConsent, CallNumber, CallOrder, CallPage, CallReport, CallsFacts, OnCall};
use consent::Consent;
use storing::CallJob;

/// The first number that is given to a question to a computer here. Every part of the loop numbers its own questions, and the answers come
/// back with nothing but the number. So each part begins far from the others: `commanding` at `1 << 61`, `documents` at `1 << 62`.
const FIRST: u64 = 3 << 60;

/// Something that somebody else has to do.
pub(crate) enum ToDo {
    Order(Order),
    Look {
        look: LookNumber,
        computer: ComputerKey,
        request: Request,
        time: Millis,
    },
    Job(CallJob),
    Android(CallOrder),
    Note(Note),
}

/// What a computer offers in a session, as far as calls need it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Offered {
    /// Everything that a call needs.
    pub calls: bool,
    /// What one with Google's voices needs besides, if it's known in this session whether that's there.
    pub google: Option<bool>,
}

/// How a paired computer stands now.
pub(crate) struct SeenComputer {
    pub number: u32,
    pub key: ComputerKey,
    pub session: Option<SessionId>,
    pub offered: Offered,
    /// How far its clock is ahead of the steady one, if it has said its time.
    pub ahead: Option<Millis>,
}

/// A call that Android doesn't know yet, because the recorder still has the microphone.
struct Held {
    call: Number,
    order: CallOrder,
}

/// See the head of this module.
pub(crate) struct Calling {
    calls: Calls,
    consent: Consent,
    computers: Vec<SeenComputer>,
    /// The state of the offers that `computers` was made with.
    offers_revision: u64,
    /// The questions and changes that are out.
    asks: BTreeMap<u64, AskId>,
    /// The first look that may have sent a token, and whether it included the language.
    token_language: Option<(LookNumber, bool)>,
    /// The watches that are open, each with its computer.
    watches: BTreeMap<u64, (WatchId, ComputerId)>,
    posts: BTreeMap<u64, PostId>,
    last: u64,
    /// With whom the last call is or was, for the page and for Android's notification.
    with: Option<(Number, FonsoId, Option<String>)>,
    held: Option<Held>,
    /// The page of the call is on the screen, by the word of the app.
    is_shown: bool,
    in_front: bool,
    /// What the rules have heard of both.
    is_seen: bool,
    /// What has to be said to the rules as soon as they have said everything themselves.
    waits: Vec<Event>,
    list: Vec<ToDo>,
    now: Now,
}

/// The number of a call in the id that it has at the computer and on the storage.
fn number_of(id: &str) -> Option<Number> {
    let digits = id.strip_prefix("phone-call-")?;
    let number = u128::from_str_radix(digits, 16).ok().map(Number)?;
    (number.id() == id).then_some(number)
}

fn outcome(answer: Answer) -> Outcome {
    Outcome::Ran(match answer {
        Answer::Body(body) => Theirs::Body(body),
        Answer::Refused { code, detail, .. } => Theirs::Refused { code, detail },
    })
}

impl Calling {
    /// Goes on with the ends that the last core has left. Only the computers that are paired still can hear of them.
    ///
    /// `agreed` are the companies to which the person's voice may go, by the storage.
    pub fn start(
        ends: Vec<KeptCallEnd>,
        agreed: Vec<String>,
        paired: &[(u32, ComputerKey)],
        now: Now,
    ) -> Self {
        let mut list = Vec::new();
        let mut lines = Vec::new();
        for end in ends {
            let computer = paired.iter().find(|(_, key)| *key == end.computer);
            match number_of(&end.call).zip(computer) {
                Some((call, (computer, _))) => lines.push(EndLine {
                    call,
                    computer: ComputerId(*computer),
                    content: end.content,
                    since: end.since,
                }),
                None => list.push(ToDo::Job(CallJob::Forget(end.call))),
            }
        }
        let (calls, actions) = Calls::start(&lines, now);
        let mut its = Self {
            calls,
            consent: Consent::default(),
            computers: Vec::new(),
            offers_revision: 0,
            asks: BTreeMap::new(),
            token_language: None,
            watches: BTreeMap::new(),
            posts: BTreeMap::new(),
            last: FIRST,
            with: None,
            held: None,
            is_shown: false,
            in_front: false,
            is_seen: false,
            waits: Vec::new(),
            list,
            now,
        };
        its.do_all(actions);
        for provider in agreed {
            its.tell(Event::Agreed(provider));
        }
        its
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.calls.wake_at()
    }

    /// Nothing but the time has come.
    pub fn tick(&mut self, now: Now) {
        self.now = now;
        if self.wake_at().is_some_and(|at| at <= now.steady) {
            self.tell(Event::Tick);
        }
    }

    // What the others have to know

    /// The computer of the call that is being made or runs.
    pub fn talks_over(&self) -> Option<u32> {
        self.calls.talks_over().map(|its| its.0)
    }

    /// The computers that have to hear of an end.
    pub fn owes(&self) -> Vec<u32> {
        self.calls.owes().into_iter().map(|its| its.0).collect()
    }

    /// Whether a call with a Fonso on this computer could begin now.
    fn takes_calls(&self, computer: &SeenComputer) -> bool {
        let facts = phone_call::Facts {
            computer: ComputerId(computer.number),
            place: phone_call::Place::Here,
            has_operations: computer.offered.calls,
            // Without one the whole list is empty, see `facts`.
            has_microphone: true,
            // A call that begins cuts a recording off, so the button stays.
            is_recording: false,
        };
        self.calls.offered(&facts).is_ok()
    }

    /// Where a call can begin now.
    pub fn open_computers(&self) -> Vec<ComputerKey> {
        let open = self.computers.iter().filter(|its| self.takes_calls(its));
        open.map(|its| its.key.clone()).collect()
    }

    pub fn page(&self, facts: &Facts, language: Language) -> Option<CallPage> {
        let page = self.calls.page()?;
        let (_, fonso, name) = self.with.as_ref().filter(|(call, ..)| *call == page.call)?;
        let computer = self.key_of(page.computer);
        let trouble = computer.as_ref().and_then(|computer| {
            let names = KnownNames::new(facts, computer);
            let mut view = names.view(phone_wire::services::COLLICULUS);
            view.language = language;
            view.fonso = Some(fonso.as_str());
            page.trouble(&view)
        });
        // A card about a spending limit can only be answered on the computer of the call, and there only while it is paired.
        let card = match &page.state {
            State::Over {
                why: Why::SpendLimit { card: Some(id) },
                ..
            } => computer.as_ref().map(|computer| ApprovalKey {
                computer: computer.clone(),
                id: id.as_str().into(),
            }),
            _ => None,
        };
        Some(CallPage {
            call: page.call.into(),
            fonso: fonso.clone(),
            name: name.clone(),
            computer,
            card,
            trouble,
            state: page.state,
            face: phone_views::Face::default(),
            is_muted: page.is_muted,
            is_on_hold: page.is_on_hold,
            camera: page.camera,
            said: page.said,
            doing: page.doing,
            is_connecting_again: page.is_connecting_again,
            closes_by_itself: page.closes_by_itself,
            can_try_again: page.can_try_again,
        })
    }

    /// The Fonso on the page of a call while that page is on the screen, by the word of the app. `None` when no call page is
    /// open on it.
    pub fn shown_fonso(&self) -> Option<FonsoId> {
        // The connecting page reuses the portrait it already has until it's certain that the voice may go where the route leads.
        if !self.is_shown || self.calls.is_routing() {
            return None;
        }
        let page = self.calls.page()?;
        let (_, fonso, _) = self.with.as_ref().filter(|(call, ..)| *call == page.call)?;
        Some(fonso.clone())
    }

    /// `None` when it isn't paired any more.
    fn key_of(&self, computer: ComputerId) -> Option<ComputerKey> {
        let its = self.computers.iter().find(|its| its.number == computer.0);
        its.map(|its| its.key.clone())
    }

    fn session_with(&self, computer: ComputerId) -> Option<SessionId> {
        let its = self.computers.iter().find(|its| its.number == computer.0);
        its?.session
    }

    // The person and Android

    /// The person calls this Fonso, which is on this computer. Says whether there's a call with this number now.
    pub fn begins(
        &mut self,
        call: CallNumber,
        fonso: FonsoId,
        name: Option<String>,
        on: u32,
        chosen: Option<FonsoId>,
        language: Option<phone_call::Language>,
    ) -> bool {
        if self
            .calls
            .selecting()
            .is_some_and(|(number, _)| number == Number::from(call))
        {
            return false;
        }
        self.discards_selection();
        if self.calls.talks_over().is_some() {
            return false;
        }
        let call = Number::from(call);
        let before = self.with.replace((call, fonso.clone(), name));
        let computer = ComputerId(on);
        self.consent.chosen = chosen;
        self.tell(Event::Call {
            call,
            computer,
            fonso: fonso.as_str().to_owned(),
            language,
        });
        let has_begun = self.calls.page().is_some_and(|page| page.call == call);
        if !has_begun {
            self.with = before;
        } else {
            self.token_language = None;
        }
        has_begun
    }

    /// Whether this very question stands on the screen: about this call and this provider.
    fn asks_about(&self, call: CallNumber, provider: &str) -> bool {
        let asks = self.calls.needs_consent();
        asks.is_some_and(|its| its.call == call.into() && its.provider == provider)
    }

    pub fn agrees(&mut self, call: CallNumber, provider: &str) -> bool {
        let is_asked = self.asks_about(call, provider);
        if is_asked {
            self.tell(Event::AgreeToProvider(call.into(), provider.to_owned()));
        }
        is_asked
    }

    pub fn on_call(&mut self, call: CallNumber, input: OnCall) {
        if matches!(&input, OnCall::Decline(provider) if !self.asks_about(call, provider)) {
            return;
        }
        let call = Number::from(call);
        self.tell(match input {
            // These have a way of their own, because a computer belongs to them.
            OnCall::Begin { .. } | OnCall::Agree(_) => return,
            OnCall::Decline(_) | OnCall::NotNow => Event::DiscardSelection(call),
            OnCall::HangUp => Event::HangUp(call),
            OnCall::Mute(is_muted) => Event::Mute(call, is_muted),
            OnCall::Resume => Event::Resume(call),
            OnCall::Camera(is_on) => Event::Camera(call, is_on),
            OnCall::TurnCamera => Event::TurnCamera(call),
            OnCall::Close => Event::Close(call),
        });
    }

    pub fn reports(&mut self, report: CallReport) {
        self.tell(match report {
            CallReport::Shown(is_shown) => {
                self.is_shown = is_shown;
                return self.looks_who_sees_it();
            }
            CallReport::Ready(call) => Event::Ready(call.into()),
            CallReport::NotReady(call, hindrance) => Event::NotReady(call.into(), hindrance),
            CallReport::Offer(call, offer) => Event::Offer(call.into(), offer),
            CallReport::Active(call) => Event::Active(call.into()),
            CallReport::OnHold(call) => Event::OnHold(call.into()),
            CallReport::Lost(call) => Event::Lost(call.into()),
            CallReport::SoundFailed(call) => Event::SoundFailed(call.into()),
            CallReport::Provider(call, message) => Event::Provider(call.into(), message),
            CallReport::Closed(close) => Event::Closed(close),
            CallReport::Told(say) => Event::Told(say),
            CallReport::Heard(call, side) => Event::Heard(call.into(), side),
            CallReport::CameraOn(camera) => Event::CameraOn(camera),
            CallReport::CameraOff(camera, trouble) => Event::CameraOff(camera, trouble),
            CallReport::Mute(call, is_muted) => Event::Mute(call.into(), is_muted),
            CallReport::HangUp(call) => Event::HangUp(call.into()),
        });
    }

    /// Whether the app is in front. Behind another app nobody sees the page of the call, whatever was said of it last.
    pub fn is_in_front(&mut self, in_front: bool) {
        self.in_front = in_front;
        if !in_front {
            self.discards_selection();
        }
        self.looks_who_sees_it();
    }

    fn looks_who_sees_it(&mut self) {
        let is_seen = self.is_shown && self.in_front;
        if std::mem::replace(&mut self.is_seen, is_seen) != is_seen {
            self.tell(Event::Seen(is_seen));
        }
    }

    /// The call that is being made or runs is over, because the person takes the phone or this computer away.
    pub fn hangs_up(&mut self, on: Option<u32>) {
        let is_its = self
            .talks_over()
            .filter(|its| on.is_none_or(|on| on == *its));
        if let (Some(_), Some(page)) = (is_its, self.calls.page()) {
            self.tell(Event::HangUp(page.call));
        }
    }

    /// The phone has left its account, and nobody can tell a computer anything any more.
    pub fn is_over(&mut self) {
        for its in std::mem::take(&mut self.computers) {
            self.tell(Event::Unpaired(ComputerId(its.number)));
        }
        self.held = None;
        self.act(ToDo::Android(CallOrder::HangUpAll));
    }

    /// The recorder doesn't have the microphone any more. Until then no call opens it.
    pub fn microphone_is_free(&mut self) {
        if let Some(held) = self.held.take() {
            self.act(ToDo::Android(held.order));
        }
    }

    // The computers

    /// What was found out about the offers of this session, if nothing about any offers is new since. The loop asks after each of its turns.
    pub fn knows_offers(&self, session: Option<SessionId>, revision: u64) -> Option<Offered> {
        let same = self.computers.iter().find(|its| its.session == session);
        same.filter(|_| self.offers_revision == revision)
            .map(|its| its.offered)
    }

    /// The computers as they are now, made from the offers in this state.
    pub fn sees(&mut self, seen: Vec<SeenComputer>, offers_revision: u64) {
        self.offers_revision = offers_revision;
        let before = std::mem::replace(&mut self.computers, seen);
        for gone in &before {
            // One that was paired once more has another number, and nothing of the old pairing counts.
            if !self.computers.iter().any(|its| its.number == gone.number) {
                self.tell(Event::Unpaired(ComputerId(gone.number)));
            }
        }
        let mut news = Vec::new();
        for its in &self.computers {
            let known = before.iter().find(|known| known.number == its.number);
            let computer = ComputerId(its.number);
            let session = known.and_then(|known| known.session);
            if session != its.session {
                if session.is_some() {
                    news.push(Event::SessionDown(computer));
                }
                if its.session.is_some() {
                    news.push(Event::SessionUp(computer));
                }
            }
            let carries = known.and_then(|known| known.offered.google);
            if let Some(now) = its.offered.google.filter(|now| carries != Some(*now)) {
                news.push(Event::CarriesGoogle(computer, now));
            }
            let ahead = known.and_then(|known| known.ahead);
            if let Some(now) = its.ahead.filter(|now| ahead != Some(*now)) {
                news.push(Event::Clock(computer, now));
            }
        }
        for event in news {
            if let Event::SessionDown(computer) = event {
                // They have ended with it, and nobody says so for each.
                self.watches.retain(|_, (_, on)| *on != computer);
            }
            self.tell(event);
        }
    }

    // What comes back

    /// Whether this number was given out here.
    pub fn has_asked(&self, number: u64) -> bool {
        (FIRST..=self.last).contains(&number)
    }

    pub fn is_its_watch(&self, report: &ChatReport) -> bool {
        self.has_asked(report.number().0)
    }

    /// A question has ended. The service has answered, or nobody knows whether it has heard it.
    pub fn looked(&mut self, look: LookNumber, answer: Option<Answer>) {
        self.has_ended(look.0, answer.map_or(Outcome::Unknown, outcome));
    }

    pub fn look_was_not_sent(&mut self, look: LookNumber) {
        if self.asks.contains_key(&look.0)
            && self.token_language.is_some_and(|(first, _)| first == look)
        {
            self.token_language = None;
        }
        self.has_ended(look.0, Outcome::DidNotRun);
    }

    /// A retry must keep its first shape unless the driver knows that nothing went out.
    pub fn token_language(&mut self, look: LookNumber, can_send: bool) -> bool {
        self.token_language.get_or_insert((look, can_send)).1
    }

    pub fn change_ended(&mut self, change: ChangeNumber, end: ChangeEnd) {
        self.has_ended(
            change.0,
            match end {
                ChangeEnd::Ran(answer) => outcome(answer),
                ChangeEnd::DidNotRun(_) => Outcome::DidNotRun,
                ChangeEnd::Unknown(UnknownCause::AnswerLeftOut) => Outcome::LeftOut,
                ChangeEnd::Unknown(_) => Outcome::Unknown,
            },
        );
    }

    /// Nobody could take this question, so it surely hasn't left.
    pub fn was_not_taken(&mut self, order: &Order) {
        match order {
            Order::Look { look, .. } | Order::LookInSession { look, .. } => {
                self.look_was_not_sent(*look);
            }
            Order::Change { change, .. } => self.has_ended(change.0, Outcome::DidNotRun),
            Order::Post { post, .. } => self.posted(*post, None),
            Order::Chat(ChatOrder::Watch { number, .. }) => {
                if let Some((watch, _)) = self.watches.remove(&number.0) {
                    self.tell(Event::WatchEnded(watch, None));
                }
            }
            _ => {}
        }
    }

    fn has_ended(&mut self, number: u64, outcome: Outcome) {
        if let Some(ask) = self.asks.remove(&number) {
            self.tell(Event::Ended(ask, outcome));
        }
    }

    pub fn posted(&mut self, post: PostNumber, answer: Option<Private<Vec<u8>>>) {
        if let Some(post) = self.posts.remove(&post.0) {
            let answer = answer.map(|Private(body)| phone_call::Message(body));
            self.tell(Event::Posted(post, answer));
        }
    }

    pub fn watch_says(&mut self, report: ChatReport) {
        let number = report.number().0;
        let Some((watch, _)) = self.watches.get(&number).copied() else {
            return;
        };
        let event = match report {
            ChatReport::Notice(_, body) => Event::Watched(watch, phone_call::Message(body)),
            ChatReport::WatchEnded(_, end) => {
                self.watches.remove(&number);
                let code = match end {
                    Err(ChatRefusal::Service { code, .. }) => Some(code),
                    Ok(()) | Err(ChatRefusal::WayLost(_) | ChatRefusal::NotThere { .. }) => None,
                };
                Event::WatchEnded(watch, code)
            }
            ChatReport::WatchStands(_)
            | ChatReport::Answered(..)
            | ChatReport::TooSlow(_)
            | ChatReport::DidNotRun(_) => return,
        };
        self.tell(event);
    }

    /// The storage has written the line of this call, or couldn't.
    pub fn line_was_kept(&mut self, call: Number, is_kept: bool) {
        self.tell(match is_kept {
            true => Event::LineStored(call),
            false => Event::LineNotStored(call),
        });
    }

    // `phone_call`

    /// What has to be done since the last call.
    pub fn take(&mut self) -> Vec<ToDo> {
        std::mem::take(&mut self.list)
    }

    fn act(&mut self, what: ToDo) {
        self.list.push(what);
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    fn tell(&mut self, event: Event) {
        self.waits.push(event);
        while !self.waits.is_empty() {
            let event = self.waits.remove(0);
            let actions = self.calls.handle(event, self.now);
            self.do_all(actions);
        }
        // Also a call that Android has can come back to the question, when the computer chooses once more.
        if self.calls.talks_over().is_none() {
            self.consent.chosen = None;
        }
        if self.calls.page().is_none() {
            self.with = None;
        }
    }

    fn do_all(&mut self, actions: Vec<Action>) {
        for action in actions {
            self.does(action);
        }
    }

    fn does(&mut self, action: Action) {
        let order = match action {
            Action::Prepare(call) => {
                let with = self.with.as_ref().filter(|(its, ..)| *its == call);
                let Some((_, fonso, name)) = with else {
                    return;
                };
                let order = CallOrder::Prepare {
                    call: call.into(),
                    fonso: fonso.clone(),
                    name: name.clone(),
                };
                // The loop says whether the microphone is free, in the same turn.
                self.held = Some(Held { call, order });
                return;
            }
            Action::HangUp(call) | Action::Farewell(call)
                if self.held.take_if(|held| held.call == call).is_some() =>
            {
                // Android has never heard of it.
                return;
            }
            Action::Ask {
                ask,
                computer,
                request,
                how,
                time,
            } => return self.asks(ask, computer, request, how, time),
            Action::Forget(ask) => {
                let number = self.asks.iter().find(|(_, its)| **its == ask);
                if let Some(number) = number.map(|(number, _)| *number) {
                    self.asks.remove(&number);
                    self.act(ToDo::Order(Order::ForgetLook(LookNumber(number))));
                }
                return;
            }
            Action::OpenWatch {
                watch,
                computer,
                request,
            } => return self.opens_a_watch(watch, computer, request),
            Action::CloseWatch(watch) => {
                let number = self.watches.iter().find(|(_, (its, _))| *its == watch);
                if let Some(number) = number.map(|(number, _)| *number) {
                    self.watches.remove(&number);
                    let close = ChatOrder::Close(phone_chat::Number(number));
                    self.act(ToDo::Order(Order::Chat(close)));
                }
                return;
            }
            Action::Post {
                post,
                address,
                offer,
                ..
            } => {
                #[derive(Serialize)]
                struct Body<'a> {
                    offer_sdp: &'a str,
                }
                let body = serde_json::to_vec(&Body {
                    offer_sdp: &offer.0,
                });
                let number = self.next();
                self.posts.insert(number, post);
                self.act(ToDo::Order(Order::Post {
                    post: PostNumber(number),
                    address: Private(address.0),
                    body: Private(body.expect("a text can be written")),
                }));
                return;
            }
            Action::StoreLine(line) => {
                let job = match self.key_of(line.computer) {
                    Some(computer) => CallJob::Keep(
                        line.call,
                        KeptCallEnd {
                            call: line.call.id(),
                            computer,
                            content: line.content,
                            since: line.since,
                        },
                    ),
                    // It was unpaired a moment ago, and the call can't begin there.
                    None => return self.waits.push(Event::LineNotStored(line.call)),
                };
                return self.act(ToDo::Job(job));
            }
            Action::DeleteLine(call) => return self.act(ToDo::Job(CallJob::Forget(call.id()))),
            Action::Note(note) => return self.act(ToDo::Note(Note::Call(note))),

            Action::Gate(gate) => CallOrder::Gate {
                call: gate.call.map(Into::into),
                sound: gate.sound,
                picture: gate.picture,
                until: gate.until,
            },
            Action::MakeOffer(call, kind) => CallOrder::MakeOffer(call.into(), kind),
            Action::Close(call, close) => CallOrder::Close(call.into(), close),
            Action::Say { call, say, message } => CallOrder::Say {
                call: call.into(),
                say,
                message,
            },
            Action::Connect(call, answer) => CallOrder::Connect(call.into(), answer),
            Action::Activate(call) => CallOrder::Activate(call.into()),
            Action::StartCamera { call, camera, lens } => CallOrder::StartCamera {
                call: call.into(),
                camera,
                lens,
            },
            Action::StopCamera(call) => CallOrder::StopCamera(call.into()),
            Action::Farewell(call) => CallOrder::Farewell(call.into()),
            Action::HangUp(call) => CallOrder::HangUp(call.into()),
        };
        self.act(ToDo::Android(order));
    }

    fn asks(&mut self, ask: AskId, computer: ComputerId, request: Request, how: How, time: Millis) {
        let Some(computer) = self.key_of(computer) else {
            return self.waits.push(Event::Ended(ask, Outcome::DidNotRun));
        };
        let number = self.next();
        self.asks.insert(number, ask);
        let sequence = match how {
            How::Question => {
                return self.act(ToDo::Look {
                    look: LookNumber(number),
                    computer,
                    request,
                    time,
                });
            }
            How::Change => Sequence::Now,
            How::ChangeInTurn(name) => Sequence::call_permission(&name),
        };
        self.act(ToDo::Order(Order::Change {
            report_handoff: false,
            session: None,
            change: ChangeNumber(number),
            computer,
            sequence,
            call: call_of(request),
            piece: None,
            time,
        }));
    }

    fn opens_a_watch(&mut self, watch: WatchId, on: ComputerId, request: Request) {
        let Some((computer, session)) = self.key_of(on).zip(self.session_with(on)) else {
            return self.waits.push(Event::WatchEnded(watch, None));
        };
        let number = self.next();
        self.watches.insert(number, (watch, on));
        self.act(ToDo::Order(Order::Chat(ChatOrder::Watch {
            number: phone_chat::Number(number),
            computer,
            session,
            call: call_of(request),
        })));
    }
}

fn call_of(request: Request) -> Call {
    Call {
        service: request.service,
        operation: request.operation,
        params: request.params,
    }
}
