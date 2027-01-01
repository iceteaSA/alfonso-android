//! "Verify it's you", when a computer asks.
//!
//! A computer asks the person for a check before it does certain things: it signs out of a service, deletes a key, changes its
//! settings. It sends the question to this phone over a watch, the phone shows it on a sheet over whatever page is open, and a
//! yes is a signature of the phone's approval key.
//!
//! [`Verify`] is a state machine without a connection, a clock, a thread or a file. It takes what the person did, what the
//! computers said and the time, and says what to do next and what the sheet shows. Its caller owns the rest.
//!
//! On the computer, Connected Devices keeps these questions. Its document `push-wire.md` is what this crate calls "the contract", and
//! `fixtures` has what the real service has recorded by it.
//!
//! Three rules stand above everything else here:
//!
//! 1. **Nothing is signed that wasn't on the screen.** What is signed is the original question. It's on the screen itself, or as a
//!    translation whose English is the original, letter for letter. Another original text under the same id is another request with
//!    another sheet.
//! 2. **A yes never becomes a no, and a no never becomes a yes.** An answer that may have arrived is only ever repeated, with the same
//!    bytes. That holds as long as the app runs, also when it was in the back meanwhile.
//! 3. **There's always a way out of the sheet.** Whatever has failed, the person can leave without an answer.
//!
//! # How it's used
//!
//! There is one [`Verify`] for the whole life of the app. The caller gives it each [`Event`] with the time, does the
//! [`Action`]s in their order, shows [`Verify::sheet`] when it differs from the last one, and has the watch open that
//! [`Verify::watch`] names. It waits for the next event at most until [`Verify::wake_at`], and then sends [`Event::Tick`].
//! When Android has stopped the app for a while, everything that waits is handled first and the `Tick` last.
//!
//! ```
//! use phone_approval::Now;
//! use phone_verify::{Action, Body, Event, Stage, Touch, Verify};
//!
//! let mut now = Now { steady: 0, real: 1_800_000_000_000 };
//! let studio = "01".repeat(32);
//! let mut verify = Verify::new(Vec::new(), now);
//! verify.handle(Event::SessionUp {
//!     computer: studio.clone(),
//!     session: 1,
//!     features: vec!["presence-review-v1".to_owned()],
//!     offers_watch: true,
//! }, now);
//!
//! // The watch waits for the approval key, but not forever.
//! assert_eq!(verify.watch(&studio), None);
//! now.steady = verify.wake_at().unwrap();
//! verify.handle(Event::Tick, now);
//! let watch = verify.watch(&studio).unwrap();
//! assert_eq!(watch.params, r#"{"any_device":true,"reviews":true}"#);
//!
//! verify.handle(Event::WatchOpened(studio.clone(), watch.number), now);
//! let notice = format!(r#"{{
//!     "request_id": "000000000000000000000000000000aa", "asked_by": "Agents and Projects",
//!     "summary": "Turn on Sleep", "summary_sha256": "sha256:00", "expires_at_ms": 1800000290000,
//!     "computer": "{studio}", "device_fingerprint": "00", "pairing_id": "1"
//! }}"#);
//! verify.handle(Event::Notice(studio.clone(), watch.number, Body(notice.into_bytes())), now);
//!
//! // A no needs neither a key nor a check.
//! let sheet = verify.sheet().unwrap();
//! now.steady = sheet.works_from;
//! let actions = verify.handle(Event::Tap(sheet.id, Touch::Decline), now);
//! assert!(matches!(actions[..], [Action::Send { .. }]));
//! assert_eq!(verify.sheet().unwrap().stage, Stage::Declining);
//! ```
//!
//! # One request, from its notice to its end
//!
//! | It is | On | Its end, or a step back |
//! |---|---|---|
//! | waiting | no other sheet is open, the app is in front, the phone isn't locked, and Android's check isn't open for something else: it gets the sheet | it ends before anybody has seen it: nothing is said |
//! | on the sheet, `Open` | "Approve": `Checking`; "Decline": `Declining` | closed: hidden, and remembered as closed |
//! | `Checking` | the signature is right: `Approving` | cancelled, not possible, a wrong signature, another key, the phone was locked: `Open`; its time is over: `Over` |
//! | `Approving`, `Declining` | the computer has taken it: the sheet closes | nobody knows: the same bytes again, every three seconds and with each session; refused for good: the sheet closes and says so; the computer couldn't check it: `Open` with what is still possible |
//! | `Connecting` | the watch sends it again, or the computer says that it's open: where it was | it isn't open any more: the sheet closes |
//! | `Over` | | ten seconds later the sheet closes |
//!
//! # Where a yes can leave
//!
//! Only in [`Action::Send`], and only after [`Event::Signed`] with a signature that is one of the bytes that were given out in
//! [`Action::Sign`]. For a tap on "Approve", the sheet's buttons must have been up for
//! [`NEW_BUTTONS_WAIT`](phone_approval::NEW_BUTTONS_WAIT). A question expected by this phone's own call can begin the check as
//! soon as it arrives and gets an available sheet. Either way the request must be certainly open, its text must match its digest,
//! and the computer's key, the phone's fingerprint and the pairing ID must match this session. A review always needs a tap after
//! its end was on the screen.
//!
//! # What the caller has to do
//!
//! - **Give each [`Action::Sign`], [`Action::Send`] and [`Action::AskStatus`] an end.** Android's check goes at the person's pace,
//!   so nothing but the end of the request ends the wait for it.
//! - **Send an answer as a question, never as a change.** What waits for it is a change of this same phone, and changes wait for each
//!   other.
//! - **Look once more right before a signature leaves.** If the phone was locked meanwhile, the end is [`AnswerEnd::NotSent`].
//! - **Say [`Event::Locked`] and [`Event::InFront`] apart.** The lock screen leaves the sheet where it is. In the back, no text of a
//!   request stays, and everything comes again with the next watch. Android's check over the app is neither of the two.
//! - **Run [`Now::steady`](phone_approval::Now::steady) on a clock that goes on while the phone sleeps,** such as `CLOCK_BOOTTIME`. All ends
//!   are counted on it.
//! - **Close the watch and open it anew when its number changes.**
//! - **Keep nothing but [`Action::Remember`],** and show the sheet on a page that can't be photographed.
//! - **Use the phone's own name for the computer,** never one from a notice.
//!
//! # The way through the crate
//!
//! `events` and `sheet` are what goes in and out. `read` turns a notice into a request, and `statement` writes what is signed and sent.
//! `request` has the rules of one request, `computer` those of the watch, `alert` those of a tapped alert, and `marks` what isn't
//! shown any more. `machine` joins them, `limits` has every span of time.

mod alert;
mod computer;
mod events;
mod expecting;
mod limits;
mod machine;
mod marks;
mod read;
mod request;
mod sheet;
mod statement;
mod turn;

pub use computer::Watch;
pub use events::{
    Action, AnswerEnd, AnswerId, Body, Call, Closed, Event, Said, Sign, SignId, StatusEnd,
    StatusId, Touch,
};
pub use machine::Verify;
/// The key, its owner's three facts and the ends of a check are its types.
pub use phone_approval;
pub use sheet::{
    Approve, Asks, Back, Close, Decline, Entry, Failure, Review, Scope, Section, Sheet, SheetId,
    Stage,
};
