//! How the end of a tap is kept in its line, so that the same reply can be given once more after a start.

use phone_changes::{Done, End as Ended, RunState, Why};
use phone_views::Json;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::kotlin::{CommandId, End, Refused};

/// The id of a command as its line and the services have it.
pub(crate) fn text_of(id: CommandId) -> String {
    format!("{id:016x}")
}

/// The other way round. `None` for a line that somebody else has written.
pub(crate) fn id_of(text: &str) -> Option<CommandId> {
    let id = CommandId::from_str_radix(text, 16).ok()?;
    (text_of(id) == text).then_some(id)
}

/// What the app hears of the end of a tap.
pub(crate) fn end_of(end: Ended) -> End {
    match end {
        Ended::Done(Done::Plain) => End::Done,
        Ended::Done(done) => End::Did(done),
        Ended::Refused(refused) => End::Refused(match refused.why {
            Why::StorageFull => Refused::StorageFull,
            Why::Storage => Refused::Storage,
            Why::Moving => Refused::Moving,
            Why::MovedAway => Refused::MovedAway,
            Why::NotPaired => Refused::NotPaired,
            Why::Photos(_) => Refused::WithoutPhotos,
            Why::Code(code) => Refused::Code(code),
        }),
        Ended::Restoring => End::Restoring,
        // Whoever has taken it back is told by the page.
        Ended::NotSent | Ended::TakenBack => End::NotSent,
        Ended::MaybeArrived { looked, word } => End::MaybeArrived { looked, word },
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Line {
    Done,
    Kept,
    Stopped { was_running: bool },
    Room { room: String, finished: bool },
    Applied(String),
    Scheduled(String),
    Started(String),
    StopIncomplete(String),
    Code(String),
    StorageFull,
    Storage,
    Moving,
    MovedAway,
    WithoutPhotos,
    NotSent,
    Restoring,
    MaybeArrived { looked: bool, word: Option<String> },
}

/// The bytes for the line. Only the ends of a tap are ever kept, and the others count as "nobody knows".
pub(crate) fn write(end: &End) -> Vec<u8> {
    let line = match end.clone() {
        End::Done | End::Did(Done::Plain) => Line::Done,
        // After a start of the app, the computer names the move again, and it alone knows how that one stands by then.
        End::Did(Done::Moves { .. }) => Line::Done,
        End::Did(Done::Kept) => Line::Kept,
        End::Did(Done::Stopped { was_running }) => Line::Stopped { was_running },
        End::Did(Done::Room { room, finished }) => Line::Room { room, finished },
        End::Did(Done::Ran { how, answer }) => {
            let answer = answer.get().to_owned();
            match how {
                RunState::Applied => Line::Applied(answer),
                RunState::Scheduled => Line::Scheduled(answer),
                RunState::Started => Line::Started(answer),
                RunState::StopIncomplete => Line::StopIncomplete(answer),
            }
        }
        End::Refused(Refused::Code(code)) => Line::Code(code),
        End::Refused(Refused::StorageFull) => Line::StorageFull,
        End::Refused(Refused::Storage) => Line::Storage,
        End::Refused(Refused::Moving) => Line::Moving,
        End::Refused(Refused::MovedAway) => Line::MovedAway,
        End::Refused(Refused::WithoutPhotos) => Line::WithoutPhotos,
        End::NotSent => Line::NotSent,
        End::Restoring => Line::Restoring,
        End::MaybeArrived { looked, word } => Line::MaybeArrived { looked, word },
        // The answer to a reading has no line.
        End::Refused(_)
        | End::Draft(_)
        | End::Staged(_)
        | End::RecordPiece(_)
        | End::Shared(_)
        | End::ContentReported(_) => Line::MaybeArrived {
            looked: false,
            word: None,
        },
    };
    serde_json::to_vec(&line).expect("it has only texts and yes or no")
}

/// Reads such bytes. What can't be read was written by another version of the app, and then nobody knows it.
pub(crate) fn read(bytes: &[u8]) -> End {
    let ran = |how, answer| {
        let answer = RawValue::from_string(answer).ok().map(Json::from);
        answer.map(|answer| End::Did(Done::Ran { how, answer }))
    };
    let end = match serde_json::from_slice(bytes) {
        Ok(Line::Done) => Some(End::Done),
        Ok(Line::Kept) => Some(End::Did(Done::Kept)),
        Ok(Line::Stopped { was_running }) => Some(End::Did(Done::Stopped { was_running })),
        Ok(Line::Room { room, finished }) => Some(End::Did(Done::Room { room, finished })),
        Ok(Line::Applied(answer)) => ran(RunState::Applied, answer),
        Ok(Line::Scheduled(answer)) => ran(RunState::Scheduled, answer),
        Ok(Line::Started(answer)) => ran(RunState::Started, answer),
        Ok(Line::StopIncomplete(answer)) => ran(RunState::StopIncomplete, answer),
        Ok(Line::Code(code)) => Some(End::Refused(Refused::Code(code))),
        Ok(Line::StorageFull) => Some(End::Refused(Refused::StorageFull)),
        Ok(Line::Storage) => Some(End::Refused(Refused::Storage)),
        Ok(Line::Moving) => Some(End::Refused(Refused::Moving)),
        Ok(Line::MovedAway) => Some(End::Refused(Refused::MovedAway)),
        Ok(Line::WithoutPhotos) => Some(End::Refused(Refused::WithoutPhotos)),
        Ok(Line::NotSent) => Some(End::NotSent),
        Ok(Line::Restoring) => Some(End::Restoring),
        Ok(Line::MaybeArrived { looked, word }) => Some(End::MaybeArrived { looked, word }),
        Err(_) => None,
    };
    end.unwrap_or(End::MaybeArrived {
        looked: false,
        word: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_comes_back_as_it_was() {
        let answer = RawValue::from_string(r#"{"outcome":"applied"}"#.into()).expect("it's JSON");
        let ran = |how| {
            let answer = answer.clone().into();
            End::Did(Done::Ran { how, answer })
        };
        for end in [
            End::Done,
            End::Did(Done::Kept),
            End::Did(Done::Stopped { was_running: true }),
            End::Did(Done::Room {
                room: "rm_1".into(),
                finished: false,
            }),
            ran(RunState::Applied),
            ran(RunState::Scheduled),
            ran(RunState::Started),
            ran(RunState::StopIncomplete),
            End::Refused(Refused::Code("title_empty".into())),
            End::Refused(Refused::StorageFull),
            End::Refused(Refused::Storage),
            End::Refused(Refused::Moving),
            End::Refused(Refused::MovedAway),
            End::Refused(Refused::WithoutPhotos),
            End::NotSent,
            End::Restoring,
            End::MaybeArrived {
                looked: true,
                word: Some("odd".into()),
            },
        ] {
            assert_eq!(read(&write(&end)), end);
        }
        let nobody_knows = End::MaybeArrived {
            looked: false,
            word: None,
        };
        assert_eq!(read(b"something newer"), nobody_knows);
    }

    #[test]
    fn a_line_of_somebody_else_has_no_id_of_ours() {
        assert_eq!(id_of(&text_of(0xab)), Some(0xab));
        assert_eq!(id_of(&text_of(u64::MAX)), Some(u64::MAX));
        for text in ["", "ab", "m-1", "00000000000000AB", "+0000000000000ab"] {
            assert_eq!(id_of(text), None, "{text}");
        }
    }
}
