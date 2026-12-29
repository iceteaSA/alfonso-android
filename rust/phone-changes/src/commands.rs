//! Running a command in a chat, and letting muted notices through again.

use std::fmt;

use phone_wire::Json;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::ends::{Done, Refused, RunState};
use crate::events::{Answer, Outcome};
use crate::lanes::Order;
use crate::reading::{Read, object};
use crate::table::{Stamp, Tap};

/// Runs a command that the person has seen a preview of.
#[derive(Clone, PartialEq, Eq)]
pub struct RunCommand {
    /// The part of the computer that has the command.
    pub module: String,
    /// The command.
    pub command: String,
    /// What it's about, as the computer has named it, for example a chat.
    pub subject: Json,
    /// What the person has filled in: a JSON object.
    pub args: Json,
    /// The version of the preview that the person saw.
    pub preview: String,
}

/// Without what the person has filled in.
impl fmt::Debug for RunCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RunCommand({} {})", self.module, self.command)
    }
}

/// What became of a run that an earlier process of the app has sent. Nothing goes out for it any more, so this is all that will ever be
/// known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LastRun {
    /// Its service has given this answer, and it holds: it has run, or nothing has.
    Answered(Answer),
    /// Surely nothing has reached its service.
    NotSent,
    /// Nobody can say whether it ran. With the last answer, if that names an outcome that this version of the app doesn't know.
    Open(Option<Answer>),
}

impl LastRun {
    /// By what has become of each of its sends, the oldest first. `None` stands for one of which nobody knows it yet, and as an answer it
    /// means that it's too early to say something. All of them had the same id, so its service took them for one run.
    ///
    /// Whoever reads "nothing has run" will perhaps run it once more. So that's only said when no send can have done it: an answer
    /// says nothing about a later send that may have arrived.
    pub fn of(sends: &[Option<Outcome>]) -> Option<Self> {
        let read = |send: &Outcome| match send {
            Outcome::Ran(answer) => Some(any().read(answer)),
            _ => None,
        };
        let known = sends.iter().flatten().map(|send| (send, read(send)));
        let known: Vec<(&Outcome, Option<Read>)> = known.collect();
        // It has run, whatever the others say or will say.
        for (send, read) in known.iter().rev() {
            if let (Outcome::Ran(answer), Some(Read::Done(_))) = (send, read) {
                return Some(Self::Answered(answer.clone()));
            }
        }
        (known.len() == sends.len()).then(|| Self::without_a_run(&known))
    }

    /// The same when no answer says that it has run.
    fn without_a_run(sends: &[(&Outcome, Option<Read>)]) -> Self {
        let did_nothing = |(send, read): &(&Outcome, Option<Read>)| {
            matches!(send, Outcome::DidNotRun(_)) || matches!(read, Some(Read::DidNotRun))
        };
        let mut not_taken = None;
        for (at, (send, read)) in sends.iter().enumerate().rev() {
            let answer = match send {
                Outcome::DidNotRun(_) => continue,
                Outcome::Unknown | Outcome::LeftOut => return Self::Open(None),
                Outcome::Ran(answer) => answer,
            };
            return match read {
                Some(Read::DidNotRun) => {
                    not_taken.get_or_insert(answer);
                    continue;
                }
                Some(Read::Unclear(_)) => Self::Open(Some(answer.clone())),
                Some(Read::Refused { settles: true, .. }) => Self::Answered(answer.clone()),
                // It says something about this send only.
                Some(Read::Refused { .. }) if sends[..at].iter().all(did_nothing) => {
                    Self::Answered(answer.clone())
                }
                _ => Self::Open(None),
            };
        }
        not_taken.map_or(Self::NotSent, |answer| Self::Answered(answer.clone()))
    }
}

/// What an answer means depends on nothing of the command.
fn any() -> Tap {
    let nothing: Json = RawValue::NULL.to_owned().into();
    Tap::RunCommand(RunCommand {
        module: String::new(),
        command: String::new(),
        subject: nothing.clone(),
        args: nothing,
        preview: String::new(),
    })
}

/// Lets notices through again that were muted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unmute {
    /// The number that the computer has given the mute.
    pub mute: i64,
}

impl RunCommand {
    /// A command about a chat goes in turn with what else the person sends there.
    pub(crate) fn order(&self) -> Order {
        #[derive(Deserialize)]
        struct Subject {
            session: Chat,
        }
        #[derive(Deserialize)]
        struct Chat {
            session: String,
        }
        let subject = self.subject.get();
        match serde_json::from_str::<Subject>(subject) {
            Ok(about) => Order::chat(&about.session.session),
            Err(_) => Order::command(subject),
        }
    }

    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        // It came from the computer as JSON, or was made as JSON, so it can always be read.
        let value = |json: &Json| serde_json::from_str::<Value>(json.get()).unwrap_or_default();
        json!({
            "module": self.module,
            "id": self.command,
            "subject": value(&self.subject),
            "args": value(&self.args),
            "preview_version": self.preview,
            "request_id": stamp.id.text(),
        })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        #[derive(Deserialize)]
        struct Wire {
            outcome: String,
        }
        let Some(Wire { outcome }) = object(raw) else {
            return Read::Unclear(None);
        };
        let how = match outcome.as_str() {
            "applied" => RunState::Applied,
            "scheduled" => RunState::Scheduled,
            "started" => RunState::Started,
            "stop_incomplete" => RunState::StopIncomplete,
            // With all of these nothing has run, or it has changed nothing.
            "preview_stale"
            | "not_applied"
            | "not_ready"
            | "approval_declined"
            | "approval_expired"
            | "approval_unavailable"
            | "approval_busy"
            | "device_proof_required" => return Read::settled(Refused::with_code(outcome)),
            // The reply is still ending. Asked again, the service looks once more whether it has.
            "stop_all_turn_not_ended" => {
                let at_last = Read::settled(Refused::with_code(outcome));
                return Read::AskAgain(Box::new(at_last));
            }
            // The service itself has lost an answer, and may find out what has happened. If it can't, nobody may say that it failed.
            "outcome_unknown" => return Read::AskAgain(Box::new(Read::Unclear(Some(outcome)))),
            // This send did nothing. But the service knows the id, so an earlier one has arrived and may have run.
            "request_conflict" => return Read::refused(Refused::with_code(outcome)),
            // The list of words grows. A new one may mean that it ran or that it didn't.
            _ => return Read::Unclear(Some(outcome)),
        };
        Read::Done(Done::Ran {
            how,
            answer: raw.to_owned().into(),
        })
    }
}

impl Unmute {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        json!({ "muteId": self.mute })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Wire {
            mute_id: i64,
        }
        match object::<Wire>(raw) {
            Some(wire) if wire.mute_id == self.mute => Read::Done(Done::Plain),
            _ => Read::Unclear(None),
        }
    }
}
