//! The border between Rust and Kotlin, as bytes: what the core says goes down, what Kotlin says comes up.
//!
//! [`phone_core`] knows nothing of bytes, and `phone-jni` knows nothing of their layout. This crate is the only one that
//! knows both sides. It decides nothing: each function puts one value into the other form.
//!
//! | Down | Up |
//! |---|---|
//! | [`down()`]: a batch, a reply, a question to Android, or how the core is; [`stored()`]: a file of a page of the web; [`alert_says`], [`target()`]: an alert, without a core | [`opening`], [`command`], [`signal`], [`view`], [`arrived`] |
//!
//! # Nearly all of it is generated
//!
//! The tool `phone-mirror` reads the types of the core and writes the schema of the bytes, both directions here, and Kotlin's types
//! with their reader and writer. After a change of a type: `scripts/mirror.sh`. Every value is taken apart with all of its members, so
//! without that step nothing compiles any more.
//!
//! # The pages of the features
//!
//! The core knows them only as boxes. `features` puts what is in them beside what the core gives, and keeps from sending a long list a
//! second time that hasn't changed: see [`Sent`].
//!
//! # What comes from Kotlin is checked
//!
//! Every offset and every text in it is verified before anything is read, so no bytes can lead out of their memory. What
//! can't be read is [`Malformed`]. It's always a mistake in the app, never one of the person.
//!
//! # Secrets
//!
//! Keys go through here in both directions. Whatever is written is wiped from memory when it's dropped, and the memory for
//! a question that holds a key is taken in one piece, because a buffer that grows leaves an old copy behind.

mod down;
#[cfg(feature = "examples")]
pub mod examples;
mod features;
mod generated;
mod phone;
mod pieces;
mod shown;
mod up;

pub use down::{Bytes, alert_says, down, stored, target};
use features::name_of_feature;
pub use features::{OfFeature, OnFeature, Sent};
pub use phone::{AlertSays, Arrived, Came, Does, Down, Opening};
pub use shown::{
    ApprovalCard, ApprovalCardLine, ApprovalSentenceSlot, CanAdd, CardCell, CardRow, CardWording,
    LastKind, LineColors, RecoveryWords, SavedForm, TypedSecret, WaitingOn, WipedBytes,
};
pub use up::{Malformed, arrived, command, opening, signal, view};
