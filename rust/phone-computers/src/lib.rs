//! Which version of each part of CortexKit runs on which of a person's computers, what is wrong there, and which updates there are.
//!
//! CortexKit has about twenty parts on each computer. Each computer tells of its own ones, and only the phone sees all of them side by side.
//! Four pages show it: the list of the computers, the page of one computer, the page with its parts, and the page with the updates.
//!
//! **No comparison and no sentence is made here.** Both come from `all-computers`, which the apps on the computers and on the iPhone use,
//! too. This crate decides who is asked when, which answer counts, what is kept, and how all of it lies on the pages.
//!
//! There's no connection, clock, thread or file here. [`Computers::handle`] hears one [`Event`] and gives the [`Order`]s that follow
//! from it, [`Computers::page`] gives everything that the four pages show, and [`Computers::wake_at`] the next moment for an [`Event::Tick`].
//!
//! # When a computer is asked
//!
//! - Only while one of the four pages is in front of the person: when it comes there, when they pull it down, when a computer connects,
//!   and once a minute. Memory and processor change all the time in the answer, so a watch would bring all of it every few seconds.
//! - Not when a page comes to the front and the last answer is younger than ten seconds. That counts across the four pages.
//! - **Each computer has one question at a time,** whether it's about the computer or about what a new version brings.
//! - A question that has failed comes again with the next minute or the next pull. What was said before stays.
//!
//! # What is kept
//!
//! The last answer of each computer, as it came. It's shown after a start until the computer has answered itself, and for one that is off.
//! Answers in which only the measurements are others aren't written down, and the others at most once a minute while a page is in front. When no page is, the newest one
//! is written at once, because nobody says when the app ends.
//!
//! # What comes from a computer
//!
//! It isn't trusted to be small or well-formed. `all-computers` reads it, and an answer that is too large isn't read at all. What a new version
//! brings is somebody else's text in English: it has no links any more, and it's cut where no person would go on reading.

#![forbid(unsafe_code)]

mod events;
mod form;
mod machine;
mod made;
mod notes;
mod page;

pub use all_computers;
pub use events::{At, Came, Computer, Event, Link, Offered, Order, QuestionId, What};
pub use machine::Computers;
pub use page::{
    ComputerParts, EndWord, InList, NewPart, Opened, Page, PartLine, PartsGroup, Pulls, Served,
    UpdatesOf, UpdatesPage, UpdatesRow, VersionNotes,
};

/// The operation with which a computer tells about itself. It belongs to the service `callosum` and takes `{}`.
pub const READ: &str = "callosum.computer_read";
/// The operation for what the new versions of one part bring. It belongs to the service `callosum` and takes `{"part": …}`.
pub const NOTES: &str = "callosum.computer_notes";

/// An answer about a computer that is kept is no larger than this. The service never sends a larger one.
pub const KEPT: usize = 128 * 1_024;
