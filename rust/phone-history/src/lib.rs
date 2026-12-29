//! Who allowed what, when, and from where: the history of all answers, on all computers of a person.
//!
//! On each computer a service called Approvals writes down every answer that a person or a Fonso has given to a request, and every
//! permission that was ended. This crate decides about the page that shows it: it says what has to be read from which computer,
//! joins the answers to one list by time, and gives finished rows. Two mistakes would be bad: the page says that nothing happened
//! when it only couldn't ask, and it says something that no computer has written down. So **an entry says only what its computer
//! says, and a computer whose answers are missing is named.**
//!
//! Its calls are `consent.history` and `consent.history_delete`. "The contract" in this crate is their description at the service,
//! in the repository `cingulate`.
//!
//! The crate has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, numbers, names
//! and the words of the computers. There's one [`History`] for the whole life of the app. **Nothing of it is written down:** a
//! copy on every phone would outlive its deletion.
//!
//! ```
//! use phone_history::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let mut history = History::new();
//! let computer = Computer { key: studio.clone(), name: "studio".into(), machine: None, keeps_history: Some(true) };
//! history.set_computers(vec![computer], 0);
//! history.set_own_device(Some("this phone".into()));
//!
//! // The page opens with the answers of the person.
//! history.open(None, 1_000);
//! let Order::Ask { id, params, .. } = history.orders().remove(0) else { panic!("a question") };
//! assert_eq!(params, r#"{"limit":50,"answered_by":"person"}"#);
//! let answer = br#"{"servedAtMs": 1800000000000, "names": {"cedar": "Cedar"}, "entries": [{
//!     "id": "h1", "answeredAtMs": 1799999990000, "kind": "sandbox_escape", "summary": "Run a command outside the sandbox",
//!     "subject": {"agentId": "cedar"},
//!     "choice": {"answer": "Allowed for this task", "effect": "grant", "standing": true},
//!     "answeredBy": {"kind": "person", "device": "this phone"}}]}"#;
//! history.heard(id, Came::Answer(answer), 2_000);
//!
//! let page = history.page().unwrap();
//! assert_eq!((page.rows.len(), page.more, page.notes.len()), (1, More::None, 0));
//! assert_eq!(page.rows[0].by, By::You(Device::ThisPhone));
//! assert!(history.open_answer(&page.rows[0].key));
//! assert_eq!(history.answer().unwrap().permissions_of[0].name.as_deref(), Some("Cedar"));
//!
//! // "Delete history…", and yes.
//! history.press_delete(&studio);
//! let question = history.question().unwrap().id;
//! assert!(history.confirm(question));
//! let Order::Check { id, .. } = history.orders().remove(0) else { panic!("a check of the person") };
//! history.checked(id, Checked::Verified, 8_000);
//! let Order::Delete { id, .. } = history.orders().remove(0) else { panic!("a change") };
//! history.ended(id, End::Answer(br#"{"deleted": 11}"#), 9_000);
//! let page = history.page().unwrap();
//! assert_eq!((page.rows.len(), &page.deletions[0].state), (0, &Deleting::Done));
//! // What remains is read anew.
//! assert!(matches!(history.orders()[..], [Order::Ask { .. }]));
//! ```
//!
//! # The rules in short
//!
//! - **No hole that nobody names.** A row stands in the list only when every computer that takes part has answered down to its
//!   time. A part that is read is always connected with what is held above it.
//! - **A computer that doesn't answer stops nobody.** After five seconds the others go on without it, and it's named. When it
//!   answers after all, its rows go in at their time. It takes part again when it has come down to the end of the list.
//! - **Two rows never change places,** and none goes away because another computer answers. What is older comes in below.
//! - **What is new comes in one step,** when all computers that were there a moment ago have been read.
//! - **Choices are asked at the computers,** and never made from what is there. With another choice the list begins anew, and an
//!   answer for the old one changes nothing.
//! - **What isn't understood stays an entry.** A kind that is unknown has its words, and an unknown effect is never "allowed", an
//!   unknown sender never the person. Only an entry without an id or a time has no place, and is counted.
//! - **A delete goes out once, and only right after a check of the person.** After a lost answer the computer's list decides, by the
//!   computer's own clock. Until then nobody says that it's deleted, and nobody that it isn't.
//!
//! # What the caller has to do
//!
//! 1. Give the paired computers, the Fonsos and the phone's own id at the start and whenever they change:
//!    [`set_computers`](History::set_computers), [`set_fonsos`](History::set_fonsos),
//!    [`set_own_device`](History::set_own_device).
//! 2. Say when the page [opens](History::open) and [closes](History::close), when the app [comes back](History::came_back) to it,
//!    when it's [pulled down](History::refresh), and when its [end is near](History::more). Say when a computer has a new
//!    [session](History::is_there).
//! 3. After each call into this crate do the [`orders`](History::orders), and call [`tick`](History::tick) at
//!    [`wake_at`](History::wake_at).
//! 4. Bring every [`Order::Ask`] back with [`heard`](History::heard), also when nothing has come. One to a computer without a
//!    session waits as every question does. After each call, [`waits_for`](History::waits_for) says which readings may be forgotten.
//! 5. At an [`Order::Check`] let Android ask who the person is, and say it with [`checked`](History::checked). The page isn't closed
//!    meanwhile. Make every [`Order::Delete`] once, before its last moment, and never again by itself. Bring its end back with
//!    [`ended`](History::ended), also when the page is closed.
//! 6. Show [`page`](History::page), [`answer`](History::answer) and [`question`](History::question) after each call. **The screen
//!    has to hold on to the first visible row by its key:** rows that come late can stand above it.
//! 7. Keep pages, answers and orders out of every log: they hold private words, and their `Debug` shows them. [`Unexpected`] is made
//!    for the record, and so are the codes.
//!
//! # The way through the crate
//!
//! `json` and `entry` read an answer. `lane` has one computer: what is held of it, and how far down that reaches. `history` says
//! what is read when, and joins the computers to one list. `names` has the names of Fonsos and devices, and makes the rows and the
//! page of one answer. `delete` goes from the question to what became of it. `rows` is what comes out, and `limits` says how much
//! is taken from outside and how long is waited.

mod delete;
mod display;
mod entry;
mod history;
mod json;
mod lane;
mod limits;
mod names;
mod rows;
mod words;
mod work;

pub use delete::End;
pub use history::{AskId, CallId, History, Order};
pub use json::Unexpected;
pub use rows::*;
#[doc(hidden)]
pub use work::Work;

pub use display::EntryWording;
/// The words of a request and the look of a text from outside, as on the page of an approval.
pub use phone_approval::{CardText, Kind, Paragraph, Part, Target};
/// The end of a check of the person, as on the page of an approval.
pub use phone_approval::{Checked, NoCheck};
/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis};
/// What this page has in common with that of the permissions.
pub use phone_permissions::{Came, ComputerName, Fonso, RowKey};

/// The call that reads, at the service `cingulate`. It's a question. A computer keeps a history if it offers this call.
pub const HISTORY: &str = "consent.history";

/// The call that deletes, at the service `cingulate`. It's a change, and the person is checked before it.
pub const DELETE: &str = "consent.history_delete";
