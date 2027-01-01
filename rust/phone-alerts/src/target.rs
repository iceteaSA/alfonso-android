//! What a tap opens, and the ticket that stands for it.

use std::fmt;

use phone_merge::{ApprovalId, ComputerKey, FonsoId, Millis, QuestionId, RoomId};

use crate::inside::{Place, Thing};

/// What a tap on a notification opens. All of it comes from a sealed text, or from this app itself.
///
/// Look for the thing on the computer that has sent it. Only a question and a Fonso's message may be found on another one,
/// because they move with their Fonso.
#[derive(Clone, PartialEq, Eq)]
pub enum Target {
    /// A question or a form.
    Question {
        /// The computer that has sent it.
        computer: ComputerKey,
        /// Its id.
        id: QuestionId,
    },
    /// An approval.
    Approval {
        /// The only computer that can take the answer.
        computer: ComputerKey,
        /// The card on that computer.
        id: ApprovalId,
        /// How often the card was opened again. 0 at first.
        round: u64,
    },
    /// A review.
    Review {
        /// The computer that has it.
        computer: ComputerKey,
        /// Its id.
        id: String,
    },
    /// A room at one of its posts.
    Room {
        /// The computer that has sent it.
        computer: ComputerKey,
        /// The room.
        id: RoomId,
        /// The number of the post.
        post: u64,
    },
    /// A Fonso's chat at one message.
    Message {
        /// The computer that has sent it.
        computer: ComputerKey,
        /// The Fonso.
        fonso: FonsoId,
        /// The chat, as its program there calls it.
        chat: String,
        /// The message in the chat.
        call: String,
        /// When the computer sent it, from the authenticated notification payload. The chat can tell whether a missing message is still coming.
        event_at_ms: Millis,
        /// The part of the computer that runs the chat.
        runner: String,
        /// The program that the Fonso works in.
        harness: String,
    },
    /// A Fonso's chat where it was, wherever the Fonso is now. A message to it has stopped there.
    Chat {
        /// The Fonso.
        fonso: FonsoId,
    },
    /// No page, only the prompt for "Verify it's you", and only while this computer still asks for the same.
    Confirmation {
        /// The computer that asks.
        computer: ComputerKey,
        /// What it calls the request.
        reference: String,
        /// Until when.
        expires_at: Millis,
    },
    /// A notice.
    Notice {
        /// The only computer that has it. Two computers can have the same number for two of them.
        computer: ComputerKey,
        /// Its number there.
        id: i64,
    },
    /// The bell at its notices. An alert that sums up several of them leads there.
    Notices,
    /// The bell. It's for everything of which nobody can say what it is or which computer has sent it. **The alerts about notices that an
    /// earlier version of the app has shown lead here as well.**
    Bell,
    /// The page of the account.
    Account,
    /// The computers that other devices have added: the card if there's one, otherwise the bell.
    Additions,
}

impl Target {
    /// What a thing opens when it's certain which computer has sent it.
    pub(crate) fn of(
        thing: &Thing,
        id: &str,
        expires: Option<Millis>,
        computer: &ComputerKey,
        event_at_ms: Millis,
    ) -> Self {
        let computer = computer.clone();
        match thing {
            Thing::Question => Self::Question {
                computer,
                id: id.into(),
            },
            Thing::Approval { card, round } => Self::Approval {
                computer,
                id: card.as_str().into(),
                round: *round,
            },
            Thing::Review => Self::Review {
                computer,
                id: id.into(),
            },
            Thing::Room { room, post } => Self::Room {
                computer,
                id: room.as_str().into(),
                post: *post,
            },
            Thing::Message(Some(place)) => {
                let Place {
                    fonso,
                    chat,
                    call,
                    runner,
                    harness,
                } = place.clone();
                Self::Message {
                    computer,
                    fonso: fonso.into(),
                    chat,
                    call,
                    event_at_ms,
                    runner,
                    harness,
                }
            }
            Thing::Confirmation { reference } => match expires {
                Some(expires_at) => Self::Confirmation {
                    computer,
                    reference: reference.clone(),
                    expires_at,
                },
                None => Self::Bell,
            },
            Thing::Notice { number } => Self::Notice {
                computer,
                id: *number,
            },
            Thing::NoticeSummary => Self::Notices,
            Thing::Message(None) => Self::Bell,
        }
    }

    /// As it's kept beside its ticket: a list of texts, the first of which says what it is.
    pub(crate) fn to_text(&self) -> String {
        let number = |number: &dyn ToString| number.to_string();
        let parts: Vec<String> = match self {
            Self::Question { computer, id } => {
                vec!["question".into(), computer.to_string(), id.to_string()]
            }
            Self::Approval {
                computer,
                id,
                round,
            } => vec![
                "approval".into(),
                computer.to_string(),
                id.to_string(),
                number(round),
            ],
            Self::Review { computer, id } => {
                vec!["review".into(), computer.to_string(), id.clone()]
            }
            Self::Room { computer, id, post } => vec![
                "room".into(),
                computer.to_string(),
                id.to_string(),
                number(post),
            ],
            Self::Message {
                computer,
                fonso,
                chat,
                call,
                event_at_ms,
                runner,
                harness,
            } => vec![
                "message".into(),
                computer.to_string(),
                fonso.to_string(),
                chat.clone(),
                call.clone(),
                runner.clone(),
                harness.clone(),
                number(event_at_ms),
            ],
            Self::Confirmation {
                computer,
                reference,
                expires_at,
            } => vec![
                "confirmation".into(),
                computer.to_string(),
                reference.clone(),
                number(expires_at),
            ],
            Self::Chat { fonso } => vec!["chat".into(), fonso.to_string()],
            Self::Notice { computer, id } => {
                vec!["notice".into(), computer.to_string(), number(id)]
            }
            Self::Notices => vec!["notices".into()],
            Self::Bell => vec!["bell".into()],
            Self::Account => vec!["account".into()],
            Self::Additions => vec!["additions".into()],
        };
        serde_json::Value::from(parts).to_string()
    }

    pub(crate) fn from_text(text: &str) -> Option<Self> {
        let parts: Vec<String> = serde_json::from_str(text).ok()?;
        let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
        Some(match parts[..] {
            ["question", computer, id] => Self::Question {
                computer: computer.into(),
                id: id.into(),
            },
            ["approval", computer, id, round] => Self::Approval {
                computer: computer.into(),
                id: id.into(),
                round: round.parse().ok()?,
            },
            ["review", computer, id] => Self::Review {
                computer: computer.into(),
                id: id.into(),
            },
            ["room", computer, id, post] => Self::Room {
                computer: computer.into(),
                id: id.into(),
                post: post.parse().ok()?,
            },
            [
                "message",
                computer,
                fonso,
                chat,
                call,
                runner,
                harness,
                event_at_ms,
            ] => Self::Message {
                computer: computer.into(),
                fonso: fonso.into(),
                chat: chat.into(),
                call: call.into(),
                event_at_ms: event_at_ms.parse().ok()?,
                runner: runner.into(),
                harness: harness.into(),
            },
            ["confirmation", computer, reference, expires_at] => Self::Confirmation {
                computer: computer.into(),
                reference: reference.into(),
                expires_at: expires_at.parse().ok()?,
            },
            ["chat", fonso] => Self::Chat {
                fonso: fonso.into(),
            },
            ["notice", computer, id] => Self::Notice {
                computer: computer.into(),
                id: id.parse().ok()?,
            },
            ["notices"] => Self::Notices,
            ["bell"] => Self::Bell,
            ["account"] => Self::Account,
            ["additions"] => Self::Additions,
            _ => return None,
        })
    }
}

impl fmt::Debug for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Target(..)")
    }
}

/// A random number that stands for a [`Target`]. It's all that a notification carries, because any app on the phone can
/// start a page of this one with whatever it likes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Ticket(pub(crate) [u8; 16]);

impl Ticket {
    /// Any number, for the tests of those who only carry it.
    #[doc(hidden)]
    pub fn for_tests(number: [u8; 16]) -> Self {
        Self(number)
    }

    /// As it goes into the notification.
    pub fn to_hex(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub(crate) fn from_hex(text: &str) -> Option<Self> {
        from_hex(text).map(Self)
    }
}

impl fmt::Debug for Ticket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ticket(..)")
    }
}

/// Reads lowercase hex of exactly this length.
pub(crate) fn from_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.as_bytes();
    if text.len() != 2 * N {
        return None;
    }
    let digit = |byte: u8| match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    };
    let mut bytes = [0; N];
    for (byte, two) in bytes.iter_mut().zip(text.as_chunks::<2>().0) {
        let [high, low] = *two;
        *byte = digit(high)? << 4 | digit(low)?;
    }
    Some(bytes)
}
