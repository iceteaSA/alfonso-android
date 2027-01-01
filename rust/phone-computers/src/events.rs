//! What the rules hear, and what they order.

use std::sync::Arc;

use phone_views::{ComputerKey, ComputerName, Millis, Reach};
use sentences::Language;

/// Names one question. It's never used twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuestionId(pub u64);

/// One of the four pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    /// The list of the computers.
    List,
    /// The page of one computer.
    Computer(ComputerKey),
    /// The page with the parts of one computer.
    Parts(ComputerKey),
    /// The page with the updates.
    Updates,
}

/// Whether a computer offers one of the two questions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Offered {
    /// It does.
    Yes,
    /// Its Connected Devices is too old for it.
    TooOld,
    /// It's new enough, and the person has switched that off for this phone.
    SwitchedOff,
    /// Nobody can say it yet, because its services are still starting.
    #[default]
    NotKnownYet,
}

/// A connection to a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    /// Which one. Each new connection has another number.
    pub session: u64,
    /// Whether it tells about itself.
    pub read: Offered,
    /// Whether it tells what a new version brings.
    pub notes: Offered,
}

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its key, which stays the same for ever.
    pub key: ComputerKey,
    /// Another number for each pairing. What a computer said before it was paired anew doesn't count any more.
    pub pairing: u32,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// Whether it answers, as every page of the app says it.
    pub reach: Reach,
    /// The connection, while there is one.
    pub link: Option<Link>,
}

/// What became of a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// The body of the answer.
    Answer(&'a [u8]),
    /// The computer has refused it, with this code.
    Refused(&'a str),
    /// Nothing has come.
    Nothing,
}

/// Something that has happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event<'a> {
    /// These computers are paired now, always all of them.
    Computers(Vec<Computer>),
    /// The pages speak this language.
    Speaks(Language),
    /// Whether the app is in front.
    InFront(bool),
    /// The pages are open. Which of them is in front, [`Comes`](Self::Comes) says.
    Opened,
    /// None of them is open any more.
    Closed,
    /// This page is in front of the person now.
    Comes(At),
    /// It isn't any more. When another one of them has come already, this says nothing.
    Leaves(At),
    /// The person has pulled the page down.
    Pulled,
    /// They want the row of this part open, or closed. At most one is open.
    Unfolds {
        /// The part's id.
        part: &'a str,
        /// What they want.
        is_open: bool,
    },
    /// The end of an [`Order::Ask`].
    Ended(QuestionId, Came<'a>),
    /// The answer to an [`Order::Find`]. `None` when nothing was kept.
    Found(ComputerKey, Option<&'a [u8]>),
    /// The moment has come that [`wake_at`](crate::Computers::wake_at) has named.
    Tick,
}

/// What a computer is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// Everything about itself: [`READ`](crate::READ).
    Itself,
    /// What the new versions of the part with this id bring: [`NOTES`](crate::NOTES).
    Notes(String),
}

/// Something to do.
#[derive(Clone, PartialEq, Eq)]
pub enum Order {
    /// Ask this computer. It always ends with an [`Event::Ended`], unless it was forgotten.
    Ask {
        /// For the end.
        id: QuestionId,
        /// Whom.
        computer: ComputerKey,
        /// What.
        what: What,
    },
    /// Nobody waits for this question any more.
    Forget(QuestionId),
    /// Say what was kept of this computer.
    Find(ComputerKey),
    /// Keep this answer of a computer in the place of the last one.
    Keep {
        /// Whose.
        computer: ComputerKey,
        /// As it came.
        answer: Vec<u8>,
    },
    /// A line for the app's record. It quotes nothing.
    Note(String),
}

/// Without the answer.
impl std::fmt::Debug for Order {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ask { id, computer, what } => {
                write!(to, "Ask({id:?}, {computer:?}, {what:?})")
            }
            Self::Forget(id) => write!(to, "Forget({id:?})"),
            Self::Find(computer) => write!(to, "Find({computer:?})"),
            Self::Keep { computer, answer } => {
                write!(to, "Keep({computer:?}, {} bytes)", answer.len())
            }
            Self::Note(text) => write!(to, "Note({text})"),
        }
    }
}

impl Computer {
    /// Whether it can be asked now, in which connection, and whether it says that it can.
    pub(crate) fn can_tell(&self) -> Option<u64> {
        let link = self.link?;
        (link.read == Offered::Yes && self.is_there()).then_some(link.session)
    }

    /// Whether it's there for a page: it answers, or it's back in a moment.
    pub(crate) fn is_there(&self) -> bool {
        match self.reach {
            Reach::Answering | Reach::Updating => true,
            Reach::Connecting { .. } => self.link.is_some(),
            Reach::Silent { .. }
            | Reach::Refused { .. }
            | Reach::NotPaired { .. }
            | Reach::TooOld { .. } => false,
        }
    }

    /// When it was there last, if somebody knows.
    pub(crate) fn last_answer(&self) -> Option<Millis> {
        match self.reach {
            Reach::Answering | Reach::Updating => None,
            Reach::Connecting { last_answer }
            | Reach::Silent { last_answer, .. }
            | Reach::Refused { last_answer }
            | Reach::NotPaired { last_answer }
            | Reach::TooOld { last_answer, .. } => last_answer,
        }
    }
}
