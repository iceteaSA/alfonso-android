//! The restore status shared by the read and each watch frame. Computer-side actions and history are not read.

use serde::de::DeserializeOwned;
use serde_json::{Value, value::RawValue};

use crate::answer::{Fields, Unexpected, body};

/// Read a whole status.
pub const READ: &str = "callosum.restore_read";
/// Watch whole statuses.
pub const WATCH: &str = "callosum.restore_watch";
/// Set the tick on one task.
pub const TODO_SET: &str = "callosum.restore_todo_set";

open_words! {
    /// What has become of the run.
    State {
        /// Restoration is under way.
        Running => "running",
        /// Restoration stopped with work that may still be done.
        Stopped => "stopped",
        /// Only part of the restore succeeded.
        Partial => "partial",
        /// Restoration finished.
        Done => "done",
        /// Local changes were reversed.
        Undone => "undone",
        /// The restore expired before completing.
        Expired => "expired",
    }
}

open_words! {
    /// The work under way.
    Phase {
        /// Check what is present on the destination.
        Here => "here",
        /// Download and prepare the saved data.
        Prepare => "prepare",
        /// Check the prepared data before placing it.
        Check => "check",
        /// Apply the saved data.
        Place => "place",
        /// Start a part after placing its data.
        Start => "start",
        /// Reverse local changes.
        Undo => "undo",
    }
}

open_words! {
    /// How far a part has come.
    PartState {
        /// No work has started.
        Waiting => "waiting",
        /// The service isn't running while its data is restored.
        Held => "held",
        /// Saved data is being prepared.
        Preparing => "preparing",
        /// The saved data is ready to apply.
        Prepared => "prepared",
        /// The saved data is being applied.
        Placing => "placing",
        /// The part is restored.
        Back => "back",
        /// The part was left out of the result.
        LeftOut => "left_out",
        /// The part has been put back as it was before the restore.
        AsBefore => "as_before",
    }
}

/// What the paired phone can read about a restore.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// The current run or the newest run still requiring a decision.
    pub run: Option<Run>,
    /// Work left for the person, even after the run leaves the status.
    pub todo: Option<Todo>,
    /// False for an empty or unrelated object: it can't confirm that a list has been completed.
    pub is_snapshot: bool,
}

/// One run's progress and outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// Identifies the run across snapshots.
    pub id: Option<String>,
    /// The run's state, not the current step.
    pub state: Option<State>,
    /// What the current step is doing.
    pub phase: Option<Phase>,
    /// What the current step is about.
    pub step_part: Option<String>,
    /// Whether the run is undoing the whole restore.
    pub undoing: Option<bool>,
    /// Whether a process is holding the run's lock.
    pub alive: Option<bool>,
    /// Whether the destination was changed.
    pub changed: Option<bool>,
    /// Whether the previous computer left the account.
    pub lost_removed: Option<bool>,
    /// The previous computer's name.
    pub lost_name: Option<String>,
    /// Whether the run is restoring the previous computer itself.
    pub lost_this_computer: Option<bool>,
    /// The parts in plan order.
    pub parts: Vec<Part>,
    /// The raw cause list, interpreted by the shared cause reader.
    pub causes: Value,
}

/// One part from the restore plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The part's service id.
    pub id: Option<String>,
    /// How far this part has come.
    pub state: Option<PartState>,
    /// Bytes prepared so far.
    pub done_bytes: Option<u64>,
    /// Bytes to prepare in all.
    pub total_bytes: Option<u64>,
    /// The raw cause list for this part.
    pub causes: Value,
}

/// The remaining work for one run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Todo {
    /// The run these tasks belong to.
    pub run: Option<String>,
    /// The tasks in the service's order.
    pub rows: Vec<Task>,
}

/// A task that may be ticked independently of the restore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    /// The id the service expects when setting the tick.
    pub id: Option<String>,
    /// Whether the task was ticked.
    pub done: Option<bool>,
    /// The row is itself a cause, without an enclosing `causes` member.
    pub cause: Value,
}

/// Reads a whole snapshot, including the empty status. Fields and rows that cannot be read don't spoil their neighbors.
pub fn read(bytes: &[u8]) -> Result<Status, Unexpected> {
    let fields = serde_json::from_str::<Fields<'_>>(body(bytes)?.get())?;
    let run = record(&fields, "run");
    let todo = record(&fields, "todo");
    let recent = fields
        .one("recent")
        .is_some_and(|raw| raw.get().starts_with('['));
    Ok(Status {
        is_snapshot: recent || run.is_some() || todo.is_some(),
        run: run.as_ref().map(read_run),
        todo: todo.as_ref().map(|todo| Todo {
            run: word(todo, "run"),
            rows: rows(todo, "rows").map(|row| task(&row)).collect(),
        }),
    })
}

fn read_run(fields: &Fields<'_>) -> Run {
    let step = record(fields, "step");
    let lost = record(fields, "lost");
    Run {
        id: word(fields, "run"),
        state: word(fields, "state").map(State::from),
        phase: step
            .as_ref()
            .and_then(|step| word(step, "phase"))
            .map(Phase::from),
        step_part: step.as_ref().and_then(|step| word(step, "module")),
        undoing: field(fields, "undoing"),
        alive: field(fields, "alive"),
        changed: field(fields, "changed"),
        lost_removed: field(fields, "lost_removed"),
        lost_name: lost.as_ref().and_then(|lost| word(lost, "name")),
        lost_this_computer: lost.as_ref().and_then(|lost| field(lost, "this_computer")),
        parts: rows(fields, "modules").map(|row| part(&row)).collect(),
        causes: field(fields, "causes").unwrap_or_default(),
    }
}

fn part(fields: &Fields<'_>) -> Part {
    Part {
        id: word(fields, "module"),
        state: word(fields, "state").map(PartState::from),
        done_bytes: field(fields, "done_bytes"),
        total_bytes: field(fields, "total_bytes"),
        causes: field(fields, "causes").unwrap_or_default(),
    }
}

fn task(fields: &Fields<'_>) -> Task {
    let cause = ["code", "group", "module", "values", "started"]
        .into_iter()
        .filter_map(|key| Some((key.to_owned(), field(fields, key)?)))
        .collect();
    Task {
        id: word(fields, "id"),
        done: field(fields, "done"),
        cause: Value::Object(cause),
    }
}

fn field<T: DeserializeOwned>(fields: &Fields<'_>, key: &str) -> Option<T> {
    serde_json::from_str(fields.one(key)?.get()).ok()
}

fn word(fields: &Fields<'_>, key: &str) -> Option<String> {
    field::<String>(fields, key).filter(|word| !word.is_empty())
}

fn record<'a>(fields: &Fields<'a>, key: &str) -> Option<Fields<'a>> {
    serde_json::from_str(fields.one(key)?.get()).ok()
}

fn rows<'a>(fields: &Fields<'a>, key: &str) -> impl Iterator<Item = Fields<'a>> {
    let raw = fields
        .one(key)
        .and_then(|raw| serde_json::from_str::<Vec<&RawValue>>(raw.get()).ok());
    raw.into_iter()
        .flatten()
        .filter_map(|entry| serde_json::from_str(entry.get()).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::{Kind, kind_of};
    use crate::services::CALLOSUM;

    #[test]
    fn restore_catalog_kinds_are_as_recorded() {
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../fixtures/restore-status-v1/cases.json")).unwrap();
        let operations: Vec<_> = cases
            .iter()
            .filter_map(|case| case.get("operation"))
            .collect();
        assert_eq!(operations.len(), 3);
        for operation in operations {
            let kind = match (operation["kind"].as_str(), operation["delivery"].as_str()) {
                (Some("query"), None) => Kind::Question,
                (Some("query"), Some("watch")) => Kind::Watch,
                (Some("mutate"), None) => Kind::Change,
                _ => panic!("unknown recorded operation {operation}"),
            };
            assert_eq!(
                kind_of(CALLOSUM, operation["name"].as_str().unwrap()),
                Some(kind)
            );
        }
    }

    #[test]
    fn restore_members_are_independent_and_new_words_remain_open() {
        assert!(read(b"[]").is_err());
        assert!(!read(b"{}").unwrap().is_snapshot);
        let status = read(br#"{"result":{"run":{"state":"suspended","step":{"phase":"compare"},
            "can":42,"modules":[null,{"module":"new","state":"skipped","done_bytes":false,"total_bytes":60},{}]},
            "todo":{"rows":[{"id":"abc","group":"settings","code":"new_code"}]}}}"#).unwrap();
        let run = status.run.unwrap();
        assert_eq!(run.state, Some(State::Other("suspended".into())));
        assert_eq!(run.phase, Some(Phase::Other("compare".into())));
        assert_eq!(run.alive, None);
        assert_eq!(run.parts[0].state, Some(PartState::Other("skipped".into())));
        assert_eq!(run.parts[0].done_bytes, None);
        assert_eq!(run.parts[0].total_bytes, Some(60));
        assert_eq!(run.parts[1].id, None);
        let todo = status.todo.unwrap();
        assert_eq!(todo.rows[0].done, None);
        assert_eq!(todo.rows[0].cause["code"], "new_code");
    }
}
