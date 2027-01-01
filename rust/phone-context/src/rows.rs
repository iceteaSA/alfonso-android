//! What comes out: the steps, the numbers above them, what fills the context, and the summary under way.
//!
//! There are no sentences here, only codes, moments and numbers. **A number that nobody has reported is `None` and never zero,**
//! and one that is an estimate says so.

use std::sync::Arc;

use phone_merge::{Change, FonsoId, Keyed};

/// A number of tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tokens {
    /// How many.
    pub count: u64,
    /// The computer has estimated it, or it's made of a number that is an estimate.
    pub is_estimate: bool,
}

/// A part of a whole. It isn't rounded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    /// 1.0 is the whole. It can be more, as when a chat is past its window.
    pub part: f64,
    /// A number that it's made of is an estimate.
    pub is_estimate: bool,
}

/// What is new on the tab "Context" of a Fonso.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    /// Whose.
    pub fonso: FonsoId,
    /// Goes up with each batch of the page.
    pub revision: u64,
    /// The steps, the newest one first.
    pub steps: Rows,
    /// Everything else. It always comes whole.
    pub facts: Facts,
}

/// How the steps have changed.
#[derive(Clone, Debug, PartialEq)]
pub enum Rows {
    /// All rows. They take the place of whatever the screen has.
    Fresh(Vec<StepRow>),
    /// What leads from the last batch to this one, to be done in this order. None if only the facts have changed.
    Changes(Vec<Change<StepRow>>),
}

/// What the page says beside its steps.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    /// How the reading of the steps stands.
    pub steps: StepsStand,
    /// Whether there are older steps than those that are here.
    pub older: Older,
    /// Down to this row nothing is missing. Between the rows below it there can be others that nobody has told. The service sends
    /// an old step once more when something about it has changed, and not those beside it. And a step that was told late can be
    /// among those that were lost in a long break.
    ///
    /// `None` if that is so for no row that is here.
    pub whole_down_to: Option<StepKey>,
    /// So many steps of the chat have no time, so the computer doesn't say what they are. They aren't among the rows.
    pub undated: u64,
    /// So many steps couldn't be read. They aren't among the rows.
    pub unreadable: u32,
    /// The numbers above the steps.
    pub cache: Cache,
    /// What fills the context.
    pub fills: Fills,
    /// The last reading of it has failed. What [`fills`](Self::fills) says is from before, and the app tries again.
    pub fills_failed: bool,
    /// The summary under way, or how the last one has ended. `None` if there is nothing to say.
    pub summary: Option<Summary>,
}

/// How the reading of the steps stands. The rows that are here stay in every case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepsStand {
    /// They are being read, for the first time or after a break. Some may be missing.
    Reading,
    /// All that the computer has announced is here.
    Current,
    /// The last reading has failed, so some may be missing. The app tries again by itself.
    NotRead,
    /// Nobody looks, or there is no session with the computer. The page is as it was at
    /// [`heard_at`](crate::Contexts::heard_at).
    Resting,
    /// This computer doesn't show them, and asking again wouldn't change that.
    Unavailable(NoSteps),
}

/// Why a computer doesn't show the steps of a chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSteps {
    /// It doesn't share them with this phone.
    NotPermitted,
    /// It can't yet read the steps of one chat alone.
    CannotFilter,
    /// It doesn't keep them.
    NotOffered,
}

/// Whether there are older steps than those that are here. The foot of the list says it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Older {
    /// Nobody knows, because the older ones couldn't be read. There can also be holes between the rows then.
    #[default]
    Unknown,
    /// There are none: the first step that was recorded is here.
    Nothing,
    /// There are some, on the computer. The next ones come after [`NearTheEnd`](crate::Event::NearTheEnd), and until then there's
    /// nothing to say.
    Exist,
    /// The next ones are on their way, or will be asked for as soon as that is possible.
    Loading,
    /// The next ones couldn't be loaded. They are asked for again after [`NearTheEnd`](crate::Event::NearTheEnd), which is also
    /// what "Try again" leads to.
    NotLoaded,
    /// There are some, and this phone doesn't get them: the computer can't read further back, or the phone holds as many as it
    /// can.
    NotShown,
}

/// The numbers above the steps. They are about the steps that are here.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cache {
    /// How much of the prompts came from the cache, over the steps that have reported it. `None` if none has.
    pub read: Option<Share>,
    /// How many steps have lost cache that they should have kept.
    pub busts: u32,
    /// How many steps there are.
    pub steps: u32,
}

/// What a step is known by, within its chat: the id that its program has given it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepKey(pub Arc<str>);

/// One step: a question to the model, and what became of the cache.
#[derive(Clone, Debug, PartialEq)]
pub struct StepRow {
    /// What it's known by.
    pub key: StepKey,
    /// When it happened, in milliseconds since 1970.
    pub at: i64,
    /// What the computer says of its cache.
    pub verdict: Verdict,
    /// By that word, the step has lost cache that it should have kept. Such a row is red.
    pub is_bust: bool,
    /// How much it kept of the cache that it could expect. It can be more than 1.0.
    pub kept: Option<f64>,
    /// "Read": what came from the cache.
    pub read: Option<Tokens>,
    /// "Wrote": what was put into the cache.
    pub wrote: Option<Tokens>,
    /// "New": what was sent and didn't come from the cache.
    pub new: Option<Tokens>,
    /// "Out": what the model has answered.
    pub out: Option<Tokens>,
    /// Something was estimated from what had come before the answer stopped.
    pub is_estimated_from_the_answer: bool,
    /// Something was estimated from the request.
    pub is_estimated_from_the_request: bool,
    /// The prompt is much smaller than that of the step before.
    pub prompt_got_smaller: bool,
    /// Why cache was lost. Only for a step that has lost some.
    pub cause: Option<Cause>,
    /// Why Magic Context has rebuilt the history, if that was the [`cause`](Self::cause) and Magic Context has said it.
    pub rebuilt: Option<Arc<Rebuilt>>,
}

impl Keyed for StepRow {
    type Key = StepKey;

    fn key(&self) -> &StepKey {
        &self.key
    }
}

/// What a computer says of the cache of a step. It judges over the whole chat, so the phone never does it itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// "Cold start": there was nothing to read yet.
    ColdStart,
    /// "Stable".
    Stable,
    /// "Warning": a part was lost.
    Warning,
    /// "Bust": much was lost.
    Bust,
    /// "Full bust": all was lost.
    FullBust,
    /// "Unknown": the computer can't judge it.
    Unknown,
    /// A word that this version of the app doesn't know. It's shown as it came.
    Other(Arc<str>),
}

impl Verdict {
    /// Whether the step has lost cache that it should have kept.
    pub fn is_bust(&self) -> bool {
        matches!(self, Self::Bust | Self::FullBust)
    }

    /// Whether some of the prompt had to be written anew.
    pub(crate) fn has_lost_cache(&self) -> bool {
        self.is_bust() || *self == Self::Warning
    }
}

/// Why a step has lost cache.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The account or model changed.
    AccountOrModel,
    /// The cache expired after a pause.
    Expired,
    /// The tools or the system prompt changed.
    ToolsOrInstructions,
    /// Magic Context rebuilt the history. [`StepRow::rebuilt`] says why.
    HistoryRebuilt,
    /// The model's saved reasoning from earlier turns had to be rebuilt.
    SavedReasoning,
    /// The computer doesn't know.
    Unexplained,
    /// A word that this version of the app doesn't know. The person reads "Other reason.", and never the word.
    Other(Arc<str>),
}

/// Why and how Magic Context has rebuilt the history of a chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rebuilt {
    /// Why.
    pub why: RebuiltFor,
    /// It was done in an emergency.
    pub in_an_emergency: bool,
    /// What became of the new history, if that is worth a word.
    pub fate: Option<Fate>,
    /// The model changed.
    pub model: Option<OtherModel>,
    /// The system prompt changed.
    pub instructions_changed: bool,
    /// The tools changed.
    pub tools_changed: bool,
    /// Messages were dropped.
    pub dropped: Option<Dropped>,
}

/// Why Magic Context has rebuilt a history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RebuiltFor {
    /// The context was full.
    Full,
    /// The prompt's cache was lost.
    CacheLost,
    /// The history of the conversation changed.
    HistoryChanged,
    /// To refresh it.
    Refresh,
    /// To apply its changes.
    OwnChanges,
    /// Somebody has asked for it.
    Asked,
    /// A word that this version of the app doesn't know. The person reads that it was another reason, and never the word.
    Other(Arc<str>),
}

/// What became of a rebuilt history that wasn't used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// It was refused.
    Refused,
    /// It wasn't delivered.
    NotDelivered,
}

/// A change of the model, with the names that the computer uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtherModel {
    /// The one before, if it's known.
    pub before: Option<Arc<str>>,
    /// The new one, if it's known.
    pub after: Option<Arc<str>>,
}

/// Messages that Magic Context has dropped from a history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dropped {
    /// How many. There is one at least.
    pub messages: u64,
    /// How many tokens they had.
    pub tokens: Option<u64>,
}

/// What fills the context, or why nobody can say it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Fills {
    /// "Reading what fills the context…"
    #[default]
    Reading,
    /// Magic Context has measured it.
    Measured(Arc<Breakdown>),
    /// Magic Context doesn't manage this chat.
    NotManaged {
        /// What the provider has counted in the last prompt, if that is known.
        provider: Option<Tokens>,
    },
    /// Magic Context can't break this chat's context down.
    CannotBreakDown,
    /// "Magic Context starts with the next message." The chat was imported, or has moved to another program, and has had no message
    /// since. Nothing is loading, and that can last for weeks.
    StartsWithNextMessage,
    /// It couldn't be read. The app tries again.
    NotRead,
}

/// What fills the context of a chat that Magic Context manages.
#[derive(Clone, Debug, PartialEq)]
pub struct Breakdown {
    /// All of it.
    pub total: Option<Tokens>,
    /// How much the chat can use.
    pub window: Option<u64>,
    /// Where the size of the window is from, if that is worth a word.
    pub window_from: Option<WindowFrom>,
    /// The total as a part of the window.
    pub used: Option<Share>,
    /// "Past the usable window, so the next reply may be cut short."
    pub is_past_the_window: bool,
    /// The parts, in the order of the computer.
    pub parts: Vec<PartRow>,
    /// "Unattributed": what no part accounts for. `None` if there is nothing left over.
    pub rest: Option<Tokens>,
    /// The same parts as the colored parts of one bar, from the beginning. What is missing to 1.0 is the room that is left.
    pub stretches: Vec<Stretch>,
    /// Something that is shown here is an estimate, so the sign for it needs its explanation.
    pub has_estimates: bool,
    /// When it was measured, in milliseconds since 1970.
    pub measured_at: Option<i64>,
}

/// Where the size of a window is from. The provider's own word for it, the usual case, isn't named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowFrom {
    /// "A lower limit learned from a refused request."
    RefusedRequest,
    /// A word that this version of the app doesn't know.
    Other(Arc<str>),
}

/// One part of a context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartRow {
    /// Which one.
    pub part: Part,
    /// How large. `None` is "not counted".
    pub tokens: Option<Tokens>,
    /// How many things are in it, if the computer has counted some.
    pub things: Option<u64>,
}

/// Which part of a context.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    /// "System prompt".
    SystemPrompt,
    /// "Tool definitions".
    ToolDefinitions,
    /// "Memory".
    Memory,
    /// "Project docs".
    ProjectDocs,
    /// "User profile".
    UserProfile,
    /// "History summaries".
    Summaries,
    /// "Recent messages".
    RecentMessages,
    /// "Tool calls and results".
    ToolCalls,
    /// "Reasoning".
    Reasoning,
    /// "Your last message".
    LastMessage,
    /// "Your messages".
    YourMessages,
    /// "Notices".
    Notices,
    /// "Runner notes".
    RunnerNotes,
    /// One that this version of the app doesn't know, by the name that the computer uses.
    Other(Arc<str>),
}

/// What fills the context, for the small panel that opens over a chat with a tap on its Fonso's picture, the creature. It has a bar
/// and no list of the parts.
#[derive(Clone, Debug, PartialEq)]
pub enum PanelFills {
    /// It's being read.
    Reading,
    /// The bar.
    Bar(Bar),
    /// Magic Context doesn't manage this chat.
    NotManaged {
        /// What the provider has counted in the last prompt, if that is known.
        provider: Option<Tokens>,
    },
    /// Magic Context can't break this chat's context down.
    CannotBreakDown,
    /// "Magic Context starts with the next message."
    StartsWithNextMessage,
    /// It couldn't be read.
    NotRead,
}

/// The total and the parts of a context as one bar.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    /// All of it.
    pub total: Option<Tokens>,
    /// How much the chat can use.
    pub window: Option<u64>,
    /// The total as a part of the window.
    pub used: Option<Share>,
    /// "Past the usable window, so the next reply may be cut short."
    pub is_past_the_window: bool,
    /// When it was measured, in milliseconds since 1970.
    pub measured_at: Option<i64>,
    /// Its colored parts, from the beginning. What is missing to 1.0 is the room that is left.
    pub stretches: Vec<Stretch>,
}

/// One colored part of a bar.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    /// Which part. `None` for what no part accounts for: that one always comes, and is the last.
    pub part: Option<Part>,
    /// How much of the bar.
    pub share: f64,
}

/// A summary of older messages, on its way or at its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// How it stands.
    pub stands: SummaryStands,
    /// The computer's own words about why a summary is waiting or paused. To be shown as they are.
    pub message: Option<Arc<str>>,
    /// Codes explaining why a summary is waiting or paused, in the order the computer gave them.
    pub reasons: Option<phone_causes::Reasons>,
    /// "34 of 120" messages.
    pub progress: Option<Progress>,
    /// So many messages wait for a summary. Only while Magic Context does it on its own, without a number to reach.
    pub waiting: Option<u64>,
    /// Which run of the model it is, counted from one.
    pub run: Option<u64>,
    /// When it began, in milliseconds since 1970.
    pub began_at: Option<i64>,
    /// When it goes on or is tried again.
    pub next_try: Option<i64>,
    /// When it ended.
    pub ended_at: Option<i64>,
}

/// How a summary stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryStands {
    /// "Summarizing history".
    Running,
    /// It waits until an account may be used again.
    WaitsForAccount,
    /// It waits until the person has signed an account in again.
    WaitsForSignIn,
    /// It waits for a model to be free.
    WaitsForModel,
    /// A spending limit prevents the summary from running.
    WaitsForSpendLimit,
    /// The spending limit could not be checked; it might still have room.
    WaitsForSpendCheck,
    /// It waits for something else.
    Waits,
    /// It's paused and goes on with the next message. Nothing has failed.
    Paused,
    /// A run has failed, and it's tried again at [`next_try`](Summary::next_try).
    PausedAfterFailure,
    /// No model may write it, and waiting alone doesn't change that: a setting on the computer does.
    NoModel,
    /// "History summarized".
    Finished,
    /// "Summarizing history stopped".
    Stopped,
    /// The same, because the chat's history changed while it ran.
    StoppedByAChange,
}

/// How many messages of how many are summarized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Summarized already.
    pub done: u64,
    /// All of them.
    pub all: u64,
}
