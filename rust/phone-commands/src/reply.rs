//! What the end of a run means.

use crate::events::RunEnd;
use crate::facts::{Fact, read_facts};
use crate::json::Members;
use crate::page::{How, Opens, OpensKind, WhyNothing};
use crate::wire::value_refused;

/// The end of a run as it came.
pub(crate) struct Reply {
    pub how: How,
    pub facts: Vec<Fact>,
    pub opens: Option<Opens>,
    /// The key of the value that the service doesn't take.
    pub value: Option<String>,
}

/// The codes with which a computer says that this phone may not run anything there.
const NOT_ALLOWED: [&str; 8] = [
    "not_exposed",
    "fed_not_exposed",
    "not_permitted",
    "forbidden",
    "unauthorized",
    "caller_not_admitted",
    "fed_unknown_operation",
    "unknown_method",
];

impl Reply {
    pub fn read(end: &RunEnd) -> Self {
        let how = match end {
            RunEnd::Answered(body) => return Self::answered(body),
            RunEnd::Open { body } => {
                // A word that this app knows would have settled it, so there was a reason not to believe this one.
                let said = body.as_deref().map(Self::answered);
                return said
                    .filter(|said| matches!(said.how, How::OtherWord(_)))
                    .unwrap_or_else(|| How::Open.into());
            }
            RunEnd::Refused { code, detail } => {
                let value = value_refused(code, detail.as_deref());
                let nothing = if value.is_some() {
                    WhyNothing::ValueNotTaken
                } else if NOT_ALLOWED.contains(&code.as_str()) {
                    WhyNothing::NotAllowed
                } else {
                    WhyNothing::Refused(code.clone())
                };
                return Self {
                    value,
                    ..How::NothingRan(nothing).into()
                };
            }
            RunEnd::NotSent => How::NothingRan(WhyNothing::NotReached),
            RunEnd::NotStored => How::NothingRan(WhyNothing::NotStored),
        };
        how.into()
    }

    fn answered(body: &[u8]) -> Self {
        let read = || {
            let reply = Members::of_body(body)?;
            let outcome = reply.filled("outcome")?;
            Some((outcome, reply))
        };
        let Some((outcome, reply)) = read() else {
            return How::Open.into();
        };
        let how = match outcome.as_str() {
            "applied" => How::Applied,
            "scheduled" => How::Scheduled,
            "started" => How::Started,
            "stop_incomplete" => How::StopIncomplete,
            "stop_all_turn_not_ended" => How::ReplyNotEnded,
            // The service was asked again already, and still can't tell.
            "outcome_unknown" => How::Open,
            "preview_stale" => How::NothingRan(WhyNothing::Stale),
            "not_ready" => How::NothingRan(WhyNothing::NotReady),
            "not_applied"
            | "approval_declined"
            | "approval_expired"
            | "approval_unavailable"
            | "approval_busy"
            | "device_proof_required"
            // Summarize history found no message that it could put into a summary yet. That's an ordinary end.
            | "no_safe_boundary"
            | "request_conflict" => How::NothingRan(WhyNothing::Said(outcome)),
            _ => How::OtherWord(outcome),
        };
        Self {
            how,
            facts: read_facts(&reply),
            opens: reply.members("open").and_then(|open| {
                let kind = match open.text("kind")?.as_str() {
                    "ask" => OpensKind::Question,
                    "artifact" => OpensKind::Artifact,
                    _ => return None,
                };
                let id = open.filled("id")?;
                Some(Opens { kind, id })
            }),
            value: None,
        }
    }
}

impl From<How> for Reply {
    fn from(how: How) -> Self {
        Self {
            how,
            facts: Vec::new(),
            opens: None,
            value: None,
        }
    }
}
