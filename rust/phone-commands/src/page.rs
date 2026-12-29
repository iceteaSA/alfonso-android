//! What the screen shows. There are only codes, numbers and the words of the services here, and the screens have the sentences.

use std::fmt;

use crate::events::{CommandKey, Millis, PreviewId};
use crate::facts::{Fact, Figure, Table};
use crate::press::HowPressed;
use crate::summary::Summary;

/// Everything about commands in the open chat. An empty one shows nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    /// The list above the field. It's open as long as it has a row.
    pub list: Vec<ListRow>,
    /// The command that stands in the field, and its card.
    pub card: Option<Card>,
    /// How the last run has ended, until the person has read it or chooses the next command.
    pub end: Option<Ended>,
    /// A line at the end of the chat: this run was out when the app has ended, and nobody knows yet what became of it.
    pub open_run: Option<OpenRun>,
    /// The other line there: how far a summary is that still goes on. It isn't there while the card shows the same.
    pub summary: Option<Summary>,
}

/// A command in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRow {
    /// The command.
    pub key: CommandKey,
    /// What it's called.
    pub title: String,
    /// What it does.
    pub summary: String,
}

/// A run from before the start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRun {
    /// The command.
    pub key: CommandKey,
    /// What it's called.
    pub title: String,
}

/// The card of the command in the field.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// The command.
    pub key: CommandKey,
    /// What it's called.
    pub title: String,
    /// Its values, in the order of the service.
    pub rows: Vec<Row>,
    /// They can be changed. Not while something is under way.
    pub can_be_changed: bool,
    /// What it would do.
    pub preview: Preview,
    /// The button in the place of "send". `None` if there's nothing to run, and the preview is the answer.
    pub run: Option<RunButton>,
    /// What is under way.
    pub doing: Option<Doing>,
    /// A line about the last press. It goes with the next change or press.
    pub notice: Option<Notice>,
    /// Magic Context is already summarizing this chat by itself, and a run now would join that. Not when the command can't run now.
    pub joins_summary: bool,
    /// The person can take the command out of the field.
    pub can_be_dropped: bool,
}

/// One value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Its name in [`Event::Set`](crate::Event::Set).
    pub key: String,
    /// What it's called.
    pub label: String,
    /// What stands there.
    pub field: Field,
    /// The value isn't one that the command takes.
    pub is_not_taken: bool,
}

/// What stands in the place of a value, and how it's changed.
#[derive(Clone, PartialEq, Eq)]
pub enum Field {
    /// A line of text.
    Text(String),
    /// A number, as the person has typed it.
    Number(String),
    /// The name of a Fonso.
    Fonso(String),
    /// One of several.
    Choice {
        /// All of them.
        options: Vec<ChoiceOption>,
        /// The value of the chosen one.
        chosen: Option<String>,
    },
    /// On or off.
    Switch(bool),
    /// It can't be changed in this version, and the service's own value stands.
    Fixed,
}

/// Without what the person has typed, because it can come into a record from any place that writes a page down.
impl fmt::Debug for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(text) => write!(f, "Text({} bytes)", text.len()),
            Self::Number(text) => write!(f, "Number({} bytes)", text.len()),
            Self::Fonso(text) => write!(f, "Fonso({} bytes)", text.len()),
            Self::Choice { options, .. } => write!(f, "Choice({} options)", options.len()),
            Self::Switch(_) => f.write_str("Switch(..)"),
            Self::Fixed => f.write_str("Fixed"),
        }
    }
}

/// One of several.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceOption {
    /// Its value.
    pub value: String,
    /// What it's called.
    pub label: String,
}

/// What a command would do, and whether that's up to date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    /// Whether something is to come.
    pub state: PreviewState,
    /// What is known. While it's being read once more for the same values, the last one stays. It never belongs to other values than
    /// those in the rows.
    pub shown: Option<Shown>,
}

/// How it stands with a preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewState {
    /// A value is missing or isn't taken, so nothing can be read.
    NeedsValues,
    /// It's on its way.
    Reads,
    /// It couldn't be read. It's tried again when the connection or the person comes back, and after the next change.
    Failed,
    /// It's there.
    IsThere,
}

/// A preview on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// A press names it.
    pub id: PreviewId,
    /// How old it is: when it was asked for, on the steady clock.
    pub asked: Millis,
    /// The command can run now.
    pub is_possible: bool,
    /// The service's code for why it can't.
    pub reason: Option<String>,
    /// What it would do, in one line of the service.
    pub effect: Option<String>,
    /// The facts, in their order.
    pub facts: Vec<Fact>,
    /// The number that it would change.
    pub figure: Option<Figure>,
    /// More, for whoever opens it.
    pub table: Option<Table>,
}

/// The button that runs a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunButton {
    /// How it's pressed.
    pub press: HowPressed,
    /// It can be pressed now.
    pub is_on: bool,
}

/// What is under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Doing {
    /// The preview was older than a minute, and it's read once more before anything runs.
    ReadsFirst,
    /// Android checks that it's the person.
    Checks,
    /// The run is out.
    Runs,
    /// The run is out, and its computer waits for the person to approve it there.
    WaitsForApproval,
    /// The answer was lost, and it's being found out what became of the run.
    LooksWhatHappened,
    /// Magic Context has taken the wish for a summary. This is how far it is, or `None` as long as nothing was heard of it.
    Summarizes(Option<Summary>),
}

/// Why nothing has run, or something else that the person has to know before the next press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The last press has run nothing.
    NothingRan(WhyNothing),
    /// The button has to be held for its whole time.
    Hold,
    /// The check has found nobody, so nothing has run.
    NotChecked,
    /// This phone can't check anybody, so nothing has run.
    CheckNotPossible,
    /// The run was to stop everything, and the Fonso's reply hasn't ended yet. Another run can end it.
    ReplyNotEnded,
    /// The preview was old, and what it says now is something else. It stands there now, and nothing has run.
    HasChanged,
}

/// Why nothing has run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyNothing {
    /// Things have changed since the preview.
    Stale,
    /// The service can't do it yet, and that passes.
    NotReady,
    /// The service couldn't be reached, or it couldn't take the run.
    NotReached,
    /// The phone's storage couldn't take it.
    NotStored,
    /// This phone may not run commands on that computer.
    NotAllowed,
    /// One of the values isn't one that the command takes.
    ValueNotTaken,
    /// The service has ended it with this known word, for example because the person has declined it.
    Said(String),
    /// The service has refused it with this code. It's for a log, and not for the screen.
    Refused(String),
}

/// How a run has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    /// The command.
    pub key: CommandKey,
    /// What it's called.
    pub title: String,
    /// What the service has said.
    pub how: How,
    /// More about it.
    pub facts: Vec<Fact>,
    /// Something to open.
    pub opens: Option<Opens>,
}

/// What a service has said about the end of a run. Each word here stands for one that has come. Nothing is ever concluded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum How {
    /// It's done.
    Applied,
    /// It was taken, and takes effect with the Fonso's next request.
    Scheduled,
    /// It works now.
    Started,
    /// It was to stop things, and has stopped what it could. Something may still be running, and the facts say how much.
    StopIncomplete,
    /// It was to stop everything, and the Fonso's reply hasn't ended yet. Another run can end it. The open card says it as a
    /// [`Notice::ReplyNotEnded`], and here it only stands when that card is gone.
    ReplyNotEnded,
    /// Nothing has run.
    NothingRan(WhyNothing),
    /// It has ended with a word that this version doesn't know. That can mean everything.
    OtherWord(String),
    /// Nobody knows whether it ran.
    Open,
}

/// Something that a run has made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opens {
    /// What it is.
    pub kind: OpensKind,
    /// Its id.
    pub id: String,
}

/// What can be opened after a run. For another kind there's no button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpensKind {
    /// A question.
    Question,
    /// An artifact.
    Artifact,
}
