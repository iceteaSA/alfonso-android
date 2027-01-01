//! What comes out for the screen: codes, moments, numbers and the words of whoever has started the run.

use std::sync::Arc;

use phone_details::{ModelName, OwnWords, Transcript, WorkTime};

use crate::places::Rect;

/// What was asked for: the whole run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunKind {
    /// Several models were asked the same.
    Consult,
    /// Work was planned and given to several workers.
    Campaign,
    /// Something that this version of the app has no name for, in the computer's word.
    Other(Arc<str>),
}

/// How the run or one step of it stands.
///
/// The computer has said each of them. Nothing here is concluded from something else, such as a time or a step below.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    /// It hasn't begun.
    NotStarted,
    /// It's at work.
    Running,
    /// It has begun, isn't finished and isn't at work: it's between two turns, or looks something up.
    Waiting,
    /// It has asked something and waits for the answer.
    WaitsForAnswer,
    /// It's paused.
    Paused,
    /// It has delivered, and nobody has looked at that yet. It isn't done.
    WaitsForReview,
    /// It's done.
    Done,
    /// It has failed.
    Failed,
    /// Somebody has cancelled it.
    Cancelled,
    /// It never ran, because the run was over before.
    Skipped,
    /// The computer says something that this version of the app doesn't know, or that can't be read.
    Unknown,
}

impl State {
    /// Whether this is what somebody looks for who opens the page: something that runs, or that can't go on without an answer.
    pub fn is_busy(self) -> bool {
        matches!(self, Self::Running | Self::WaitsForAnswer)
    }

    /// Whether nothing comes after it any more, as far as anybody knows.
    pub fn is_over(self) -> bool {
        matches!(
            self,
            Self::Done | Self::Failed | Self::Cancelled | Self::Skipped
        )
    }
}

/// The line about the whole run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Whole {
    /// How the run stands. That is the computer's word for it, whatever its steps say.
    pub state: State,
    /// Its time. It comes only with [`Running`](State::Running), [`Done`](State::Done), [`Failed`](State::Failed) and
    /// [`Cancelled`](State::Cancelled), and never for a run that is over and [cut off](Self::of_all).
    pub time: WorkTime,
    /// How many of the steps that are here are done.
    pub done: u32,
    /// How many of them are paused.
    pub paused: u32,
    /// How many steps are here.
    pub steps: u32,
    /// The computer has left steps out, because there are too many.
    pub is_cut: bool,
    /// How many there are then, if it says so and that is more than are here.
    pub of_all: Option<u32>,
}

/// What a step is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(
    missing_docs,
    reason = "each name is the computer's own word, and its contract says what it is"
)]
pub enum StepKind {
    Classify,
    Gather,
    Seat,
    Reader,
    Increment,
    Synthesis,
    Partition,
    Clarify,
    Plan,
    Round,
    Discussion,
    Aggregate,
    Decision,
    Mint,
    Slice,
    Verify,
    Execution,
    /// Something that this version of the app has no name for, in the computer's word.
    Other(Arc<str>),
}

/// One step, as a card.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// What it's known by, in every answer about this run. No other card has the same.
    pub id: Arc<str>,
    /// What it is.
    pub kind: StepKind,
    /// Its name.
    pub name: OwnWords,
    /// The model that does it.
    pub model: Option<ModelName>,
    /// How much effort the model was told to make, in the computer's word.
    pub effort: Option<Arc<str>>,
    /// How it stands.
    pub state: State,
    /// Its time. For a step that waits or is paused, that is how long it does so.
    pub time: WorkTime,
    /// Why it's paused, in the words of whoever did it.
    pub paused_reason: Option<OwnWords>,
    /// What the computer says went wrong, only for a failed step.
    pub failure: Option<OwnWords>,
    /// What went wrong, in the app's language for TalkBack, when the cause is known.
    pub cause: Option<phone_causes::Sentence>,
    /// The short word at the end. A paused step has none.
    pub detail: Option<Detail>,
    /// The chat that a tap opens, with [`name`](Self::name) as its title. Without one, the card can't be tapped.
    pub opens: Option<Transcript>,
    /// The steps that it needed, as far as a line leads from them: the places in [`Picture::cards`](crate::Picture::cards).
    pub after: Vec<u32>,
    /// The ground that it stands on: the place in [`Picture::grounds`](crate::Picture::grounds).
    pub ground: Option<u32>,
    /// Where it stands.
    pub place: Rect,
}

/// The short word about a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    /// Another attempt has taken its place.
    Replaced(Why),
    /// Words of the computer, such as "2 of 2 seats".
    Words(OwnWords),
}

/// Why an attempt was replaced. The computer's own code for it is never shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The model's runner started anew during the attempt.
    RunnerRestarted,
    /// It had used up its time while it was still writing, and was stopped.
    HitItsTimeLimit,
    /// It ended without a result that could be used.
    NoResult,
    /// It was still at work when its time was over.
    RanOutOfTime,
    /// The runner knew nothing of it.
    NoRecord,
    /// The runner couldn't be asked about it.
    RunnerNotReached,
    /// Something else.
    Other,
}
