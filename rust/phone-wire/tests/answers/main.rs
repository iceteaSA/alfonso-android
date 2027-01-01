//! Reads the recorded answers of the computers, and answers that are broken in one place.
//!
//! One test program for all of them, so that a change in the library links once.

use serde_json::{Value, value::RawValue};

mod approval_watch;
mod approvals;
mod ask_watch;
mod asks;
mod consent_key;
mod fleet_row;
mod fleet_watch;
mod identity;
mod moves;
mod own_proof;
mod pages;
mod paths;
mod places;
mod presence;
mod push_secrets;
mod room_watch;
mod rooms;
mod sender_keys;
mod served;
mod services;
mod tap_key;
mod vault;

/// A recorded sample, byte for byte.
macro_rules! sample {
    ($name:literal) => {
        include_str!(concat!("../../fixtures/", $name))
    };
}
pub(crate) use sample;

/// A recorded sample as JSON.
fn json(sample: &str) -> Value {
    serde_json::from_str(sample).unwrap()
}

/// `value` as the bytes of an answer.
fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}

/// `value` as a row of a list, still unread.
fn raw(value: &Value) -> Box<RawValue> {
    serde_json::value::to_raw_value(value).unwrap()
}
