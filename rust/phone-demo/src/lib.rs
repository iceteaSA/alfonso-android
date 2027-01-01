//! Computers that exist only in memory: the demo in the app, and a larger world for tests and for building screens.
//!
//! A world is data, a folder with replies as they come over the wire and an index that says when which one holds. This crate
//! is a player of it, and the iPhone app has another one that has to play a world alike: `check/` is there to prove it.
//! `FORMAT.md` describes the format, as a copy: the original belongs to the iPhone app, and both follow the same words.
//!
//! | Folder | What it is |
//! |---|---|
//! | `alfonso/` | the shared world of the demo in the app |
//! | `world/` | three computers with twenty Fonsos, only with the feature `test-world` |
//! | `src/test_world/long/` | a world to measure in, made when it begins, also only with `test-world` |
//! | `check/` | what a player has to make of a world, for a test. A copy, too |
//!
//! **How a room numbers its posts:** no mark says how long a list is, and the list of the rooms has to name the number of the last post. So
//! each post has `"seq": "@count"`, and the room's page and the list say `"@count"` as well. The app takes the numbers that are missing
//! between two posts for posts that it may not see. The posts that are there from the start have `"@n"`, and the index has one step
//! without any effect at the beginning for each of them. Each step raises `@count`, so the next post gets a higher number.
//!
//! [`Demo`] is one run of a world. It outlives a core: when the core panics and the next one is opened, the world has
//! gone on meanwhile, as real computers would.
//!
//! **The test world is never in an app for people,** and neither is its account that lets everybody in.
//! `scripts/check-app.py` looks into the finished app for [`TEST_MARK`].

mod account;
mod body;
mod computer;
mod demo;
mod model_changes;
mod moments;
mod player;
#[cfg(feature = "test-world")]
mod test_world;
mod track;
mod worker;
mod world;

pub use computer::NoAnswer;
pub use demo::Demo;
pub use player::{Player, Way};
#[cfg(feature = "test-world")]
pub use test_world::long::Diary;
#[cfg(feature = "test-world")]
pub use test_world::{LeaveScript, LeaveVerdict, RemovalQuestion, RemovalScript, RemovalVerdict};
pub use world::{Files, Mistake, World};

/// The mark of a world that an app for people may have.
pub const DEMO_MARK: &str = "alfonso-demo-world-v1";

/// The mark of the test world. The whole text is in every program that has it, because its index has to have it.
#[cfg(feature = "test-world")]
pub const TEST_MARK: &str = "alfonso-demo-world: never in a release";
