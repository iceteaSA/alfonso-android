//! `callosum.own_proof_read`: what a computer makes of this phone's proof that it runs the genuine app.

use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::answer::{Unexpected, body, object};

open_words! {
    /// What the computer has recorded about this phone.
    ProofState {
        /// It has no proof. The phone was paired without one.
        NoProof => "none",
        /// It has one and can't judge it yet. It tries again by itself, and nobody has to do anything.
        Waiting => "waiting",
        /// It has accepted the proof.
        Accepted => "accepted",
        /// It had accepted the proof and has taken that back.
        Withdrawn => "withdrawn",
        /// It has never accepted it.
        Refused => "refused",
    }
}

open_words! {
    /// Why it isn't accepted. Most of them mean something else to the person when the phone was accepted before, so read
    /// them together with the state.
    ProofReason {
        /// The phone's system protection is switched off.
        Unlocked => "unlocked",
        /// The phone has no secure hardware for the key.
        NotHardware => "not_hardware",
        /// Google has withdrawn the key with which the phone's maker vouches for it.
        Revoked => "revoked",
        /// The app isn't one that CortexKit has signed.
        OtherApp => "other_app",
        /// The computer couldn't get Google's list of withdrawn keys.
        ListTooOld => "list_too_old",
        /// The proof can't be read or doesn't fit.
        Invalid => "invalid",
    }
}

/// What a computer makes of this phone's proof.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OwnProof {
    /// What is recorded about the phone.
    pub state: ProofState,
    /// Why it isn't accepted.
    pub reason: Option<ProofReason>,
    /// Whether the session that has asked began with a valid signature. An approval needs one. When the state is
    /// [`Accepted`](ProofState::Accepted) and this is `false`, a new connection puts it right, and the person needs to do
    /// nothing.
    ///
    /// `None` when the computer's software is too old to say it.
    pub session_proven: Option<bool>,
    /// The computer keeps this phone away from its vault until somebody allows it there.
    #[serde(default, deserialize_with = "vault_held")]
    pub vault_held: bool,
}

fn vault_held<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    Ok(Value::deserialize(deserializer)?.as_bool().unwrap_or(false))
}

/// Reads the answer of `callosum.own_proof_read`.
pub fn read_own_proof(bytes: &[u8]) -> Result<OwnProof, Unexpected> {
    object(body(bytes)?).map_err(Unexpected::new)
}
