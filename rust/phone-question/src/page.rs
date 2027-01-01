//! What the page shows. Everything that has a meaning is a value of its own; the screen has the words for it.

use std::sync::Arc;

use phone_hiring::ProposalPage;
use phone_merge::{FonsoId, Millis, QuestionId};
use phone_notes::{Count, Problem as NotesProblem, ReviewId};
use phone_views::{Asker, ComputerName};
use phone_words::Written;

use crate::{AgainBlocked, ClosedActions, Previous};

/// The whole page.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// It goes up each time the page has changed. A tap that sends something names it, because it's an answer to what the
    /// person saw.
    pub number: u64,
    /// The question's id.
    pub question: QuestionId,
    /// Who asks. `None` until the question has been read.
    pub who: Option<Who>,
    /// It went to this Fonso and not to the person. **Then there's only something to read:** [`Can`] offers nothing, all fields are
    /// locked or not there, and the options just stand there. So does a [`proposal`](Self::proposal), whatever could be done with it
    /// otherwise. When the Fonso passes it on to the person, it becomes an ordinary
    /// question on the page that is open.
    pub recipient: Option<Recipient>,
    /// The computer it's on, only when several are paired.
    pub computer: Option<Arc<ComputerName>>,
    /// The question's words, marks and attachments. `None` until it has been read.
    pub about: Option<Arc<About>>,
    /// It's put off, but still open.
    pub kept: Option<Kept>,
    /// What can be done with the last outcome, if the computer says.
    pub closed_actions: Option<ClosedActions>,
    /// What happened before this reopening, only on the open question.
    pub previous: Option<Previous>,
    /// What happens if nobody answers. Only while it's open.
    pub silence: Option<Silence>,
    /// The document that it's about, if it asks for a verdict on one. Only while it's open.
    pub document: Option<ReviewedDocument>,
    /// An unread reply to a review that doesn't match any of this question's attachments.
    pub review_news: Option<QuestionReviewNews>,
    /// The person's notes that no computer has taken yet, on every document of the question, also when the question has ended.
    pub waiting: WaitingNotes,
    /// What it proposes, if it's about hiring or retiring a Fonso, also when that has ended. Then it stands in the place of the
    /// question's own words.
    pub proposal: Option<Arc<ProposalPage>>,
    /// How to answer. Only while it's open, also while an answer is on its way.
    pub answering: Option<Answering>,
    /// The photos beside the answer. `None` when this question takes none and none is there. If the question is
    /// [gone](State::Gone), those that stand there still can be taken out, because it can turn up again.
    pub answer_photos: Option<Photos>,
    /// The talk about the question, the oldest first.
    pub thread: Vec<Entry>,
    /// The field for a question back. `None` if the question isn't open, or if its computer doesn't offer it.
    pub back: Option<TextField>,
    /// The photos beside the question back. It's there whenever [`back`](Self::back) is, and as long as the question is
    /// [gone](State::Gone) if there are some.
    pub back_photos: Option<Photos>,
    /// The field for the note with which the question is put off, up to 200 characters. `None` if it's put off already,
    /// too.
    pub note: Option<TextField>,
    /// What can be done now.
    pub can: Can,
    /// How it stands with the question.
    pub state: State,
    /// What the person has sent and what has no end yet. `None` also while nobody knows how it has ended.
    pub sending: Option<Sending>,
    /// The Fonso is moving to another computer. Until it's there, nothing can be sent.
    pub moving: bool,
    /// The first of two taps was made, and the same tap once more sends it. A second tap counts half a second after the
    /// first one, and only on a page that has shown this.
    pub armed: Option<Armed>,
    /// What has just happened.
    pub notice: Option<Notice>,
    /// Words that the person has typed and not sent, and for which the page has no field any more. They stay until the
    /// person deletes them.
    pub own_words: Vec<OwnWords>,
}

/// Who asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Who {
    /// The Fonso that the question counts for. `None` if no computer lists one.
    pub fonso: Option<Asker>,
    /// A worker asks, and not the Fonso itself.
    pub is_worker: bool,
}

/// The Fonso that a question went to in the person's place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipient {
    /// The Fonso, with its picture. `None` if no computer of this phone lists it.
    pub fonso: Option<Asker>,
    /// What to call it: by the name on this phone, or else by the one in the record. `None` for "another Fonso".
    pub name: Option<Arc<str>>,
}

/// Whom the record names as asking, for the caller to find the Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskedBy {
    /// The Fonso, or for a worker the one that it works for.
    pub fonso: Option<FonsoId>,
    /// The session that asked.
    pub session: Option<String>,
    /// A worker asks.
    pub is_worker: bool,
}

/// What a version of the question says. The four texts are Markdown, and here they are as they're drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct About {
    /// The question, or the title of a form. `None` if it can't be read.
    pub question: Option<Arc<Written>>,
    /// What one has to know for it.
    pub context: Option<Arc<Written>>,
    /// Why it matters.
    pub why: Option<Arc<Written>>,
    /// What it touches.
    pub scope: Option<Arc<Written>>,
    /// Whoever asks stands still until it's answered.
    pub stops: bool,
    /// A wrong answer does material damage.
    pub damage: bool,
    /// What follows from the answer is hard to undo.
    pub hard_to_undo: bool,
    /// How urgent it is, in the service's word. `None` if it's an ordinary one.
    pub urgency: Option<Arc<str>>,
    /// When it was asked.
    pub asked_at: Option<Millis>,
    /// What the Fonso does by itself if nobody answers and it may go ahead.
    pub default_decision: Option<Arc<str>>,
    /// The files, artifacts and links.
    pub attachments: Vec<Attachment>,
}

/// A text on the question's page whose blocks can be opened as documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionText {
    /// The question's own words.
    Question,
    /// What one has to know for it.
    Context,
    /// Why it matters, also shown as the reason for a proposal.
    Why,
    /// What it touches.
    Scope,
    /// An entry written by the Fonso, by its zero-based index in the shown talk.
    Thread(u32),
}

/// The document that a question wants a verdict on, and the person's notes on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedDocument {
    /// The review, which leads to the document.
    pub review: ReviewId,
    /// So much isn't sent, for the document's own row: "2 notes not sent".
    pub unsent: Count,
    /// So many notes have no words, or can't be sent for another reason: "1 note can't be sent".
    pub cannot: usize,
    /// So many answers of the Fonso are new: "1 new answer".
    pub new_answers: usize,
    /// What becomes of the notes with the next answer. It stands above the button, before anything is sent.
    pub along: Along,
}

/// The person's notes on the documents of a question that no computer has taken yet. What is on its way counts, and what has no
/// words doesn't.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaitingNotes {
    /// The documents that have any, on the version that hangs on the question now or on an earlier one. Each stands here once, in the
    /// order in which the page shows them.
    pub documents: Vec<DocumentNotes>,
    /// So much is on documents that don't hang on the question any more: "2 notes are on an earlier version of a document."
    pub on_removed: Count,
}

/// The person's notes on one document of a question, for the row of that document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentNotes {
    /// Which document: the artifact in the [`Attachment::opens`] of its row.
    pub artifact: String,
    /// So much is on the version that hangs on the question now: "1 note not sent".
    pub here: Count,
    /// What is on the versions before it, if anything is.
    pub earlier: Option<EarlierNotes>,
}

/// The person's notes on versions of a document that the Fonso has replaced. They never go with the answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EarlierNotes {
    /// So much is on all of them together: "2 notes are on an earlier version".
    pub count: Count,
    /// The artifact that a tap opens: the newest of them that has any.
    pub opens: String,
}

/// What becomes of the notes on a document when its question is answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Along {
    /// There are none, or nobody knows yet.
    Nothing,
    /// They go along, or are just going: "2 notes go with your answer", "Send answer with 2 notes".
    Go(Count),
    /// They couldn't be sent, and so the answer wasn't sent either. The next tap on "Send" tries both again, and beside it
    /// [`Event::WithoutNotes`](crate::Event::WithoutNotes) is offered.
    NotSent {
        /// So much would go.
        count: Count,
        /// Why the computer doesn't take them, if it has said so.
        problem: Option<NotesProblem>,
    },
    /// The person has chosen to answer without them: "Your answer goes without these notes."
    Stay(Count),
    /// Everything was sent before the answer, and the answer wasn't: "Your notes are sent. Your answer isn't yet."
    Sent,
}

/// Something that hangs on the question or on an entry of the talk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    /// Its title.
    pub title: Option<Arc<str>>,
    /// What it is.
    pub kind: AttachmentKind,
    /// The type of its content, as in `image/png`.
    pub mime: Option<Arc<str>>,
    /// Its size.
    pub bytes: Option<u64>,
    /// The width and height of a picture in pixels, turned as it's shown. With them the page can keep a place for the picture
    /// before it has come. `None` if the computer doesn't know them, and for everything that isn't a picture.
    pub pixels: Option<(u32, u32)>,
    /// How to open it. `None` if the record doesn't say it, or if it's no address on the web.
    pub opens: Option<Opens>,
    /// What is new on this document. Only attachments of the question itself have this line.
    pub review_news: Option<AttachmentNews>,
}

/// A review update on an attachment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentNews {
    /// The line below the attachment.
    pub sentence: sentences::Sentence,
    /// The exact artifact that a tap on the line opens, which may be an earlier version.
    pub opens: String,
}

/// A review update that belongs to the whole question, not an attachment row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionReviewNews {
    /// The line on the question.
    pub sentence: sentences::Sentence,
    /// The review that a tap opens, if the question says enough to offer navigation.
    pub review: Option<ReviewId>,
}

/// What an attachment is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttachmentKind {
    /// A file.
    File,
    /// Something that the Fonso has made.
    Artifact,
    /// An address on the web.
    Link,
    /// A word that this version doesn't know.
    Other(Arc<str>),
}

/// What is needed to open an attachment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opens {
    /// Read the artifact with this id.
    Artifact(String),
    /// Read the attachment with this place in the question.
    Inline(u64),
    /// Open this address. It begins with `http://` or `https://`.
    Web(String),
}

/// The person has put the question off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// When.
    pub at: Option<Millis>,
    /// The note that they wrote for it.
    pub note: Option<Arc<str>>,
}

/// What happens if nobody answers.
///
/// The words for what the Fonso would do then are in [`About::default_decision`]. A form has none: it goes ahead with the
/// recommended answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Silence {
    /// Nothing. It waits.
    Waits,
    /// It never goes ahead by itself, because it could do material damage.
    NeverAhead,
    /// It goes ahead at this moment, in Unix milliseconds.
    AheadAt(Millis),
    /// That moment is over, and it can go ahead any time.
    AheadAnyTime,
}

/// How the question is answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Answering {
    /// With one of the options or in one's own words. Without options there are only the words.
    Plain {
        /// The options.
        options: Vec<OptionRow>,
        /// The field for the own words. They count when no option is chosen.
        words: TextField,
    },
    /// With a form.
    Form {
        /// The questions.
        questions: Vec<FormRow>,
        /// The rounds that were answered before.
        earlier: Vec<Round>,
    },
    /// With a yes or a no to [`Page::proposal`]. Whether a yes can be given stands there.
    Proposal {
        /// "Tell Juniper why (optional)".
        reply: TextField,
        /// The longest reply the computer takes, in Unicode scalars after trimming.
        reply_limit: usize,
        /// It has more characters than go along.
        reply_is_too_long: bool,
    },
    /// Not on this page.
    Cannot(CannotAnswer),
}

/// Why a question can't be answered on this page. It can still be read and dismissed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CannotAnswer {
    /// This version can't read how it's answered.
    Unreadable,
    /// It's about hiring or retiring a Fonso, and this version can't read the proposal.
    Hiring,
    /// It has a purpose that this version doesn't know.
    OtherPurpose(Arc<str>),
}

/// One option of a plain question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionRow {
    /// Its name, which is the answer, too.
    pub label: Arc<str>,
    /// What it means.
    pub description: Option<Arc<str>>,
    /// What it costs.
    pub tradeoff: Option<Arc<str>>,
    /// The Fonso recommends it.
    pub is_recommended: bool,
    /// The person has chosen it.
    pub is_chosen: bool,
    /// What a second tap on this option would leave behind or send with it.
    pub leaves: Option<Leaves>,
}

/// What happens to the person's text and document notes when an option is confirmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leaves {
    /// Their text stays on the phone and isn't sent with the option.
    pub text: bool,
    /// Notes, answers to notes and marks that go with the answer.
    pub notes: Count,
}

/// One question of a form.
#[derive(Clone, Debug, PartialEq)]
pub struct FormRow {
    /// Its id, for the events.
    pub id: String,
    /// The question.
    pub title: Arc<str>,
    /// What stands below it.
    pub subtitle: Option<Arc<str>>,
    /// Its fields.
    pub field: FormField,
    /// Why its answer can't go as it is.
    pub problem: Option<Problem>,
}

/// The fields of a form's question.
#[derive(Clone, Debug, PartialEq)]
pub enum FormField {
    /// Options, and beside them the person's own words.
    Options {
        /// The options.
        options: Vec<FormOption>,
        /// More than one can be ticked.
        several: bool,
        /// The person wants to answer in their own words.
        own_is_on: bool,
        /// The field for them, up to 200 characters.
        own: TextField,
    },
    /// A text.
    Text {
        /// The field.
        field: TextField,
        /// The longest text it takes. Above 200 it's meant for several lines.
        limit: usize,
    },
    /// A number.
    Number {
        /// The field.
        field: TextField,
        /// What the number counts.
        unit: Option<Arc<str>>,
        /// There is a next step up.
        can_go_up: bool,
        /// There is a next step down.
        can_go_down: bool,
    },
    /// A kind that this version doesn't know. The computer takes the recommended answer, which is this.
    Recommended(Arc<str>),
}

/// One option of a form's question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormOption {
    /// Its id, for the events.
    pub id: String,
    /// Its name.
    pub label: Arc<str>,
    /// What it means.
    pub detail: Option<Arc<str>>,
    /// It's chosen now, by the person or because the Fonso recommends it.
    pub is_chosen: bool,
}

/// A field in which a person types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextField {
    /// **The screen writes the text into its field only when this number has gone up.** Otherwise the text is what the
    /// screen itself has reported, perhaps a moment late, and writing it back would take letters from under a finger.
    pub number: u32,
    /// The text.
    pub text: Arc<str>,
    /// It's on its way, so nobody can type here for the moment.
    pub locked: bool,
}

/// The photos beside a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Photos {
    /// They go in this order.
    pub photos: Vec<PhotoRow>,
    /// So many more can be added, or why none can.
    pub can_add: Result<usize, NoPhoto>,
    /// Each of them can be taken out. While they are on their way with an answer, they stand still.
    pub can_remove: bool,
}

/// One photo beside a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhotoRow {
    /// Its id, for the command that takes it out.
    pub id: String,
    /// Its name.
    pub name: Arc<str>,
    /// Its name in the app's folder for files. The small picture is made from there.
    pub stored_as: Arc<str>,
    /// Why it couldn't go the last time. It's tried again with the next tap, and the person can take it out.
    pub problem: Option<PhotoProblem>,
}

/// Why no photo can be added, or not this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPhoto {
    /// The question isn't open, or it can't be answered or asked back about on this page.
    NotOpen,
    /// The answer to this kind of question can't have photos.
    NotForThisQuestion,
    /// Four are the most, and they are there.
    Enough,
    /// The answer or the question back is on its way with the photos that are there.
    OnItsWay,
    /// It's no photo of a kind that can go: PNG, JPEG, WebP or GIF.
    NotAPhoto,
    /// It has too many bytes.
    TooLarge {
        /// The most bytes that a photo can have.
        limit: u64,
    },
}

/// Why a photo couldn't be brought to the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhotoProblem {
    /// It isn't on the phone any more.
    NotOnThePhone,
    /// It arrived with other bytes each time.
    Damaged,
    /// The computer takes only smaller ones.
    TooLarge,
    /// The computer doesn't take a photo of this kind.
    NotTaken,
    /// The computer has said no, with this code.
    Refused(String),
}

/// How far the photos of a tap are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HowFar {
    /// The one that is on its way, counted from one.
    pub number: usize,
    /// So many are there altogether.
    pub of: usize,
    /// How much of all their bytes the computer has, from 0 to 100.
    pub percent: u8,
}

/// Why an answer can't go as it is.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// One option has to be chosen.
    ChooseOne,
    /// The text is too long.
    TooLong {
        /// The most characters it may have.
        limit: usize,
    },
    /// It's no number.
    NotANumber,
    /// The number is too small or too large.
    OutOfRange {
        /// The smallest one.
        min: Option<f64>,
        /// The largest one.
        max: Option<f64>,
    },
    /// The number isn't on a step.
    OffStep {
        /// The distance of the steps.
        step: f64,
        /// Where they begin.
        from: f64,
    },
    /// It has to be a whole number.
    NotWhole,
    /// The own words are wanted, but there are none.
    OwnEmpty,
    /// The own words are too long.
    OwnTooLong {
        /// The most characters they may have.
        limit: usize,
    },
    /// The computer says: more than one answer in one's own words.
    OwnRepeated,
    /// The computer can't take answers in one's own words yet.
    OwnNotTaken,
    /// The computer says that this option isn't there any more.
    NotAnOption,
    /// The computer has refused it for a reason that this version doesn't know.
    Refused(String),
}

/// One entry of the talk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Who has written it.
    pub who: Speaker,
    /// The words.
    pub says: Says,
    /// When.
    pub at: Option<Millis>,
    /// Pictures and files.
    pub attachments: Arc<[Attachment]>,
    /// How far it has got. Only for the person's own.
    pub way: Option<Way>,
}

/// The words of an entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// Somebody has typed them, and they are shown as they are.
    Typed(Arc<str>),
    /// A Fonso has written them, in Markdown.
    Written(Arc<Written>),
}

impl Says {
    /// The words as a person would copy them.
    pub fn plain(&self) -> String {
        match self {
            Self::Typed(text) => text.to_string(),
            Self::Written(written) => written.plain(),
        }
    }
}

/// Who has written an entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// The person, here or on another device.
    Person,
    /// The Fonso.
    Fonso,
    /// Somebody else, in the service's word.
    Other(Arc<str>),
}

/// How far a question back has got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// It's on its way to the computer.
    OnItsWay,
    /// The computer has it.
    Sent,
    /// The Fonso got it at this moment.
    Reached(Millis),
}

/// What can be done now, or why not yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Can {
    /// Send the answer. For a proposal, a yes and a no.
    pub send: Result<(), NotYet>,
    /// Send what stands in the field of a plain question, whether an option is chosen or not. A form and a proposal have no such
    /// field, and for them it's [`NotYet::NotOffered`].
    pub send_words: Result<(), NotYet>,
    /// Ask back. With [`NotYet::NotOffered`] the page has no field for it.
    pub ask_back: Result<(), NotYet>,
    /// Put the question off, or take that back when [`Page::kept`] is there.
    pub keep: Result<(), NotYet>,
    /// Dismiss the question.
    pub dismiss: Result<(), NotYet>,
}

/// Something that is on its way to the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sending {
    /// What it is.
    pub what: What,
    /// The Fonso is moving to another computer. As soon as it's there, this goes on by itself, and nobody has to tap again.
    /// Most moves are over before this is said.
    pub waits_for_a_move: bool,
    /// Its photos are on their way to the computer, and so far. What the tap is for goes behind them.
    pub brings_photos: Option<HowFar>,
    /// The person can still take it back.
    pub can_be_taken_back: bool,
}

/// Why something can't be done now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotYet {
    /// The question isn't open.
    NotOpen,
    /// It went to another Fonso, see [`Page::recipient`].
    ForAnotherFonso,
    /// This page can't answer it; [`Answering::Cannot`] says why.
    CannotAnswer,
    /// The computer doesn't offer it.
    NotOffered,
    /// Something else is on its way.
    Busy,
    /// The Fonso is moving.
    Moving,
    /// The question is gone from the list, and its computer is being asked what has become of it.
    Checking,
    /// Its computer doesn't answer.
    Unreachable,
    /// Its computer said that it no longer knows this phone.
    NotPaired,
    /// There is nothing to send.
    Nothing,
    /// Something in it has to be changed first. For a form, each question says what.
    HasProblems,
    /// There are photos, and an answer to this question can't have any. It never goes without them in silence, so the person has
    /// to take them out.
    PhotosNotTaken,
    /// There are more photos than can go at once, and the person has to take some out.
    TooManyPhotos,
}

/// How it stands with the question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It's being looked for.
    Looking,
    /// It couldn't be read, because a computer doesn't answer. The page opens by itself when it does.
    Away {
        /// The computer, if it's certain which one.
        computer: Option<Arc<ComputerName>>,
    },
    /// Every computer has said that it doesn't have it.
    Gone {
        /// The computer that had it or should have had it.
        computer: Option<Arc<ComputerName>>,
    },
    /// It waits for the person, or for the Fonso in [`Page::recipient`].
    Open,
    /// The answer is on its way.
    Sending,
    /// Nobody knows whether the answer has arrived.
    Unsure,
    /// It's over. It can open again, with a new round or when the Fonso asks anew.
    Settled(Settled),
}

/// How a question has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Settled {
    /// With an answer.
    Answered {
        /// By whom. `None` if it was answered before this page was opened.
        by: Option<AnsweredBy>,
        /// The answer.
        answer: Option<RecordedWhole>,
        /// The Fonso has it.
        is_delivered: bool,
    },
    /// The Fonso went ahead without one.
    WentAhead {
        /// For a form, the recommended answers that were taken. Otherwise it's [`About::default_decision`].
        answer: Option<RecordedWhole>,
    },
    /// The person has dismissed it.
    Dismissed {
        /// The note with it.
        note: Option<Arc<str>>,
    },
    /// It's not needed any more.
    Canceled(Canceled),
}

/// Who has answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnsweredBy {
    /// The person, on this page.
    Here,
    /// Somebody else, or the person on another device.
    Elsewhere,
    /// The Fonso that it went to, see [`Page::recipient`].
    AnotherFonso,
}

/// Why a question isn't needed any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Canceled {
    /// The work it was for has ended.
    WorkEnded,
    /// The computer doesn't say why.
    Unsaid,
    /// A word that this version doesn't know.
    Other(Arc<str>),
}

/// An answer as the computer has recorded it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordedWhole {
    /// To a plain question.
    Words(Arc<str>),
    /// To a form.
    Rounds(Arc<[Round]>),
}

/// One round of a form with its answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Round {
    /// Its number.
    pub round: i64,
    /// Its questions in their order.
    pub items: Vec<RecordedItem>,
}

/// One question of a form with its answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedItem {
    /// The question.
    pub title: Arc<str>,
    /// The answer, if there is one.
    pub answer: Option<RecordedAnswer>,
    /// Who chose it.
    pub by: Option<ChosenBy>,
}

/// The answer to one question of a form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordedAnswer {
    /// Options by their names, and words of one's own. Both can be missing: then nothing was ticked.
    Options {
        /// The names of the options.
        labels: Vec<Arc<str>>,
        /// The own words.
        own: Option<Arc<str>>,
    },
    /// A text. It can be empty.
    Text(Arc<str>),
    /// A number.
    Number {
        /// The number as the person writes it.
        number: Arc<str>,
        /// What it counts.
        unit: Option<Arc<str>>,
    },
    /// The answer to a kind of question that this version doesn't know, as JSON.
    Other(String),
}

/// Who chose an answer of a form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChosenBy {
    /// The person.
    Person,
    /// Nobody, so the recommended one was taken.
    Recommended,
    /// A word that this version doesn't know.
    Other(String),
}

/// What the next tap would send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Armed {
    /// The answer.
    Answer,
    /// The dismissal.
    Dismiss,
}

/// What has just happened. There is one at a time, the newest, and it's gone when the page closes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The answer was recorded.
    AnswerSent,
    /// Another answer was recorded before this one. The page shows it.
    AlreadyAnswered,
    /// There is a new version of the question, and the person has to look at it again.
    Updated,
    /// The computer couldn't take the answers because the form is another one now.
    FormChanged,
    /// Nobody knows yet whether it was done.
    Settling(What),
    /// It wasn't done.
    NotDone(What, Why),
}

/// What a tap was for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// To answer.
    Answer,
    /// To ask back.
    AskBack,
    /// To put the question off.
    Keep,
    /// Not to put it off any more.
    TakeBack,
    /// To reopen a closed question.
    OpenAgain,
    /// To reopen a closed question and park it in the same step.
    ParkAgain,
    /// To dismiss it.
    Dismiss,
}

/// Why something wasn't done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The question cannot be opened again.
    AgainBlocked(AgainBlocked),
    /// The computer couldn't be reached.
    Unreachable,
    /// The computer said that it no longer knows this phone.
    NotPaired,
    /// The computer is being updated.
    Updating,
    /// The computer is being brought back from a backup and takes nothing until that's done, which can be hours.
    Restoring,
    /// This phone couldn't write it down.
    NotStored,
    /// The Fonso is moving to another computer, and that has taken too long.
    Moving,
    /// The Fonso runs on a computer now that this phone isn't paired with.
    MovedAway,
    /// Its photos couldn't be brought to the computer. If it's because of one of them, that one says why, see
    /// [`PhotoRow::problem`].
    WithoutPhotos,
    /// The computer takes only photos with it, and one of these isn't one.
    OnlyPhotos,
    /// The computer takes no photos with an answer to this kind of question.
    TakesNoPhotos,
    /// Nobody could say what became of it, and the question doesn't show it. It could still arrive.
    Unknown,
    /// Some answers of the form need a change.
    NeedsChanges,
    /// The question had ended before.
    Ended,
    /// The notes on the document couldn't be sent, so the answer wasn't sent either. The page has the reason in
    /// [`Along::NotSent`].
    Notes,
    /// There are notes that the page hadn't named before the tap. It names them now, and the person decides again.
    NewNotes,
    /// The computer has said no, with this code.
    Refused(String),
}

/// Words of the person that were never sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnWords {
    /// What they were for.
    pub what: OwnWordsFor,
    /// The words.
    pub text: Arc<str>,
}

/// What the words were for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnWordsFor {
    /// The answer to a plain question.
    Answer,
    /// What they say about a no to a proposal.
    Reply,
    /// The answer to a question of a form.
    Question {
        /// The question, if it's still known.
        title: Option<Arc<str>>,
    },
    /// A question back.
    Back,
    /// A note for later.
    Note,
}

impl Page {
    /// Whether the question back has the same words and the same photos in the same order.
    pub(crate) fn asks_back_the_same(&self, other: &Self) -> bool {
        let words = |page: &Self| page.back.as_ref().map(|field| field.text.clone());
        let photos = |page: &Self| -> Vec<String> {
            let photos = page.back_photos.iter().flat_map(|photos| &photos.photos);
            photos.map(|photo| photo.id.clone()).collect()
        };
        words(self) == words(other) && photos(self) == photos(other)
    }

    /// Takes over the texts that the screen has reported itself, so that a comparison finds only what the screen doesn't
    /// know yet.
    pub(crate) fn has_typed(&mut self, now: &Self) {
        let follow = |old: &mut TextField, new: &TextField| {
            if old.number == new.number {
                old.text = new.text.clone();
            }
        };
        let both = [(&mut self.back, &now.back), (&mut self.note, &now.note)];
        for (old, new) in both {
            if let (Some(old), Some(new)) = (old, new) {
                follow(old, new);
            }
        }
        match (&mut self.answering, &now.answering) {
            (
                Some(Answering::Plain { words: old, .. }),
                Some(Answering::Plain { words: new, .. }),
            )
            | (
                Some(Answering::Proposal { reply: old, .. }),
                Some(Answering::Proposal { reply: new, .. }),
            ) => follow(old, new),
            (
                Some(Answering::Form { questions: old, .. }),
                Some(Answering::Form { questions: new, .. }),
            ) => {
                for (old, new) in old
                    .iter_mut()
                    .zip(new)
                    .filter(|(old, new)| old.id == new.id)
                {
                    if let (Some(old), Some(new)) = (old.field.text_mut(), new.field.text()) {
                        follow(old, new);
                    }
                }
            }
            _ => {}
        }
    }
}

impl FormField {
    fn text(&self) -> Option<&TextField> {
        match self {
            Self::Options { own: field, .. }
            | Self::Text { field, .. }
            | Self::Number { field, .. } => Some(field),
            Self::Recommended(_) => None,
        }
    }

    fn text_mut(&mut self) -> Option<&mut TextField> {
        match self {
            Self::Options { own: field, .. }
            | Self::Text { field, .. }
            | Self::Number { field, .. } => Some(field),
            Self::Recommended(_) => None,
        }
    }
}
