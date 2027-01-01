//! The small notices that Fonsos, automations and the computers themselves send to a person, such as "The price for the wider sign has
//! arrived."
//!
//! A Fonso is one of the person's agents. It lives on one of their computers, and each computer has a list of notices of its own. This crate
//! makes one list out of them, says what has to be asked for next, finds one notice after a tap on its alert, and says what the person's
//! taps lead to. It has no connection, clock, thread or file, and no sentences: what comes out are codes, moments, names and the words of
//! others.
//!
//! The service on the computers is `prefrontal`. The recorded answers in `fixtures` have its contract beside them.
//!
//! # The rules in short
//!
//! - **A notice is named by its computer and its number there.** Two computers count both from 1.
//! - **The newest page of a computer comes whole,** from its watch or from its list, and takes the place of the last one. The list has no
//!   version of its own, so its answer counts only if the watch hasn't said anything since the question has left.
//! - **The list is read** when the page opens, when the app comes back to the front, in each new session, behind the first word of a watch
//!   (which has no notices in it), and after a minute in which the watch was silent.
//! - **Older pages come only when the person asks,** and lie under the newest one without a hole.
//! - **After a failure** the same is tried again: after 5 seconds, then after twice as long each time, up to a minute.
//! - **What the person has read or put away counts at once,** and the computer hears it some time. When the sender brings a notice back, it
//!   has a newer version, and what was done to the old one says nothing about it. See [`OwedHere`].
//! - **"Mark all read" reads what the person could see,** in one call for each computer: everything up to the moment at which its newest
//!   notice had changed. What comes or changes later stays unread. After each end of the call the list is read again, and after one
//!   without an answer that list decides. A computer that is too old gets the numbers of those that are still as they were seen.
//! - **What was read last stays** while a computer is away, as long as the page is open. Nothing of it is written down anywhere.
//! - **An open notice stays open** when a new page changes it. It closes when a page that would have it doesn't.
//! - **The search for one notice** asks only its own computer, page by page. It's over when it's found or when no page is left. A cursor that
//!   comes twice ends it, too. Until the person does something else, the notice still opens if a new page brings it.
//!
//! # What the caller has to do
//!
//! 1. Give the computers, the names and what is owed at the start and whenever they change: [`Notices::set_computers`],
//!    [`Notices::set_names`], [`Notices::are_owed`], [`Notices::were_refused`].
//! 2. Say when the page opens and closes, when the app is in front with it, and what the person does: [`Notices::open`],
//!    [`Notices::close`], [`Notices::set_seen`], [`Notices::does`].
//! 3. After each call of any of these, and at [`Notices::wake_at`], do what [`Notices::orders`] gives, forget the questions and watches that
//!    nobody waits for any more ([`Notices::waits_for`], [`Notices::watches`]), and show [`Notices::page`] if there's [news](Notices::take_news).
//! 4. Bring back what has come: [`Notices::heard`], [`Notices::told`], [`Notices::watch_ended`], [`Notices::unmuted`].
//! 5. Keep rows and pages out of every log. They hold private words. [`Unexpected`] is made for the record.
//!
//! # The way through the crate
//!
//! `json`, `words`, `attachments` and `held` read what a computer says. `marks` has what the person has done, for one computer. `lane` has
//! all of one computer: its pages, and what is asked for next. `search` finds one notice. `notices` holds everything, `rows` is what comes
//! out, and `limits` says how much is taken from outside and how long is waited.

mod attachments;
mod held;
mod json;
mod lane;
mod limits;
mod marks;
mod notices;
mod rows;
mod search;
mod words;

pub use json::Unexpected;
pub use notices::{
    AskId, Came, Computer, End, Notices, Order, OwedHere, RefusedHere, Saw, UnmuteId, WatchId,
};
pub use rows::*;

pub use phone_changes::{AllRead, HowRead, MuteScope, MuteTime, Owed};
pub use phone_views::{ComputerKey, ComputerName, FonsoId, Millis};
/// The service on a computer that has the notices.
pub use phone_wire::services::PREFRONTAL as SERVICE;

/// The question for a page of notices.
pub const LIST: &str = "notice.list";
/// The watch that says the newest page whenever it's another one.
pub const WATCH: &str = "notice.watch";
