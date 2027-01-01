//! What goes in, and what comes out beside the page.

use std::{collections::BTreeMap, fmt, sync::Arc};

use phone_hiring::Names;
use phone_merge::{ComputerKey, Millis, QuestionId};
use phone_notes::{Count, Problem, ReviewId, RunsOn, VerdictEnd, WithAnAnswer};
use phone_views::{Asker, ComputerName, Reach};
use phone_voice::RecordingId;
use phone_wire::Json;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::answer::Answer;
use crate::page::{HowFar, PhotoProblem};
use crate::photos::{KeptPhotos, Photo, PhotosOf};
use crate::spoken::{Said, SpokenInto};

/// One reading of the question, from [`Action::Read`] to [`Event::Read`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadingId(pub(crate) u64);

/// One tap that a computer has to do something for, from [`Action::Send`] to [`Event::Ended`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TapId(pub(crate) u64);

/// Everything that is known when the page opens.
#[derive(Clone, Debug)]
pub struct Opening {
    /// Which question.
    pub question: QuestionId,
    /// Its row in the list, if a list has it.
    pub listed: Option<Listed>,
    /// The computer that sent the alert, if the page was opened from one. It's asked first.
    pub sender: Option<ComputerKey>,
    /// The computers and the Fonso.
    pub around: Around,
    /// What was kept by the last [`Action::Keep`] for this question.
    pub kept: Option<HalfWritten>,
    /// How this phone's person writes decimals. It's only for numbers that the page writes: both marks can be read.
    pub decimal_mark: DecimalMark,
    /// The app is in the back. Nobody is asked for the question before [`Event::Front`].
    pub in_back: bool,
}

/// The question as the merged list has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// The computer that gets the answer.
    pub computer: ComputerKey,
    /// The whole record as it came.
    pub record: Json,
    /// The Fonso is moving, and for the moment no computer lists the question.
    pub moving: bool,
}

/// What stands around the question.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Around {
    /// All paired computers, in the order of pairing.
    pub computers: Vec<Computer>,
    /// The Fonso that the question counts for. [`Question::asked_by`](crate::Question::asked_by) says which one that is
    /// when the page was opened from an alert and no list has the question.
    pub fonso: Option<Asker>,
    /// The Fonso that answers the question in the person's place, if a computer lists it.
    /// [`Question::recipient`](crate::Question::recipient) says which one that is.
    pub recipient: Option<Asker>,
    /// Where this Fonso runs, if anybody knows it. The question goes along with it, so another place is a reason to look again
    /// soon.
    pub runs: Option<RunsOn>,
}

/// One paired computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Computer {
    /// Its key.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// Whether it can be talked to.
    pub reach: Reach,
    /// What it offers this phone.
    pub offers: Offers,
}

/// Which of the operations beside the answer a computer offers. Say `true` when it isn't known: a refusal then takes the
/// offer back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offers {
    /// `ask.resolve_user_ask_checked`. The older operation without a revision is never used in its place: it could dismiss
    /// a question that was changed a moment ago.
    pub dismiss: bool,
    /// `ask.request_clarification`.
    pub ask_back: bool,
    /// `ask.keep_for_later`.
    pub keep: bool,
    /// `ask.reopen` is known to be available.
    pub reopen: bool,
    /// `ask.keep_for_later` is known to be available for the revisioned action on a closed question.
    pub park_closed: bool,
}

impl Offers {
    /// All of them.
    pub const ALL: Self = Self {
        dismiss: true,
        ask_back: true,
        keep: true,
        reopen: true,
        park_closed: true,
    };
}

/// What stands between a number and its decimals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DecimalMark {
    /// 0.5
    #[default]
    Point,
    /// 0,5
    Comma,
}

/// Something that has happened.
///
/// An event with the number of something that is over changes nothing, so the caller needn't sort them out. The same is
/// true for a tap on something that the page doesn't offer any more.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The merged list has the question, for the first time or changed.
    Listed(Listed),
    /// No computer lists the question any more. Not to be said while a list hasn't been read yet.
    NotListed,
    /// The computers or the Fonso have changed.
    Around(Around),
    /// The answer to a reading.
    Read(ReadingId, ReadEnd),
    /// The end of a tap. Each tap has one.
    Ended(TapId, TapEnd),
    /// How far a tap is that has no end yet, when that's another thing than before. In the beginning it's
    /// [`Progress::default`].
    Progress(TapId, Progress),

    /// How far the photos of this tap are, while [`Progress::brings_photos`] says that they are on their way.
    PhotosAre(TapId, HowFar),
    /// This photo of the tap can't be brought, so nothing goes. The end of the tap follows it.
    PhotoStopped {
        /// The tap.
        tap: TapId,
        /// The photo.
        photo: String,
        /// Why.
        why: PhotoProblem,
    },

    /// How it stands with the notes on the document that the question is about: at first when it's known, and after each
    /// change. When nothing can be written on it, because there's no such review or the phone can't show it, or when nothing
    /// is unsent on the whole phone, it's [`NotesNow::default`].
    Notes(NotesNow),
    /// What has come of [`Action::TakeNotes`].
    NotesAre(TapId, NotesAre),
    /// The unsent notes on every document that hangs on the question or hung on it once. To be said when the page opens and each time
    /// one of the numbers has changed. Until then the page takes it that there are none.
    Waiting(NotesWaiting),

    /// The names behind the ids of a proposal, all of them each time. Without the name of a place or a Fonso there's no yes. Which
    /// ones are needed says [`Question::proposal`](crate::Question::proposal).
    Names(Arc<Names>),

    /// The text in a field has changed.
    Typed {
        /// The field.
        field: Field,
        /// The number that the field had on the screen. If spoken words have come since, nothing happens, and the page brings the
        /// screen the newer text.
        number: u32,
        /// The whole text.
        text: String,
    },
    /// Put the words of a recording into this field, whether it's on the page or not. The [`Action::Keep`] that follows has them, and
    /// names the recording. If they stand there already, only what isn't on the storage yet follows.
    Spoken {
        /// The field.
        into: SpokenInto,
        /// The words.
        said: Said,
    },
    /// The person has picked an option of a question to which there is one answer. For a plain question it's the first of
    /// the two taps that send it.
    Chose {
        /// The question of a form, or `None` for a plain question.
        question: Option<String>,
        /// The option's id in a form, and its label in a plain question.
        option: String,
    },
    /// The person has ticked an option of a form's question with several answers, or has taken the tick back.
    Ticked {
        /// The question of the form.
        question: String,
        /// The option's id.
        option: String,
        /// Whether it's ticked now.
        on: bool,
    },
    /// The person wants to answer in their own words, or not any more. What was typed there stays.
    OwnWords {
        /// The question of a form, or `None` for a plain question. In a plain question it takes back the chosen option.
        question: Option<String>,
        /// Whether they want to.
        on: bool,
    },
    /// The person has pressed one of the two buttons beside a number.
    Stepped {
        /// The question of the form.
        question: String,
        /// One step up, or one down.
        up: bool,
    },

    /// The person has chosen a photo, and it lies whole in the app's folder. [`Question::may_add`](crate::Question::may_add) says
    /// before that whether it may stand there. The [`Action::Keep`] that follows brings its line to the storage.
    AddPhoto {
        /// The field that it stands beside.
        of: PhotosOf,
        /// The photo.
        photo: Photo,
    },
    /// The person takes a photo out again, or the storage couldn't take it. Its bytes go with the [`Action::Keep`] that follows.
    /// See [`Question::may_remove`](crate::Question::may_remove).
    RemovePhoto {
        /// The field that it stands beside.
        of: PhotosOf,
        /// Its id.
        photo: String,
    },

    /// The person sends the answer. The first tap only makes the page ask for the second one.
    Send {
        /// The [number](crate::Page::number) of the page that was tapped.
        page: u64,
    },
    /// The person sends what stands in [`Field::Words`], with the button beside it. An option that is chosen is taken back: the first
    /// tap on it doesn't count for the words, so they need two of their own.
    SendWords {
        /// The [number](crate::Page::number) of the page that was tapped.
        page: u64,
    },
    /// The person says yes to a proposal. One press is enough, and for a retirement the screen makes it a long one.
    Approve {
        /// The [number](crate::Page::number) of the page that was pressed. If the proposal, a name in it or its computer has changed
        /// since, nothing is sent.
        page: u64,
    },
    /// The person says no to a proposal, with what stands in [`Field::Reply`].
    Decline {
        /// The [number](crate::Page::number) of the page that was pressed.
        page: u64,
    },
    /// The person sends what stands in [`Field::Back`], with the photos beside it. Nothing is sent when that page had other words
    /// or photos than there are now.
    AskBack {
        /// The [number](crate::Page::number) of the page that was tapped.
        page: u64,
    },
    /// The person puts the question off, with what stands in [`Field::Note`].
    Keep,
    /// The person doesn't want to put it off any more.
    TakeBack,
    /// Show the note field for an action on a closed question, or confirm it once the field is shown.
    Again {
        /// The number of the displayed page.
        page: u64,
        /// Which action.
        action: crate::AgainAction,
        /// Whether the person pressed the button beside the note, rather than the row that opens it.
        confirm: bool,
    },
    /// Close the note field without sending.
    CancelAgain {
        /// The number of the displayed page.
        page: u64,
    },
    /// "Answer without the notes": the next answer leaves them on the phone. Nothing is sent by it. It ends as soon as the
    /// person writes, changes or deletes a note.
    WithoutNotes,
    /// The person dismisses the question. It takes two taps, like the answer.
    Dismiss {
        /// The [number](crate::Page::number) of the page that was tapped.
        page: u64,
    },
    /// The person takes back what is on its way: the answer, the question back or the dismissal. Only while
    /// [`Sending::can_be_taken_back`](crate::Sending::can_be_taken_back) says so.
    Recall,
    /// The person deletes the words in [`Page::own_words`](crate::Page::own_words).
    DeleteWords {
        /// The [number](crate::Page::number) of the page that was tapped.
        page: u64,
    },
    /// The person wants to look for the question again now.
    TryNow,

    /// The app goes to the back, where Android may end it. Until [`Front`](Self::Front) nobody is asked for the question.
    Back,
    /// The app is in front again. If the page looks for the question, that goes on at once.
    Front,
    /// The page is opened again before [`Question::is_over`](crate::Question::is_over) said yes.
    Open,
    /// The person closes the page.
    Close,
    /// Nothing but the time. To be sent when [`Question::wake_at`](crate::Question::wake_at) has come, and only when no
    /// other event waits: it ends the wait for an answer.
    Tick,
}

impl Event {
    /// Only somebody who may answer the question can do this. What is typed isn't among them: the screen has to hear that its field is
    /// closed.
    pub(crate) fn is_for_whoever_answers(&self) -> bool {
        self.is_of_the_person()
            && !matches!(
                self,
                Self::Typed { .. } | Self::DeleteWords { .. } | Self::TryNow | Self::Open
            )
    }

    /// The person does something on the page, so they are there and wait for what comes of it.
    pub(crate) fn is_of_the_person(&self) -> bool {
        match self {
            Self::AddPhoto { .. }
            | Self::RemovePhoto { .. }
            | Self::Typed { .. }
            | Self::Chose { .. }
            | Self::Ticked { .. }
            | Self::OwnWords { .. }
            | Self::Stepped { .. }
            | Self::Send { .. }
            | Self::SendWords { .. }
            | Self::Approve { .. }
            | Self::Decline { .. }
            | Self::AskBack { .. }
            | Self::Keep
            | Self::TakeBack
            | Self::Again { .. }
            | Self::CancelAgain { .. }
            | Self::WithoutNotes
            | Self::Dismiss { .. }
            | Self::Recall
            | Self::DeleteWords { .. }
            | Self::TryNow
            | Self::Open => true,
            Self::Spoken { .. }
            | Self::Listed(_)
            | Self::NotListed
            | Self::Around(_)
            | Self::Read(..)
            | Self::Ended(..)
            | Self::Progress(..)
            | Self::PhotosAre(..)
            | Self::PhotoStopped { .. }
            | Self::Notes(_)
            | Self::Names(_)
            | Self::NotesAre(..)
            | Self::Waiting(_)
            | Self::Back
            | Self::Front
            | Self::Close
            | Self::Tick => false,
        }
    }
}

/// The unsent notes of the person on the document that a question is about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotesNow {
    /// What goes along with an answer, what has to go before it, and what can't go.
    pub with: WithAnAnswer,
    /// So many answers of the Fonso are new to the person.
    pub new_answers: usize,
    /// Why the computer has refused them the last time. It's gone once the person has changed what was wrong.
    pub refused: Option<Problem>,
}

/// What the person has written on the documents of a question and no computer has taken yet.
///
/// A new version of a document is another artifact, so whatever was written on an older one is found only by that one's id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotesWaiting {
    /// So much waits on each artifact, by its id. An artifact with nothing may be missing.
    pub on: BTreeMap<String, Count>,
    /// The artifact that the question's review is on. A question can name it only through the review.
    pub reviewed: Option<String>,
    /// It isn't known yet what the review is on.
    pub looks_for_the_reviewed: bool,
}

/// Whether the notes can go with the answer.
#[derive(Clone, PartialEq, Eq)]
pub enum NotesAre {
    /// Everything that has to go before it was taken. This goes with it, as JSON. `None` if nothing is left for that.
    Ready(Option<String>),
    /// They can't, and all of them are drafts again.
    Staying(Option<Problem>),
}

/// Without the words.
impl fmt::Debug for NotesAre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ready(None) => f.write_str("Ready"),
            Self::Ready(Some(notes)) => write!(f, "Ready({} bytes)", notes.len()),
            Self::Staying(why) => write!(f, "Staying({why:?})"),
        }
    }
}

/// A field in which a person types.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Field {
    /// The answer to a plain question.
    Words,
    /// The answer to a question of a form, by its id.
    Question(String),
    /// The own words beside the options of a form's question, by its id.
    Own(String),
    /// What the person says about a no to a proposal.
    Reply,
    /// The question back.
    Back,
    /// The note of a question that is kept for later.
    Note,
    /// The note of an action on a closed question.
    AgainNote,
}

/// The answer to a reading of `ask.get`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadEnd {
    /// The computer has answered, and this is the body as it came. It may say that there's no such question.
    Answered(Vec<u8>),
    /// There was no answer, or the computer refused.
    Failed,
}

/// How far a tap is that has no end yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// The Fonso is moving to another computer. The tap waits for that and goes on by itself.
    pub is_moving: bool,
    /// Its photos are on their way to the computer, and nothing else goes before they are there.
    pub brings_photos: bool,
    /// Surely nothing of it has gone out, so it can be taken back.
    pub can_be_taken_back: bool,
}

/// How a tap has ended.
///
/// Whoever sends has asked again and repeated by itself, as far as that is right. This crate never sends anything a
/// second time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TapEnd {
    /// The computer has done it.
    Recorded(Recorded),
    /// The service says why the closed question cannot be opened again.
    AgainBlocked(crate::AgainBlocked),
    /// The computer has said no.
    Refused {
        /// Its code.
        code: String,
        /// The question as it is, if the refusal has it.
        record: Option<Json>,
        /// Which answers of a form it can't take.
        errors: Vec<AnswerError>,
    },
    /// It surely wasn't sent.
    NotSent(NotSent),
    /// Nobody knows whether it was done.
    Unknown {
        /// What was read last. It was read before this end, so it can say that it was done, but not that it wasn't.
        record: Option<Json>,
    },
}

/// What a computer hands back when it has done something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recorded {
    /// The whole question.
    Question(Json),
    /// The talk about the question, after a question back.
    Thread(Json),
    /// The mark of a question that is kept for later, or `None` when it isn't any more.
    Kept(Option<Json>),
    /// The service acknowledged a reopening but did not send the full question.
    Again,
}

/// Why the computer can't take one answer of a form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerError {
    /// The question's id.
    pub question: String,
    /// The computer's word for the reason.
    pub reason: String,
}

/// Why something surely wasn't sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotSent {
    /// The computer couldn't be reached.
    Unreachable,
    /// The computer said that it no longer knows this phone.
    NotPaired,
    /// The computer is being updated.
    Updating,
    /// The computer is being brought back from a backup and takes nothing until that's done.
    Restoring,
    /// This phone couldn't write down that it sends, so it didn't.
    NotStored,
    /// The Fonso is moving to another computer, and that has taken too long.
    Moving,
    /// The Fonso runs on a computer now that this phone isn't paired with.
    MovedAway,
    /// Its photos couldn't be brought to the computer.
    WithoutPhotos,
    /// The person has taken it back.
    TakenBack,
}

/// What a person has chosen and typed and not sent, in a form of its own. It has none of the question's words.
///
/// It's wiped from memory when it's dropped, and has to be sealed before it's written.
#[derive(Clone, PartialEq, Eq)]
pub struct HalfWritten(Zeroizing<Vec<u8>>);

impl HalfWritten {
    /// What was written before. What can't be read counts as nothing.
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self(Zeroizing::new(bytes.into()))
    }

    /// What is to be written.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Without the content.
impl fmt::Debug for HalfWritten {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HalfWritten({} bytes)", self.0.len())
    }
}

/// Something to be done, in the order given.
///
/// [`Keep`](Self::Keep) and [`Forget`](Self::Forget) always come first, and have to be finished before the next action
/// begins: if the app ends while an answer is on its way, the words are only there.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Keep what is half written, sealed, in the place of what was kept before.
    Keep {
        /// The computer that asks now. If the person unpairs it, the words go with it.
        computer: ComputerKey,
        /// What to keep.
        content: HalfWritten,
        /// All photos that belong to it, for the storage's own list. **It has to be written together with the content.** The bytes
        /// of a photo that was there before and isn't here any more aren't needed by it.
        photos: KeptPhotos,
        /// All recordings whose words stand in it. They're needed before the content can be opened.
        recordings: Vec<RecordingId>,
        /// The time of day at which it was written.
        at: Millis,
    },
    /// Delete what was kept, and with it every photo.
    Forget,
    /// Read the question with `ask.get`. An older reading that is still open isn't needed any more.
    Read {
        /// The number of the reading.
        reading: ReadingId,
        /// The computer to ask.
        computer: ComputerKey,
    },
    /// Send the notes on this review with the answer that comes. First everything has to be taken that can't go with it. The
    /// answer waits for [`Event::NotesAre`], for half a minute at most.
    TakeNotes {
        /// The number of the tap.
        tap: TapId,
        /// The review.
        review: ReviewId,
    },
    /// What has become of the answer for which [`TakeNotes`](Self::TakeNotes) has asked. `Unknown` can be followed by one
    /// more. It also comes when the answer was never sent.
    NotesEnded {
        /// The number of the tap.
        tap: TapId,
        /// Whether they were recorded with it.
        end: VerdictEnd,
    },
    /// Send this.
    Send {
        /// The number of the tap.
        tap: TapId,
        /// The computer that gets it.
        computer: ComputerKey,
        /// What to send.
        command: Command,
    },
    /// The person doesn't want this any more. If nothing of it has gone out yet, it ends with [`NotSent::TakenBack`].
    /// Otherwise its end comes as it would have come.
    Recall(TapId),
}

/// Something that a computer has to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Record the answer.
    Answer {
        /// The question.
        question: QuestionId,
        /// The revision that the person saw. The computer refuses the answer if there's a newer one.
        revision: u64,
        /// The answer.
        answer: Answer,
        /// The moment of the tap, as the time of day.
        at: Millis,
        /// The photos that go along, in this order. The answer never goes without them.
        photos: Vec<Photo>,
        /// The notes that go along, as JSON (`reviewRound`).
        notes: Option<String>,
    },
    /// Add a question of the person to the talk.
    AskBack {
        /// The question that it's about.
        question: QuestionId,
        /// The words.
        text: String,
        /// The moment of the tap, as the time of day. Together with the words it's how the entry is recognized later.
        at: Millis,
        /// The photos that go along, in this order. The question back never goes without them.
        photos: Vec<Photo>,
    },
    /// Put the question off.
    Keep {
        /// The question.
        question: QuestionId,
        /// A note, if the person wrote one.
        note: Option<String>,
    },
    /// Don't put it off any more.
    TakeBack {
        /// The question.
        question: QuestionId,
    },
    /// Bring back a closed question at the version the person saw.
    Again {
        /// The question.
        question: QuestionId,
        /// The version shown on the page.
        revision: u64,
        /// Whether to park it in the same step.
        action: crate::AgainAction,
        /// Why, if the person left a note.
        note: Option<String>,
    },
    /// Close the question without an answer.
    Dismiss {
        /// The question.
        question: QuestionId,
        /// The revision that the person saw.
        revision: u64,
        /// The moment of the tap, as the time of day.
        at: Millis,
    },
}
