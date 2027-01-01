//! What comes out: the finished rows of the three lists, the cards, and the few facts beside them.

use std::sync::Arc;

use phone_board::{Bead, OwnWords, Target};
use phone_merge::{Millis, QuestionId};

use crate::model::ModelName;

/// What kind of work was given away. In the order in which the kinds are offered as a choice.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkKind {
    /// Work for a worker that changes something.
    Mason,
    /// A look at something, by a worker that only reads.
    Sidekick,
    /// A consult.
    Consult,
    /// A plan with several steps.
    Campaign,
    /// Something that this version of the app has no name for, in the computer's word.
    Other(Arc<str>),
}

impl WorkKind {
    pub(crate) fn of(word: &str) -> Self {
        match word {
            "mason" => Self::Mason,
            "sidekick" => Self::Sidekick,
            "consult" => Self::Consult,
            "spec_campaign" => Self::Campaign,
            other => Self::Other(other.into()),
        }
    }

    pub(crate) fn word(&self) -> &str {
        match self {
            Self::Mason => "mason",
            Self::Sidekick => "sidekick",
            Self::Consult => "consult",
            Self::Campaign => "spec_campaign",
            Self::Other(word) => word,
        }
    }
}

/// What a piece of work is known by. Two kinds can use the same id, so neither says it alone.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkKey {
    /// Its kind.
    pub kind: WorkKind,
    /// Its id within the kind.
    pub id: Arc<str>,
}

/// The list of the work that the Fonso has given to others. See [`Details::work`](crate::Details::work).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkPage {
    /// How the newest page of this list stands.
    pub first: First,
    /// The kinds to choose from, with their numbers. Empty when there is nothing to choose.
    pub kinds: Vec<KindChoice>,
    /// The kind that is shown alone, or `None` for all.
    pub chosen: Option<WorkKind>,
    /// How much runs, of every kind, whatever is [chosen](Self::chosen). `None` if nobody knows.
    pub runs: Option<u32>,
    /// How much runs or waits to start, of every kind, whatever is chosen.
    pub active: Option<u32>,
    /// The work that is open and that nobody has paused, the one that began last first. It isn't all at work: some of it
    /// waits, and [`doing`](WorkRow::doing) says so.
    pub running: Vec<WorkRow>,
    /// How much of the chosen kinds that is. It can be more than there are rows, because a computer names fifty at most.
    pub running_count: Option<u32>,
    /// The work that waits to start, rather than work that is already underway and needs something to go on.
    pub waiting: Vec<WorkRow>,
    /// How much of the chosen kinds is waiting to start.
    pub waiting_count: Option<u32>,
    /// The work that somebody has paused.
    pub paused: Vec<WorkRow>,
    /// How much of the chosen kinds that is.
    pub paused_count: Option<u32>,
    /// All other work, the one that began last first: finished, not begun, or without a readable state. Never has a row
    /// that is in a list above.
    pub others: Vec<WorkRow>,
    /// Whether there is more below [`others`](Self::others).
    pub older: Older,
    /// How many rows the computer sent that this version of the app can't read.
    pub unreadable: u32,
}

/// One kind of work to choose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindChoice {
    /// The kind.
    pub kind: WorkKind,
    /// How much of it runs or waits to start. Work from the past only decides which kinds there are to choose.
    pub active: Option<u32>,
}

/// How the newest page of a list stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// It was read. Without rows, there is nothing.
    Read,
    /// It's on its way for the first time, or for the first time since another kind of work was chosen. The rows are what
    /// is known already, and that can be a part.
    Reading,
    /// As [`Reading`](Self::Reading), but nothing is on its way.
    NotRead,
}

/// Whether a list goes on below its last row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Older {
    /// That was the whole history.
    Nothing,
    /// There is more, and [`Details::older`](crate::Details::older) gets it.
    More,
    /// More is on its way.
    Reading,
    /// Nobody knows until the newest page was read.
    Unknown,
}

/// One piece of work, for a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkRow {
    /// What it's known by. No other row of the page has the same.
    pub key: WorkKey,
    /// Its title. `None` if it has none; the screen then names its kind.
    pub title: Option<OwnWords>,
    /// How it stands.
    pub doing: Doing,
    /// What the computer says went wrong, only for failed work.
    pub failure: Option<OwnWords>,
    /// What went wrong in the app's language, when it knows the cause of the failure.
    pub trouble: Option<phone_causes::Trouble>,
    /// The one time that is said about it.
    pub time: WorkTime,
    /// The model that does it.
    pub model: Option<ModelName>,
    /// How well it was done.
    pub score: Option<Score>,
    /// How far it's moved in below the work that started it: 0, 1 or 2.
    pub below: u8,
    /// The title of the work that started it, if that one isn't the row above it.
    pub of: Option<OwnWords>,
    /// The work's own transcript, which can be opened directly from the row.
    pub transcript: Option<Transcript>,
    /// Whether the [card](Card) offers any transcript, including one for an individual execution.
    pub can_open: bool,
    /// The moment under whose day it stands in [`others`](WorkPage::others). It's never later than that of the row above, so
    /// that each day comes once. `None` in the other two lists, and at the end of this one for work that never got a time.
    ///
    /// It's the beginning, by which the computer orders its pages, and all rows of one tree have that of the row which has
    /// brought the tree to this place. A work that has begun yesterday and ended today stands under yesterday.
    pub day: Option<Millis>,
    /// The explanation for work in the Waiting section. Legacy work that only says it's waiting has none.
    pub launch_wait: Option<WaitingForLaunch>,
}

/// What the app can say about a task that has not started yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingForLaunch {
    /// The known causes, in order, without raw codes.
    pub reasons: Vec<phone_causes::Sentence>,
    /// Its next attempt, if one is due in the future.
    pub next_try: Option<WaitRetry>,
}

/// A next attempt, not a promise that the task will be able to start then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitRetry {
    /// When to stop showing the sentence, in Unix milliseconds.
    pub at: Millis,
    /// The shared words with a time for the device to format.
    pub words: phone_causes::Sentence,
}

/// How a piece of work stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Doing {
    /// It's at work now.
    Running,
    /// It has asked the Fonso something and waits for the answer.
    WaitsForAnswer,
    /// It waits for a look at something that it has asked for itself.
    WaitsForResearch,
    /// It has used up what it may spend, and goes on when there is more.
    WaitsForMoney {
        /// When the limit begins anew.
        resets_at: Option<Millis>,
    },
    /// It isn't at work, and not finished either: it waits for its turn, for its Fonso, or for something without a name.
    Waiting,
    /// Somebody has paused it.
    Paused {
        /// Why, in the words of whoever did it.
        reason: Option<OwnWords>,
    },
    /// It's over.
    Ended(How),
    /// Not known to be over, in the computer's own word, for which this version of the app has none.
    Other(Arc<str>),
    /// Nobody can say. So it is with a work that ran when it was read, and that the computer doesn't count among the
    /// running ones any more: [`Details::next_check`](crate::Details::next_check) finds out.
    Unknown,
}

/// How a piece of work has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum How {
    /// It's done.
    Done,
    /// It has failed.
    Failed,
    /// It was stopped, or nobody needs it any more.
    Stopped,
    /// It's over, and only the computer's word says how.
    Other(Arc<str>),
}

/// The time that is said about a piece of work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkTime {
    /// It's at work: the time from `since` until now, less `paused_for`. It counts up by itself.
    Since {
        /// When it began.
        since: Millis,
        /// How long it has stood still in between, in milliseconds.
        paused_for: Millis,
    },
    /// It waits or is paused: the time from this moment until now. It says nothing about how long it was at work.
    InState(Millis),
    /// It's over, and the computer recorded both moments.
    Took {
        /// How long it was at work, in milliseconds, not counting pauses.
        time: Millis,
        /// When it began, as recorded by the computer.
        began: Millis,
        /// When it ended, as recorded by the computer.
        ended: Millis,
    },
    /// Nothing can be said.
    Unknown,
}

/// How well work was done, as the computer has recorded it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score {
    /// The score in tenths, so 45 is 4.5.
    pub tenths: u16,
}

/// Everything about one piece of work. See [`Details::card`](crate::Details::card).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// The same as in its list, with the title of the work that started it, wherever that one stands.
    pub row: WorkRow,
    /// What it was asked to do.
    pub request: WholeRequest,
    /// How much effort the model was told to make, in the computer's word.
    pub effort: Option<Arc<str>>,
    /// The transcript that "Transcript" opens. `None` when it has several ones or none.
    pub transcript: Option<Transcript>,
    /// The sessions that have worked on it, in the order of the computer.
    pub sessions: Vec<Session>,
    /// The last execution that can be asked about, if this work has not ended.
    pub execution: Option<Arc<str>>,
    /// Whether this work is a step of a campaign.
    pub campaign_step: bool,
}

/// The whole text with which a piece of work was given away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WholeRequest {
    /// This text.
    Words(OwnWords),
    /// There is none, or it says no more than the title.
    Nothing,
    /// It isn't here yet, and [`Details::whole_request`](crate::Details::whole_request) gets it.
    NotRead,
    /// It's on its way.
    Reading,
}

/// One session that has worked on something: an attempt, or one of several tasks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// Its task, if it had one of its own.
    pub name: Option<OwnWords>,
    /// The model, if it's known for this session alone.
    pub model: Option<ModelName>,
    /// As in [`Card::effort`].
    pub effort: Option<Arc<str>>,
    /// Its transcript, if that can be read.
    pub transcript: Option<Transcript>,
}

/// What a transcript is opened with. For the computers; nothing of it is ever shown.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Transcript {
    /// The service in which the session runs.
    pub runner: Arc<str>,
    /// The program under whose name the session is known.
    pub harness: Arc<str>,
    /// The session.
    pub session: Arc<str>,
}

/// The list of closed questions. See [`Details::asks`](crate::Details::asks).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsksPage {
    /// How the newest page of this list stands.
    pub first: First,
    /// The questions, the one that was closed last first.
    pub closed: Vec<Arc<ClosedAsk>>,
    /// Whether there is more below.
    pub older: Older,
    /// How many the computer sent that this version of the app can't read.
    pub unreadable: u32,
}

/// A question to the person that is closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedAsk {
    /// Its id. No other row has the same.
    pub id: QuestionId,
    /// The whole question.
    pub question: OwnWords,
    /// What has become of it.
    pub outcome: Outcome,
    /// The answer that was given: the name of an option, or the person's own text. `None` if the computer has none. That
    /// is never made up for, not even for a question that was answered.
    pub answer: Option<Arc<str>>,
    /// When it was closed.
    pub closed_at: Option<Millis>,
}

/// What has become of a question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It was answered.
    Answered,
    /// It was put away without an answer.
    Dismissed,
    /// Its time was over.
    Expired,
    /// Something that this version of the app has no name for, in the computer's word.
    Other(Arc<str>),
}

/// The list of what has happened on the Fonso's board. See [`Details::timeline`](crate::Details::timeline).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelinePage {
    /// How the newest page of this list stands.
    pub first: First,
    /// The events, the last one first. Events of a kind that this version of the app doesn't know aren't here, as the
    /// computers want it.
    pub events: Vec<Arc<Event>>,
    /// Whether there is more below.
    pub older: Older,
    /// How many events of a known kind can't be read.
    pub unreadable: u32,
}

/// Something that has happened on the board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Its id. No other row has the same.
    pub id: Arc<str>,
    /// When it happened.
    pub at: Millis,
    /// What happened.
    pub what: Happened,
}

/// What has happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Happened {
    /// The Fonso has said where it stands.
    Said(OwnWords),
    /// Something about one item.
    Item {
        /// The item.
        text: Option<OwnWords>,
        /// The lane in which it is.
        lane: Option<OwnWords>,
        /// What has changed.
        change: ItemChange,
        /// How it has stood since then, as the board draws it.
        bead: Bead,
    },
    /// A lane was put on the board.
    LaneAdded {
        /// Its title.
        title: Option<OwnWords>,
        /// With how many items.
        items: Option<u32>,
    },
    /// A lane was taken off the board.
    LaneRetired {
        /// Its title.
        title: Option<OwnWords>,
    },
}

/// What has changed about an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemChange {
    /// It's new.
    Added,
    /// It was taken away.
    Removed,
    /// Work on it has begun.
    Started,
    /// It's finished.
    Done,
    /// It was finished and isn't any more.
    Reopened,
    /// It waits, or waits for something else than before.
    Waits(Option<Target>),
    /// It's put back among those that haven't begun.
    PutBack,
    /// It stands in a way for which this version of the app has no name, in the computer's word.
    Other(Arc<str>),
    /// Something has changed, and the event doesn't say what.
    Changed,
}
