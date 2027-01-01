//! The history of a Fonso: the work it has given to others, the questions it has asked, and what has happened on its board.
//!
//! A Fonso is an AI partner on a person's computer. The person asks "what have you been doing?" and looks for one thing
//! they remember. This crate takes the computer's answers to `agent.details`, which come in pages, joins them, and gives
//! finished rows. Nothing here may be wrong with confidence: work that waits never looks as if it ran, what nobody knows never
//! looks finished, and a list that was put together from several answers never says a row twice, never hides a hole, and never
//! shows a number that belongs to another moment than its rows.
//!
//! It has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, numbers and
//! the Fonso's [own words](phone_board::OwnWords). Its caller works like this:
//!
//! 1. Keep one [`Details`] for each Fonso, and one [`Habits`] for each computer until its next session.
//! 2. Send what [`newest`](Details::newest) gives, now and then while the page is open, and what
//!    [`older`](Details::older), [`choose`](Details::choose) and [`whole_request`](Details::whole_request) give when a finger
//!    asks for it.
//! 3. Hand back what becomes of each request: [`answered`](Details::answered), [`refused`](Details::refused), which can give
//!    the next request, [`gave_up`](Details::gave_up), or [`is_over`](Details::is_over). Several can be on their way at once, and the answers can come in any
//!    order.
//! 4. After an answer, send what [`next_check`](Details::next_check) gives, if anything.
//! 5. Show [`work`](Details::work), [`asks`](Details::asks) and [`timeline`](Details::timeline). They change only by one of
//!    the calls above.
//! 6. When the Fonso is on another computer, say [`moved`](Details::moved).
//! 7. For the tab with the commands, hand the list of `phone-shells` to [`shells`](Details::shells), whenever either of the two
//!    has changed. That crate asks for it, and this one knows what the workers are called.
//!
//! When the newest page was read, and whether the last reading has failed, only the caller knows.
//!
//! ```
//! use phone_details::{Details, Doing, Habits, How, Older};
//!
//! let mut details = Details::new("ag_fay".into());
//! let mut habits = Habits::default();
//! let request = details.newest(&habits).expect("nothing is on its way");
//! assert_eq!(request.operation, "agent.details");
//! let answer = br#"{"work":[{"kind":"mason","id":"w1","title":"Port the tests","status":"done",
//!     "startedAtMs":1000,"endedAtMs":61000}],"running":[],"paused":[],"runningCounts":{},"closedAsks":[],
//!     "timeline":{"events":[]}}"#;
//! details.answered(request.id, answer, &mut habits)?;
//! let page = details.work();
//! assert_eq!(page.others[0].doing, Doing::Ended(How::Done));
//! assert_eq!((page.runs, page.older), (Some(0), Older::Nothing));
//! # Ok::<(), phone_details::Unexpected>(())
//! ```
//!
//! # The rules in short
//!
//! - **What runs comes from the computer's list of running work,** never from the state that a row had when its page was read.
//!   This list, the one of paused work and all numbers come from one answer, and change together.
//! - **What a worker does now counts more than the word for the whole.** A state that this version of the app doesn't know is
//!   said as such, and never as an end.
//! - **Time that was paused doesn't count.**
//! - **A work stands below the one that has started it.** On top, that one is drawn only if it's in the same list. Below, it's
//!   drawn also when its own page wasn't read, but never when it's on top already.
//! - **A newest page joins what is here only without a hole.** If its last row isn't here at the same place, the older rows go.
//! - **Another kind of work begins anew,** and so does a list whose way on the computer refuses. The rows stay until the new
//!   page is here.
//! - **What can't be read is counted.** Rows are private texts, and their `Debug` shows them, so they don't belong in a log.
//!   [`Unexpected`] does.

mod asking;
mod details;
mod events;
mod joined;
mod json;
mod model;
mod page;
mod reply;
mod rows;
mod shells;
mod tree;
mod work;
mod worker;

pub use asking::{Habits, Next, Request, RequestId, Tab};
pub use details::Details;
pub use json::Unexpected;
pub use model::ModelName;
pub use rows::{
    AsksPage, Card, ClosedAsk, Doing, Event, First, Happened, How, ItemChange, KindChoice, Older,
    Outcome, Score, Session, TimelinePage, Transcript, WaitRetry, WaitingForLaunch, WholeRequest,
    WorkKey, WorkKind, WorkPage, WorkRow, WorkTime,
};
pub use worker::Worker;

pub use shells::{ShellLine, ShellsPage};

/// The types of the crates below that the rows are made of.
pub use phone_board::{Bead, OwnWords, Target, WhichFonso};
/// As above.
pub use phone_merge::{FonsoId, Millis, QuestionId};
pub use work::failure_words;

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}
