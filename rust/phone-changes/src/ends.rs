//! How a tap ends: exactly one [`Reply`]. There are only codes and types here, the screens have the words.

use std::fmt;

use phone_wire::{AskRow, Json};

use crate::events::{CommandId, NotBrought};

/// The answer to a command.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    /// The command.
    pub id: CommandId,
    /// What became of it.
    pub end: End,
}

/// What became of a tap.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    /// It's done, or things are as the person wanted them.
    Done(Done),
    /// It wasn't done, and the computer or the storage says why.
    Refused(Refused),
    /// Surely nothing has happened. The person may try again.
    NotSent,
    /// Surely nothing has happened, because the computer is being brought back from a backup and takes nothing until that's done. The
    /// person may try again then.
    Restoring,
    /// The person has taken it back, and nothing of it had gone out.
    TakenBack,
    /// Nobody can say whether it was done. The page reads the thing and shows how it is.
    MaybeArrived {
        /// The computer was asked after the last try, and it isn't done there. It could still be done later.
        looked: bool,
        /// A code or a word with which the computer has answered, and which doesn't settle it.
        word: Option<String>,
    },
}

/// What was done.
#[derive(Clone, PartialEq, Eq)]
pub enum Done {
    /// There is nothing more to say about it.
    Plain,
    /// A reply was stopped, or it had ended already.
    Stopped {
        /// It was still being written.
        was_running: bool,
    },
    /// The computer has a wish about a room.
    Room {
        /// The room. For one that was just created, the id is new.
        room: String,
        /// Everybody in the room can see it. If not, the computer holds the wish and does it by itself.
        finished: bool,
    },
    /// A [`VaultYes`](crate::VaultYes) is on the storage, and goes its way from there. What becomes of it is an
    /// [`Action::Vault`](crate::Action::Vault).
    Kept,
    /// A Fonso moves to another harness. How that goes on, only the move itself says.
    Moves {
        /// The computer's id of the move, which names it from then on.
        switch: String,
    },
    /// A command has run.
    Ran {
        /// How far it is.
        how: RunState,
        /// The whole answer, with the facts to show.
        answer: Json,
    },
}

/// Without the answer, which can hold names.
impl fmt::Debug for Done {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plain => f.write_str("Plain"),
            Self::Kept => f.write_str("Kept"),
            Self::Stopped { was_running } => write!(f, "Stopped(was_running: {was_running})"),
            Self::Room { room, finished } => write!(f, "Room({room}, finished: {finished})"),
            Self::Moves { switch } => write!(f, "Moves({switch})"),
            Self::Ran { how, .. } => write!(f, "Ran({how:?})"),
        }
    }
}

/// How far a command is that has run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    /// It's finished.
    Applied,
    /// It takes effect later, for example with the next message.
    Scheduled,
    /// It works now.
    Started,
    /// It was to stop things, and something may still be running.
    StopIncomplete,
}

/// Why something wasn't done.
#[derive(Clone, PartialEq)]
pub struct Refused {
    /// The reason.
    pub why: Why,
    /// How the question stands now, if it was about one and the computer said so.
    pub question: Option<Box<QuestionNow>>,
    /// The answers of a form that can't be taken as they are.
    pub problems: Vec<Problem>,
}

/// The reason of a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The phone's storage is full.
    StorageFull,
    /// The phone's storage has refused for another reason.
    Storage,
    /// The Fonso is moving to another computer, and that has taken longer than anybody waits.
    Moving,
    /// The Fonso runs on a computer now that this phone isn't paired with.
    MovedAway,
    /// The computer said that it no longer knows this phone.
    NotPaired,
    /// The photos that belong to it couldn't be brought to the computer, and it never goes without them.
    Photos(NotBrought),
    /// The computer's code. For one that isn't known, the screens have a general sentence.
    Code(String),
}

/// A question as the computer has it now.
#[derive(Clone, PartialEq)]
pub struct QuestionNow {
    /// Whether it still waits.
    pub state: QuestionState,
    /// The recorded answer. For a form it's a text with all answers.
    pub answer: Option<String>,
    /// The question.
    pub row: AskRow,
}

/// Whether a question still waits for the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionState {
    /// It waits.
    Open,
    /// Somebody has answered it.
    Answered,
    /// Nobody has answered in time, and the Fonso went on by its own default.
    WentAhead,
    /// It was dismissed or withdrawn.
    Closed,
}

/// An answer of a form that can't be taken as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The question's id within the form.
    pub question: String,
    /// The computer's word for what is wrong.
    pub reason: String,
}

impl Refused {
    /// A refusal of which only the code is known.
    pub fn with_code(code: impl Into<String>) -> Self {
        Why::Code(code.into()).into()
    }

    /// The computer's code, if the computer has refused.
    pub fn code(&self) -> Option<&str> {
        match &self.why {
            Why::Code(code) => Some(code),
            Why::StorageFull
            | Why::Storage
            | Why::Moving
            | Why::MovedAway
            | Why::NotPaired
            | Why::Photos(_) => None,
        }
    }
}

impl From<Why> for Refused {
    fn from(why: Why) -> Self {
        Self {
            why,
            question: None,
            problems: Vec::new(),
        }
    }
}

/// Without the question, which holds words.
impl fmt::Debug for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Refused({:?}", self.why)?;
        if let Some(question) = &self.question {
            write!(f, ", question {:?}", question.state)?;
        }
        if !self.problems.is_empty() {
            write!(f, ", {:?}", self.problems)?;
        }
        f.write_str(")")
    }
}
