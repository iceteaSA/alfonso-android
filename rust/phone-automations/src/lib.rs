//! What runs in a person's name on their computers, and pausing, resuming and removing it.
//!
//! A Fonso, the AI partner that works on a person's computer, sets itself reminders, watches pull requests and tidies its
//! board. A service on each computer, Automations, runs all that. This crate decides about the pages that show it. It takes
//! the answers of all computers and gives finished cards, says what has to be asked for next, and what became of a tap. Two
//! mistakes would be bad: the page says that something is paused or gone that still runs, and something that runs isn't on it.
//! So **how something stands is said only on the word of its computer, and what isn't known is named.**
//!
//! The service is `basal`, and what the person reads as an automation is a *flow* there. Its calls are described in its
//! repository, in `docs/ops.md`.
//!
//! The crate has no connection, clock, thread or file: what comes out are codes, moments, numbers, names and
//! [the words of others](TheirWords). The only sentences are those that all apps of Alfonso share. **Which automation stands where, how many
//! there are of a kind and what a search finds is decided by the crate `automations-page`,** the same for every phone. There's one [`Automations`] for the whole life of the app.
//!
//! ```
//! use phone_automations::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let now = Now { steady: 5_000, real: 1_800_000_000_000 };
//! let mut all = Automations::new();
//! all.set_computers(vec![Computer { key: studio.clone(), name: "studio".into() }]);
//! let offers = Offers::of(|_operation| true);
//! all.set_reach(&studio, Reach::Here { session: 1, offers }, now);
//!
//! // The page opens, and the list is watched.
//! all.set_shown(true, now);
//! let orders = all.orders(now);
//! let Order::OpenWatch { id: watch, params, .. } = &orders[0] else { panic!("a watch") };
//! assert_eq!(params, r#"{"changes":true}"#);
//! let frame = br#"{"frame": "snapshot", "digest": "d1", "body": {"removed_count": 0, "flows": [{
//!     "flow_id": "tides", "title": "Tide table", "state": "enabled", "owner": "ada", "audience": null,
//!     "allowed_actions": ["pause"]}]}}"#;
//! assert_eq!(all.told(*watch, frame, now), None);
//! let reader = Reader { now, zone: Zone::Utc, language: Language::English };
//! let ListChange::Fresh(lines) = all.take(reader).unwrap().lines else { panic!("all lines") };
//! // The first line is the heading, "RUNNING".
//! let Shows::Automation(card, _) = &lines[1].shows else { panic!("a card") };
//! assert_eq!(card.standing, Standing::Running);
//!
//! // A tap on "Pause". The card goes on saying "Running" until the computer has answered.
//! let key = card.key.clone();
//! let call = all.press(&key, Action::Pause).unwrap();
//! assert_eq!((call.operation, &*call.params), ("flow.disable", r#"{"flow_id":"tides"}"#));
//! let line = |all: &mut Automations| match all.take(reader).unwrap().lines {
//!     ListChange::Changes(steps) => match &steps[..] {
//!         [Change::Replace(Line { shows: Shows::Automation(card, _), .. })] => card.clone(),
//!         other => panic!("one card: {other:?}"),
//!     },
//!     ListChange::Fresh(_) => panic!("only what has changed"),
//! };
//! let card = line(&mut all);
//! assert_eq!((&card.standing, &card.tapped), (&Standing::Running, &Some(Tapped::UnderWay(Action::Pause))));
//! let done = br#"{"flow_id": "tides", "state": "disabled", "changed": true}"#;
//! assert_eq!(all.ended(call.id, End::Answer(done), now), None);
//! let ListChange::Changes(steps) = all.take(reader).unwrap().lines else { panic!("only what has changed") };
//! assert_eq!(steps.len(), 2, "it isn't on any more, so it has left the page with its heading");
//! let now_paused = all.sheet(Language::English);
//! assert!(now_paused.is_none(), "no sheet is open");
//! ```
//!
//! # The rules in short
//!
//! - **An automation belongs to its computer.** The same id on two computers is two automations,
//!   also when both are of one kind.
//! - **Each row is read by itself.** One that can't be read is counted, and what a row says in a word that this version
//!   doesn't know is unknown and never guessed.
//! - **The list of a computer is watched while a page is in front,** and read every 30 seconds where that isn't possible.
//!   Changes count only if they build on what is held. Otherwise the watch is opened anew, and the page stays meanwhile.
//! - **Of two lists the one that was asked for later counts,** whichever comes first.
//! - **A tap goes out once.** Until its end the card says what is under way beside how it stands, and never the result.
//! - **What the computer answers counts until a list that was asked for later.** A frame of the watch may have been sent
//!   before the answer and say something else, so for ten seconds none takes the answer back. If the watch doesn't show the
//!   same within five seconds, it's opened anew: when somebody undoes a pause at once, a watch never speaks of it.
//! - **After a lost answer the list decides.** If none comes, or it shows the old state, nobody can tell, and another try does
//!   no harm.
//! - **Only what the computer allows is offered,** and only while it has a call for it.
//! - **Nothing that runs is missing from the first page.** It's in a row or in a number, or the filter hides it.
//!
//! # What the caller has to do
//!
//! 1. Give the paired computers and the Fonsos at the start and whenever they change: [`Automations::set_computers`],
//!    [`Automations::set_fonsos`]. For each computer say how it stands: [`Automations::set_reach`].
//! 2. Say when a page of the automations comes to the front and when it goes, also with the whole app:
//!    [`Automations::set_shown`]. When the person leaves it: [`Automations::close`].
//!    Say for which computers the page has the card of a restore review: [`Automations::set_review_cards`].
//! 3. After each call of any method, and at [`Automations::wake_at`], do what [`Automations::orders`] gives, and then hand
//!    [`Automations::take`] and [`Automations::sheet`] to the screen.
//! 4. Bring back every [`Ask`] with [`Automations::heard`], also when nothing has come, every frame of a watch with
//!    [`Automations::told`] and its end with [`Automations::watch_ended`]. After the end of a session none of it is needed.
//! 5. Make every [`Call`] once, as soon as there is a session, and never again by itself. When there's none within 30
//!    seconds its end is [`End::NotSent`]: a pause that arrives an hour later isn't what the person wanted. **Every call
//!    needs its end** ([`Automations::ended`]), also after the session and the page are gone.
//! 6. Keep rows, pages and orders out of every log: they hold private words, and their `Debug` shows them. [`Unexpected`] is
//!    made for the record, and so is the code in [`Refusal::Other`].
//!
//! # What nobody can tell
//!
//! A `hint` says that the list is another one, and not what it is; the list is then read. If something changes and changes
//! back within the three seconds in which the computer puts its changes together, and the reading falls between the two, then
//! the page has the state between them until the next change. No frame says so, because to the watch nothing has happened. It
//! can only happen with a list of more than 196,608 bytes.
//!
//! # The way through the crate
//!
//! `json`, `held` and `answer` read what a computer says, `words` and `moments` the texts and times in it. `lane` has one
//! computer: its list and what is asked for next. `taps` goes from the button to the word of the computer. `cards` makes the
//! card of one automation, `arrange` tells the shared rules what they have to know of it, and `page` makes the lines of what they
//! answer and says what has changed. `sheet` has one automation in full. `automations` holds everything, `rows` is what comes out, and `limits` says
//! how much is taken from outside and how long is waited.

mod answer;
mod arrange;
mod automations;
mod cards;
mod held;
mod json;
mod lane;
mod limits;
mod moments;
mod page;
mod rows;
mod sheet;
mod taps;
mod words;
mod work;

pub use alfonso_chat::clock::Zone;
pub use automations::{
    Ask, AskId, Automations, Call, CallId, Came, Computer, Fonso, InWorkspace, Now, Offers, Order,
    Reach, WatchEnd, WatchId,
};
pub use json::Unexpected;
pub use page::{Reaching, Reader};
pub use rows::*;
pub use taps::End;
#[doc(hidden)]
pub use work::Work;

/// So many characters of a search are looked at, and what is behind them isn't. A text field needn't take more. They are
/// Unicode's characters, and one of them can be two units of UTF-16.
pub const LONGEST_SEARCH: u32 = limits::SEARCH as u32;

/// The words of the shared rules, and the language that they come in.
pub use sentences::{Language, Sentence};

/// The types of the crates below that the rows are made of.
pub use phone_merge::{ApprovalId, Change, ComputerKey, FonsoId, Keyed, Millis};
/// How a list goes to a screen: whole, or as the steps from the last one.
pub use phone_views::ListChange;
