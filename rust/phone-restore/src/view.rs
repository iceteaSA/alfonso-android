use phone_causes::{Of, Reasons, Trouble, View, known_name};
use phone_wire::restore as wire;
use serde_json::{Value, json};

use crate::{Problem, Restore};

macro_rules! display_words {
    ($name:ident { $($word:ident),+ $(,)? }) => {
        impl From<&wire::$name> for $name {
            fn from(word: &wire::$name) -> Self {
                match word {
                    $(wire::$name::$word => Self::$word,)+
                    wire::$name::Other(_) => Self::Other,
                }
            }
        }
    };
}

/// What has become of the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// There is work under way.
    Running,
    /// The run stopped before it could finish.
    Stopped,
    /// Some parts could not be put back.
    Partial,
    /// The run finished.
    Done,
    /// The changes on this computer were put back as before.
    Undone,
    /// The time to finish the run has passed.
    Expired,
    /// The phone doesn't have a label for this state.
    Other,
}

/// What the run is doing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Finding what is already on this computer.
    Here,
    /// Preparing the saved bytes.
    Prepare,
    /// Checking before a part is put back.
    Check,
    /// Putting back data or applying settings.
    Place,
    /// Starting a part again.
    Start,
    /// Reversing a change.
    Undo,
    /// The phone doesn't have a label for this step.
    Other,
}

/// How far a part has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartState {
    /// This part hasn't started yet.
    Waiting,
    /// This part is held while the restore runs.
    Held,
    /// The part's data is being prepared.
    Preparing,
    /// The part's data is ready to be put back.
    Prepared,
    /// The part is being put back.
    Placing,
    /// The part is back.
    Back,
    /// The part was left out.
    LeftOut,
    /// The part is as it was before the restore.
    AsBefore,
    /// The phone doesn't have a label for this part's state.
    Other,
}

display_words! {
    State { Running, Stopped, Partial, Done, Undone, Expired }
}
display_words! {
    Phase { Here, Prepare, Check, Place, Start, Undo }
}
display_words! {
    PartState { Waiting, Held, Preparing, Prepared, Placing, Back, LeftOut, AsBefore }
}

/// Everything worth showing about the restore on an open computer page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// The current run or the last run still needing attention.
    pub run: Option<Run>,
    /// Tasks in the computer's order. Completed tasks may stay until this page is closed.
    pub todo: Vec<Task>,
}

/// A run, its parts, and the facts that explain what has changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The run's display state.
    pub state: Option<State>,
    /// What is happening now, when the run names a step.
    pub phase: Option<Phase>,
    /// What the current step is about, if named.
    pub step_part: Option<String>,
    /// Whether this is an undo of the whole run rather than a single part.
    pub undoing: Option<bool>,
    /// The combined progress, only during preparation and only when some part reports both byte counts.
    pub bytes: Option<Bytes>,
    /// Whether a process is running the restore. A running state without a process isn't a failure.
    pub alive: Option<bool>,
    /// Whether anything on the destination has changed.
    pub changed: Option<bool>,
    /// Whether the lost computer is already out of the account.
    pub lost_removed: Option<bool>,
    /// The name of the lost computer.
    pub lost_name: Option<String>,
    /// Whether the lost computer and the destination are the same.
    pub lost_this_computer: Option<bool>,
    /// The parts in plan order.
    pub parts: Vec<Part>,
    /// Causes for the run, put into the phone's language.
    pub trouble: Option<Trouble>,
}

/// The two byte counts for one progress bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bytes {
    /// Prepared bytes so far.
    pub done: i64,
    /// Bytes to prepare in all.
    pub total: i64,
}

impl Bytes {
    pub(crate) fn sum(run: &wire::Run) -> Option<Self> {
        if run.phase != Some(wire::Phase::Prepare) {
            return None;
        }
        run.parts
            .iter()
            .filter_map(|part| {
                // Kotlin reads these as signed Longs, so an oversized count must not turn negative.
                Some(Self {
                    done: i64::try_from(part.done_bytes?).unwrap_or(i64::MAX),
                    total: i64::try_from(part.total_bytes?).unwrap_or(i64::MAX),
                })
            })
            .reduce(|sum, part| Self {
                done: sum.done.saturating_add(part.done),
                total: sum.total.saturating_add(part.total),
            })
    }
}

/// One row of the restore's parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The part's service id.
    pub id: Option<String>,
    /// The localized name of the part, when this app knows it.
    pub name: Option<String>,
    /// The part's state, when the computer names one.
    pub state: Option<PartState>,
    /// Causes for this part.
    pub trouble: Option<Trouble>,
}

/// A to-do row and the cause that explains it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    /// Give this back to set the tick. Without an unambiguous id the task is read-only.
    pub id: Option<String>,
    /// Whether the row should look ticked. It may show a tick that is still on its way.
    pub done: Option<bool>,
    /// The displayed tick is waiting for its answer or for a fresh reading afterwards.
    pub pending: bool,
    /// A newer cause code still gets a general message for its category.
    pub cause: Option<Trouble>,
}

/// Why a tick didn't settle as requested. A refusal may also carry a cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Nothing was sent.
    NotSent,
    /// The computer declined the tick.
    Refused,
    /// The tick might have arrived, but the reply didn't.
    MayHaveRun,
}

impl Restore {
    /// Put the status into shapes and localized causes ready to draw.
    pub fn card(&self, view: &View<'_>) -> Option<Card> {
        let run = self.status.run.as_ref().map(|run| Run {
            state: run.state.as_ref().map(State::from),
            phase: run.phase.as_ref().map(Phase::from),
            step_part: run.step_part.clone(),
            undoing: run.undoing,
            bytes: self.shown_bytes,
            alive: run.alive,
            changed: run.changed,
            lost_removed: run.lost_removed,
            lost_name: run.lost_name.clone(),
            lost_this_computer: run.lost_this_computer,
            parts: run
                .parts
                .iter()
                .map(|part| shown_part(part, view))
                .collect(),
            trouble: show(&run.causes, view),
        });
        let todo: Vec<_> = self
            .status
            .todo
            .iter()
            .flat_map(|todo| {
                todo.rows.iter().map(move |row| Task {
                    id: row.id.clone(),
                    done: self.done(todo.run.as_deref(), row),
                    pending: self
                        .ticks
                        .iter()
                        .any(|tick| tick.run == todo.run && row.id.as_ref() == Some(&tick.id)),
                    cause: show_task(row.cause.clone(), view),
                })
            })
            .collect();
        (run.is_some() || !todo.is_empty()).then_some(Card { run, todo })
    }

    /// The result of pressing a task's box, with any cause that can be shown.
    pub fn notice(&self, view: &View<'_>) -> (Option<Notice>, Option<Trouble>) {
        match &self.problem {
            None => (None, None),
            Some(Problem::NotSent) => (Some(Notice::NotSent), None),
            Some(Problem::MayHaveRun) => (Some(Notice::MayHaveRun), None),
            Some(Problem::Refused(reasons, message)) => (Some(Notice::Refused), {
                reasons
                    .as_ref()
                    .and_then(|reasons| reasons.show(view, message.as_deref()))
            }),
        }
    }
}

fn shown_part(part: &wire::Part, view: &View<'_>) -> Part {
    let name = part
        .id
        .as_deref()
        .and_then(|id| known_name(Of::Module, id, view.language));
    let view = View {
        module: part.id.as_deref().unwrap_or(view.module),
        ..*view
    };
    Part {
        id: part.id.clone(),
        name,
        state: part.state.as_ref().map(PartState::from),
        trouble: show(&part.causes, &view),
    }
}

fn show(causes: &Value, view: &View<'_>) -> Option<Trouble> {
    Reasons::in_value(&json!({"causes": causes}))?.show(view, None)
}

fn show_task(mut cause: Value, view: &View<'_>) -> Option<Trouble> {
    // Unknown codes still carry their group's words. An absent group needn't hide the row's cause.
    if !cause["group"].is_string() {
        cause["group"] = json!("other");
    }
    show(&json!([cause]), view)
}
