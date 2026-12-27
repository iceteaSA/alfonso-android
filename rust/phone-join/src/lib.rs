//! The first minutes with the app: signing in to the account, joining it with this phone, and pairing the phone with a
//! computer: by a scanned code, by a code that is compared with another computer, or with several at once when a paired one
//! offers it.
//!
//! [`Joining`] is a state machine without a connection, a clock, a thread or a file. It takes what the person did, what
//! came back and the time, and says what to do next and what the page shows. Its caller owns the rest.
//!
//! # How it's used
//!
//! At its start the app gives what it has kept to [`Joining::start`]. From then on it calls [`Joining::handle`] with
//! each [`Event`] and the time, does the [`Action`]s in their order, and shows [`Joining::page`] when it differs from
//! the last one. It waits for the next event at most until [`Joining::wake_at`], and then sends [`Event::Tick`]. When
//! Android has stopped the app for a while, everything that waits is handled first and the `Tick` last.
//!
//! ```
//! use phone_join::{Account, Action, Address, Event, Found, Joining, Now, Page, SignInWith};
//!
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let phone_name = "Mina's phone".to_owned();
//! let found = Found { record: None, account: Account::None, phone_name };
//! let (mut joining, actions) = Joining::start(found, now);
//! assert!(actions.is_empty());
//!
//! let address = Address::new("somebody@example.test");
//! let actions = joining.handle(Event::SignIn(SignInWith::Email(address)), now);
//! let Action::Send(request) = &actions[0] else {
//!     panic!("it asks for a mail");
//! };
//! assert_eq!(request.route.path(), "/v1/login/email/start");
//! // Without an answer it would give up after half a minute.
//! assert_eq!(joining.wake_at(), Some(30_000));
//!
//! joining.handle(Event::NotAnswered(request.number), now);
//! assert!(matches!(joining.page(), Page::SignIn { trouble: Some(_), .. }));
//! ```
//!
//! # The rules in short
//!
//! - **Whatever can come back late has a number.** What comes for an old number does nothing.
//! - **The browser's return has none,** because it may come to a new process. It counts only with the handle of the open
//!   attempt, and the secret that stayed on the phone finishes the sign-in. When nothing is open and nothing else is told, the
//!   page says that the sign-in was [interrupted](Trouble::Interrupted).
//! - **Nobody opens a second account by accident.** When the address has one already, the service says so in the place of an end, and only
//!   [`Event::SecondAccount`] goes on all the same, for one attempt.
//! - **A computer is saved only after the person's yes** on the page that asks for it. Everything else, an end of the app
//!   included, saves nothing.
//! - **Only one pairing runs at a time,** whichever way it began. A code and a comparison share one place in `pairing`, and while an
//!   offer runs neither can begin.
//! - **After the person's word that the codes are the same,** nothing says that the computer wasn't paired unless the computer has said
//!   so. See [`Joining::unfinished`].
//! - **Nothing waits without a moment at which it ends,** except for a decision of the person and the approval by another
//!   device. `limits` has every span, and says which of them may be changed.
//! - **Android may end the app at any moment.** What is needed to go on is in a [`Record`], which the caller seals and
//!   keeps. A finished token is never in it.
//!
//! # The steps, and what leads out of each
//!
//! | Page | On | Back, or an end without success |
//! |---|---|---|
//! | `SignIn` | the service took a mail: `EmailCode`; a finished sign-in: `Joining` | `Close`, `Cancelled`, a trouble, 30 seconds for each request, the end of the handle: `SignIn` |
//! | `EmailCode` | the right code: `Joining` | `Close`, too many tries, `expired`, the end of the code: `SignIn` with the address |
//! | `Joining` | `Joined`: `NoComputer`; `Pending`: `WaitingForApproval` | a refusal: `SignIn`; no connection: the page offers another try or `Close`, and after 5 minutes (14 without a context) `SignIn` |
//! | `WaitingForApproval` | `Joined`: `NoComputer`, which says so if the person had stopped waiting | `StopWaiting` and `Withdrawn`, or a refusal: `SignIn` |
//! | `NoComputer` | `Scanned`: `Pairing`; a computer from elsewhere: `Done` | `SignedOut`: `SignIn` |
//! | `Pairing` | the yes and `Paired`, or `Proved`, and then the first session or 20 seconds: `Paired` | `Close`: `NoComputer` or `Done`; any other result, a no, a limit, or too long in the back: `PairingEnded` |
//! | `Confirming` | the same yes about the codes and `Paired`, then as above: `Paired` | `Close`: `NoComputer` or `Done`; "Cancel", any other result, a no, a limit: `ConfirmingEnded` |
//! | `ConfirmingEnded` | `Confirm`: `Confirming`; `LookAgain` with a yes of the computer: `Pairing` | `Close`: `NoComputer` or `Done` |
//! | `Paired` | `Close`: `Done`; `Scanned`: `Pairing` | `SignedOut`: `SignIn` |
//! | `PairingEnded` | `Scanned` or `PairItToo`: `Pairing`; a late `Paired` after the yes: `Paired` | `Close`: `NoComputer` or `Done` |
//! | `Done` | `Scanned`: `Pairing` | the last computer is gone: `NoComputer`; `SignedOut`: `SignIn` |
//!
//! After a start each page is there again, or the one before it. A sign-in that was used up shows as
//! [`Trouble::Interrupted`], a pairing whose code was used up as [`PairingEnd::DidntFinish`], and a stop that wasn't done as
//! [`Stopping::Failed`].
//!
//! **The phone never takes itself off the account here.** When somebody has approved it, that is another person's yes, or the same
//! person's on another device, and a removal can't be taken back. So a stop that came too late is only told.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `service` knows the account service's requests and answers. `signing`,
//! `entering` and `pairing` are the three parts of the way, `confirming` is the second kind of pairing, `offers` the third, `name`
//! what the phone is called, `machine` joins them, and `record` is what outlives the app. `again` is a small machine beside it: a phone
//! that is in its account signs in once more, for something that needs a proof.

mod again;
mod confirming;
mod entering;
mod events;
mod limits;
mod machine;
mod name;
mod offers;
mod page;
mod pairing;
mod record;
mod secret;
mod service;
mod signing;
mod turn;

pub use again::{AgainEnd, AgainPage, Fresh, SignInAgain};
pub use events::{
    Action, AndroidAnswer, Ask, AskId, CodeDigest, CodeRead, ConfirmProgress, ConfirmResult, Event,
    JoinFailure, JoinId, LeftOut, LookId, Looked, Millis, Now, Offer, OfferId, OfferState,
    PairedAlready, PairingId, PairingResult, Pending, Progress, RequestId, SignInWith, Unfinished,
    WhyNotPaired,
};
pub use machine::{Account, Found, Joining};
pub use name::GivenNames;
pub use page::{
    AccountWays, Again, ConfirmAgain, ConfirmEnd, ConfirmPhase, OfferRow, OfferSheet, OfferStep,
    Page, PairingEnd, Phase, PhoneClock, Proof, ProofReason, ProxyTrouble, Refusal, Stopping,
    Trouble, Way,
};
pub use record::Record;
pub use secret::{Address, RandomBytes, Secret};
pub use service::{Answer, Request, Route};
