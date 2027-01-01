//! How a command and its reply look to the service.

use serde_json::{Value, json, value::RawValue};

use crate::{
    AgainAction, AgainBlocked,
    events::{AnswerError, Command, Recorded, TapEnd},
};

impl Command {
    /// The name of the operation.
    pub fn operation(&self) -> &'static str {
        match self {
            Self::Answer { .. } => "ask.persist_answer",
            Self::AskBack { .. } => "ask.request_clarification",
            Self::Keep { .. } | Self::TakeBack { .. } => "ask.keep_for_later",
            Self::Again {
                action: AgainAction::Open,
                ..
            } => "ask.reopen",
            Self::Again {
                action: AgainAction::Park,
                ..
            } => "ask.keep_for_later",
            Self::Dismiss { .. } => "ask.resolve_user_ask_checked",
        }
    }

    /// Its parameters, as JSON. Without the photos: how they are named depends on the computer that they are brought to, and only
    /// whoever sends knows that.
    pub fn params(&self) -> String {
        let params = match self {
            Self::Answer {
                question,
                revision,
                answer,
                at,
                photos: _,
                notes,
            } => {
                let member = match answer {
                    crate::Answer::Words(_) | crate::Answer::Proposal { .. } => "answer",
                    crate::Answer::Form(_) => "answers",
                };
                let mut params = json!({
                    "requestID": question.as_str(),
                    "expectedRevision": revision,
                    "answeredAt": at,
                    member: answer.json(),
                });
                if let crate::Answer::Proposal {
                    reply: Some(reply), ..
                } = answer
                {
                    params["reply"] = reply.as_str().into();
                }
                let notes = notes.as_deref();
                if let Some(notes) = notes.and_then(|notes| serde_json::from_str(notes).ok()) {
                    params["reviewRound"] = notes;
                }
                params
            }
            Self::AskBack {
                question, text, at, ..
            } => {
                json!({ "requestID": question.as_str(), "requestText": text, "atMs": at })
            }
            Self::Keep {
                question,
                note: None,
            } => json!({ "id": question.as_str() }),
            Self::Keep { question, note } => json!({ "id": question.as_str(), "note": note }),
            // To leave the note out would put the question off once more.
            Self::TakeBack { question } => json!({ "id": question.as_str(), "note": null }),
            Self::Again {
                question,
                revision,
                note,
                ..
            } => {
                let mut params = json!({ "id": question.as_str(), "revision": revision });
                if let Some(note) = note {
                    params["note"] = json!(note);
                }
                params
            }
            Self::Dismiss {
                question,
                revision,
                at,
            } => json!({ "requestID": question.as_str(), "expectedRevision": revision, "at": at }),
        };
        params.to_string()
    }
}

impl TapEnd {
    /// Reads the reply to any [`Command`], or the error with which the service refused it. The reply may stand in
    /// `{"result": …}`.
    ///
    /// `None` if it can't be read. Then the computer has probably done it, but only the question itself can say so.
    pub fn read(body: &[u8]) -> Option<Self> {
        let whole: &RawValue = serde_json::from_slice(body).ok()?;
        let raw = member(whole, "result").unwrap_or(whole);
        let value: Value = serde_json::from_str(raw.get()).ok()?;
        let copy = |name| member(raw, name).map(|raw| raw.to_owned().into());
        let text = |value: &Value, name: &str| value.get(name)?.as_str().map(str::to_owned);
        match value.get("ok") {
            Some(Value::Bool(true)) => {
                return copy("request").map(|record| Self::Recorded(Recorded::Question(record)));
            }
            Some(Value::Bool(false)) | None => {}
            Some(_) => return None,
        }
        if let Some(code) = text(&value, "code") {
            if code == "ask_not_reopenable" {
                let reason = value.get("detail").and_then(|detail| detail.get("reason"));
                let reason = reason.and_then(Value::as_str).unwrap_or_default();
                return Some(Self::AgainBlocked(AgainBlocked::read(reason)));
            }
            let errors = value.get("errors").and_then(Value::as_array);
            let error = |error: &Value| {
                Some(AnswerError {
                    question: text(error, "question_id")?,
                    reason: text(error, "reason")?,
                })
            };
            return Some(Self::Refused {
                code,
                record: copy("request"),
                errors: errors.into_iter().flatten().filter_map(error).collect(),
            });
        }
        if value.get("thread").is_some_and(Value::is_array) {
            return copy("thread").map(|thread| Self::Recorded(Recorded::Thread(thread)));
        }
        if value.get("id").is_some_and(Value::is_string)
            && value.get("revision").and_then(Value::as_u64).is_some()
            && value.get("previous").is_some_and(Value::is_object)
        {
            return Some(Self::Recorded(Recorded::Again));
        }
        value
            .get("kept_for_later")
            .map(|_| Self::Recorded(Recorded::Kept(copy("kept_for_later"))))
    }
}

/// One member of an object, unread. `None` if it's missing or null.
pub(crate) fn member<'a>(raw: &'a RawValue, name: &str) -> Option<&'a RawValue> {
    #[derive(serde::Deserialize)]
    struct Members<'a>(#[serde(borrow)] std::collections::HashMap<String, &'a RawValue>);
    let Members(members) = serde_json::from_str(raw.get()).ok()?;
    (members.get(name).copied()).filter(|raw| raw.get() != "null")
}
