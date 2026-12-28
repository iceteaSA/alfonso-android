//! The commands of a Fonso, "Shells" in front of the person: what it and its workers run right now or have run in the last half
//! hour, what one of them prints, and stopping it.
//!
//! Agent Foundational Toolkit runs the commands and tells of them. Two rules stand above everything else here:
//!
//! 1. **"Stopped" is said only when the computer has said so.** A command's row says how it ended, and nothing else does: not the
//!    press of the button, not an answer without a row, not a stop whose answer was lost.
//! 2. **A list that is being read is never shown half.** It comes in parts, and counts when the last one is here.
//!
//! The crate has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, numbers, and
//! the words of the Fonso and of its commands.
//!
//! # How it's used
//!
//! There is one [`Pages`] for the whole life of the app. The caller hands it each [`Event`] with the time, does the [`Order`]s in
//! their sequence, and waits for the next event at most until [`Pages::wake_at`]. Then it sends [`Event::Tick`]. When
//! [`Pages::has_news`], it fetches them with [`Pages::take_news`].
//!
//! ```
//! use phone_shells::{Choice, ComputerId, Event, How, ListState, Now, Order, Pages, StopButton, StopEnd};
//!
//! let mut pages = Pages::new(Choice::Own);
//! let now = Now { steady: 0, real: 1_800_000_010_000 };
//! let studio = ComputerId(1);
//! pages.handle(Event::Session { computer: studio, session: Some(7) }, now);
//! let orders = pages.handle(Event::Opened { fonso: "ada".into(), at: Some(studio) }, now);
//! let [Order::Watch { number, operation: "shells.watch", .. }] = orders[..] else { panic!() };
//! assert_eq!(pages.take_news().list.unwrap().state, ListState::Reading);
//!
//! let row = r#"{"task_id": "t1", "revision": 1, "holder": {"kind": "agent", "agent_id": "ada"}, "title": "Build it",
//!     "command": "make", "kind": "background", "state": "running", "started_at_ms": 1800000000000}"#;
//! let whole = format!(r#"{{"type": "resync", "part": 0, "final": true, "rows": [{row}]}}"#);
//! pages.handle(Event::Notice { number, body: whole.into_bytes() }, now);
//! let list = pages.take_news().list.unwrap();
//! assert_eq!((list.state, list.runs), (ListState::Current, Some(1)));
//! assert_eq!(list.rows[0].how, How::Running { since: 1_800_000_000_000 });
//!
//! pages.handle(Event::OpenShell("t1".into()), now);
//! assert_eq!(pages.take_news().shell.unwrap().stop, StopButton::Offered);
//! let orders = pages.handle(Event::Stop, now);
//! let [Order::Stop { number, .. }] = orders[..] else { panic!() };
//! assert_eq!(pages.take_news().shell.unwrap().stop, StopButton::Stopping);
//!
//! let ended = row.replace("running", "ended").replace("\"revision\": 1", "\"revision\": 2, \"stopped_by\": \"person\"");
//! let answer = format!(r#"{{"result": "stopped", "row": {ended}}}"#);
//! pages.handle(Event::StopEnded { number, end: StopEnd::Answer(answer.into_bytes()) }, now);
//! let news = pages.take_news();
//! assert_eq!(news.shell.unwrap().row.how, How::StoppedByYou);
//! assert_eq!(news.list.unwrap().runs, Some(0));
//! ```
//!
//! - **A session** is told with the number that the driver has given it. When it ends, everything that was open in it is over, and
//!   no report comes for it. **Only a stop has its end told in any case.**
//! - **When the person leaves** the page with the tabs, [`Event::Left`] takes list and number away. Another tab in front is
//!   [`Event::Hidden`]: both stay, and nothing is asked for them.
//! - **The choice** of [`Pages::choice`] counts for every Fonso. Only the caller can keep it for the next start.
//! - **The titles of the workers** are known where their work is listed. `phone-details` puts them to the rows.
//!
//! # The rules in short
//!
//! - **A row is news only when something of it that is shown has changed.** A command that prints changes its entry each time, and
//!   nothing goes out for it.
//! - **"Running" becomes "Quiet" by the time alone,** a minute after the command has last printed. The minute is taken from the
//!   moments that the computer tells and the phone's time of day. **While nobody tells what the commands do, no row changes:** nobody
//!   knows then whether one is quiet.
//! - **A command that is lost was not stopped,** whoever has tried.
//! - **The rows are those of one computer.** When the Fonso is on another one, the list begins anew.
//! - **A failed reading leaves the rows** and says that it failed.
//!
//! # The way through the crate
//!
//! `shell` reads the entries of Agent Foundational Toolkit, `output` puts together what a command prints, and `body` gives the screen the lines that
//! it shows. **These three are used by the page of one step of a chat, too** (`phone-chat`), so that the same bytes are read in one
//! place. `rows` says what a person reads of a command, `list` follows the commands of a Fonso, `page` is one of them, `stops` has
//! everything about "Stop", and `pages` joins them.

mod body;
mod events;
mod list;
mod output;
mod page;
mod pages;
mod rows;
mod shell;
mod stops;
mod turn;

pub use body::{
    Body, Copied, Head, How as Changed, StepLine, StepLines, Text, TextId, What, Whats, as_lines,
    without_escapes,
};
pub use events::{
    Choice, ComputerId, Event, Failure, Millis, Now, Number, Order, Session, StopEnd,
};
pub use list::{Commands, ListState};
pub use output::Printed;
pub use page::{ShellOutput, ShellPage};
pub use pages::{News, Pages};
pub use rows::{How, Phase, Place, ShellRow, Who};
pub use shell::{End, Holder, OutOfOrder, Shell, Shells, Told};
pub use stops::{StopButton, StopSaid};
