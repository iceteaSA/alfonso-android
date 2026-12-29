//! What the page shows. Everything that has a meaning is a value of its own; the screen has the words for it.

use std::collections::HashMap;
use std::sync::Arc;

use phone_merge::{Millis, QuestionId};

use crate::anchor::Place;
use crate::events::{DraftId, NoteKey, SetNumber};
use crate::review::{Author, Copy, Kind, State};
use crate::versions::Version;

/// The whole page of notes.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// All notes in their order: those with a passage in this version by the place of it, then those on the whole
    /// document, then those whose passage isn't in this version. A note's number on the screen is its place here, counted
    /// from one, so that a note that comes or goes changes no other row.
    pub order: Vec<NoteKey>,
    /// The notes. Each one of `order` is here, and no other.
    pub rows: HashMap<NoteKey, Arc<Row>>,
    /// The bar at the bottom.
    pub bar: Bar,
    /// Whether notes can be written.
    pub takes: Takes,
    /// Whether the notes that were written before are known.
    pub earlier: Earlier,
    /// Whether what was typed is on the storage.
    pub kept: Kept,
    /// The copy that the computer has kept of the last round's document. If the document itself isn't there any more, for
    /// example after its Fonso has moved, this is what is shown in its place.
    pub last_copy: Option<LastCopy>,
    /// The earlier versions of the document on which notes were sent, the newest first. When there are any, a strip stands
    /// above the document: "Now", and then these.
    pub versions: Vec<Version>,
}

impl Page {
    /// The notes in their order.
    pub fn notes(&self) -> impl Iterator<Item = &Arc<Row>> {
        self.order.iter().filter_map(|key| self.rows.get(key))
    }
}

/// The document as the last round has seen it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastCopy {
    /// The checksum of that version.
    pub version: Arc<str>,
    /// The copy.
    pub copy: Copy,
}

/// Whether the document takes notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// Yes.
    Notes,
    /// It isn't a text. What was written nevertheless stays in the list.
    NotText,
    /// What was kept of this document's drafts was written by a newer app or is damaged. It stays as it is, and nothing
    /// is written over it.
    Unreadable,
}

/// Whether the earlier notes on the document are known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Earlier {
    /// The computer is asked.
    Looking,
    /// It has answered.
    Known,
    /// It couldn't be asked, or its answer was of no use. It's tried again, and what was kept is shown.
    Failed,
    /// The review that the page was opened from isn't there any more.
    Gone,
}

/// Whether everything that was typed is on the storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// Yes.
    Yes,
    /// Not yet.
    Soon,
    /// The storage has failed. It's tried again, and the words are only in memory so long.
    Failed,
}

/// One note with everything that hangs on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Its name.
    pub key: NoteKey,
    /// Its kind.
    pub kind: Kind,
    /// Who has written it.
    pub author: Author,
    /// Where it stands.
    pub stands: Stands,
    /// Where its passage is in the version that is shown.
    pub place: Spot,
    /// The passage. `None` for a note on the whole document.
    pub quote: Option<Arc<str>>,
    /// Its words.
    pub text: Arc<str>,
    /// The new wording of a change.
    pub wording: Option<Arc<str>>,
    /// It has gone up when the app itself has put words into a field of this draft. **Only then the screen writes the texts into its
    /// fields.** Otherwise they are what the screen has reported, perhaps a moment late.
    pub edition: u32,
    /// When the computer has taken it.
    pub at: Option<Millis>,
    /// Its answers, the oldest first, and then those that aren't sent.
    pub answers: Vec<AnswerRow>,
    /// The mark that the computer has.
    pub mark: Mark,
    /// The mark that the person has set and that isn't sent, or that the computer hasn't shown yet.
    pub own_mark: Option<OwnMark>,
    /// Why the note itself was refused.
    pub problem: Option<Problem>,
    /// It has nothing to send yet: no words, for example.
    pub is_unfinished: bool,
    /// Something in it is new to the person: the note itself, an answer or a mark of the Fonso.
    pub is_new: bool,
    /// The note isn't in the document's present review any more. It's shown because the person has written something on it.
    pub is_gone: bool,
    /// It can be answered now.
    pub can_answer: bool,
    /// It can be marked now.
    pub can_mark: bool,
    /// The version that it was written on, for a passage that isn't in this one.
    pub before: Option<Before>,
}

/// Where something is on its way from the person to the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// On this phone, and it can be changed.
    Draft,
    /// In a set that goes to the computer. It can't be changed.
    OnItsWay,
    /// The computer has it.
    Sent,
}

/// Where a note's passage is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Here.
    At(Place),
    /// The note is on the whole document.
    Whole,
    /// The passage isn't in this version, or it can't be told which one of several places it is.
    NotInThisVersion,
    /// No version is there yet to look in.
    NoText,
}

/// The version in which a passage can still be seen: "Show where this was".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Before {
    /// Its [`Version::number`], to open its sheet.
    pub number: u64,
    /// Its checksum.
    pub version: Arc<str>,
    /// What the computer has kept of it. [`Notes::in_an_earlier_version`](crate::Notes::in_an_earlier_version) finds the
    /// passage in it.
    pub copy: Copy,
    /// The first and the last line of the passage there, as they were written down with the note.
    pub lines: Option<(u32, u32)>,
}

/// One answer to a note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerRow {
    /// Its draft, as long as it isn't sent.
    pub draft: Option<DraftId>,
    /// Who has written it.
    pub author: Author,
    /// Where it stands.
    pub stands: Stands,
    /// Its words.
    pub text: Arc<str>,
    /// The same as [`Row::edition`], for the draft of an answer.
    pub edition: u32,
    /// When the computer has taken it.
    pub at: Option<Millis>,
    /// Why it was refused.
    pub problem: Option<Problem>,
    /// It's new to the person.
    pub is_new: bool,
}

/// The mark that a note has on the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Which one.
    pub state: State,
    /// Why, for "won't fix".
    pub reason: Option<Arc<str>>,
    /// Who has set it, if anybody has.
    pub by: Option<Author>,
    /// When.
    pub at: Option<Millis>,
}

/// A mark of the person that the computer hasn't shown yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnMark {
    /// Which one.
    pub state: State,
    /// Where it stands.
    pub stands: Stands,
    /// Why it was refused.
    pub problem: Option<Problem>,
}

/// The bar: everything about sending, in one value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bar {
    /// All notes of the list, also those that aren't in this version. There is no other count of them.
    pub notes: usize,
    /// So many of those that were sent are open, also ones that aren't in this version. A mark that isn't sent yet changes nothing here.
    pub open: usize,
    /// So many answers of the Fonso are new to the person.
    pub new_answers: usize,
    /// So much is on its way.
    pub on_their_way: Count,
    /// So much goes with the next "Send".
    pub to_send: Count,
    /// So much can't go yet: a comment without words, or a new note while no version of
    /// the document is there.
    pub unfinished: Count,
    /// How the oldest set stands that is on its way.
    pub way: Option<Way>,
    /// What was refused last, until it's fixed or sent again.
    pub not_sent: Option<NotSent>,
    /// Everything that was sent has been taken, just now or since the page was opened.
    pub is_sent: bool,
}

/// How much of each kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    /// Notes.
    pub notes: usize,
    /// Answers.
    pub answers: usize,
    /// Marks.
    pub marks: usize,
}

impl Count {
    /// Nothing at all.
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}

/// What a question's answer takes along, for the page of that question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WithAnAnswer {
    /// So much goes with it. Whether the document itself is loaded doesn't matter for that.
    pub goes: Count,
    /// So much is on its way already, and has to be taken before the answer goes. What went with an earlier answer counts,
    /// too, until it's known what has become of it.
    pub before: Count,
    /// So many notes can't be sent: they have no words, or the document takes none.
    pub cannot: usize,
    /// It rises each time the person begins, changes or throws away something. The numbers of one machine say nothing about
    /// those of another one.
    pub edition: u64,
}

/// How a set stands that is on its way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// It's being sent.
    Sending,
    /// It goes as soon as the computer can be reached, and nobody has to do anything for it.
    Waits {
        /// Its number, for one of the two ways to end it.
        number: SetNumber,
        /// What the person can do instead.
        end: WayOut,
        /// So much is in this set, and [`end`](Self::Waits::end) is about all of it and about nothing else.
        holds: Count,
        /// It isn't the computer that it waits for: "Juniper is moving to another computer."
        is_moving: bool,
    },
    /// It waits because the check for earlier notes has failed. [`Event::TryNow`](crate::Event::TryNow) repeats the check.
    NotChecked {
        /// Its number, for [`Event::TakeBack`](crate::Event::TakeBack).
        number: SetNumber,
    },
    /// The notes went with a question's answer, and nobody knows whether it was recorded. The question says it.
    Unsure {
        /// The number of the verdict.
        number: SetNumber,
        /// The question.
        question: QuestionId,
    },
}

/// How a person can end a set that waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayOut {
    /// It surely never left. [`Event::TakeBack`](crate::Event::TakeBack) makes drafts of it again.
    TakeBack,
    /// It may have arrived, so its words must not come back as drafts: they would be sent twice.
    /// [`Event::Delete`](crate::Event::Delete) deletes them.
    Delete,
}

/// A set was refused, and nothing of it was taken. Everything in it is a draft again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotSent {
    /// Why.
    pub problem: Problem,
    /// The refusal is about one draft, and that one has the problem, too. Otherwise it's about the whole set.
    pub is_marked: bool,
}

/// Why something couldn't be sent.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Problem {
    /// A text is too long.
    TooLong {
        /// Which one, if the computer says so.
        what: Option<TooLong>,
        /// The most bytes it may have.
        limit: Option<u64>,
    },
    /// The note isn't there any more.
    NoteGone,
    /// The review isn't there any more. The next "Send" looks for another one or begins one.
    ReviewGone,
    /// The computer doesn't know this mark.
    MarkUnknown,
    /// The attachment has changed since it was opened. It has to be opened again.
    AttachmentChanged,
    /// The document takes no notes.
    NotText,
    /// The computer couldn't tell which question the attachment is from.
    WhichQuestion,
    /// This phone couldn't write the set down, so it wasn't sent.
    NotStored,
    /// The question's answer was recorded, but the notes weren't with it.
    NotWithTheAnswer,
    /// The computer has refused it for another reason, which is its code.
    Refused(String),
}

/// Which text is too long.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TooLong {
    /// The words of a note or an answer.
    Words,
    /// The new wording.
    Wording,
    /// The quote.
    Quote,
}

/// What has changed on the page since the last event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Changed {
    /// This row, or it has come or gone.
    Row(NoteKey),
    /// [`Page::order`].
    Order,
    /// [`Page::bar`].
    Bar,
    /// [`Page::kept`].
    Kept,
    /// [`Page::takes`], [`Page::earlier`] or [`Page::last_copy`].
    Around,
    /// [`Page::versions`].
    Versions,
}
