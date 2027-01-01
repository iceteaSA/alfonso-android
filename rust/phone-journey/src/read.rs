//! Reading what a computer says about a move, about the computers, and in a refusal.
//!
//! What this version doesn't know is left out one by one, so that a new word in one place doesn't take the whole card away. Only what a
//! rule hangs on has to be there: which move it is, and how far.

use std::sync::Arc;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::page::{Busy, Loss, Lost, Refusal, Says, Service, ServiceSaid, StopRefusal, WhyStopped};

/// The answer isn't what was asked for. It says nothing else, because an answer has names in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unexpected;

/// The body, bare or in its `{"result": …}`.
fn object(body: &[u8]) -> Result<Value, Unexpected> {
    let mut whole: Value = serde_json::from_slice(body).map_err(|_| Unexpected)?;
    let inner = whole.get_mut("result").map(Value::take);
    Some(inner.unwrap_or(whole))
        .filter(Value::is_object)
        .ok_or(Unexpected)
}

fn read<T: DeserializeOwned>(from: Value) -> Result<T, Unexpected> {
    serde_json::from_value(from).map_err(|_| Unexpected)
}

fn filled(text: Option<&str>) -> Option<Arc<str>> {
    let text = text?.trim();
    (!text.is_empty()).then(|| text.into())
}

fn text(from: &Value, name: &str) -> Option<Arc<str>> {
    filled(from.get(name)?.as_str())
}

// A move

/// How far a move is, by the word of the computer that it leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Far {
    /// `preparing`, `exported`
    Gathers,
    /// `sealed`
    Sealed,
    /// `published`: the other computer can take it, or has just done so.
    Published,
    /// `releasing`
    Clears,
    /// `released`
    Arrived,
    /// `aborted`
    Stopped,
    /// A step that this version doesn't know. The move hasn't ended.
    Elsewhere,
}

impl Far {
    pub fn of(step: &str) -> Self {
        match step {
            "preparing" | "exported" => Self::Gathers,
            "sealed" => Self::Sealed,
            "published" => Self::Published,
            "releasing" => Self::Clears,
            "released" => Self::Arrived,
            "aborted" => Self::Stopped,
            _ => Self::Elsewhere,
        }
    }

    pub fn is_over(self) -> bool {
        matches!(self, Self::Arrived | Self::Stopped)
    }
}

/// What only a repair can end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StuckAs {
    Fork,
    BrokenWord,
    Stop,
}

/// Why a step is held up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hold {
    pub service: Option<Service>,
    pub gets_ready: bool,
}

/// A move as one of its computers has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub cut: Arc<str>,
    pub fonso: Arc<str>,
    /// The computer that says this is the one that the Fonso leaves.
    pub leaves: bool,
    pub far: Far,
    /// The other computer.
    pub peer: Option<Arc<str>>,
    pub peer_name: Option<Arc<str>>,
    /// The key of the start. Whoever has that key has started it.
    pub key: Option<Arc<str>>,
    /// Somebody wants it to stop.
    pub is_stopping: bool,
    pub stuck: Option<StuckAs>,
    pub hold: Option<Hold>,
    pub why: WhyStopped,
    pub reasons: Option<phone_causes::Reasons>,
    pub details: Option<Arc<str>>,
    pub losses: Arc<[Loss]>,
    pub warnings: Arc<[Arc<str>]>,
}

#[derive(Deserialize)]
struct RawMove {
    cut_id: String,
    agent_id: String,
    side: String,
    step: String,
    #[serde(default)]
    peer: Value,
    #[serde(default)]
    peer_name: Value,
    #[serde(default)]
    request_key: Value,
    #[serde(default)]
    abort_requested: Value,
    #[serde(default)]
    status: Value,
    #[serde(default)]
    hold: Value,
    #[serde(default)]
    reason: Value,
    #[serde(default)]
    detail: Value,
    #[serde(default)]
    losses: Value,
    #[serde(default)]
    warnings: Value,
}

impl From<RawMove> for Record {
    fn from(raw: RawMove) -> Self {
        let hold = (!raw.hold.is_null()).then(|| Hold {
            service: text(&raw.hold, "module_id"),
            gets_ready: raw.hold["code"] == "unavailable",
        });
        Self {
            cut: raw.cut_id.into(),
            fonso: raw.agent_id.into(),
            leaves: raw.side == "source",
            far: Far::of(&raw.step),
            peer: filled(raw.peer.as_str()),
            peer_name: filled(raw.peer_name.as_str()),
            key: filled(raw.request_key.as_str()),
            is_stopping: !raw.abort_requested.is_null(),
            stuck: match raw.status.as_str() {
                Some("held_as_fork") => Some(StuckAs::Fork),
                Some("contract_violation") => Some(StuckAs::BrokenWord),
                Some("abort_stuck") => Some(StuckAs::Stop),
                _ => None,
            },
            hold,
            why: why_stopped(raw.reason.as_str(), &raw.detail),
            reasons: raw
                .detail
                .get("detail")
                .and_then(phone_causes::Reasons::in_value),
            details: text(&raw.detail, "reason").or_else(|| text(&raw.detail, "message")),
            losses: losses(&raw.losses).into(),
            warnings: list(&raw.warnings)
                .filter_map(|one| text(one, "message"))
                .collect(),
        }
    }
}

fn list(from: &Value) -> impl Iterator<Item = &Value> {
    from.as_array().into_iter().flatten()
}

fn why_stopped(reason: Option<&str>, detail: &Value) -> WhyStopped {
    if reason == Some("operator") {
        return WhyStopped::ByPerson;
    }
    let Some(service) = text(detail, "module_id") else {
        return WhyStopped::CouldntFinish;
    };
    let said = match (detail["state"].as_str(), detail["code"].as_str()) {
        (Some("advanced"), _) => ServiceSaid::HasOtherData,
        (Some("unknown"), _) => ServiceSaid::CouldntVerify,
        (_, Some("not_exportable")) => ServiceSaid::CouldntPrepare,
        _ => ServiceSaid::Refused,
    };
    WhyStopped::ByService(service, said)
}

/// One for each service and reason, in the order of the computer.
fn losses(from: &Value) -> Vec<Loss> {
    let mut sums: Vec<(Service, String, u64)> = Vec::new();
    for one in list(from) {
        let (Some(service), Some(reason)) = (text(one, "participant"), text(one, "reason")) else {
            continue;
        };
        let count = one["count"].as_u64().unwrap_or(1);
        let known = sums
            .iter_mut()
            .find(|(its, why, _)| *its == service && **why == *reason);
        match known {
            Some((.., sum)) => *sum = sum.saturating_add(count),
            None => sums.push((service, reason.to_string(), count)),
        }
    }
    let sums = sums.into_iter().map(|(service, reason, count)| Loss {
        service,
        what: match &*reason {
            "optional_participant_absent" => Lost::StayedBehind,
            _ => Lost::NotCarried(count),
        },
    });
    sums.collect()
}

/// The answer to `agent.move_status`, and to a stop.
pub(crate) fn status(body: &[u8]) -> Result<Record, Unexpected> {
    read::<RawMove>(object(body)?).map(Record::from)
}

/// The answer to `agent.moves`. **One row that can't be read makes nothing of all,** because the one that is looked for could be it.
pub(crate) fn moves(body: &[u8]) -> Result<Vec<Record>, Unexpected> {
    #[derive(Deserialize)]
    struct Raw {
        moves: Vec<RawMove>,
    }
    let raw: Raw = read(object(body)?)?;
    Ok(raw.moves.into_iter().map(Record::from).collect())
}

/// The answer to a start: what the move is called, and its first step.
pub(crate) fn started(body: &[u8]) -> Result<(Arc<str>, Far), Unexpected> {
    let its = object(body)?;
    let cut = text(&its, "cut_id").ok_or(Unexpected)?;
    let step = its["step"].as_str().unwrap_or("preparing");
    Ok((cut, Far::of(step)))
}

// The computers

/// A computer of the person, as the one that was asked knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Member {
    pub id: Arc<str>,
    pub name: Option<Arc<str>>,
    /// Why it can't take the Fonso. `None` when it can.
    pub cannot: Option<Says>,
    /// The services whose part would wait there.
    pub waits_for: Arc<[Service]>,
}

pub(crate) fn targets(body: &[u8]) -> Result<Vec<Member>, Unexpected> {
    #[derive(Deserialize)]
    struct Raw {
        targets: Vec<RawMember>,
    }
    #[derive(Deserialize)]
    struct RawMember {
        #[serde(rename = "box")]
        id: String,
        #[serde(default)]
        name: Value,
        can_take: bool,
        #[serde(default)]
        reasons: Value,
    }
    let raw: Raw = read(object(body)?)?;
    let members = raw.targets.into_iter().map(|raw| {
        let mut waits_for: Vec<Service> = Vec::new();
        for service in named(&raw.reasons, "waits_for_module") {
            if !waits_for.contains(&service) {
                waits_for.push(service);
            }
        }
        Member {
            id: raw.id.into(),
            name: filled(raw.name.as_str()),
            cannot: (!raw.can_take).then(|| cannot(&raw.reasons)),
            waits_for: waits_for.into(),
        }
    });
    Ok(members.collect())
}

/// The services that a reason of this kind names.
fn named<'a>(reasons: &'a Value, kind: &'a str) -> impl Iterator<Item = Service> + 'a {
    let its = list(reasons).filter(move |one| one["kind"] == kind);
    its.filter_map(|one| text(one, "module"))
}

fn cannot(reasons: &Value) -> Says {
    if let Some(service) = named(reasons, "version_pair_untested").next() {
        return match &*service {
            "magic-context" => Says::CannotReadMemory,
            _ => Says::CannotRead(service),
        };
    }
    let missing = named(reasons, "different_runner").next();
    missing.map_or(Says::CannotTakeIt, Says::DoesntRun)
}

// Refusals

fn detail_of(detail: Option<&[u8]>) -> Value {
    let read = detail.and_then(|detail| serde_json::from_slice(detail).ok());
    read.unwrap_or_default()
}

pub(crate) fn start_refusal(code: &str, detail: Option<&[u8]>, message: Option<&str>) -> Refusal {
    let detail = detail_of(detail);
    match code {
        "agent_busy" => Refusal::Busy(busy(&detail)),
        "not_holder" | "claim_integrity_failed" => Refusal::MovedAway,
        "unknown_member" => Refusal::TargetIsGone,
        // With this member nothing moves any more: the Fonso has arrived there, and a service still takes in its part.
        "move_in_progress" => match detail.get("late_import") {
            Some(_) => Refusal::StillArrives(text(&detail, "late_import")),
            None => Refusal::MovesAlready,
        },
        "move_cap" => Refusal::TooManyMoves,
        "participant_unavailable" => Refusal::NotReady(text(&detail, "module_id")),
        "receiver_format_unsupported" => Refusal::TargetCannotRead(text(&detail, "module")),
        "project_not_checked_out" => Refusal::NoProjectFolder(text(&detail, "project_name")),
        "workspace_not_checked_out" => Refusal::NoWorkspaceFolder(text(&detail, "workspace_name")),
        "live_ref_cap" => Refusal::TooManyChats,
        "operator_declined" => Refusal::Declined,
        "operator_presence_unavailable" => Refusal::CouldntAsk,
        "hub_not_ready" => Refusal::NotConnected,
        "identity_log_disabled" => Refusal::SharingIsOff,
        "unknown_agent" | "gone" => Refusal::NotThere,
        _ => Refusal::Other(filled(message)),
    }
}

/// By the first thing that the computer names.
fn busy(detail: &Value) -> Busy {
    let first = detail["refs"].get(0).unwrap_or(&Value::Null);
    match first["reason_code"].as_str() {
        Some("run_active") => Busy::Writing,
        Some("session_active") => Busy::ChatIsOpen,
        Some("liveness_unknown" | "busy_unknown") => Busy::CannotTell,
        // The computer's own look at the chats has a name with a dot, and it's no service.
        _ => match text(first, "participant").filter(|its| !its.contains('.')) {
            Some(service) => Busy::With(service),
            None => Busy::Something,
        },
    }
}

/// `None` when the move has gone too far to be stopped.
pub(crate) fn stop_refusal(code: &str) -> Option<StopRefusal> {
    Some(match code {
        "invalid_state" => return None,
        "operator_declined" => StopRefusal::Declined,
        "operator_presence_unavailable" => StopRefusal::CouldntAsk,
        "unknown_move" => StopRefusal::NoSuchMove,
        _ => StopRefusal::Failed,
    })
}
