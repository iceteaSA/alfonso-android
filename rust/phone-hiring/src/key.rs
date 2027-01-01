//! Whether the key of a hire can be used again. **This is the only place that decides it.**
//!
//! A hire carries a key. With the same key and the same words, the computer goes on with the hire or repeats its answer, and never
//! hires a second Fonso. With another key it always hires another one. So there are two mistakes:
//!
//! - **Another key too early hires two Fonsos,** because the first request may have been carried out and only its answer is lost.
//! - **The same key too long never hires anybody,** because the computer keeps its last word under the key and repeats a refusal for
//!   ever, also when the reason is gone.
//!
//! What decides between them is what the computer keeps: a hire that is done, and a refusal for good. A second request waits for
//! the first one and gets its answer. So a refusal for good also says that the first request, whose answer was lost, has
//! hired nobody. Everything else says nothing about it.
//!
//! **The key is made out of the form,** by [`key_of`]: its own random id, the computer, everything that the hire says, and how often the
//! computer has refused just that for good. So a form that comes back from an earlier moment, because the app has crashed, arrives at the
//! same keys once more, one after the other, and the computer repeats what it has said to each. Nobody has to remember a hire for that.
//! It only works as long as the number goes up for nothing else than a refusal that the computer repeats.

use phone_merge::ComputerKey;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::answer::{Heard, Reason};

/// What is known about the Fonso of one key.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// Surely nobody was hired under it, and the computer keeps nothing under it. It can be used.
    #[default]
    Free,
    /// Somebody may have been hired under it. Only this key can find that out without hiring a second one.
    MayHaveHired,
    /// The computer has named the Fonso that it has made under this key. It goes on with that one only under the same key.
    Exists(String),
    /// The computer has said its last word, and would only repeat it.
    Settled,
}

/// Errors after which the request surely wasn't looked at.
const NOT_LOOKED_AT: [&str; 9] = [
    "caller_not_admitted",
    "invalid_params",
    "invalid_request",
    "unknown_method",
    "fed_not_exposed",
    "fed_unknown_module",
    "fed_bad_call",
    "fed_mutability_stale",
    "unknown_op",
];

/// Refusals of one call. They look like the ones that the computer keeps, but it says them before it has looked for an earlier
/// request with this key, or because it couldn't. So they prove nothing about that one, and under this key the next request can still
/// hire.
const NOT_KEPT: [&str; 3] = ["caller_not_admitted", "invalid_params", "store_error"];

/// Refusals of the key itself. They prove nothing about an earlier request either, but the computer says them each time.
const OF_THE_KEY: [&str; 2] = ["request_key_conflict", "request_key_reserved"];

impl Standing {
    /// What is known after one more send with this key has ended.
    #[must_use]
    pub fn after(self, heard: &Heard) -> Self {
        if let Heard::Started { .. } | Heard::Abandoned { .. } = heard {
            return Self::Settled;
        }
        if let Some(fonso) = heard.fonso() {
            return Self::Exists(fonso.as_str().to_owned());
        }
        if let Self::Exists(_) = self {
            // Somebody who is there doesn't vanish because of a refusal.
            return self;
        }
        match heard {
            Heard::DidNotRun => self,
            Heard::Error { why } if is_one_of(why, &NOT_LOOKED_AT) => self,
            Heard::Refused { why, .. } if is_one_of(why, &NOT_KEPT) => self,
            Heard::Refused { why, .. }
                if self == Self::MayHaveHired && is_one_of(why, &OF_THE_KEY) =>
            {
                self
            }
            Heard::Refused { .. } => Self::Settled,
            Heard::Started { .. }
            | Heard::Abandoned { .. }
            | Heard::Failed { .. }
            | Heard::Error { .. }
            | Heard::NoAnswer
            | Heard::Unreadable { .. } => Self::MayHaveHired,
        }
    }

    /// Whether the next press needs another key. If not, the same words have to go under the same one.
    pub fn needs_another_key(&self) -> bool {
        *self == Self::Settled
    }
}

fn is_one_of(why: &Reason, codes: &[&str]) -> bool {
    codes.iter().any(|code| why.is(code))
}

/// The key of a hire. `words` is everything that it says beside the key, and `refusals` says how often the computer has refused just that
/// for good, to this form.
pub(crate) fn key_of(
    form: &[u8; 32],
    computer: &ComputerKey,
    words: &str,
    refusals: u32,
) -> String {
    labeled_key(b"alfonso/hire/1", form, computer, words, Some(refusals))
}

/// The registry doesn't keep refusals. An older copy of the form must reach the same project even if the successful press followed a refusal.
pub(crate) fn project_key_of(form: &[u8; 32], computer: &ComputerKey, words: &str) -> String {
    labeled_key(b"alfonso/project/1", form, computer, words, None)
}

fn labeled_key(
    label: &[u8],
    form: &[u8; 32],
    computer: &ComputerKey,
    words: &str,
    refusals: Option<u32>,
) -> String {
    let mut hash = Sha256::new();
    let refusals = refusals.map(u32::to_be_bytes);
    let parts = [
        label,
        &form[..],
        computer.as_str().as_bytes(),
        words.as_bytes(),
    ];
    for part in parts
        .into_iter()
        .chain(refusals.as_ref().map(<[u8; 4]>::as_slice))
    {
        // With its length in front, the end of one part can't pass for the beginning of the next.
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part);
    }
    hex(&hash.finalize()[..16])
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let digit = |byte: u8| char::from(DIGITS[usize::from(byte & 15)]);
    let digits = bytes.iter().flat_map(|byte| [byte >> 4, *byte]);
    digits.map(digit).collect()
}

#[cfg(test)]
mod tests {
    use super::{key_of, project_key_of};

    /// Computed with another program. A form can come back after an update of the app, and then the new version has to arrive at the keys
    /// of the old one.
    #[test]
    fn a_key_stays_the_same_in_every_version() {
        let key = key_of(&[1; 32], &"studio".into(), r#"{"name":"Kestrel"}"#, 2);
        assert_eq!(key, "0a4ee0e9c7b296a8b4a8a99313b1a04b");
    }

    #[test]
    fn a_project_key_stays_the_same_in_every_version() {
        let words = r#"{"name":"Garden","roots":[],"workspaceId":"home"}"#;
        let key = project_key_of(&[1; 32], &"studio".into(), words);
        assert_eq!(key, "a4fefd15bbc4f931b7d3cd1a4c253fc2");
    }
}
