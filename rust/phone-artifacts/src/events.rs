//! What goes in, and what is to be done.

use phone_merge::{ComputerKey, FonsoId, Millis, QuestionId};
use phone_notes::ReviewId;

/// A question to a computer, from [`Order::Ask`] to [`Event::Answered`]. No number is used twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub(crate) u64);

/// Something that has happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The page of this Fonso is there. If another one was, it's gone.
    Opened(FonsoId),
    /// The page is gone.
    Closed,
    /// Whether the person sees the list: its tab is chosen, and the app is in front. After [`Opened`](Self::Opened) they don't.
    Shown(bool),
    /// Where the Fonso is. To be said after [`Opened`](Self::Opened), and whenever it's something else.
    Is(Whereabouts),
    /// The questions of this Fonso that wait for the person: always all of them.
    Questions(Vec<QuestionId>),
    /// This review lies on the screen with its notes, whoever has opened it, or something in it is new there. To be said also while no page
    /// of a Fonso is open.
    Sees(OnTheScreen),
    /// What [`Order::Keep`] has kept last, at the start of the app. Until then no list is shown, because nobody can say what is new.
    Kept(Option<Vec<u8>>),
    /// What was kept separately about the exact attachment versions shown.
    DocumentsKept(Option<Vec<u8>>),
    /// The phone has shown this attachment version.
    OpensDocument(phone_views::ReadDocument),
    /// "Show older artifacts".
    Older,
    /// "Try again".
    TryAgain,
    /// What has become of a question.
    Answered(Number, Came),
    /// The moment of [`wake_at`](crate::Artifacts::wake_at) has come.
    Tick,
}

/// Where the Fonso of the page is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whereabouts {
    /// On this computer.
    At {
        /// The computer.
        computer: ComputerKey,
        /// Whether it can be asked.
        standing: Standing,
    },
    /// Nobody can say it just now. What the page has stays.
    NotKnown,
    /// Its computer isn't paired any more, and nobody knows of another one. Everything from there goes.
    Unpaired,
}

/// Whether a computer can be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// There's a session with it.
    Here {
        /// A number that no other session has. When it's another one, everything that was asked in the old one is over.
        session: u64,
        /// Whether it offers both lists. `None` as long as its services are starting.
        offers: Option<bool>,
    },
    /// It's being connected, or it's being updated.
    Coming,
    /// It doesn't answer.
    Silent,
}

/// A review on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnTheScreen {
    /// The Fonso that has the review.
    pub fonso: FonsoId,
    /// The review.
    pub review: ReviewId,
    /// The moment of the newest answer of a Fonso that stands there, in the time of the computer. `None` if there's none.
    pub answered_at: Option<Millis>,
}

/// What has come of a question.
#[derive(Clone, PartialEq, Eq)]
pub enum Came {
    /// The whole body of the answer.
    Body(Vec<u8>),
    /// A refusal, with its code.
    Refused(String),
    /// Nothing in the time that it was given.
    TooSlow,
    /// Nothing, because the way to the computer was lost.
    Lost,
}

/// Without the body, which has titles and paths.
impl std::fmt::Debug for Came {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Body(body) => write!(f, "Body({} bytes)", body.len()),
            Self::Refused(code) => write!(f, "Refused({code})"),
            Self::TooSlow => f.write_str("TooSlow"),
            Self::Lost => f.write_str("Lost"),
        }
    }
}

/// Something to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask the computer on which the Fonso is.
    Ask {
        /// For the answer.
        number: Number,
        /// The operation.
        operation: &'static str,
        /// The parameters, as JSON.
        params: String,
        /// How long it may take.
        patience: Millis,
    },
    /// Nobody waits for this question any more.
    Forget(Number),
    /// Keep this for good, in the place of what was kept before.
    Keep(Vec<u8>),
    /// Keep the attachment versions separately from the review answer timestamps.
    KeepDocuments(Vec<u8>),
}
