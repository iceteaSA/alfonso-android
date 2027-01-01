//! What arrives through Google, before anything is opened.

use std::fmt;

/// One message as it arrived, reduced to the members that count.
///
/// Everything that isn't sealed may have been written by a stranger. So every other member is dropped here, and nothing
/// later can take an id or a text from one of them.
#[derive(Default)]
pub struct Message {
    pub(crate) version: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) id: Option<String>,
    pub(crate) sealed: Option<String>,
    pub(crate) server_notice: Option<ServerNotice>,
}

/// What the push service itself has to say about the account. A stranger can write this as well, so it only chooses a fixed text and a place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ServerNotice {
    /// Another device has added a computer.
    ComputerAdded,
    /// Everything else, also what only a later version of the app knows.
    Other,
}

/// The tag of a notification whose message has no usable id. No sealed id looks like it, so it's never shown for one.
const NO_ID: &str = "alert";

/// The service's word for an addition.
const COMPUTER_ADDED: &str = "computer-added-v1";

impl Message {
    /// Takes the names and values of the message's data.
    pub fn new<N: AsRef<str>, V: Into<String>>(data: impl IntoIterator<Item = (N, V)>) -> Self {
        let mut message = Self::default();
        for (name, value) in data {
            match name.as_ref() {
                "v" => message.version = Some(value.into()),
                "kind" => message.kind = Some(value.into()),
                "id" => message.id = Some(value.into()).filter(|id| is_id(id)),
                "cks" => message.sealed = Some(value.into()),
                "server_notice" => {
                    message.server_notice = Some(match value.into().as_str() {
                        COMPUTER_ADDED => ServerNotice::ComputerAdded,
                        _ => ServerNotice::Other,
                    });
                }
                _ => {}
            }
        }
        message
    }

    /// The tag of the notification.
    pub(crate) fn tag(&self) -> &str {
        self.id.as_deref().unwrap_or(NO_ID)
    }

    /// Whether the outside says that something is taken away without a word.
    pub(crate) fn is_silent(&self) -> bool {
        matches!(self.kind.as_deref(), Some("retraction" | "resolved"))
    }

    /// What is sealed, as bytes.
    pub(crate) fn envelope(&self) -> Option<Vec<u8>> {
        // Google carries 4 KB at most.
        let sealed = self.sealed.as_deref().filter(|it| it.len() <= 8 * 1024)?;
        from_base64(sealed)
    }
}

impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Message").finish_non_exhaustive()
    }
}

/// What the push service lets through as an id: up to 64 visible characters of ASCII, or spaces.
fn is_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|byte| (b' '..=b'~').contains(&byte))
}

/// Reads standard base64 with its padding.
fn from_base64(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if text.is_empty() || !text.len().is_multiple_of(4) {
        return None;
    }
    let padding = text.iter().rev().take_while(|byte| **byte == b'=').count();
    if padding > 2 {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    for four in text[..text.len() - padding].chunks(4) {
        let mut bits = 0_u32;
        for byte in four {
            let value = match byte {
                b'A'..=b'Z' => byte - b'A',
                b'a'..=b'z' => byte - b'a' + 26,
                b'0'..=b'9' => byte - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            bits = bits << 6 | u32::from(value);
        }
        // Four characters are three bytes. Each one that is missing at the end takes a byte with it.
        bits <<= 6 * (4 - four.len());
        bytes.extend_from_slice(&bits.to_be_bytes()[1..four.len()]);
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_is_read_as_everybody_writes_it() {
        for (text, bytes) in [
            ("Zg==", &b"f"[..]),
            ("Zm8=", b"fo"),
            ("Zm9v", b"foo"),
            ("Zm9vYg==", b"foob"),
            ("+/8A", &[0xFB, 0xFF, 0]),
        ] {
            assert_eq!(from_base64(text).as_deref(), Some(bytes), "{text}");
        }
        for text in [
            "", "Z", "Zg", "Zg=", "Z===", "====", "Zm9v\n", "-_8A", "Z=g=", "Zé==",
        ] {
            assert_eq!(from_base64(text), None, "{text}");
        }
    }
}
