//! What only the test world has: an account service that takes any address and any code, computers that accept every phone, and a world to
//! measure in.
//!
//! **None of it may be in an app for people.** The path of this folder stands in what a panic in it would say, and
//! `scripts/check-app.py` looks for it.

mod account;
mod entrance;
mod leaving;
pub(crate) mod long;
pub(crate) mod removing;

pub use leaving::{LeaveScript, LeaveVerdict};
pub use removing::{RemovalQuestion, RemovalScript, RemovalVerdict};

pub(crate) use entrance::Entrance;
