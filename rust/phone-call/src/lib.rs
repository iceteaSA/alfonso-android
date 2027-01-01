//! A call with a Fonso: when it begins, what may leave the phone while it runs, and that it ends.
//!
//! The person taps the phone beside a Fonso's name and talks. A quick voice answers, and its sound comes straight from the
//! provider. The person's computer gives the permission, picks the model, asks the provider, and watches.
//!
//! [`Calls`] is a state machine without a connection, a clock, a thread, a storage, a sound or a sentence. It takes what the
//! person did, what Android, the provider and the computer said, and the time, and says what to do next. Its caller owns the rest.
//!
//! **Two things matter more than all others here:**
//!
//! 1. **Nothing leaves the phone that may not.** There's one answer to that, the [`Gate`], and it's shut unless everything is
//!    right: the provider has begun, Android has given the sound to this call, the microphone isn't muted, the camera is on, and the
//!    computer's permission holds. It also ends by itself.
//! 2. **Every call that may have reached a computer gets exactly one end,** because an open call costs money. The line of the end
//!    is on the storage before the computer is asked for the call, and it stays until the computer has taken the end. So the end
//!    goes out at the next start, too.
//!
//! # How it's used
//!
//! At its start the app gives the lines that the store has kept to [`Calls::start`]. From then on it calls [`Calls::handle`] with
//! each [`Event`] and the time, does the [`Action`]s in their order, and shows [`Calls::page`] when it differs from the last one. It
//! waits for the next event at most until [`Calls::wake_at`], and then sends [`Event::Tick`]. When Android has stopped the app for
//! a while, everything that waits is handled first and the `Tick` last.
//!
//! **Every call begins with a look at its route, and with nothing else.** The caller has said with [`Event::Agreed`] to which providers the
//! person has agreed. When the route goes to another one, [`Calls::needs_consent`] has the notice, and [`Event::AgreeToProvider`] lets the
//! call go on. The route is looked at once more after that, because the computer's setting can have changed below the notice.
//!
//! ```
//! use phone_call::{Action, Answer, CallNumber, Calls, ComputerId, Event, Gate, How, Now, Outcome, State, Why};
//!
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let (mut calls, actions) = Calls::start(&[], now);
//! assert!(actions.is_empty());
//! let computer = ComputerId(1);
//! calls.handle(Event::SessionUp(computer), now);
//! calls.handle(Event::Agreed("OpenAI".into()), now);
//!
//! // The computer says first who would speak.
//! let call = CallNumber(7);
//! let actions = calls.handle(Event::Call { call, computer, fonso: "fonso-1".into(), language: None }, now);
//! let [Action::Ask { ask, request, .. }] = &actions[..] else { panic!("only the route") };
//! assert_eq!(request.operation, "route.select");
//!
//! // The person has agreed to that provider, so Android gets ready: the microphone's permission and the foreground service.
//! let route = br#"{"result": {"decision_id": "d", "engine": {"provider": "openai", "module": "colliculus", "model": "m"}}}"#;
//! let actions = calls.handle(Event::Ended(*ask, Outcome::Ran(Answer::Body(route.to_vec()))), now);
//! assert_eq!(actions, [Action::Prepare(call)]);
//!
//! // Then the phone's offer and the permission, both at once.
//! let actions = calls.handle(Event::Ready(call), now);
//! let [Action::MakeOffer(..), Action::Ask { request: grant, .. }] = &actions[..] else {
//!     panic!("two things at once");
//! };
//! assert_eq!(grant.operation, "head_reader.grant");
//! assert_eq!(calls.gate(), Gate::SHUT);
//!
//! // The person has changed their mind. The computer hasn't been asked for the call yet, so there's no end to report. But the
//! // permission may have been given, so it's given back.
//! let actions = calls.handle(Event::HangUp(call), now);
//! let [Action::HangUp(_), Action::Ask { request, how: How::ChangeInTurn(_), .. }] = &actions[..] else {
//!     panic!("it's over at once");
//! };
//! assert_eq!(request.operation, "head_reader.end");
//! let State::Over { why, .. } = calls.page().unwrap().state else { panic!("it's over") };
//! assert_eq!(why, Why::HungUp);
//! ```
//!
//! # What the caller has to do
//!
//! - **Give each [`Action::Ask`] exactly one end,** and say [`Outcome::DidNotRun`] only when that's certain. With a wrong one the
//!   end of a call would be left out.
//! - **Send each question once.** Voice and Media lists `realtime.token` as a question, but it can begin a call that costs money. The
//!   repeats are made here, because each has to be the same to the last byte, and because after the last one an end is owed.
//! - **Hold the [`Gate`] against the steady clock itself.** Nobody else shuts it when this machine has no time.
//! - Count the app as in front for the links as long as [`Calls::talks_over`] names a computer, and keep the links to the computers
//!   of [`Calls::owes`] when the app goes to the back.
//! - Say with [`Event::CarriesGoogle`] whether a computer offers everything in [`NEEDED_FOR_GOOGLE`], as soon as its list of
//!   operations is known, and with [`Event::Clock`] how its clock stands against the steady one. Both also after a start of this
//!   machine, which has forgotten them.
//!
//! For a call with Google's voices, whoever holds the connection also has to
//!
//! - listen only to **the first channel with the name `events` that Google itself opens.** The one that the phone makes is only there
//!   for the offer. What Google says and what it's told goes over Google's.
//! - give each message of Google's exactly once and in its order: the cost of a call is in them.
//! - say [`Event::Closed`] only when the old connection is really closed, and nothing about it afterwards. Google ends a call as soon
//!   as a second connection to it comes.
//! - say [`Event::Told`] for a message as soon as the channel has taken it, and never for one that it hasn't: the machine gives that one
//!   again over the next connection.
//! - send the offer of an [`Action::Post`] once and to no other address.
//!
//! **What never goes into a log, a file or the text of an error:** a [`Message`], an [`Sdp`], an [`Address`], the parameters of a
//! [`Request`], the body of an [`Answer`] and the text of a [`Said`]. They hold what was said, what the voice wants to know, network
//! addresses, and with [`Address`] the pass to a running call. The `Debug` of everything here leaves all of that out, and an
//! [`EndLine`] and a [`Note`] never have any of it.
//!
//! For `realtime.tool_call` that holds for the client library, too, which writes the answers of changes down: its store leaves the
//! body of this one out from the start. An answer that is lost for that reason is [`Outcome::LeftOut`].
//!
//! # The way of a call
//!
//! There are two kinds of calls, and the person sees no difference. With OpenAI's voices ([`Kind::OpenAi`]) the computer listens in,
//! and the phone carries sound and pictures. With Google's ([`Kind::Google`]) only the phone is connected, so it also carries what
//! the voice asks, what it's told, what was said and what it costs. The provider's name in the answer to `route.select` says which
//! kind is asked for. If that was wrong, the computer names the right one. When this provider has it, it's asked once more. Otherwise the
//! voice would go to somebody else, so the route is selected once more and looked at like the first one: with the person's yes to its
//! provider the call goes on, and without one Android lets go of it and the notice comes. When it names the provider once more whose kind the
//! computer has just contradicted, the call ends.
//!
//! | Step | It waits for | What ends it there |
//! |---|---|---|
//! | the route | the computer's choice | a refusal, 20 seconds, a computer that lacks what Google needs |
//! | the notice, when the person hasn't agreed to this provider yet | [`Event::AgreeToProvider`], and then the route once more | [`Event::DiscardSelection`] |
//! | Android gets ready | [`Event::Ready`] | the microphone isn't allowed, Android refuses |
//! | permission and an offer for OpenAI, at once | the first, and the offer if it's needed | a refusal, 20 seconds; the notice, when the first choice is over and the new one is for a provider without a yes |
//! | the line of the end is written | [`Event::LineStored`] | the storage fails |
//! | the token | OpenAI's answer, or a pass for Google | a refusal, three tries, 110 seconds |
//! | **OpenAI:** the connection goes up | the provider's `session.started` | 15 seconds |
//! | **Google:** the first offer is thrown away, a second one goes to Google | [`Event::Closed`], [`Event::Offer`], [`Event::Posted`], and Google's `interaction.connected` | anything that fails, 15 seconds for all of it |
//! | **Google:** the computer notes that the call has begun | the answer to `realtime.call_started` | a refusal, three tries, 15 seconds |
//! | it runs | | everything in [`Why`] |
//! | **Google:** the farewell, when everything else is over already | Google's last count | 3 seconds, the end of the pass, the next call |
//!
//! In each step the person can hang up, and the permission is renewed every minute; for Google also the pass, about every half
//! minute. When the call never ran, the permission is given back. When the token may have reached the computer, the end is reported,
//! also when the computer has refused it.
//!
//! What a call with Google's voices does while it runs:
//!
//! - **A lost connection is made again,** three times within 30 seconds at most. The gate is shut meanwhile, and the camera needs a
//!   tap afterwards.
//! - **Each question of the voice gets one answer within 15 seconds,** from the computer or from the phone.
//! - **What was said and what it costs goes to the computer in numbered reports.** One is sent until it's taken, and never changes.
//!   The last ones go with the end, as long as the pass holds. They're only in memory.
//! - **What the person said is passed on only when it's whole:** `hand_off` waits until every line that began before it is finished
//!   and taken, and it isn't sent when one of them was lost.
//!
//! # The way through the crate
//!
//! `events` is what goes in and out, `page` what is shown and why a call is over, `gate` what may leave the phone, and `offered`
//! whether the phone stands beside a name. `machine` joins everything, and `call` is the one call, with all that both kinds have in
//! common. `google` is what only one with Google's voices has. `permission`, `watch`, `camera`, `words` and `owed` are parts of a
//! call, and `errand` is what they have in common: something that is asked until there's an answer. `wire` reads and writes what
//! goes between the phone and the computer, and `provider` what OpenAI says. `limits` has every span of time.

mod call;
mod camera;
mod errand;
mod events;
mod gate;
mod google;
mod limits;
mod machine;
mod offered;
mod owed;
mod page;
mod permission;
mod provider;
mod turn;
mod watch;
mod wire;
mod words;

pub use events::{
    Action, Address, Answer, AskId, CallNumber, CameraId, CameraTrouble, CloseId, ComputerId,
    EndLine, Event, Hindrance, How, Kind, Language, Lens, Message, Millis, Note, Notice, Now,
    Outcome, PostId, Request, SayId, Sdp, Side, WatchId,
};
pub use gate::Gate;
pub use limits::HEARD;
pub use machine::Calls;
pub use offered::{Facts, NEEDED, NEEDED_FOR_GOOGLE, NotOffered, Place};
pub use page::{CameraPage, Doing, Page, State, Why};
pub use words::Said;
