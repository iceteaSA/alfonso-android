//! What a vault answers, before it means anything: something done, or a refusal.

use std::fmt;

use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::limits;

/// Why an answer can't be read. It never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unexpected(pub(crate) &'static str);

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not an answer about secrets: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// A refusal of the vault, or of the computer in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub code: String,
    /// It passes by itself.
    pub passes: bool,
    /// Proof that pairing or phone authorization stopped a reported revocation before the write.
    pub before_write: bool,
    /// The vault's word for what is wrong with a key.
    pub reason: Option<String>,
    pub sync_is_off: bool,
    pub message: Option<String>,
    pub min_length: Option<usize>,
}

impl Refusal {
    pub fn of(code: &str) -> Self {
        Self {
            code: code.to_owned(),
            passes: matches!(code, "store_error" | "pairing_unavailable"),
            before_write: authorization_refusal(code),
            reason: None,
            sync_is_off: false,
            message: None,
            min_length: None,
        }
    }
}

pub(crate) enum Reply<'a> {
    Done(&'a RawValue),
    Refused(Refusal),
}

/// An answer, bare or inside `{"result": …}`.
pub(crate) fn reply(bytes: &[u8]) -> Result<Reply<'_>, Unexpected> {
    #[derive(Deserialize)]
    struct Around<'a> {
        #[serde(borrow)]
        result: Option<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Inside<'a> {
        #[serde(borrow)]
        error: Option<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Wire {
        code: String,
        class: Option<String>,
        reason: Option<String>,
        message: Option<serde_json::Value>,
        min_length: Option<usize>,
    }
    if bytes.len() > limits::ANSWER {
        return Err(Unexpected("too long"));
    }
    let raw: &RawValue = serde_json::from_slice(bytes).map_err(|_| Unexpected("broken JSON"))?;
    let around: Around<'_> =
        serde_json::from_str(raw.get()).map_err(|_| Unexpected("not an object"))?;
    let raw = around.result.unwrap_or(raw);
    let inside: Inside<'_> =
        serde_json::from_str(raw.get()).map_err(|_| Unexpected("not an object"))?;
    let Some(error) = inside.error else {
        return Ok(Reply::Done(raw));
    };
    let wire: Wire =
        serde_json::from_str(error.get()).map_err(|_| Unexpected("a refusal without a code"))?;
    let is_transient = wire.class.as_deref() == Some("transient");
    Ok(Reply::Refused(Refusal {
        passes: is_transient || Refusal::of(&wire.code).passes,
        before_write: refused_before_write(raw),
        sync_is_off: phone_wire::vault_sync_is_off(
            &wire.code,
            wire.class.as_deref(),
            wire.reason.as_deref(),
        ),
        code: wire.code,
        reason: wire.reason,
        message: wire
            .message
            .as_ref()
            .and_then(serde_json::Value::as_str)
            .and_then(phone_wire::vault_sentence),
        min_length: wire.min_length,
    }))
}

fn authorization_refusal(code: &str) -> bool {
    code == "phone_not_registered" || crate::why::NoChanges::of(code).is_some()
}

// Additional facts (for example, whether a write started) can change the
// meaning of a refusal. Do not ignore them when deciding it never started.
fn refused_before_write(raw: &RawValue) -> bool {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ResultOnly {
        error: ErrorOnly,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ErrorOnly {
        code: String,
        class: String,
    }
    serde_json::from_str::<ResultOnly>(raw.get()).is_ok_and(|it| {
        let error = it.error;
        (error.code == "pairing_unavailable" && error.class == "transient")
            || (error.class == "permanent" && authorization_refusal(&error.code))
    })
}

/// Reads an object. The error of the JSON reader stays here, because it can quote the text.
pub(crate) fn object<'a, T: Deserialize<'a>>(
    raw: &'a RawValue,
    what: &'static str,
) -> Result<T, Unexpected> {
    serde_json::from_str(raw.get()).map_err(|_| Unexpected(what))
}

/// For a member of which `null` isn't the same as its absence.
pub(crate) fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    from: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(from).map(Some)
}

pub(crate) fn is_hex(text: &str, digits: usize) -> bool {
    text.len() == digits && (text.bytes()).all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `fed-computer:` and 32 digits, the name of a computer's vault.
pub(crate) fn is_member(text: &str) -> bool {
    (text.strip_prefix("fed-computer:")).is_some_and(|digits| is_hex(digits, 32))
}

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub(crate) fn is_ulid(text: &str) -> bool {
    text.len() == 26
        && text.as_bytes()[0] <= b'7'
        && text.bytes().all(|sign| CROCKFORD.contains(&sign))
}

/// A new id: when, and ten random bytes.
pub(crate) fn ulid(now: i64, random: [u8; 10]) -> String {
    let mut all = (u128::from(u64::try_from(now).unwrap_or(0) & 0xffff_ffff_ffff)) << 80;
    for (place, byte) in random.iter().enumerate() {
        all |= u128::from(*byte) << (8 * (9 - place));
    }
    (0..26)
        .map(|place| char::from(CROCKFORD[((all >> (5 * (25 - place))) & 31) as usize]))
        .collect()
}
