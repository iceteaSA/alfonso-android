//! One Fonso's row of `fleet.status`: what it is doing and what of it waits for the person.

use std::collections::BTreeMap;

use alfonso_chat::transcript::FonsoPaused;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::value::RawValue;

use crate::answer::{filled, object, plain};

/// The members of a row by name, each still as it came. Patches of the watch replace single members, so the row is
/// kept like this and read again after each patch.
pub(crate) type Members = BTreeMap<String, Box<RawValue>>;

open_words! {
    /// Whether a Fonso is at work, as its computer last saw it.
    Activity {
        /// It is in a turn.
        Busy => "busy",
        /// It isn't in a turn.
        Idle => "idle",
        /// The computer can't tell: no session runs, or it has seen no turn since it started.
        Unknown => "unknown",
    }
}

open_words! {
    /// A part of the row that a computer reads as one, and can fail to read.
    RowGroup {
        /// [`FleetRow::board`] and [`FleetRow::latest_activity_ms`].
        Board => "board",
        /// [`FleetRow::pending_ask_count`] and [`FleetRow::latest_activity_ms`].
        Asks => "asks",
        /// [`FleetRow::work`].
        Work => "work",
    }
}

impl RowGroup {
    /// The members the computer leaves out of a row, or sends as null in a patch, while it can't read this group.
    pub(crate) fn members(&self) -> &'static [&'static str] {
        match self {
            Self::Board => &["board", "latestActivityMs"],
            Self::Asks => &["pendingAskCount", "latestActivityMs"],
            Self::Work => &["work"],
            Self::Other(_) => &[],
        }
    }
}

open_words! {
    /// Who holds a Fonso back, or its notices.
    HoldLayer {
        /// The person turned on Do not disturb for all Fonsos.
        UserFleet => "user_fleet",
        /// The person turned on Do not disturb for this Fonso.
        UserAgent => "user_agent",
        /// The Fonso turned it on itself.
        AgentSelf => "agent_self",
        /// Nothing is delivered to the Fonso at all; [`Hold::held_by`] says why.
        MoveHold => "move_hold",
    }
}

open_words! {
    /// Why nothing is delivered to a Fonso.
    HoldHolder {
        /// The person put it to sleep.
        Person => "person",
        /// Its computer restarts something it needs.
        Restart => "restart",
        /// It is moving.
        Move => "move",
    }
}

open_words! {
    /// Why a computer let go of a Fonso's session.
    ReleaseReason {
        /// Another computer holds the Fonso.
        HeldElsewhere => "held_elsewhere",
        /// It moved away.
        Moved => "moved",
        /// It was deleted.
        Deleted => "deleted",
        /// It was merged into another Fonso.
        Merged => "merged",
        /// The computer lost the record that the session was its own.
        RegistrationLost => "registration_lost",
    }
}

open_words! {
    /// How a move of a Fonso from one harness to another stands.
    SwitchState {
        /// Under way.
        Running => "running",
        /// Finished.
        Done => "done",
        /// Stopped before anything moved; the Fonso carries on as before.
        Aborted => "aborted",
        /// Too far to go back and unable to go on; the Fonso stays paused.
        Stuck => "stuck",
    }
}

open_words! {
    /// The place a Fonso has in its workspace.
    Seat {
        /// It leads the workspace.
        WorkspaceHead => "workspace_head",
    }
}

open_words! {
    /// When a waiting plan is taken over by itself.
    PlanApplies {
        /// When the runner next builds its prompt cache anew.
        Rebuild => "rebuild",
        /// With the next run.
        NextRun => "next_run",
    }
}

open_words! {
    /// When a waiting plan is taken over, more exactly than [`PlanApplies`]. Where both are given, this one counts.
    ApplyMode {
        /// Whenever it costs nothing.
        FreePoints => "free_points",
        /// When the runner next shortens its context.
        NextView => "next_view",
        /// With the next run.
        NextRun => "next_run",
        /// It has been asked for and is taken with the next run.
        Now => "now",
    }
}

/// What a Fonso is doing, as the computer that was asked sees it.
///
/// `None` in a field means that the computer didn't say. For a count this is never zero: a computer leaves a count
/// out when it can't tell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FleetRow {
    /// The Fonso.
    pub agent_id: String,
    /// The project it works in.
    pub project: Option<Project>,
    /// The session it lives in on this computer. `None` if none runs here.
    pub residence: Option<Session>,
    /// The computer's record that it let go of the Fonso's session.
    pub released_here: Option<ReleasedHere>,
    /// Its board: the status line it wrote and its lanes.
    pub board: Option<Board>,
    /// The newest of its questions to the person and its board's last change, in Unix milliseconds.
    pub latest_activity_ms: Option<i64>,
    /// How many of its questions wait for the person. `None` if the computer can't tell.
    pub pending_ask_count: Option<u64>,
    /// How many of its notices the person hasn't read. `None` if the computer doesn't count them.
    pub unread_notice_count: Option<u64>,
    /// Whether it is at work.
    pub activity: Activity,
    /// When that last changed, in Unix milliseconds.
    pub activity_at_ms: Option<i64>,
    /// The current turn is paused. The activity can still describe the turn as busy.
    pub paused: Option<FonsoPaused>,
    /// The work it has given to others that runs now.
    pub work: Option<RunningWork>,
    /// The parts the computer couldn't read this time. Their fields hold the last value it could read, if this list
    /// was held before, and are `None` otherwise.
    pub unavailable_groups: Vec<RowGroup>,
    /// The holds in force. Empty if there are none.
    pub holds: Vec<Hold>,
    /// Its open move to another harness.
    pub switch: Option<HarnessSwitch>,
    /// The Fonso that hired it into its project.
    pub supervisor_agent_id: Option<String>,
    /// The head of its workspace that it reports to.
    pub reports_to: Option<ReportLink>,
    /// The Fonsos that report to it. `None` if the computer didn't look, which isn't the same as nobody.
    pub reports: Option<Vec<ReportLink>>,
    /// Its place in its workspace.
    pub seat: Option<Seat>,
    /// The workspace it has that place in.
    pub workspace: Option<Workspace>,
    /// A newer plan that waits until its runner takes it.
    pub plan: Option<WaitingPlan>,
    /// Why it takes no turns, although it should. `None` as soon as it does again.
    pub held: Option<Held>,
    /// The last turn of its chat on this computer ended in an error. `None` as soon as one ends well.
    pub last_turn_failed: Option<LastTurnFailed>,
    /// Members that were there and can't be read, by their name on the wire; their fields above are `None`. Only
    /// members a row can do without are treated so. `board.lanes` means that one lane or more is missing in
    /// [`Board::lanes`].
    pub left_out: Vec<&'static str>,
}

open_words! {
    /// Whether a Fonso that takes no turns waits, or couldn't begin.
    HeldState {
        /// It waits for something and goes on by itself. [`HeldState::Other`] counts as this, too.
        Waiting => "waiting",
        /// Its chat couldn't start. Its computer tries it again.
        Failed => "failed",
    }
}

/// Why a Fonso takes no turns.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Held {
    /// Whether it waits or couldn't begin.
    pub state: HeldState,
    /// The computer's word for the reason, such as `waiting_for_permission`. Empty where it has none: the sentence says enough.
    #[serde(default)]
    pub code: String,
    /// A finished sentence for the person.
    pub text: String,
    /// The approval for which it waits, as long as that is open.
    pub card_id: Option<String>,
    /// Only `fonso_admission_wait` distinguishes a restored chat from a first start with the same status code.
    #[serde(default, rename = "causes", deserialize_with = "admission_reason")]
    pub admission_reason: Option<String>,
}

// An unknown or malformed cause must not drop the surrounding status or give it a link.
fn admission_reason<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<Option<String>, D::Error> {
    let causes = serde_json::Value::deserialize(input)?;
    let Some([cause]) = causes.as_array().map(Vec::as_slice) else {
        return Ok(None);
    };
    if cause["code"] != "fonso_admission_wait"
        || cause["group"] != "other"
        || cause.get("module").is_some_and(|m| m != "prefrontal")
    {
        return Ok(None);
    }
    Ok(cause["values"]["reason"].as_str().map(str::to_owned))
}

/// How the last turn of a Fonso's chat failed. One that waits, was stopped or was cancelled doesn't count.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct LastTurnFailed {
    /// When, in Unix milliseconds. The next failure has another moment.
    pub at_ms: i64,
    /// How many have failed one after another.
    pub in_a_row: u64,
    /// The word for the reason, by whoever provides the model.
    pub code: Option<String>,
    /// Their sentence. It isn't written for the person, so it stands only in the chat and never on the home page.
    pub message: Option<String>,
}

/// The project a Fonso works in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The project's id.
    pub id: String,
    /// Its name, if the computer knows one.
    pub name: Option<String>,
    /// The folder it works in on that computer, as a whole path. If the computer doesn't say which one of the project's
    /// folders it is, the first of them. `None` if it names none.
    pub folder: Option<String>,
    /// The repository it pushes to, if it has one.
    pub repository: Option<Repository>,
}

/// A code repository.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Repository {
    /// Such as `github.com`.
    pub host: String,
    /// The account or organization.
    pub owner: String,
    /// The repository's name.
    pub name: String,
}

/// The session a Fonso lives in.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Session {
    /// The program the session runs in, as the computer calls it.
    pub harness: String,
    /// The computer's word for the session's state, such as `active`. It says nothing about holds; those are in
    /// [`FleetRow::holds`].
    pub state: String,
    /// The session's id, if the computer knows it.
    pub session: Option<String>,
}

/// The computer's record that it let go of a Fonso's session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleasedHere {
    /// When the computer let go, in Unix milliseconds. The session may have ended at another time.
    pub at_ms: i64,
    /// The computer saw the session end.
    pub end_confirmed: bool,
    /// Why it let go.
    pub reason: ReleaseReason,
    /// The box id of the computer that holds the Fonso instead, if the record names it.
    pub holder_box: Option<String>,
}

/// A Fonso's board, summed up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    /// The status line it wrote.
    pub status_text: Option<String>,
    /// Its own word for its state. Fonsos choose it freely.
    pub status_state: Option<String>,
    /// When the board last changed, in Unix milliseconds.
    pub updated_at_ms: Option<i64>,
    /// Its lanes in the order of the board, at most 20. `None` if the computer sends none, which isn't the same as a
    /// board without lanes.
    pub lanes: Option<Vec<LaneSummary>>,
    /// The board has more lanes than these.
    pub truncated: bool,
}

/// One lane of a board, with the number of its items in each state.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LaneSummary {
    /// The lane's id.
    pub lane_id: String,
    /// Its title.
    pub title: String,
    /// Items not begun.
    pub pending: u32,
    /// Items in work.
    pub active: u32,
    /// Items that wait for something.
    pub blocked: u32,
    /// Finished items.
    pub done: u32,
    /// Those among the blocked that wait for the person.
    pub on_user: u32,
}

/// The work a Fonso has given to others that runs now, counted by its kind.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct RunningWork {
    /// Workers that edit.
    pub masons: u32,
    /// Workers that look things up.
    pub sidekicks: u32,
    /// Questions to other models.
    pub consults: u32,
    /// Work in several rounds.
    pub campaigns: u32,
}

/// One hold on a Fonso.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Hold {
    /// Who set it, and what it holds back.
    pub layer: HoldLayer,
    /// When it ends, in Unix milliseconds. `None` if it stays until somebody ends it.
    pub until_ms: Option<i64>,
    /// Who keeps a [`HoldLayer::MoveHold`] in force. It lasts as long as any of them is left. Empty for the other
    /// layers.
    #[serde(default)]
    pub held_by: Vec<HoldClaim>,
}

/// One of those that keep a hold in force.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct HoldClaim {
    /// Who it is.
    pub claim: HoldHolder,
    /// When this one ends, in Unix milliseconds. `None` if it has no end.
    pub until_ms: Option<i64>,
}

/// An open move of a Fonso to another harness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarnessSwitch {
    /// The move's id.
    pub switch_id: String,
    /// How it stands.
    pub state: SwitchState,
    /// The harness it goes to, as the computer calls it.
    pub to_harness: String,
}

/// A Fonso that another one reports to, or that reports to it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ReportLink {
    /// The Fonso.
    pub agent_id: String,
    /// Its name when the row was made.
    pub name: String,
}

/// A workspace.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Workspace {
    /// The workspace's id.
    pub id: String,
    /// Its name, if the computer knows it.
    pub name: Option<String>,
}

/// A newer plan (a Fonso's instructions, tools and model) that waits until its runner takes it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct WaitingPlan {
    /// How many versions the runner is behind. It isn't the number of differences.
    pub pending: u64,
    /// The version that waits.
    pub pending_generation: Option<u64>,
    /// When it is taken over, exactly.
    pub apply_mode: Option<ApplyMode>,
    /// When it is taken over by itself.
    pub applies: Option<PlanApplies>,
    /// Since when it waits, in Unix milliseconds.
    pub since_ms: Option<i64>,
    /// Whether the model changes with it.
    pub model_change: Option<bool>,
    /// Whether the model sees nothing of what changes.
    pub internal_only: Option<bool>,
}

/// Reads members of a row and notes those left out.
struct Reader<'a> {
    members: &'a Members,
    left_out: Vec<&'static str>,
}

impl<'a> Reader<'a> {
    /// A member that is there and not null.
    fn raw(&self, name: &str) -> Option<&'a RawValue> {
        self.members
            .get(name)
            .map(|raw| &**raw)
            .filter(|raw| raw.get() != "null")
    }

    /// A member that may be absent. If it is there and broken, the row can't be read.
    fn read<T>(
        &self,
        name: &'static str,
        read: fn(&'a RawValue) -> Result<T, String>,
    ) -> Result<Option<T>, String> {
        self.raw(name)
            .map(|raw| read(raw).map_err(|reason| format!("{name}: {reason}")))
            .transpose()
    }

    fn value<T: DeserializeOwned>(&self, name: &'static str) -> Result<Option<T>, String> {
        self.read(name, plain)
    }

    /// A member the row can do without, even if it is there and broken.
    fn extra<T>(
        &mut self,
        name: &'static str,
        read: fn(&'a RawValue) -> Result<T, String>,
    ) -> Option<T> {
        self.read(name, read).unwrap_or_else(|_| {
            self.left_out.push(name);
            None
        })
    }
}

impl FleetRow {
    /// The row that `members` make up, or why they make up none.
    pub(crate) fn of(members: &Members) -> Result<Self, String> {
        let mut from = Reader {
            members,
            left_out: Vec::new(),
        };
        let needed = |name| format!("missing field `{name}`");
        Ok(Self {
            agent_id: from.value("agentId")?.ok_or_else(|| needed("agentId"))?,
            activity: from.value("activity")?.ok_or_else(|| needed("activity"))?,
            residence: from.read("residence", object)?,
            board: match from.read("board", board)? {
                Some((board, all)) => {
                    if !all {
                        from.left_out.push("board.lanes");
                    }
                    Some(board)
                }
                None => None,
            },
            latest_activity_ms: from.value("latestActivityMs")?,
            pending_ask_count: from.value("pendingAskCount")?,
            unread_notice_count: from.value("unreadNoticeCount")?,
            activity_at_ms: from.value("activityAtMs")?,
            // The watch has already merged the members, including removing nulls.
            paused: from
                .raw("paused")
                .and_then(|raw| FonsoPaused::read(&serde_json::from_str(raw.get()).ok()?)),
            unavailable_groups: from.value("unavailableGroups")?.unwrap_or_default(),
            holds: from.value("dnd_layers")?.unwrap_or_default(),
            supervisor_agent_id: from.value("supervisorAgentId")?,
            seat: from.value("seat")?,
            workspace: from.read("workspace", object)?,
            project: from.extra("project", project),
            released_here: from.extra("releasedHere", released),
            work: from.extra("work", object),
            switch: from.extra("switch", switch),
            reports_to: from.extra("reports_to", object),
            reports: from.extra("reports", plain),
            plan: from.extra("plan", object),
            held: from.extra("status", object),
            last_turn_failed: from.extra("last_turn_failed", object),
            left_out: from.left_out,
        })
    }
}

fn project(raw: &RawValue) -> Result<Project, String> {
    #[derive(Deserialize)]
    struct Wire {
        id: String,
        name: Option<String>,
        repository: Option<Repository>,
        working_root: Option<String>,
        roots: Option<Vec<String>>,
    }
    let wire: Wire = object(raw)?;
    let first = || wire.roots.unwrap_or_default().into_iter().find_map(filled);
    Ok(Project {
        id: wire.id,
        name: wire.name,
        folder: wire.working_root.and_then(filled).or_else(first),
        repository: wire.repository,
    })
}

/// A board, and whether all its lanes could be read.
fn board(raw: &RawValue) -> Result<(Board, bool), String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire<'a> {
        status_text: Option<String>,
        status_state: Option<String>,
        updated_at_ms: Option<i64>,
        #[serde(borrow)]
        lanes: Option<Vec<&'a RawValue>>,
        #[serde(default)]
        truncated: bool,
    }
    let wire: Wire<'_> = object(raw)?;
    let sent = wire.lanes.as_ref().map_or(0, Vec::len);
    let lanes: Option<Vec<LaneSummary>> = wire.lanes.map(|lanes| {
        lanes
            .into_iter()
            .filter_map(|lane| object(lane).ok())
            .collect()
    });
    let all = lanes.as_ref().map_or(0, Vec::len) == sent;
    let board = Board {
        status_text: wire.status_text,
        status_state: wire.status_state,
        updated_at_ms: wire.updated_at_ms,
        lanes,
        truncated: wire.truncated,
    };
    Ok((board, all))
}

fn released(raw: &RawValue) -> Result<ReleasedHere, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire<'a> {
        at_ms: i64,
        end_confirmed: bool,
        reason: ReleaseReason,
        #[serde(borrow)]
        detail: Option<&'a RawValue>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Detail {
        holder_box: Option<String>,
    }
    let wire: Wire<'_> = object(raw)?;
    let detail: Option<Detail> = wire.detail.map(object).transpose()?;
    Ok(ReleasedHere {
        at_ms: wire.at_ms,
        end_confirmed: wire.end_confirmed,
        reason: wire.reason,
        holder_box: detail.and_then(|detail| detail.holder_box),
    })
}

fn switch(raw: &RawValue) -> Result<HarnessSwitch, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire {
        switch_id: String,
        state: SwitchState,
        to: End,
    }
    #[derive(Deserialize)]
    struct End {
        harness: String,
    }
    let wire: Wire = object(raw)?;
    Ok(HarnessSwitch {
        switch_id: wire.switch_id,
        state: wire.state,
        to_harness: wire.to.harness,
    })
}
