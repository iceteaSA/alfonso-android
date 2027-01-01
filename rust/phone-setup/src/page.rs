//! What the screen shows. There are only codes, numbers, moments and the computers' own words here; the screen has the sentences.
//!
//! Two pages that are equal look the same, so a caller finds out by comparing whether something is different.

use std::sync::Arc;

use phone_causes::{Reasons, Sentence};
use phone_merge::{ComputerKey, FonsoId, Millis};

use crate::events::{Model, ModelList, QuestionId, Refusal};
use crate::moves::{Harness, History, Step, StepName, Target};
use crate::plan::{ApplyButton, Begins, PlanChanges, PlanRow};
use crate::quiet::{Quiet, QuietKind, Until};
use crate::team::Team;

/// The page behind the chat of one Fonso, without the tab "Context".
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// Whose page it is.
    pub fonso: FonsoId,
    /// The computer that it runs on, for "Change it on studio.".
    pub computer: Option<ComputerKey>,
    /// How far the first reading is. Without it the page shows what the list of Fonsos says.
    pub details: Known,
    /// When the details were read, by the phone's time of day. To be said beside them if they aren't
    /// [`is_current`](Self::is_current).
    pub read_at: Option<Millis>,
    /// Its computer is there, and the last reading has worked.
    pub is_current: bool,
    /// The tab "Team".
    pub team: Team,
    /// The tab "Setup".
    pub setup: SetupTab,
}

/// How far something is that has to be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Known {
    /// It's here.
    Yes,
    /// It's on its way, or will be in a moment.
    NotYet,
    /// It couldn't be read. That is tried again.
    Failed,
    /// The computer doesn't offer it.
    NotOffered,
}

/// The tab "Setup".
#[derive(Clone, Debug, PartialEq)]
pub struct SetupTab {
    /// What the computer says about this Fonso's persona, independently of its harness.
    pub persona: Option<phone_wire::PersonaInfo>,
    /// The value of "Harness".
    pub harness: Option<Harness>,
    /// The value of "Model".
    pub model: Option<Model>,
    /// The row "New plan". It isn't there when nothing waits, and neither when the plan begins with the next message anyway.
    pub plan: Option<PlanRow>,
    /// The row "Move to another harness…" is there. It isn't while the Fonso moves to another computer.
    pub can_move: bool,
    /// How far the list of harnesses is.
    pub targets: Known,
    /// How the last yes to a move stands, as long as there's something to say about it.
    pub start: Option<Start>,
    /// The card of a move.
    pub card: Option<MoveCard>,
    /// The rows "Do not disturb" and "Sleep".
    pub quiet: [QuietRow; 2],
    /// The sheet "New plan", while it's open.
    pub plan_sheet: Option<PlanSheet>,
    /// The sheet "Move to another harness…", while it's open. It closes by itself when a move has begun.
    pub move_sheet: Option<MoveSheet>,
}

/// What has become of a tap that didn't do what it was for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The computer or the phone has refused it, and nothing has happened.
    Refused(Refusal),
    /// "The request didn't reach the computer. Nothing changed."
    NotSent,
    /// Nobody can say whether it was done.
    NotKnown,
}

/// Which tap on the page behind the chat was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The one on a plan that waits.
    Plan,
    /// The start of a move to another harness.
    StartMove,
    /// The stop of one.
    StopMove,
    /// The one on "Do not disturb".
    DoNotDisturb,
    /// The one on "Sleep".
    Sleep,
}

impl Refused {
    /// Whether the screen has a sentence of its own for this code of the computer. For any other one it says only that it didn't work.
    pub fn has_words_for(self, code: &str) -> bool {
        let known = match self {
            Self::Plan => PLAN_WORDS,
            Self::StartMove | Self::StopMove => MOVE_WORDS,
            Self::DoNotDisturb | Self::Sleep => QUIET_WORDS,
        };
        known.contains(&code)
    }
}

/// The codes of a refused plan for which the screen has a sentence of its own. The sentences are in `SetupWords.kt`, so a code that gets one there
/// belongs here, too.
const PLAN_WORDS: &[&str] = &["operator_required", "runner_head_not_runner_head"];

/// Those of a move.
const MOVE_WORDS: &[&str] = &[
    "agent_moving",
    "agent_archived",
    "switch_in_progress",
    "same_harness",
    "harness_unsupported",
    "move_unavailable",
    "agent_unknown",
    "store_unavailable",
    "sealed_history_source_unsupported",
    "sealed_history_destination_unsupported",
    "sealed_history_parts_unreadable",
    "sealed_history_compaction_unsupported",
    "move_check_unavailable",
    "model_not_served",
    "switch_not_cancellable",
];

/// Those of "Do not disturb" and "Sleep".
const QUIET_WORDS: &[&str] = &[
    "until_not_in_future",
    "person_route_required",
    "operator_required",
    "unknown_head",
    "invalid_request",
    "storage_error",
];

impl Page {
    /// Every refusal on the page for which the screen has only a general sentence, with what the computer says about it.
    pub fn unknown_refusals(&self) -> impl Iterator<Item = (Refused, &Reasons)> {
        let setup = &self.setup;
        let plan = match &setup.plan_sheet {
            Some(PlanSheet::Waits(Plan {
                news: Some(PlanNews::Trouble(trouble)),
                ..
            })) => Some((Refused::Plan, trouble)),
            _ => None,
        };
        let start = setup.start.as_ref().and_then(|start| match &start.state {
            StartState::Trouble(trouble) => Some((Refused::StartMove, trouble)),
            StartState::OnItsWay(_) => None,
        });
        let stop = setup.card.as_ref().and_then(|card| match &card.stop_news {
            Some(StopNews::Trouble(trouble)) => Some((Refused::StopMove, trouble)),
            _ => None,
        });
        let quiet = setup.quiet.iter().filter_map(|row| {
            let of = match row.kind {
                QuietKind::DoNotDisturb => Refused::DoNotDisturb,
                QuietKind::Sleep => Refused::Sleep,
            };
            Some((of, row.news.as_ref()?))
        });
        let all = plan.into_iter().chain(start).chain(stop).chain(quiet);
        all.filter_map(|(of, trouble)| match trouble {
            Trouble::Refused(Refusal::Code { code, reasons }) if !of.has_words_for(code) => {
                Some((of, reasons.as_ref()?))
            }
            _ => None,
        })
    }
}

/// The sheet "Juniper's next plan".
#[derive(Clone, Debug, PartialEq)]
pub enum PlanSheet {
    /// It's being read.
    Reading,
    /// "Couldn't load the new plan." It's tried again, and at once with [`Event::ReadAnew`](crate::Event::ReadAnew).
    Failed,
    /// The computer doesn't offer it.
    NotOffered,
    /// "Juniper is using the latest plan."
    Latest,
    /// "No plan change is waiting.": after a tap whose answer was lost, and nobody says that it was this plan that was taken over.
    NothingWaits,
    /// A plan waits.
    Waits(Plan),
}

/// A plan that waits.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Its number, for [`Event::Apply`](crate::Event::Apply).
    pub generation: Option<u64>,
    /// When it begins by itself. `None` if the computer says something that this version doesn't know.
    pub begins: Option<Begins>,
    /// What changes.
    pub changes: Arc<PlanChanges>,
    /// "Internal plan details changed.": there is nothing in [`changes`](Self::changes), because the Fonso sees nothing of it.
    pub is_internal: bool,
    /// The model that the Fonso has now.
    pub sees_now: Option<Model>,
    /// The buttons, the first one as the main one. While there are any, the sentence about the cost stands above them.
    pub buttons: &'static [ApplyButton],
    /// They can be tapped. They can't while a tap is on its way, or when the list of Fonsos already knows of another plan than
    /// this one.
    pub can_tap: bool,
    /// "This runner can't wait for a context reduction."
    pub cannot_wait: bool,
    /// "Juniper may lose earlier thinking."
    pub may_lose_thinking: bool,
    /// It works just now, so nothing begins before the end of this turn.
    pub is_working: bool,
    /// Where the last tap is.
    pub tap: Option<OnItsWay>,
    /// What has to be said about the last tap.
    pub news: Option<PlanNews>,
}

/// Where a tap is that hasn't ended for the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnItsWay {
    /// It's on its way to the computer.
    Sending,
    /// It has ended, and the page reads how things stand now.
    Checking,
}

/// What has to be said about a tap on a plan's button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanNews {
    /// Another plan has taken the place of the one that was on the screen. Nothing was applied, and this is the new one.
    Replaced,
    /// "This runner can't wait for a context reduction right now. The plan is still waiting."
    CannotWaitNow,
    /// It didn't work.
    Trouble(Trouble),
}

/// How the last yes to a move stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    /// Where it goes.
    pub to: Harness,
    /// How it stands.
    pub state: StartState,
}

/// How a yes to a move stands before there is a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartState {
    /// It's on its way.
    OnItsWay(OnItsWay),
    /// It didn't work.
    Trouble(Trouble),
}

/// The card of a move.
#[derive(Clone, Debug, PartialEq)]
pub struct MoveCard {
    /// The move, for "Stop the move" and "Try again".
    pub switch: Arc<str>,
    /// The harness that it goes to.
    pub to: Harness,
    /// How it stands, by the word of its computer.
    pub state: MoveState,
    /// Its steps in their order. Empty until the computer has said them.
    pub steps: Arc<[Step]>,
    /// "Stop the move" is there and can be tapped.
    pub can_stop: bool,
    /// Where the last tap on it is.
    pub stop: Option<OnItsWay>,
    /// What has to be said about it.
    pub stop_news: Option<StopNews>,
    /// "Try again" is there and can be tapped.
    pub can_try_again: bool,
}

/// Words for why a move stopped, without service details or actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveExplanation {
    /// Why the move stopped.
    pub says: Sentence,
    /// What to do before starting a new move.
    pub help: Option<Sentence>,
}

/// How a move stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoveState {
    /// "Moving to Claude Code".
    Moves,
    /// It goes back, because somebody has stopped it or it couldn't go on. It hasn't ended yet.
    GoesBack,
    /// "The move didn't finish. Juniper is paused until it does."
    Stuck {
        /// The computer's own sentence, when a part of CortexKit has refused a step: "Magic Context refused a step of the move, so the move
        /// couldn't finish." It says what became of the move, so it stands in the place of the general words. Shown as it is.
        says: Option<Arc<str>>,
    },
    /// "Juniper now runs on Claude Code."
    Done,
    /// "The move stopped. Juniper carries on as before."
    Stopped {
        /// "You stopped the move."
        by_person: bool,
        /// "It stopped while summarizing its history."
        during: Option<StepName>,
        /// As in [`Stuck`](Self::Stuck): "Third-Party Harnesses refused a step of the move, so nothing moved. The Fonso goes on where it was."
        says: Option<Arc<str>>,
    },
}

/// What has to be said about "Stop the move".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StopNews {
    /// "The move can't be stopped any more. It finishes on its own."
    TooLate,
    /// It didn't work.
    Trouble(Trouble),
}

/// The sheet "Move to another harness…".
#[derive(Clone, Debug, PartialEq)]
pub enum MoveSheet {
    /// Where to.
    Harnesses {
        /// Each harness that there is.
        targets: Arc<[Target]>,
    },
    /// With which model.
    Models {
        /// The harness that was chosen.
        to: Harness,
        /// The models, once they are here.
        models: Option<ModelList>,
    },
    /// The question before the move.
    Question(MoveQuestion),
}

/// "Move Juniper to Claude Code?"
#[derive(Clone, Debug, PartialEq)]
pub struct MoveQuestion {
    /// Its number, for the notice and for the yes.
    pub id: QuestionId,
    /// The harness.
    pub to: Harness,
    /// The model.
    pub model: Model,
    /// What becomes of the older messages.
    pub history: History,
    /// The computer's own words, to be shown exactly as they are. [`Event::NoticeShown`](crate::Event::NoticeShown) says when they were
    /// on the screen.
    pub notice: Option<Arc<str>>,
    /// The computer says something else about this move than a moment ago.
    pub has_changed: bool,
    /// The yes can be tapped.
    pub can_confirm: bool,
}

/// The row "Do not disturb" or "Sleep", with its sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuietRow {
    /// Which of the two.
    pub kind: QuietKind,
    /// Why it's on, or `None` if it's off.
    pub state: Option<Quiet>,
    /// What the sheet offers.
    pub choices: Vec<Until>,
    /// The sheet also offers the end.
    pub can_end: bool,
    /// The last tap is still on its way. Nothing can be tapped until it has ended.
    pub is_sending: bool,
    /// What has to be said about the last tap.
    pub news: Option<Trouble>,
}
