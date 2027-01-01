//! An answer to `work.graph`, and a notice of `work.graph_watch`, read once.

use std::{collections::HashMap, sync::Arc};

use phone_details::{Doing, How, Millis, ModelName, OwnWords, Transcript, WorkTime, Worker};
use serde::Deserialize;
use serde_json::value::RawValue;
use sha2::{Digest as _, Sha256};

use crate::rows::{Detail, RunKind, State, StepKind, Whole, Why};

/// What can't be read. The picture that is there stays then, and is told to be old.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unreadable;

/// What a computer names an answer by: the SHA-256 of its bytes, in hexadecimal digits.
pub(crate) type Digest = Arc<str>;

/// A run as it was in one answer.
#[derive(Clone, Debug)]
pub(crate) struct Graph {
    pub kind: RunKind,
    pub title: OwnWords,
    pub whole: Whole,
    /// Two answers with the same version show the same.
    pub version: String,
    /// In the order in which they began. Each id is there once.
    pub steps: Vec<Step>,
}

/// One step as it was in one answer.
#[derive(Clone, Debug)]
pub(crate) struct Step {
    pub id: Arc<str>,
    pub kind: StepKind,
    pub name: OwnWords,
    pub model: Option<ModelName>,
    pub effort: Option<Arc<str>>,
    pub state: State,
    pub time: WorkTime,
    pub paused_reason: Option<OwnWords>,
    pub failure: Option<OwnWords>,
    pub causes: Option<phone_causes::Reasons>,
    pub detail: Option<Detail>,
    pub opens: Option<Transcript>,
    /// The ids of the steps that it needed. An answer that is cut off can name some that it doesn't have.
    pub parents: Vec<String>,
    /// The id of the round or the slice that it belongs to. It can be missing, too.
    pub group: Option<String>,
    began: Option<Millis>,
    ended: Option<Millis>,
}

/// The members of a run. One that is missing or of another type makes the whole answer unreadable: a picture without one of its
/// steps, or without a line, would look finished. Only the members that are still raw here may be missing or broken.
#[derive(Deserialize)]
struct SentRun<'a> {
    #[serde(rename = "id")]
    _id: String,
    kind: String,
    title: String,
    state: String,
    version: String,
    #[serde(borrow)]
    nodes: Vec<&'a RawValue>,
    #[serde(borrow)]
    truncated: Option<&'a RawValue>,
    #[serde(borrow)]
    total: Option<&'a RawValue>,
}

/// The same for one step.
#[derive(Deserialize)]
struct SentStep<'a> {
    id: Arc<str>,
    kind: String,
    label: String,
    state: String,
    parents: Vec<String>,
    #[serde(borrow)]
    group: Option<&'a RawValue>,
    #[serde(borrow)]
    detail: Option<&'a RawValue>,
    #[serde(borrow)]
    failure: Option<&'a RawValue>,
    #[serde(borrow)]
    causes: Option<&'a RawValue>,
    #[serde(borrow)]
    replaced: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct SentReplaced {
    code: String,
    cause: Option<String>,
}

/// Reads the answer to `work.graph`, bare or inside `{"result": ...}`, and says what the computer would name it by.
pub(crate) fn answer(body: &[u8]) -> Result<(Graph, Digest), Unreadable> {
    #[derive(Deserialize)]
    struct Wrapped<'a> {
        #[serde(borrow)]
        result: Option<&'a RawValue>,
    }
    let whole: &RawValue = serde_json::from_slice(body).map_err(|_| Unreadable)?;
    let wrapped: Wrapped<'_> = object(whole)?;
    let sent = wrapped.result.unwrap_or(whole);
    Ok((Graph::read(sent)?, digest(sent.get())))
}

fn digest(answer: &str) -> Digest {
    let sum = Sha256::digest(answer);
    let digits: String = sum.iter().map(|byte| format!("{byte:02x}")).collect();
    digits.into()
}

/// What a notice of the watch says.
pub(crate) enum Notice {
    /// The whole answer, and its digest.
    Snapshot(Box<Graph>, Digest),
    /// Something has changed, and it has to be read. There's a digest unless the notice can't be read.
    Hint(Option<Digest>),
}

/// Reads a notice. One that this version of the app can't read still says that something has changed.
pub(crate) fn notice(body: &[u8]) -> Notice {
    #[derive(Deserialize)]
    struct Sent<'a> {
        digest: Option<Digest>,
        #[serde(borrow)]
        body: Option<&'a RawValue>,
    }
    let Ok(sent) = serde_json::from_slice::<Sent<'_>>(body) else {
        return Notice::Hint(None);
    };
    match (sent.body.map(Graph::read), sent.digest) {
        (Some(Ok(graph)), Some(digest)) => Notice::Snapshot(Box::new(graph), digest),
        (_, digest) => Notice::Hint(digest),
    }
}

impl Graph {
    fn read(sent: &RawValue) -> Result<Self, Unreadable> {
        let run: SentRun<'_> = object(sent)?;
        let steps = (run.nodes.iter())
            .map(|node| Step::read(node))
            .collect::<Result<Vec<_>, _>>()?;
        let steps = once_each(steps);
        let kind = match &*run.kind {
            "consult" => RunKind::Consult,
            "campaign" => RunKind::Campaign,
            other => RunKind::Other(other.into()),
        };
        let is_cut = optional(run.truncated).unwrap_or(false);
        let here = steps.len();
        let all = optional::<u32>(run.total).filter(|all| is_cut && *all as usize > here);
        Ok(Self {
            kind,
            title: run.title.into(),
            whole: Whole::of(state(&run.state), &steps, is_cut, all),
            version: run.version,
            steps,
        })
    }
}

impl Step {
    fn read(raw: &RawValue) -> Result<Self, Unreadable> {
        let sent: SentStep<'_> = object(raw)?;
        let worker = Worker::of(raw).ok_or(Unreadable)?;
        let said = state(&sent.state);
        // For a step that isn't over, what the worker does now says more than the word for the step.
        let doing = match said {
            State::Running => worker.now().unwrap_or(Doing::Running),
            State::Paused => worker.paused(),
            State::Done | State::WaitsForReview => Doing::Ended(How::Done),
            State::Failed => Doing::Ended(How::Failed),
            State::Cancelled | State::Skipped => Doing::Ended(How::Stopped),
            State::NotStarted | State::Waiting | State::WaitsForAnswer | State::Unknown => {
                Doing::Unknown
            }
        };
        let state = match (&doing, said) {
            (_, said) if said != State::Running => said,
            (Doing::Running, _) => State::Running,
            (Doing::WaitsForAnswer, _) => State::WaitsForAnswer,
            (Doing::WaitsForResearch | Doing::Waiting, _) => State::Waiting,
            (Doing::Paused { .. } | Doing::WaitsForMoney { .. }, _) => State::Paused,
            (Doing::Ended(_) | Doing::Other(_) | Doing::Unknown, _) => State::Unknown,
        };
        let time = worker.time(&doing);
        // The words beside it can have the computer's code in them, so they never take the place of a reason that can't be read.
        let replaced = (sent.replaced).map(|raw| {
            let why = optional(Some(raw)).map_or(Why::Other, |sent| Why::of(&sent));
            Detail::Replaced(why)
        });
        let words = || optional::<String>(sent.detail).filter(|words| !words.trim().is_empty());
        Ok(Self {
            id: sent.id,
            kind: StepKind::of(&sent.kind),
            name: sent.label.into(),
            detail: (state != State::Paused)
                .then(|| {
                    replaced.or_else(|| Some(Detail::Words(words()?.trim().to_owned().into())))
                })
                .flatten(),
            model: worker.model,
            effort: worker.effort,
            state,
            time,
            failure: if state == State::Failed {
                optional::<String>(sent.failure)
                    .as_deref()
                    .and_then(phone_details::failure_words)
            } else {
                None
            },
            causes: optional(sent.causes)
                .as_ref()
                .and_then(phone_causes::Reasons::in_list),
            paused_reason: match doing {
                Doing::Paused { reason } => reason,
                _ => None,
            },
            opens: worker.transcript,
            parents: sent.parents,
            group: optional(sent.group),
            began: worker.began,
            ended: worker.ended,
        })
    }
}

/// Reads an object. A list isn't one, although serde would take the entries of one for the members in their order.
fn object<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Result<T, Unreadable> {
    let is_object = raw.get().starts_with('{');
    let read = is_object.then(|| serde_json::from_str(raw.get()).ok());
    read.flatten().ok_or(Unreadable)
}

/// A member without which the rest still says something. One that is of another type is as good as none.
fn optional<'a, T: Deserialize<'a>>(raw: Option<&'a RawValue>) -> Option<T> {
    serde_json::from_str(raw?.get()).ok()
}

/// Each id once. The computers never send one twice; if one does, what it wrote last counts.
fn once_each(steps: Vec<Step>) -> Vec<Step> {
    let last: HashMap<Arc<str>, usize> = (steps.iter().enumerate())
        .map(|(index, step)| (step.id.clone(), index))
        .collect();
    let steps = steps.into_iter().enumerate();
    (steps.filter(|(index, step)| last[&step.id] == *index))
        .map(|(_, step)| step)
        .collect()
}

/// The words of the contract for a run and for a step. In the list of the work that a Fonso has given away (`phone-details`) some
/// mean something else: "delivered" is an end there, and here it means that somebody still has to look at it. A word that isn't one of these is never taken for an end.
fn state(word: &str) -> State {
    match word {
        "pending" => State::NotStarted,
        "running" => State::Running,
        "paused" => State::Paused,
        "delivered" => State::WaitsForReview,
        "done" => State::Done,
        "failed" => State::Failed,
        "cancelled" => State::Cancelled,
        "skipped" => State::Skipped,
        _ => State::Unknown,
    }
}

impl Whole {
    fn of(state: State, steps: &[Step], is_cut: bool, of_all: Option<u32>) -> Self {
        let count = |state| crate::number(steps.iter().filter(|step| step.state == state).count());
        let began = steps.iter().filter_map(|step| step.began).min();
        // The steps that a cut answer lacks are the last ones, so it doesn't know when the run was over.
        let ended = (steps.iter().filter_map(|step| step.ended).max()).filter(|_| !is_cut);
        let time = match (state, began) {
            (State::Running, Some(since)) => WorkTime::Since {
                since,
                paused_for: 0,
            },
            (State::Done | State::Failed | State::Cancelled, Some(began)) => (ended)
                .and_then(|ended| {
                    let time = ended.checked_sub(began)?;
                    (time >= 0).then_some(WorkTime::Took { time, began, ended })
                })
                .unwrap_or(WorkTime::Unknown),
            _ => WorkTime::Unknown,
        };
        Self {
            state,
            time,
            done: count(State::Done),
            paused: count(State::Paused),
            steps: crate::number(steps.len()),
            is_cut,
            of_all,
        }
    }
}

impl StepKind {
    fn of(word: &str) -> Self {
        match word {
            "classify" => Self::Classify,
            "gather" => Self::Gather,
            "seat" => Self::Seat,
            "reader" => Self::Reader,
            "increment" => Self::Increment,
            "synthesis" => Self::Synthesis,
            "partition" => Self::Partition,
            "clarify" => Self::Clarify,
            "plan" => Self::Plan,
            "round" => Self::Round,
            "discussion" => Self::Discussion,
            "aggregate" => Self::Aggregate,
            "decision" => Self::Decision,
            "mint" => Self::Mint,
            "slice" => Self::Slice,
            "verify" => Self::Verify,
            "execution" => Self::Execution,
            other => Self::Other(other.into()),
        }
    }
}

impl Why {
    fn of(replaced: &SentReplaced) -> Self {
        let cause = replaced.cause.as_deref();
        match &*replaced.code {
            "cancel_grace_interrupted_run_superseded" => Self::RunnerRestarted,
            "cancel_grace_terminal_without_result_superseded"
                if cause == Some("cancelled_at_deadline_while_generating") =>
            {
                Self::HitItsTimeLimit
            }
            "cancel_grace_terminal_without_result_superseded" => Self::NoResult,
            "cancel_grace_active_run_superseded" => Self::RanOutOfTime,
            "cancel_grace_missing_run_superseded" => Self::NoRecord,
            "cancel_grace_unqueryable_run_superseded" => Self::RunnerNotReached,
            _ => Self::Other,
        }
    }
}

#[cfg(test)]
impl Step {
    /// A step that is done, for the tests of the arrangement.
    pub(crate) fn plain(id: &str, parents: &[&str], name: &str) -> Self {
        let sent = serde_json::json!({"id": id, "kind": "step", "label": name, "state": "done", "parents": parents});
        let raw = serde_json::value::to_raw_value(&sent).expect("JSON");
        Self::read(&raw).expect("a step")
    }
}
