//! What the crates say to each other, in the words of the one that hears it. Nothing is decided here.

use phone_approval::{Age, Answered};
use phone_changes::{
    AgainQuestion, Answer, AnswerQuestion, Answers, Choice, Clarify, Dismiss, End, FormAnswer,
    Keep, KeepForLater, Outcome, Tap, Why, WhyNot,
};
use phone_question::{
    AgainAction, AgainBlocked, AnswerError, Command, Given, NotSent, Recorded, TapEnd,
};
use phone_views::{Json, Millis, NeedsKey};
use serde_json::Value;

use super::taps::Settles;
use crate::driver::{ChangeEnd, NotRun, UnknownCause};

/// The codes for what the driver says about a change itself. The pages know them as words of a computer, and the first one
/// says that nothing was recorded.
const NOT_OFFERED: &str = "unknown_method";
const TOO_LARGE: &str = "too_large";
const TOO_LARGE_FOR_AN_APPROVAL: &str = "elicitation_request_too_large";

/// For a tap, "not offered" and "too large" are a refusal. Neither passes by waiting.
pub(super) fn refusal_of_the_driver(end: ChangeEnd, is_approval: bool) -> ChangeEnd {
    let code = match end {
        ChangeEnd::DidNotRun(NotRun::NotOffered) => NOT_OFFERED,
        ChangeEnd::DidNotRun(NotRun::TooLarge) if is_approval => TOO_LARGE_FOR_AN_APPROVAL,
        ChangeEnd::DidNotRun(NotRun::TooLarge) => TOO_LARGE,
        end => return end,
    };
    ChangeEnd::Ran(Answer::Refused {
        code: code.into(),
        detail: None,
        message: None,
    })
}

pub(super) fn outcome_of(end: ChangeEnd) -> Outcome {
    match end {
        ChangeEnd::Ran(answer) => Outcome::Ran(answer),
        ChangeEnd::DidNotRun(why) => Outcome::DidNotRun(match why {
            NotRun::NotDispatched => WhyNot::NotDispatched,
            NotRun::Updating => WhyNot::Updating,
            NotRun::Restoring => WhyNot::Restoring,
            NotRun::NoConnection
            | NotRun::NotReady
            | NotRun::TooLarge
            | NotRun::NotOffered
            | NotRun::NotReadable => WhyNot::NotReady,
        }),
        ChangeEnd::Unknown(UnknownCause::AnswerLeftOut) => Outcome::LeftOut,
        ChangeEnd::Unknown(_) => Outcome::Unknown,
    }
}

/// The same for the outbox and for the files, which know all of them themselves.
pub(crate) fn outcome_for_the_outbox(end: ChangeEnd) -> chat_outbox::Outcome {
    use chat_outbox::{NotRun as Their, Outcome as Ends};
    match end {
        ChangeEnd::Ran(Answer::Body(body)) => {
            Ends::Answered(String::from_utf8_lossy(&body).into_owned())
        }
        ChangeEnd::Ran(Answer::Refused { code, detail, .. }) => Ends::Refused {
            code,
            detail: detail.and_then(|detail| String::from_utf8(detail).ok()),
        },
        ChangeEnd::DidNotRun(why) => Ends::DidNotRun(match why {
            NotRun::NoConnection => Their::NoConnection,
            // Only a piece of a file can't be read, and `chat_files` hears that in its own words.
            NotRun::Updating | NotRun::NotReady | NotRun::NotReadable | NotRun::NotDispatched => {
                Their::NotReady
            }
            NotRun::Restoring => Their::Restoring,
            NotRun::TooLarge => Their::TooLarge,
            NotRun::NotOffered => Their::NotOffered,
        }),
        ChangeEnd::Unknown(UnknownCause::AnswerLeftOut) => Ends::LeftOut,
        ChangeEnd::Unknown(_) => Ends::Unknown,
    }
}

/// What the page of a question sends, as `phone_changes` takes it: the tap, the moment that the page has named, and what
/// it settles. `round` is that of the form in the version that is answered.
pub(super) fn tap_of(command: Command, round: u64) -> (Tap, Option<Millis>, Settles) {
    match command {
        Command::Answer {
            question,
            revision,
            answer,
            at,
            photos,
            notes,
        } => {
            let tap = Tap::Answer(AnswerQuestion {
                question: question.as_str().into(),
                revision,
                answer: match answer {
                    phone_question::Answer::Words(words) => Answers::One(words.into()),
                    phone_question::Answer::Proposal { yes, reply } => Answers::Proposal {
                        yes,
                        reply: reply.map(Into::into),
                    },
                    phone_question::Answer::Form(answers) => Answers::Form {
                        round,
                        answers: (answers.into_iter())
                            .map(|(id, given)| (id, form_answer(given)))
                            .collect(),
                    },
                },
                photos: photos_of(photos),
                notes: notes.map(phone_changes::Notes),
            });
            (
                tap,
                Some(at),
                Some((NeedsKey::Question(question), signed(revision))),
            )
        }
        Command::AskBack {
            question,
            text,
            at,
            photos,
        } => {
            let tap = Tap::Clarify(Clarify {
                question: question.as_str().into(),
                text: text.into(),
                photos: photos_of(photos),
            });
            (tap, Some(at), None)
        }
        Command::Keep { question, note } => {
            let tap = Tap::KeepForLater(KeepForLater {
                question: question.as_str().into(),
                keep: Keep::Yes(note.map(Into::into)),
            });
            (tap, None, None)
        }
        Command::TakeBack { question } => {
            let tap = Tap::KeepForLater(KeepForLater {
                question: question.as_str().into(),
                keep: Keep::No,
            });
            (tap, None, None)
        }
        Command::Again {
            question,
            revision,
            action,
            note,
        } => {
            let again = AgainQuestion {
                question: question.as_str().into(),
                revision,
                note: note.map(Into::into),
            };
            let tap = match action {
                AgainAction::Open => Tap::OpenAgain(again),
                AgainAction::Park => Tap::ParkClosed(again),
            };
            (tap, None, None)
        }
        Command::Dismiss {
            question,
            revision,
            at,
        } => {
            let tap = Tap::Dismiss(Dismiss {
                question: question.as_str().into(),
                revision,
                words: None,
            });
            (
                tap,
                Some(at),
                Some((NeedsKey::Question(question), signed(revision))),
            )
        }
    }
}

/// `phone_changes` names a photo only by its id on the storage. What else is known of it, `chat_files` needs.
fn photos_of(photos: Vec<phone_question::Photo>) -> Vec<phone_changes::Photo> {
    let photo = |photo: phone_question::Photo| phone_changes::Photo {
        file: photo.id,
        name: photo.name,
    };
    photos.into_iter().map(photo).collect()
}

pub(super) fn signed(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

fn form_answer(given: Given) -> FormAnswer {
    match given {
        Given::Option(id) => FormAnswer::One(Choice::Option(id)),
        Given::Own(words) => FormAnswer::One(Choice::Own(words.into())),
        Given::Text(words) => FormAnswer::Text(words.into()),
        Given::Number(number) => FormAnswer::Number(number),
        Given::Several { options, own } => {
            let options = options.into_iter().map(Choice::Option);
            let own = own.map(|words| Choice::Own(words.into()));
            FormAnswer::Several(options.chain(own).collect())
        }
    }
}

/// The end of a tap as the page of its question takes it. `answer` is the last one that has come about it, to the tap or to
/// a look.
pub(super) fn end_for_a_question(end: End, answer: Option<&Answer>, is_updating: bool) -> TapEnd {
    let body = match answer {
        Some(Answer::Body(body)) => Some(&body[..]),
        Some(Answer::Refused { .. }) | None => None,
    };
    match end {
        End::Done(_) => {
            let said = body.and_then(TapEnd::read);
            said.or_else(|| {
                // A look has found it, and then the answer is the question itself.
                let record = body.and_then(record_in)?;
                Some(TapEnd::Recorded(Recorded::Question(record)))
            })
            .unwrap_or(TapEnd::Unknown { record: None })
        }
        End::Refused(refused) => match refused.why {
            Why::StorageFull | Why::Storage => TapEnd::NotSent(NotSent::NotStored),
            Why::Moving => TapEnd::NotSent(NotSent::Moving),
            Why::MovedAway => TapEnd::NotSent(NotSent::MovedAway),
            Why::NotPaired => TapEnd::NotSent(NotSent::NotPaired),
            Why::Photos(_) => TapEnd::NotSent(NotSent::WithoutPhotos),
            Why::Code(code) if code == "ask_not_reopenable" => {
                if let Some(end @ TapEnd::AgainBlocked(_)) = body.and_then(TapEnd::read) {
                    return end;
                }
                let detail = match answer {
                    Some(Answer::Refused { detail, .. }) => detail.as_deref(),
                    _ => None,
                };
                let detail = detail.and_then(|detail| serde_json::from_slice::<Value>(detail).ok());
                let reason = detail
                    .as_ref()
                    .and_then(|detail| detail.get("reason"))
                    .and_then(Value::as_str);
                TapEnd::AgainBlocked(AgainBlocked::read(reason.unwrap_or_default()))
            }
            Why::Code(code) => TapEnd::Refused {
                code,
                record: refused.question.map(|now| now.row.raw),
                errors: (refused.problems.into_iter())
                    .map(|problem| AnswerError {
                        question: problem.question,
                        reason: problem.reason,
                    })
                    .collect(),
            },
        },
        End::TakenBack => TapEnd::NotSent(NotSent::TakenBack),
        End::Restoring => TapEnd::NotSent(NotSent::Restoring),
        End::NotSent if is_updating => TapEnd::NotSent(NotSent::Updating),
        End::NotSent => TapEnd::NotSent(NotSent::Unreachable),
        End::MaybeArrived { .. } => TapEnd::Unknown {
            record: body.and_then(record_in),
        },
    }
}

/// The question in an answer of `ask.get`, bare or in its `result`.
pub(super) fn record_in(body: &[u8]) -> Option<Json> {
    let whole: Value = serde_json::from_slice(body).ok()?;
    let record = whole.get("result").unwrap_or(&whole);
    record.get("requestID")?.as_str()?;
    let raw = serde_json::value::to_raw_value(record).ok()?;
    Some(raw.into())
}

/// The version of a question, and the round of its form that waits in it.
pub(super) fn version_and_round(record: &str) -> Option<(u64, u64)> {
    let record: Value = serde_json::from_str(record).ok()?;
    let revision = match record.get("revision") {
        None => 1,
        Some(revision) => revision.as_u64()?,
    };
    // Without a word about it, it's the last one that is listed.
    let last = || record.get("rounds")?.as_array()?.last()?.get("round");
    let round = record.get("round").filter(|round| !round.is_null());
    Some((revision, round.or_else(last)?.as_u64()?))
}

/// The end of an answer as the page of its approval takes it. It reads the computer's word itself.
pub(super) fn end_for_an_approval(end: End, answer: Option<&Answer>, sent_at: Millis) -> Answered {
    match end {
        End::Refused(refused)
            if matches!(
                refused.why,
                Why::Storage | Why::StorageFull | Why::NotPaired
            ) =>
        {
            return Answered::NotSent;
        }
        End::NotSent | End::Restoring | End::TakenBack => return Answered::NotSent,
        End::Done(_) | End::Refused(_) | End::MaybeArrived { .. } => {}
    }
    match answer {
        Some(Answer::Body(body)) => Answered::Answered(body.clone(), age(sent_at)),
        Some(Answer::Refused { code, message, .. }) => Answered::Refused {
            code: code.clone(),
            message: message.clone().unwrap_or_default(),
        },
        None => Answered::NotKnown(None),
    }
}

/// How old something is that was asked for at this moment. Nothing says yet how far the phone's clock is off: that comes
/// with the answers of the account's service, and only for cards without a time of their own.
pub(super) fn age(asked: Millis) -> Age {
    Age {
        asked,
        clock_ahead: None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// Two crates write the same call. If they wrote it differently, the one that repeats a tap would do something else than
    /// the page says.
    #[test]
    fn a_tap_of_a_question_page_is_the_call_that_the_page_means() {
        let question = || "ask-1".into();
        let given = [
            ("a", Given::Option("x".into())),
            ("b", Given::Own("mine".into())),
            ("c", Given::Text("words".into())),
            ("d", Given::Number(15.0)),
            (
                "e",
                Given::Several {
                    options: vec!["x".into(), "y".into()],
                    own: Some("more".into()),
                },
            ),
        ];
        let answers: BTreeMap<_, _> = given.map(|(id, given)| (id.to_owned(), given)).into();
        let commands = [
            Command::Answer {
                question: question(),
                revision: 3,
                answer: phone_question::Answer::Words("Yes".into()),
                at: 7,
                photos: Vec::new(),
                notes: None,
            },
            Command::Answer {
                question: question(),
                revision: 3,
                answer: phone_question::Answer::Proposal {
                    yes: true,
                    reply: None,
                },
                at: 7,
                photos: Vec::new(),
                notes: None,
            },
            Command::Answer {
                question: question(),
                revision: 3,
                answer: phone_question::Answer::Proposal {
                    yes: false,
                    reply: Some("Not now".into()),
                },
                at: 7,
                photos: Vec::new(),
                notes: None,
            },
            Command::Answer {
                question: question(),
                revision: 3,
                answer: phone_question::Answer::Form(answers),
                at: 7,
                photos: Vec::new(),
                notes: None,
            },
            Command::AskBack {
                question: question(),
                text: "Which?".into(),
                at: 7,
                photos: Vec::new(),
            },
            Command::Keep {
                question: question(),
                note: None,
            },
            Command::Keep {
                question: question(),
                note: Some("Friday".into()),
            },
            Command::TakeBack {
                question: question(),
            },
            Command::Dismiss {
                question: question(),
                revision: 3,
                at: 7,
            },
        ];
        for command in commands {
            let (operation, params) = (command.operation(), command.params());
            let (tap, at, _) = tap_of(command, 1);
            let call = first_call(tap, at.unwrap_or(7));
            assert_eq!(call.operation, operation);
            let ours: Value = serde_json::from_str(&call.params).expect("it's JSON");
            let theirs: Value = serde_json::from_str(&params).expect("it's JSON");
            assert_eq!(ours, theirs, "{operation}");
        }
    }

    fn first_call(tap: Tap, at: Millis) -> phone_changes::Call {
        use phone_changes::{Action, Changes, Command, CommandId, ComputerId, Event, Now};
        let now = Now {
            steady: 0,
            real: at,
            lasting: at,
        };
        let (mut changes, _) = Changes::start(phone_changes::Found::default(), now);
        changes.handle(Event::SessionUp(ComputerId(1)), now);
        let command = Command {
            id: CommandId(1),
            computer: ComputerId(1),
            given: phone_changes::Given::First,
            tap,
            until: None,
        };
        changes.handle(Event::Tap(command), now);
        let actions = changes.handle(Event::LineStored(CommandId(1)), now);
        let sent = actions.into_iter().find_map(|action| match action {
            Action::Send { call, .. } => Some(call),
            _ => None,
        });
        sent.expect("it goes out")
    }

    #[test]
    fn the_round_is_that_of_the_version_which_is_answered() {
        for (record, found) in [
            (r#"{"revision":4,"round":2}"#, Some((4, 2))),
            (r#"{"rounds":[{"round":1},{"round":3}]}"#, Some((1, 3))),
            (
                r#"{"revision":4,"round":null,"rounds":[{"round":1}]}"#,
                Some((4, 1)),
            ),
            (r#"{"revision":4}"#, None),
            (r#"{"revision":"x","round":2}"#, None),
            ("[]", None),
        ] {
            assert_eq!(version_and_round(record), found, "{record}");
        }
    }
}
