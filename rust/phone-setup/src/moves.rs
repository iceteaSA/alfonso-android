//! A Fonso's move to another harness, the program that runs it: where it can go, and how a move stands.

use std::sync::Arc;

use phone_causes::Reasons;
use phone_merge::Millis;
use phone_programs::Program;
use phone_wire::SwitchState;
use phone_words::signs::plain;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::events::{Model, Runner};
use crate::json::{Unexpected, answer, filled, object};

/// A program that runs Fonsos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Harness {
    /// What its computer calls it. That's what goes back to the computer.
    pub id: Arc<str>,
    /// Its name. `None` for one that this version of the app doesn't know and whose computer hasn't said it.
    pub name: Option<Arc<str>>,
    /// Which program that is. Two words can mean the same one, so whoever compares or names a harness takes this.
    pub program: Program,
}

impl Harness {
    /// A harness by its id. The computer's own name for it counts, if it's in this list.
    pub(crate) fn named(id: &str, targets: Option<&[Target]>) -> Self {
        let program = Program::named(id);
        let mut targets = targets.unwrap_or_default().iter();
        let told = targets.find(|target| target.harness.program == program);
        Self {
            id: id.into(),
            name: told
                .and_then(|target| target.harness.name.clone())
                .or_else(|| program.name().map(Into::into)),
            program,
        }
    }
}

/// A harness on the first page of the sheet "Move to another harness…".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// The harness.
    pub harness: Harness,
    /// The service that runs it, for the list of its models.
    pub module: Arc<str>,
    /// Whether it can be chosen, and what the move would do.
    pub offer: Offered,
}

/// Whether a harness can be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offered {
    /// It can.
    Yes {
        /// What becomes of the chat's older messages.
        history: History,
        /// The computer's own words about this move, exactly as they came. The person has to have them before their eyes when they
        /// say yes.
        notice: Option<Arc<str>>,
    },
    /// It can't.
    No(WhyNot),
}

/// What becomes of a chat's older messages in a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum History {
    /// The whole history goes along.
    Copied(WayBack),
    /// Only the messages in use go along. The older ones stay readable in this chat.
    StaysBehind,
}

/// Whether a Fonso whose history was copied can come back by a second move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayBack {
    /// It can.
    ComesBack,
    /// It can't yet.
    OneWay,
    /// This version doesn't know the harness, so it claims nothing.
    Unknown,
}

impl WayBack {
    fn from(harness: &str) -> Self {
        match Program::named(harness) {
            Program::OpenCode | Program::ClaudeCode => Self::ComesBack,
            // Nothing can bring a chat out of these as a copy.
            Program::ModelRunner | Program::Antigravity => Self::OneWay,
            Program::Pi | Program::Other(_) => Self::Unknown,
        }
    }
}

/// Why a harness can't be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyNot {
    /// The Fonso runs on it already.
    RunsOnIt,
    /// "Moving there isn't supported yet."
    NotSupported,
    /// "Not available on studio right now.", with the services that aren't ready, as the computer calls them.
    NotReady {
        /// What the computer calls them.
        services: Vec<Arc<str>>,
    },
    /// The Fonso is moving to another computer.
    FonsoMoves,
    /// Its harness can't pass on the older messages.
    HistoryCannotLeave,
    /// The other harness can't take them over.
    HistoryCannotArrive,
    /// The other harness can't open them.
    HistoryUnreadable,
    /// Its memory can't follow them.
    MemoryCannotFollow,
    /// "Not available right now.": for a reason that this version doesn't know, or because what the computer says about the move
    /// can't be read, and nobody may agree to something they weren't told.
    Other,
}

/// Reads an answer to `agent.switch_targets`.
pub(crate) fn read_targets(body: &[u8]) -> Result<Arc<[Target]>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        targets: Vec<TargetWire<'a>>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct TargetWire<'a> {
        harness: String,
        runner_module: String,
        title: String,
        offered: bool,
        reason: Option<String>,
        #[serde(borrow)]
        detail: Option<&'a RawValue>,
        #[serde(borrow)]
        history: Option<&'a RawValue>,
        #[serde(borrow)]
        notice: Option<&'a RawValue>,
    }
    let wire: Wire<'_> = answer(body)?;
    let target = |wire: TargetWire<'_>| {
        let offer = if wire.offered {
            offered(&wire.harness, wire.history, wire.notice)
        } else {
            Offered::No(why_not(wire.reason.as_deref(), wire.detail))
        };
        Target {
            harness: Harness {
                name: filled(Some(&wire.title)).map(Into::into),
                program: Program::named(&wire.harness),
                id: wire.harness.into(),
            },
            module: wire.runner_module.into(),
            offer,
        }
    };
    Ok(wire.targets.into_iter().map(target).collect())
}

fn offered(harness: &str, history: Option<&RawValue>, notice: Option<&RawValue>) -> Offered {
    let text = |raw: &RawValue| serde_json::from_str::<String>(raw.get()).ok();
    let history = match history.map(text) {
        // A computer that is older than this word always copies.
        None => History::Copied(WayBack::from(harness)),
        Some(Some(word)) if word == "copy" => History::Copied(WayBack::from(harness)),
        Some(Some(word)) if word == "sealed" => History::StaysBehind,
        Some(_) => return Offered::No(WhyNot::Other),
    };
    let notice = match notice.map(text) {
        None => None,
        Some(Some(words)) if !words.trim().is_empty() => Some(words.into()),
        Some(_) => return Offered::No(WhyNot::Other),
    };
    Offered::Yes { history, notice }
}

fn why_not(reason: Option<&str>, detail: Option<&RawValue>) -> WhyNot {
    match reason.unwrap_or_default() {
        "same_harness" => WhyNot::RunsOnIt,
        "harness_unsupported" => WhyNot::NotSupported,
        "move_unavailable" => WhyNot::NotReady {
            services: missing(detail),
        },
        "agent_moving" => WhyNot::FonsoMoves,
        "sealed_history_source_unsupported" => WhyNot::HistoryCannotLeave,
        "sealed_history_destination_unsupported" => WhyNot::HistoryCannotArrive,
        "sealed_history_parts_unreadable" => WhyNot::HistoryUnreadable,
        "sealed_history_compaction_unsupported" => WhyNot::MemoryCannotFollow,
        _ => WhyNot::Other,
    }
}

/// The targets as the page shows them to a Fonso that runs on `home`. They are the same piece unless that one is offered to it, see
/// [`Target::is_offered`].
pub(crate) fn seen_from(home: Option<&Program>, targets: &Arc<[Target]>) -> Arc<[Target]> {
    let is_wrong = |its: &Target| its.is_home(home) && matches!(its.offer, Offered::Yes { .. });
    if !targets.iter().any(is_wrong) {
        return targets.clone();
    }
    let seen = targets.iter().map(|its| Target {
        offer: match is_wrong(its) {
            true => Offered::No(WhyNot::RunsOnIt),
            false => its.offer.clone(),
        },
        ..its.clone()
    });
    seen.collect()
}

/// The services that a refusal names, each once. They only add words to it.
fn missing(detail: Option<&RawValue>) -> Vec<Arc<str>> {
    #[derive(Deserialize)]
    struct Detail {
        missing: Vec<Missing>,
    }
    #[derive(Deserialize)]
    struct Missing {
        module: String,
    }
    let detail = detail.and_then(|raw| object::<Detail>(raw).ok());
    let mut modules: Vec<Arc<str>> = Vec::new();
    for Missing { module } in detail.map(|detail| detail.missing).unwrap_or_default() {
        if modules.iter().all(|its| **its != *module) {
            modules.push(module.into());
        }
    }
    modules
}

impl Target {
    /// Whether it can be chosen by a Fonso that runs on `home`. **A computer can offer the program on which it runs already under that one's other
    /// word,** and nobody moves to where they are.
    pub(crate) fn is_offered(&self, home: Option<&Program>) -> bool {
        matches!(self.offer, Offered::Yes { .. }) && !self.is_home(home)
    }

    fn is_home(&self, home: Option<&Program>) -> bool {
        home == Some(&self.harness.program)
    }

    pub(crate) fn runner(&self) -> Runner {
        Runner {
            module: self.module.clone(),
            harness: self.harness.id.clone(),
        }
    }
}

/// A move, as its computer describes it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Record {
    pub switch: Arc<str>,
    pub from: Arc<str>,
    pub to: Arc<str>,
    pub model: Model,
    pub state: SwitchState,
    pub steps: Arc<[Step]>,
    pub cancellable: bool,
    /// Why it goes back or can't go on.
    pub stopped: Option<Stopped>,
}

/// Why a move goes back or can't go on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stopped {
    pub code: Arc<str>,
    /// The computer's sentence about it. Only there when it names the part of CortexKit that has refused the step.
    pub says: Option<Arc<str>>,
    pub reasons: Option<Reasons>,
}

impl Stopped {
    fn read(wire: StoppedWire<'_>) -> Self {
        #[derive(Deserialize)]
        struct Detail {
            module: String,
        }
        // `detail` has a `message`, too. That one is technical, and nobody but the log of the computer needs it.
        let detail = wire.detail.and_then(|raw| object::<Detail>(raw).ok());
        let names_a_part = detail.is_some_and(|detail| !detail.module.trim().is_empty());
        let says = wire.message.filter(|_| names_a_part);
        let says = says.and_then(|raw| serde_json::from_str::<String>(raw.get()).ok());
        let says = says.map(|says| plain(&says));
        let reasons = wire
            .causes
            .and_then(|raw| serde_json::from_str(raw.get()).ok())
            .as_ref()
            .and_then(Reasons::in_list);
        Self {
            code: wire.code.into(),
            says: says.filter(|says| !says.is_empty()).map(Into::into),
            reasons,
        }
    }
}

#[derive(Deserialize)]
struct StoppedWire<'a> {
    code: String,
    // These only add words, so one that can't be read is left out.
    #[serde(borrow)]
    message: Option<&'a RawValue>,
    #[serde(borrow)]
    detail: Option<&'a RawValue>,
    #[serde(borrow)]
    causes: Option<&'a RawValue>,
}

/// A step of a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Which one it is.
    pub name: StepName,
    /// How it stands.
    pub state: StepState,
    /// How far it is: so many of so many messages. Only while it runs or waits.
    pub count: Option<(u64, u64)>,
}

/// What a step does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepName {
    /// "Preparing older messages".
    PrepareOlder,
    /// "Pausing Juniper". While it waits, [`StepState::Waiting`] says for what.
    Pause,
    /// "Summarizing its history".
    Summarize,
    /// "Preparing the new chat".
    Translate,
    /// "Collecting the current messages".
    Collect,
    /// "Bringing its history into Claude Code".
    Import,
    /// "Checking its memory can move".
    Check,
    /// "Copying its undo history".
    CopyUndo,
    /// "Moving its memory".
    MoveMemory,
    /// "Setting up the new chat".
    SetUp,
    /// "Starting on Claude Code".
    Start,
    /// "Closing the old chat".
    Leave,
    /// "One more step": one that this version doesn't know.
    Other,
}

/// How a step stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    /// "Done".
    Done,
    /// "Running".
    Running,
    /// "Waiting".
    Waiting {
        /// Until this moment, if the computer knows it.
        until: Option<Millis>,
        /// What it waits for.
        waits_for: Option<WaitsFor>,
    },
    /// "Failed".
    Failed,
    /// "Not started yet".
    NotYet,
}

/// What a Fonso waits for before it can be paused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitsFor {
    /// "Waiting for message delivery".
    Delivery,
    /// "Waiting for a tool call".
    ToolCall,
    /// "Waiting for the transfer to another computer".
    Transfer,
    /// "Waiting for the history summary".
    Summary,
    /// "Waiting for a change to the chat".
    ChatChange,
    /// "Waiting for a run to finish".
    Run,
    /// "Waiting for a command".
    Command,
    /// "Waiting to pause the chat".
    Pause,
}

/// Reads an answer to `agent.switch_status`, or a notice of its watch. `None` if there was never a move.
pub(crate) fn read_record(body: &[u8], fonso: &str) -> Result<Option<Record>, Unexpected> {
    // An answer without the member isn't one that says "no move".
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        switch: &'a RawValue,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct RecordWire<'a> {
        switch_id: String,
        agent_id: String,
        from: End,
        to: End,
        state: SwitchState,
        #[serde(borrow)]
        steps: Vec<StepWire<'a>>,
        cancellable: bool,
        #[serde(borrow)]
        stopped: Option<StoppedWire<'a>>,
    }
    #[derive(Deserialize)]
    struct End {
        harness: String,
        model: Model,
    }
    let wire: Wire<'_> = answer(body)?;
    if wire.switch.get() == "null" {
        return Ok(None);
    }
    let wire: RecordWire<'_> = object(wire.switch)?;
    if wire.agent_id != fonso {
        return Err(Unexpected::new("it's about another Fonso"));
    }
    Ok(Some(Record {
        switch: wire.switch_id.into(),
        from: wire.from.harness.into(),
        to: wire.to.harness.into(),
        model: wire.to.model,
        state: wire.state,
        steps: wire.steps.iter().map(StepWire::step).collect(),
        cancellable: wire.cancellable,
        stopped: wire.stopped.map(Stopped::read),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StepWire<'a> {
    name: String,
    state: String,
    until_ms: Option<Millis>,
    // These two only add words, so one that can't be read is left out.
    #[serde(borrow)]
    progress: Option<&'a RawValue>,
    #[serde(borrow)]
    blocker: Option<&'a RawValue>,
}

impl StepWire<'_> {
    fn step(&self) -> Step {
        let name = match self.name.as_str() {
            "seal" => StepName::PrepareOlder,
            "hold" => StepName::Pause,
            "wrap_up" => StepName::Summarize,
            "translate" => StepName::Translate,
            "export" => StepName::Collect,
            "import" => StepName::Import,
            "check" => StepName::Check,
            "code_history" => StepName::CopyUndo,
            "move_memory" => StepName::MoveMemory,
            "first_view" => StepName::SetUp,
            "start" => StepName::Start,
            "leave" => StepName::Leave,
            _ => StepName::Other,
        };
        let state = match self.state.as_str() {
            "done" => StepState::Done,
            "running" => StepState::Running,
            "waiting" => StepState::Waiting {
                until: self.until_ms,
                waits_for: (name == StepName::Pause).then(|| self.waits_for()),
            },
            "failed" => StepState::Failed,
            _ => StepState::NotYet,
        };
        let is_under_way = matches!(state, StepState::Running | StepState::Waiting { .. });
        Step {
            name,
            state,
            count: is_under_way.then(|| self.count(name)).flatten(),
        }
    }

    fn waits_for(&self) -> WaitsFor {
        #[derive(Deserialize)]
        struct Blocker {
            code: String,
        }
        let blocker = self.blocker.and_then(|raw| object::<Blocker>(raw).ok());
        match blocker.as_ref().map(|blocker| blocker.code.as_str()) {
            Some("send_queued") => WaitsFor::Delivery,
            Some("tool_call_in_flight") => WaitsFor::ToolCall,
            Some("session_moving") => WaitsFor::Transfer,
            Some("compaction_wait") => WaitsFor::Summary,
            Some("turn_in_flight") => WaitsFor::ChatChange,
            Some("run_active") => WaitsFor::Run,
            Some("command_pending") => WaitsFor::Command,
            _ => WaitsFor::Pause,
        }
    }

    fn count(&self, name: StepName) -> Option<(u64, u64)> {
        #[derive(Deserialize)]
        struct Progress {
            done: Option<u64>,
            total: Option<u64>,
            wrapup: Option<Summary>,
        }
        #[derive(Deserialize)]
        struct Summary {
            done_messages: Option<u64>,
            total_messages: Option<u64>,
        }
        let progress = object::<Progress>(self.progress?).ok()?;
        match name {
            StepName::PrepareOlder => progress.done.zip(progress.total),
            StepName::Summarize => {
                let summary = progress.wrapup?;
                summary.done_messages.zip(summary.total_messages)
            }
            _ => None,
        }
    }
}

impl Record {
    /// It hasn't ended. An unknown word is no end.
    pub(crate) fn is_open(&self) -> bool {
        !matches!(self.state, SwitchState::Done | SwitchState::Aborted)
    }

    /// The step in which it has failed.
    pub(crate) fn failed_in(&self) -> Option<StepName> {
        let step = self
            .steps
            .iter()
            .find(|step| step.state == StepState::Failed)?;
        Some(step.name)
    }
}
