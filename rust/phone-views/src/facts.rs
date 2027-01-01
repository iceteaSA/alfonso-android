//! What the rows of the computers say, in the words of the pages, and as the values that `phone-merge` decides with.
//!
//! These values are made once, when an answer comes, and are shared from then on. Making a page copies only pointers.

use std::sync::{Arc, Mutex};

use alfonso_chat::transcript::FonsoPaused;
use phone_merge::{
    Approval, BoardState, Carried, ComputerKey, FonsoId, Millis, Place, PlaceStatus, Question,
    RunRow,
};
use phone_wire::{
    Activity, ApprovalRow, ApprovalState, AskRow, Board, FleetAgentIdentity, FleetAgentRole,
    FleetRow, HeldState, HoldHolder, HoldLayer, MoveSide, MoveStatus, Presence, ReleaseReason,
    Repository, RowGroup, RunningWork, SilenceMode, SwitchState, Unreadable,
};
use phone_words::{StyledText, among_words};

/// Below this, an answer to a question counts as hard to undo.
const HARD_TO_UNDO: f64 = 0.4;

/// The types that travel through `phone-merge`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Facts;

impl Carried for Facts {
    type Name = NameFacts;
    type Run = Arc<RunFacts>;
    type Place = Option<Arc<Move>>;
    type Question = Arc<QuestionFacts>;
    type Approval = Arc<ApprovalFacts>;
    type Room = Arc<phone_rooms::RoomFacts>;
}

/// Who a Fonso is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NameFacts {
    pub who: Arc<Who>,
    pub picture: Option<Arc<Picture>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Who {
    /// `None` when no computer has a name for it that this version can read.
    pub name: Option<Arc<str>>,
    pub tag: Option<Arc<str>>,
    pub labels: Arc<[Arc<str>]>,
    pub project: Option<Arc<str>>,
    pub project_id: Option<Arc<str>>,
    /// It leads its project.
    pub leads: bool,
    pub picture: Option<Look>,
}

/// Which picture a Fonso has.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Look {
    pub kind: String,
    pub version: Option<i64>,
    pub fingerprint: String,
}

/// The picture of a Fonso, by the facts that name it. It's drawn elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// What kind of picture it is, as the computers call it, such as `creature.classic`.
    pub kind: Arc<str>,
    /// The version of what it's drawn from.
    pub version: Option<i64>,
    /// The fingerprint of what it's drawn from. The same one gives the same picture.
    pub fingerprint: Arc<str>,
    /// The computers that say the Fonso has this picture, in the order of pairing. Whoever fetches it takes one that
    /// answers. All are named, because naming one would change the row each time another computer has read a little more
    /// of the names than that one.
    pub computers: Arc<[ComputerKey]>,
}

/// What a computer says that a Fonso is doing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RunFacts {
    /// `false` if this version can't read the row.
    pub readable: bool,
    pub project: Option<Arc<str>>,
    pub project_id: Option<Arc<str>>,
    pub workspace: Option<Arc<Workspace>>,
    /// The repository of that project.
    pub repository: Option<Arc<Repository>>,
    /// The program that its session runs in, as the computer calls it.
    pub harness: Option<String>,
    pub session: Option<String>,
    pub at_work: AtWork,
    pub paused: Option<FonsoPaused>,
    /// The computer's timestamp of the last failed turn.
    pub last_failed: Option<Millis>,
    /// Where it goes, if it's moving to another harness, and whether that is stuck.
    pub switch: Option<(Arc<str>, bool)>,
    pub released: Option<Released>,
    pub held: Option<Held>,
    pub quiet: Option<Quiet>,
    pub speech: Speech,
    pub lanes: Lanes,
    /// When its board has last changed, by the computer's clock.
    pub board_changed_at: Option<Millis>,
    /// The work it has given to others that runs now. No row shows it: it says when the history has changed.
    pub work: Option<RunningWork>,
    pub unreadable_parts: Arc<[RowPart]>,
}

/// Where a Fonso belongs beside its project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Workspace {
    pub id: Arc<str>,
    pub name: Option<Arc<str>>,
}

/// Why a Fonso takes no turns, although it should.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    pub admission: Option<Arc<str>>,
    pub why: HeldBack,
    /// The computer's own sentence about it.
    pub says: Option<Arc<str>>,
    pub card: Option<Arc<str>>,
}

/// What a Fonso waits for that takes no turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldBack {
    /// The chat waits for the Spending Tracker to answer.
    SpendCheck,
    /// The person has to allow something that it needs, or has refused it.
    NeedsPermission,
    /// Its chat is starting, or waits for something else before it can.
    Starting,
    /// Its chat couldn't start. Its computer tries that again by itself.
    CouldntStart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AtWork {
    Busy,
    Idle(Option<Millis>),
    CantTell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Released {
    pub moved: bool,
    pub at: Millis,
    /// The computer saw the end itself, so the moment is that of the end.
    pub confirmed: bool,
}

/// Why nothing reaches a Fonso at the moment, or only quietly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quiet {
    /// It's asleep.
    Asleep,
    /// It's asleep because its computer restarts something that it needs.
    AsleepForRestart,
    /// Do not disturb is on.
    DoNotDisturb,
}

/// The line that a Fonso wrote about itself, or why there is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speech {
    /// Its words, with the links in them.
    Words(Arc<StyledText>),
    /// It hasn't written anything.
    NothingPosted,
    /// No computer has said yet what is on its board.
    NotReadYet,
    /// Its computer couldn't read its board, or this version of the app can't read the row, and there is no earlier line.
    CouldntBeRead,
}

/// The lanes of a Fonso's board, or why there are none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lanes {
    /// The lanes in the order of the board. Empty if the board has none.
    Listed {
        /// The lanes.
        lanes: Arc<[Lane]>,
        /// The board has more of them than these.
        more: bool,
    },
    /// There is no board.
    NoBoard,
    /// No computer has said yet what is on its board, or it has a board and the computer doesn't tell its lanes.
    NotReadYet,
    /// As in [`Speech::CouldntBeRead`].
    CouldntBeRead,
}

/// One lane, with the number of its items in each state. An item is counted once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lane {
    /// The lane's id.
    pub id: Arc<str>,
    /// Its title.
    pub title: Arc<str>,
    /// Finished.
    pub done: u32,
    /// In work.
    pub active: u32,
    /// Waiting for something or somebody else than the person.
    pub waiting_for_others: u32,
    /// Waiting for the person.
    pub waiting_for_person: u32,
    /// Not begun.
    pub pending: u32,
}

/// A part of what a computer says about a Fonso, which it reads as one and can fail to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowPart {
    /// The board: what the Fonso wrote about itself, and its lanes.
    Board,
    /// How many questions wait.
    Questions,
    /// The work it has given to others.
    Work,
}

/// A move to another computer that is under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Move {
    /// What its two computers call it.
    pub cut: Arc<str>,
    /// The other computer of the two, seen from the one that says this, by its box id.
    pub peer: Arc<str>,
    pub to: MoveTo,
    /// Everything is ready, and only the other computer has to take it.
    pub waiting: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MoveTo {
    /// To the computer that says this.
    ItsTeller(ComputerKey),
    Another {
        box_id: String,
        name: Option<Arc<str>>,
    },
}

/// What the bell shows of a question.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct QuestionFacts {
    pub words: Words,
    pub review_facts: Option<Arc<phone_wire::AskReviewFacts>>,
    pub by_worker: bool,
    pub hard_to_undo: bool,
    pub kept: bool,
    pub kept_since: Option<Millis>,
    pub decides_at: Option<Millis>,
}

/// What the bell shows of an approval.
#[derive(Debug, PartialEq)]
pub(crate) struct ApprovalFacts {
    pub words: Words,
    pub glance: phone_approval::Glance,
    pub display: ApprovalDisplay,
    /// The row may show whose it is. Of a signed approval that names nobody, only what stands outside of its signed text says it. That is
    /// good enough to count it at a Fonso, and not to show their face beside a permission.
    pub shows_fonso: bool,
    pub by_worker: bool,
    pub hard_to_undo: bool,
    pub draft: Option<Arc<str>>,
    pub asked_at: Option<Millis>,
    pub ends_at: Option<Millis>,
}

/// A list can be drawn repeatedly while nothing about this card has changed.
pub(crate) struct ApprovalDisplay {
    raw: Option<phone_wire::Json>,
    last: Mutex<Option<(DisplayNames, approval_words::GlanceWords)>>,
}

impl std::fmt::Debug for ApprovalDisplay {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("ApprovalDisplay").finish_non_exhaustive()
    }
}

impl PartialEq for ApprovalDisplay {
    fn eq(&self, other: &Self) -> bool {
        self.raw.as_ref().map(|raw| raw.get()) == other.raw.as_ref().map(|raw| raw.get())
    }
}

#[derive(PartialEq, Eq)]
struct DisplayNames {
    computer: String,
    fonso: Option<(String, String)>,
    language: phone_causes::Language,
}

impl ApprovalDisplay {
    fn from_reading(raw: &phone_wire::Json, reading: &phone_approval::GlanceReading) -> Self {
        Self {
            raw: reading.served().is_some().then(|| raw.clone()),
            last: Mutex::new(None),
        }
    }

    pub(crate) fn words(
        &self,
        glance: &phone_approval::Glance,
        computer: String,
        fonso: Option<(String, String)>,
        language: phone_causes::Language,
    ) -> approval_words::GlanceWords {
        let names = DisplayNames {
            computer,
            fonso,
            language,
        };
        let mut last = self.last.lock().expect("approval display cache");
        if let Some((before, words)) = &*last
            && before == &names
        {
            return words.clone();
        }
        let name = |id: &str| {
            names
                .fonso
                .as_ref()
                .filter(|(known, _)| id == known)
                .map(|(_, name)| name.clone())
        };
        let reading = if let Some(raw) = &self.raw {
            let own_fonsos = names
                .fonso
                .iter()
                .map(|(id, name)| phone_approval::phone_signed::OwnFonso {
                    agent_id: id.clone(),
                    name: name.clone(),
                })
                .collect();
            phone_approval::glance(
                raw,
                &phone_approval::Names {
                    computer: names.computer.clone(),
                    computers: phone_approval::phone_signed::Place {
                        own_fonsos,
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )
        } else {
            // Without a readable ordinary card, keep the original glance. Signed cards use only their signed facts.
            let mut glance = glance.clone();
            match &mut glance.place {
                phone_approval::Place::On(computer)
                | phone_approval::Place::EveryComputer { asked_on: computer } => {
                    computer.clone_from(&names.computer)
                }
            }
            if let phone_approval::GlanceAsker::Person {
                person:
                    phone_approval::Who::Fonso(who) | phone_approval::Who::Worker { of: who, .. },
            } = &mut glance.asker
                && let Some(known) = name(&who.id)
            {
                who.name = Some(known);
            }
            phone_approval::GlanceReading::without_served(glance)
        };
        let words = approval_words::glance(
            &reading,
            &approval_words::App {
                language,
                check: approval_words::CheckBy::ThenVerify,
                device: approval_words::Device::AndroidPhone,
                computer: &|_| None,
                fonso: &name,
                project: &|_| None,
                workspace: &|_| None,
                provider: &|_| None,
                saved: &|_| None,
            },
        );
        *last = Some((names, words.clone()));
        words
    }
}

/// The words of a row in the bell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Words {
    /// The question, or the title of an approval.
    Text(Arc<str>),
    /// A typed approval headline, with its own source for the byline.
    Approval {
        /// The main line. Nothing drawn from an unsigned part of a signed card can get here.
        line: Arc<phone_approval::GlanceLine>,
        /// Who asks, as the card can safely say.
        asker: Arc<phone_approval::GlanceAsker>,
    },
    /// It came without words, or this version of the app can't read it.
    Missing,
}

fn filled(text: &str) -> Option<Arc<str>> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.into())
}

/// What to call a project: its name, else the last part of its folder. Never the whole path, which on a phone is only
/// noise. Both ways of writing a path count, because the folder is on the person's computer and not here.
fn project(name: Option<&str>, folder: Option<&str>) -> Option<Arc<str>> {
    let last = |folder: &str| folder.split(['/', '\\']).rev().find_map(filled);
    name.and_then(filled).or_else(|| folder.and_then(last))
}

fn present<T>(value: &Presence<T>) -> Option<&T> {
    match value {
        Presence::Present(value) => Some(value),
        _ => None,
    }
}

pub(crate) fn who(row: &FleetAgentIdentity) -> Who {
    let in_project = present(&row.project);
    Who {
        name: filled(&row.display_name),
        tag: filled(&row.tag),
        labels: row
            .labels
            .iter()
            .filter_map(|label| filled(label))
            .collect(),
        project: in_project.and_then(|its| {
            let folder = present(&its.canonical_root).map(String::as_str);
            project(Some(&its.name), folder)
        }),
        project_id: in_project.and_then(|its| filled(&its.id)),
        leads: row.role == FleetAgentRole::Head,
        picture: present(&row.avatar).map(|avatar| Look {
            kind: avatar.avatar_type.clone().into(),
            version: present(&avatar.version).copied(),
            fingerprint: avatar.fingerprint.clone(),
        }),
    }
}

/// `teller` is the computer that answers.
pub(crate) fn place(row: &phone_wire::Place, teller: &ComputerKey) -> Place<Option<Arc<Move>>> {
    let moving = row.moving.as_ref().and_then(|moving| {
        let to = match moving.side {
            MoveSide::Source => MoveTo::Another {
                box_id: moving.peer.clone(),
                name: moving.peer_name.as_deref().and_then(filled),
            },
            MoveSide::Receiver => MoveTo::ItsTeller(teller.clone()),
            // A side with an unknown name doesn't say in which direction it goes.
            _ => return None,
        };
        let waiting = present(&moving.status) == Some(&MoveStatus::WaitingForTarget);
        Some(Arc::new(Move {
            cut: moving.cut_id.as_str().into(),
            peer: moving.peer.as_str().into(),
            to,
            waiting,
        }))
    });
    Place {
        fonso: row.agent_id.as_str().into(),
        status: match row.status {
            phone_wire::PlaceStatus::HeldHere => PlaceStatus::HeldHere,
            phone_wire::PlaceStatus::HeldElsewhere => PlaceStatus::HeldElsewhere,
            phone_wire::PlaceStatus::Unclaimed => PlaceStatus::Unclaimed,
            phone_wire::PlaceStatus::Archived => PlaceStatus::Archived,
            phone_wire::PlaceStatus::Other(_) => PlaceStatus::Other,
        },
        known: row.known,
        stale: row.stale,
        epoch: row.epoch,
        holder_box: row.holder_box.as_deref().map(Into::into),
        holder_name: row.holder_name.clone(),
        carry: moving,
    }
}

/// The place of a Fonso whose row can't be read and never could. It keeps the merge from taking the Fonso for one that
/// the computer doesn't know, and states nothing.
pub(crate) fn unreadable_place(fonso: &str) -> Place<Option<Arc<Move>>> {
    Place {
        fonso: fonso.into(),
        status: PlaceStatus::Other,
        known: false,
        stale: true,
        epoch: 0,
        holder_box: None,
        holder_name: None,
        carry: None,
    }
}

pub(crate) fn run(row: &FleetRow) -> RunRow<Arc<RunFacts>> {
    let board = row.board.as_ref();
    let word = |board: &Board| match board.status_state.as_deref().map(str::trim) {
        Some(word) if word.eq_ignore_ascii_case("blocked") => BoardState::Blocked,
        Some(word) if word.eq_ignore_ascii_case("working") => BoardState::Working,
        _ => BoardState::Other,
    };
    let parts = row
        .unavailable_groups
        .iter()
        .filter_map(|group| match group {
            RowGroup::Board => Some(RowPart::Board),
            RowGroup::Asks => Some(RowPart::Questions),
            RowGroup::Work => Some(RowPart::Work),
            RowGroup::Other(_) => None,
        });
    // The last value stays while a part can't be read, so only a part that never could be is missing.
    let unread_board = board.is_none() && row.unavailable_groups.contains(&RowGroup::Board);
    let facts = RunFacts {
        readable: true,
        project: (row.project.as_ref())
            .and_then(|its| project(its.name.as_deref(), its.folder.as_deref())),
        project_id: (row.project.as_ref()).and_then(|its| filled(&its.id)),
        workspace: (row.workspace.as_ref()).and_then(|its| {
            Some(Arc::new(Workspace {
                id: filled(&its.id)?,
                name: its.name.as_deref().and_then(filled),
            }))
        }),
        repository: (row.project.as_ref())
            .and_then(|its| its.repository.clone())
            .map(Arc::new),
        harness: (row.residence.as_ref()).map(|residence| residence.harness.clone()),
        session: (row.residence.as_ref()).and_then(|residence| residence.session.clone()),
        at_work: match row.activity {
            Activity::Busy => AtWork::Busy,
            Activity::Idle => AtWork::Idle(row.activity_at_ms),
            Activity::Unknown | Activity::Other(_) => AtWork::CantTell,
        },
        paused: row.paused,
        last_failed: row.last_turn_failed.as_ref().map(|failure| failure.at_ms),
        switch: row.switch.as_ref().and_then(|switch| {
            let stuck = match switch.state {
                SwitchState::Running => false,
                SwitchState::Stuck => true,
                SwitchState::Done | SwitchState::Aborted | SwitchState::Other(_) => return None,
            };
            Some((switch.to_harness.as_str().into(), stuck))
        }),
        released: row.released_here.as_ref().map(|released| Released {
            moved: matches!(
                released.reason,
                ReleaseReason::Moved | ReleaseReason::HeldElsewhere
            ),
            at: released.at_ms,
            confirmed: released.end_confirmed,
        }),
        held: row.held.as_ref().map(held),
        quiet: quiet(row),
        speech: match board.map(|board| board.status_text.as_deref().and_then(filled)) {
            Some(Some(words)) => Speech::Words(Arc::new(among_words(&words))),
            None if unread_board => Speech::CouldntBeRead,
            _ => Speech::NothingPosted,
        },
        lanes: match board {
            Some(board) => lanes(board, row.left_out.contains(&"board.lanes")),
            None if unread_board => Lanes::CouldntBeRead,
            None => Lanes::NoBoard,
        },
        board_changed_at: board.and_then(|board| board.updated_at_ms),
        work: row.work,
        unreadable_parts: parts.collect(),
    };
    RunRow {
        fonso: row.agent_id.as_str().into(),
        running: row.residence.is_some(),
        board: board.map(word),
        pending_ask_count: row.pending_ask_count.map(small),
        latest_activity: row.latest_activity_ms,
        carry: Arc::new(facts),
    }
}

fn held(from: &phone_wire::Held) -> Held {
    let admission = from.admission_reason.as_deref().filter(|reason| {
        from.code == *reason
            && !reason.is_empty()
            && matches!(from.state, HeldState::Waiting | HeldState::Failed)
    });
    let why = match (&from.state, from.code.as_str()) {
        (HeldState::Waiting, "spend_check") => HeldBack::SpendCheck,
        (HeldState::Failed, _) => HeldBack::CouldntStart,
        (_, "waiting_for_permission" | "not_allowed") => HeldBack::NeedsPermission,
        _ => HeldBack::Starting,
    };
    Held {
        admission: admission.map(Into::into),
        why,
        says: filled(&from.text),
        card: (why != HeldBack::SpendCheck)
            .then(|| from.card_id.as_deref().and_then(filled))
            .flatten(),
    }
}

/// The row of a Fonso that this version of the app can't read. Nobody knows whether it runs, but the computer has a row
/// for it, and that is most often the case for one that does.
pub(crate) fn unreadable_run(fonso: &str) -> RunRow<Arc<RunFacts>> {
    RunRow {
        fonso: fonso.into(),
        running: true,
        board: None,
        pending_ask_count: None,
        latest_activity: None,
        carry: Arc::new(RunFacts {
            readable: false,
            project: None,
            project_id: None,
            workspace: None,
            repository: None,
            harness: None,
            session: None,
            at_work: AtWork::CantTell,
            paused: None,
            last_failed: None,
            switch: None,
            released: None,
            held: None,
            quiet: None,
            speech: Speech::CouldntBeRead,
            lanes: Lanes::CouldntBeRead,
            board_changed_at: None,
            work: None,
            unreadable_parts: Arc::default(),
        }),
    }
}

fn small(number: u64) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// The strongest hold in force. A computer sends a change when one ends, so the phone's clock has no say in it.
pub(crate) fn quiet(row: &FleetRow) -> Option<Quiet> {
    let held = row
        .holds
        .iter()
        .filter(|hold| hold.layer == HoldLayer::MoveHold);
    let claims = || held.clone().flat_map(|hold| &hold.held_by);
    if claims().any(|claim| claim.claim == HoldHolder::Person) {
        return Some(Quiet::Asleep);
    }
    if claims().any(|claim| claim.claim == HoldHolder::Restart) {
        return Some(Quiet::AsleepForRestart);
    }
    // For a move, the page says where the Fonso goes, and that it sleeps meanwhile is no news. A hold for a reason that
    // this version doesn't know is still a hold.
    let unknown = |hold: &&phone_wire::Hold| {
        let mut claims = hold.held_by.iter();
        hold.held_by.is_empty() || claims.any(|claim| claim.claim != HoldHolder::Move)
    };
    if held.clone().any(|hold| unknown(&hold)) {
        return Some(Quiet::Asleep);
    }
    let do_not_disturb = |layer: &HoldLayer| {
        matches!(
            layer,
            HoldLayer::UserFleet | HoldLayer::UserAgent | HoldLayer::AgentSelf
        )
    };
    let mut layers = row.holds.iter().map(|hold| &hold.layer);
    layers.any(do_not_disturb).then_some(Quiet::DoNotDisturb)
}

/// `left_out` says that some lanes of the board can't be read.
fn lanes(board: &Board, left_out: bool) -> Lanes {
    let Some(lanes) = &board.lanes else {
        return Lanes::NotReadYet;
    };
    let lanes = lanes.iter().map(|lane| Lane {
        id: lane.lane_id.as_str().into(),
        title: lane.title.as_str().into(),
        done: lane.done,
        active: lane.active,
        waiting_for_others: lane.blocked.saturating_sub(lane.on_user),
        waiting_for_person: lane.on_user,
        pending: lane.pending,
    });
    Lanes::Listed {
        lanes: lanes.collect(),
        more: board.truncated || left_out,
    }
}

/// `fonso_of` finds the Fonso that a session of the same computer belongs to.
pub(crate) fn question(
    row: &AskRow,
    fonso_of: impl Fn(&str) -> Option<FonsoId>,
) -> Question<Arc<QuestionFacts>> {
    let head: Option<FonsoId> = row.head_agent_id.as_deref().map(Into::into);
    let mut asker: Option<FonsoId> = row.asker_agent_id.as_deref().map(Into::into);
    // Only a worker's question has it. The other id can be the same, because it names the Fonso behind the worker, too.
    let by_worker = head.is_some();
    if asker.is_none() && head.is_none() {
        asker = row.asker_session_id.as_deref().and_then(fonso_of);
    }
    let silence = row.silence.as_ref();
    let facts = QuestionFacts {
        words: filled(&row.question).map_or(Words::Missing, Words::Text),
        review_facts: row.review_facts.clone(),
        by_worker,
        hard_to_undo: row.material_damage == Some(true)
            || row
                .reversibility
                .is_some_and(|degree| degree < HARD_TO_UNDO),
        kept: row.kept_for_later,
        kept_since: row.kept_since_ms,
        decides_at: silence
            .filter(|silence| silence.mode == SilenceMode::VetoWindow)
            .and_then(|silence| silence.wait_until_ms),
    };
    Question {
        id: row.id.as_str().into(),
        revision: signed(row.revision),
        asker,
        head,
        stops: row.blocking == Some(true),
        readable: true,
        counts: !row.kept_for_later,
        asked_at: Some(row.asked_at_ms),
        carry: Arc::new(facts),
    }
}

fn signed(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

/// `place` is the row's place among those without a readable id.
pub(crate) fn unreadable_question(
    row: &Unreadable,
    computer: &ComputerKey,
    place: usize,
) -> Question<Arc<QuestionFacts>> {
    let id = row.id.clone().unwrap_or_else(|| {
        // The first character keeps it apart from every id that a service makes.
        format!("\u{0}{computer}:{place}")
    });
    Question {
        id: id.into(),
        revision: 0,
        asker: row.agent_id.as_deref().map(Into::into),
        head: None,
        stops: false,
        readable: false,
        counts: true,
        asked_at: None,
        carry: Arc::new(QuestionFacts {
            words: Words::Missing,
            review_facts: None,
            by_worker: false,
            hard_to_undo: false,
            kept: false,
            kept_since: None,
            decides_at: None,
        }),
    }
}

/// `None` for an approval that no longer waits.
pub(crate) fn approval(row: &ApprovalRow, real: Millis) -> Option<Approval<Arc<ApprovalFacts>>> {
    if row.state != ApprovalState::Pending {
        return None;
    }
    let reading = phone_approval::glance(&row.raw, &phone_approval::Names::default());
    let display = ApprovalDisplay::from_reading(&row.raw, &reading);
    let glance = reading.into_glance();
    let protected = glance.protected || row.signed;
    let (glanced_fonso, worker) = match &glance.asker {
        phone_approval::GlanceAsker::Person {
            person: phone_approval::Who::Fonso(fonso),
        } => (Some(fonso.id.as_str()), false),
        phone_approval::GlanceAsker::Person {
            person: phone_approval::Who::Worker { of, .. },
        } => (Some(of.id.as_str()), true),
        _ => (None, false),
    };
    let shows_fonso = !protected || glanced_fonso.is_some();
    let fonso = glanced_fonso.or(row.agent_id.as_deref()).map(Into::into);
    let facts = ApprovalFacts {
        shows_fonso,
        words: approval_words(&glance),
        glance,
        display,
        by_worker: if protected { worker } else { row.by_worker },
        hard_to_undo: !protected && row.material_damage == Some(true),
        draft: row
            .draft_label
            .as_deref()
            .filter(|_| !protected)
            .and_then(filled),
        asked_at: row.created_at_ms,
        // Also of a signed one the time that the list says: it allows nothing, and only tells when the row can go. The time in the signed
        // text is by the clock of its vault, which can be another computer than the one that has the card.
        ends_at: row.expires_at_ms,
    };
    Some(Approval {
        id: row.id.as_str().into(),
        round: Some(signed(row.round)),
        fonso,
        stops: row.block_until_ms.is_some(),
        readable: true,
        counts: !has_ended(&facts, real),
        carry: Arc::new(facts),
    })
}

fn approval_words(glance: &phone_approval::Glance) -> Words {
    match &glance.line {
        phone_approval::GlanceLine::Unreadable if !glance.protected => Words::Missing,
        line => Words::Approval {
            line: Arc::new(line.clone()),
            asker: Arc::new(glance.asker.clone()),
        },
    }
}

/// Whether the time of an approval is over by this phone's clock.
pub(crate) fn has_ended(approval: &ApprovalFacts, real: Millis) -> bool {
    approval.ends_at.is_some_and(|end| real >= end)
}

/// See [`unreadable_question`].
pub(crate) fn unreadable_approval(row: &Unreadable, place: usize) -> Approval<Arc<ApprovalFacts>> {
    let reading = phone_approval::glance(&row.raw, &phone_approval::Names::default());
    let display = ApprovalDisplay::from_reading(&row.raw, &reading);
    let glance = reading.into_glance();
    let shows_fonso = !glance.protected;
    let fonso = row.agent_id.as_deref().map(Into::into);
    Approval {
        id: (row.id.clone().unwrap_or_else(|| format!("\u{0}{place}"))).into(),
        round: None,
        fonso,
        stops: false,
        readable: false,
        counts: true,
        carry: Arc::new(ApprovalFacts {
            shows_fonso,
            words: approval_words(&glance),
            glance,
            display,
            by_worker: false,
            hard_to_undo: false,
            draft: None,
            asked_at: None,
            ends_at: None,
        }),
    }
}

/// What the list needs of a room beside what the merge has.
pub(crate) fn room(raw: &str) -> Arc<phone_rooms::RoomFacts> {
    // A row with an id and a head can always be read here, too. If the two ever disagree, the room has no title and no number.
    let nothing = || phone_rooms::RoomFacts::read(br#"{"room":{}}"#);
    let read = phone_rooms::RoomFacts::read(raw.as_bytes()).or_else(|_| nothing());
    Arc::new(read.expect("an empty row can be read"))
}
