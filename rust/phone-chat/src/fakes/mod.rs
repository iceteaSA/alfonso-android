//! A computer that has chats and serves them, for the tests of this crate and of those above it. It has no network: whoever
//! uses it carries the calls to it and the notices back.
//!
//! It serves a chat as the contract of Chat Views and its recorded answers have it.

#![allow(
    missing_docs,
    reason = "the names of a test's helpers say what they are"
)]

mod cards;
mod computer;
mod list;
mod sending;
mod services;
mod writing;

pub use cards::{BASH, Makers, READ, with_a_live_page, with_a_page_that_names_its_file};
pub use computer::*;
pub use list::{Entry, Log};
pub use sending::{Queued, ToAWish, Took};
pub use services::Shell;
pub use writing::BEGAN;
