//! Files, artifacts and pictures: the page of one document, and the links and pictures that rows of a chat have.
//!
//! [`phone_documents`] decides everything about them: what a link leads to, what is loaded and in which order, and what is
//! kept. It knows no connection, clock, thread or file. Those are joined to it here:
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the start | rules `start` | when the first page is on the screen, or as soon as somebody needs a document. What happens before waits for it | [`Documenting::begins`](joined::Documenting::begins) |
//! | the lists: sessions, paired computers | rules `Answers`, `Silent`, `Unpaired` | only what is new. A computer that was paired anew is another one | [`sees`](joined::Documenting::sees) |
//! | the lists: the questions that wait | rules `Questions` | only those that links near the screen name | [`sees`](joined::Documenting::sees) |
//! | the outbox: photos that are on their way | the second thread, then rules `Own` | each is read once for what it is | [`own_photos_are`](joined::Documenting::own_photos_are) |
//! | the posts of a room that are near | rules `Rows`, `Left` | by the computer on which their authors are, see [`in_rooms`] | [`in_rooms`] |
//! | whoever shows a chat | rules `Rows`, `Left` | [`near`](joined::Documenting::near) gives back how each link and picture stands | [`near`](joined::Documenting::near) |
//! | the person | rules `Open`, `Load`, `Again`, `ShowNewer`, `Close` | only with the number of this opening | [`on_page`](joined::Documenting::on_page) |
//! | the player of a video | rules `Needs` | [`Video`] has the parts that are there, and waits for the others | [`player`] |
//! | rules `Ask`, `Forget` | driver | as a [`Fetch`](crate::Order::Fetch), which waits for its turn by its rank | [`does`](joined::Documenting::does) |
//! | rules: everything about files | the thread of the folder | in the order given | [`folder`] |
//! | rules `Ask` for a page of the web | driver | as a change, because the computer stores something for it. One at a time | [`does`](joined::Documenting::does) |
//! | rules `Look` | the second thread | it can take seconds, and nothing else may wait for it | [`reading`] |
//! | whoever draws a page of the web | rules `NeedsFile`, and back by `File` | each call waits on its own thread and always gets an end | [`asked`] |
//! | rules `Page` | the page, the player, the text | | [`page_is`](joined::Documenting::page_is) |
//! | the person: "Show all" in a chat | the second thread, then the page | the rules hear nothing of it, because it's a copy in memory and no file | [`opens_whole`](joined::Documenting::opens_whole) |
//! | rows of a text that have gone to the screen | the thread for colors, then the page | those that came last go first | [`next_to_color`](joined::Documenting::next_to_color) |
//! | a text that is there | the notes on it | the core itself says which version is on the screen | [`carrying`] |
//!
//! `joined` has the part without the work loop, and `carrying` what the loop does for it. **Nothing here waits for a file.**
//! There are two threads, each only as long as it has something to do: one for the folder, and one for everything that reads.

pub(crate) mod asked;
mod bench;
mod carrying;
pub(crate) mod folder;
mod in_rooms;
mod joined;
pub(crate) mod links;
pub(crate) mod player;
pub(crate) mod reading;
mod text;

use std::fmt;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use phone_chat::{AllOf, Copied, FileOpens, Key};
use phone_documents::{Chat, FileName, Opening, Opens, Page, RowId, Small, Window};
use phone_notes::Document;
use phone_question::{Attachment, QuestionText};
use phone_views::{FonsoId, QuestionId, RoomId};
use phone_words::{Align, Block, Styled, StyledText, TableRow, Target};

use crate::pages::PageNumber;

pub(crate) use bench::{Begin, Bench};
pub(crate) use carrying::Papers;
pub use in_rooms::{PostLinks, RoomLinks};
pub(crate) use joined::{Documenting, Parts};
pub use player::{Filled, Video, VideoIsOver};
pub(crate) use reading::{IsOver, WriteText};
pub(crate) use text::Place;

/// Which document is opened.
#[derive(Clone, PartialEq, Eq)]
pub enum OpenDocument {
    /// A picture of a chat, by its [`PictureShows::opens`].
    Named(Box<Opening>),
    /// A link.
    Linked {
        /// Where the link stands.
        from: LinkIn,
        /// What the core has said about it: an [`Opens::Document`]. Nothing else is a document.
        link: Box<Opens>,
    },
    /// A link on the board of a Fonso, or in what it says of itself. Nobody has asked its computer beforehand whether it's there. When it
    /// isn't, the page says so.
    ///
    /// The core finds the computer: the one that has the Fonso at the moment of the tap, also when it has moved since the board was read.
    /// The same path on another computer is another file, so while no paired computer has the Fonso, a file is
    /// [`Refused::Gone`](crate::Refused::Gone).
    OnBoard {
        /// Whose board it is.
        fonso: FonsoId,
        /// Where the link leads: a [`Target::File`] or a [`Target::Artifact`]. Nothing else is a document.
        target: Target,
    },
    /// Something that hangs on a question, or on an entry of the talk about it. Both come from the question's page. An address
    /// on the web is no document and opens in the browser.
    Attached {
        /// The question.
        question: QuestionId,
        /// What hangs on it, as the page has it.
        attachment: Box<Attachment>,
    },
    /// A file or a picture of a chat, from its row or from the page of a step.
    InChat {
        /// The number of the page on which it stands.
        page: PageNumber,
        /// What the row says that a tap opens ([`File::opens`](phone_chat::File::opens)), unchanged.
        file: Box<FileOpens>,
    },
    /// A file that the page of a call names, at the line that was tapped. It's only the text, whatever kind of file it is, and nothing here
    /// changes it. When the chat has moved to another computer since, it's [`Refused::Gone`](crate::Refused::Gone).
    InCall {
        /// The number of the page of the step.
        page: PageNumber,
        /// What that page says that a tap opens: an [`Opens::File`](phone_chat::phone_display::Opens::File), unchanged but for the place
        /// in it. Nothing else is a file of a call.
        opens: Box<phone_chat::phone_display::Opens>,
    },
    /// "Show all" at a row of the open chat: a copy of what the row has at that moment. It stays when the chat moves on, and it lies in
    /// memory only, so its [`Page::state`] names [`Stored::Memory`](phone_documents::Stored::Memory). It can be copied and shared as text.
    /// There's no "Open with…", no "Save" and no notes, because it's no file.
    ///
    /// When the row has gone meanwhile, the page doesn't open and the answer is [`Refused::Gone`](crate::Refused::Gone). Nothing is said
    /// then.
    Whole {
        /// The number of the chat's page.
        page: PageNumber,
        /// The row.
        row: Key,
        /// What of it.
        what: AllOf,
    },
    /// A long block or a diagram on the open question. The copy stays in memory even if the question or its computer goes away.
    /// As with [`Self::Whole`], a tap for a page or block that's no longer there is refused as [`Refused::Gone`](crate::Refused::Gone).
    QuestionWhole {
        /// The number of the question's page.
        page: PageNumber,
        /// The number in the question's contents. A block number can mean something else after the page changes.
        version: u64,
        /// Where on the page the words stand.
        text: QuestionText,
        /// The number of the block.
        block: u32,
        /// The way to a block inside of it, as in [`phone_words::Change`].
        within: Vec<u32>,
    },
    /// A long block or a diagram from a post still on the room page.
    RoomWhole {
        /// Which room holds it.
        room: RoomId,
        /// The number of the post in that room.
        seq: u64,
        /// The number of the block.
        block: u32,
        /// The way to a nested block, as in [`phone_words::Change`].
        within: Vec<u32>,
    },
    /// A long block or a diagram from a post still in the outbox. The open copy survives its arrival.
    SentWhole {
        /// The command that sent the post, as the waiting row names it.
        command: chat_outbox::MessageId,
        /// The number of the block.
        block: u32,
        /// The way to a nested block, as in [`phone_words::Change`].
        within: Vec<u32>,
    },
    /// A long block or a diagram from a message still on the conversation page.
    ThreadWhole {
        /// The number of the conversation page.
        page: PageNumber,
        /// Which message in the conversation.
        message: String,
        /// The number of the block.
        block: u32,
        /// The way to a nested block, as in [`phone_words::Change`].
        within: Vec<u32>,
    },
    /// The one that the page of the notes names, see [`OpenedNotes::On`](crate::OpenedNotes::On).
    Noted(Document),
}

/// Without paths and titles.
impl fmt::Debug for OpenDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Named(_) => "Named(..)",
            Self::Linked { .. } => "Linked(..)",
            Self::OnBoard { .. } => "OnBoard(..)",
            Self::Attached { .. } => "Attached(..)",
            Self::InChat { .. } => "InChat(..)",
            Self::InCall { .. } => "InCall(..)",
            Self::Whole { .. } => "Whole(..)",
            Self::QuestionWhole { .. } => "QuestionWhole(..)",
            Self::RoomWhole { .. } => "RoomWhole(..)",
            Self::SentWhole { .. } => "SentWhole(..)",
            Self::ThreadWhole { .. } => "ThreadWhole(..)",
            Self::Noted(_) => "Noted(..)",
        })
    }
}

/// Where a link stands. **A file becomes a page of the web only with the rights of the Fonso that has named it,** so the core works out
/// from this in which session its computer has to read it. A screen never chooses that itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkIn {
    /// In this chat.
    Chat(Chat),
    /// On the board of this Fonso. It's read in the session in which the Fonso runs now.
    Board(FonsoId),
    /// Anywhere else. A file from there is shown only as its text.
    Elsewhere,
}

/// What the person does on the page of a document.
#[derive(Clone, PartialEq, Eq)]
pub enum OnDocument {
    /// The screen has scrolled near the end of the rows that it has.
    Rows {
        /// The [`DocumentText::number`]. Asking for rows of another text does nothing.
        text: TextNumber,
        /// Which ones it needs.
        from: RowsFrom,
    },
    /// "More above", see [`TextStands::Lines`].
    MoreAbove {
        /// Which text.
        number: TextNumber,
    },
    /// "More below".
    MoreBelow {
        /// Which text.
        number: TextNumber,
    },
    /// Load all of a document that is too large to be shown here, for another app.
    LoadAll,
    /// "Try again".
    TryAgain,
    /// "Show the newer version", see [`Page::newer`].
    ShowNewer,
    /// The document is shown as the page of the web that it is, for the first time: it opens in this form, or the person has changed
    /// to it. Only then its computer makes one. It's also "Try again" after
    /// [`WebState::Failed`](phone_documents::WebState::Failed).
    ShowWeb,
    /// The person has confirmed that this page of the web may run fully.
    RunFully,
    /// Make the copy for another app: "Open with…" or "Share". See [`DocumentNews::copy`].
    Copy,
    /// "Copy" on a page that "Show all" has opened. The text comes in [`DocumentNews::copied`]. On any other page it does nothing.
    CopyText,
}

/// Without what it's about.
impl fmt::Debug for OnDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Rows { .. } => "Rows",
            Self::MoreAbove { .. } => "MoreAbove",
            Self::MoreBelow { .. } => "MoreBelow",
            Self::LoadAll => "LoadAll",
            Self::TryAgain => "TryAgain",
            Self::ShowNewer => "ShowNewer",
            Self::ShowWeb => "ShowWeb",
            Self::RunFully => "RunFully",
            Self::Copy => "Copy",
            Self::CopyText => "CopyText",
        })
    }
}

/// Which rows of a text are needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowsFrom {
    /// Those from this one on, itself included.
    At(u64),
    /// Those right before this one, for a person who scrolls up.
    Before(u64),
}

/// Names one text of a page. When the document is shown in another version, or when the screen has lost the page, it's
/// another number, and nothing of before counts any more.
pub type TextNumber = u64;

/// The content of [`View::Document`](crate::View::Document).
///
/// Everything in it is always there as a whole, except [`DocumentText::rows`], which has only the rows that are new.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentNews {
    /// Each input on this page gives it back, and [`Cores::video`](crate::Cores::video) wants it.
    pub number: PageNumber,
    /// The first batch of the page, and the first one after the screen has lost it.
    pub is_whole: bool,
    /// The document and how far it is. The text itself is never in it. For a picture, a PDF and a video it names the file.
    ///
    /// A [`Stored::Folder`](phone_documents::Stored::Folder) lies in the folder `documents` of Android's cache folder for the
    /// app. When it isn't there or can't be read, say [`Signal::DocumentGone`](crate::Signal::DocumentGone).
    ///
    /// If it can also be a page of the web, [`Page::web`] says how far that is. Once it's
    /// [`There`](phone_documents::WebState::There), its files are had by their numbers from
    /// [`Cores::page_file`](crate::Cores::page_file). The page is another one only when
    /// [`WebPage::entry`](phone_documents::WebPage::entry) is another number. Which of the files are on the phone already is as it was when
    /// the batch was made, and no batch comes for a change of nothing but that.
    pub page: Page,
    /// The folder of the file as the call names it, for a page that [`OpenDocument::InCall`] has opened. Empty for a file right in the folder
    /// of the project.
    pub folder: Option<String>,
    /// What another app would get, once all of it is there. "Save" needs nothing more: the file of the page is the document.
    pub offers: Option<Offers>,
    /// The copy for another app, since it was last asked for.
    pub copy: CopyIs,
    /// The text, for a document that is shown as one.
    pub text: Option<DocumentText>,
    /// What was asked for with [`OnDocument::CopyText`]. It comes once.
    pub copied: Option<Copied>,
}

/// What another app gets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offers {
    /// The name for the file. It's harmless on every file system.
    pub name: String,
    /// The type for Android. It's never the one of an app package.
    pub mime: &'static str,
    /// Whether "Open with…" may stand there. If not, the document can only be shared and saved.
    pub may_be_opened: bool,
}

/// The copy of a document for another app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CopyIs {
    /// Nobody has asked for one.
    None,
    /// It's being made.
    Coming,
    /// It's this file. Give it to the other app for reading, and nothing else. It's deleted after a day.
    There(PathBuf),
    /// The phone couldn't make it. Its storage is probably full.
    NotMade,
}

/// The text of a document.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentText {
    /// Every input about this text gives it back.
    pub number: TextNumber,
    /// What there is of it.
    pub is: TextStands,
    /// Rows that are new since the last batch, in the order in which they were asked for. The first ones come by themselves.
    pub rows: Vec<TextRows>,
    /// The colors of code in rows that have come before. A row never waits for them, and one without colors is never named: a language
    /// that nobody knows, a line that is too long, or code with nothing in it to be told apart.
    pub colors: Vec<TextColors>,
}

/// Colors of the code in some rows of a text, as [`Style::Ink`](phone_words::Style::Ink)s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextColors {
    /// Of lines.
    Lines {
        /// The number of the first one.
        first: u64,
        /// What lies over each. The places are those in the line.
        lines: Vec<Vec<Styled>>,
    },
    /// Of a piece of code in a block.
    Code {
        /// The number of the block.
        block: u64,
        /// The way to a piece inside of it, as in [`phone_words::Change`].
        within: Vec<u32>,
        /// What lies over the piece. It had nothing before.
        inks: Vec<Styled>,
    },
}

/// What there is of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextStands {
    /// It's being read.
    Coming,
    /// It's shown line by line. The lines are counted from one.
    Lines {
        /// How many the text has.
        count: u64,
        /// The lines that can be asked for.
        section: Range<u64>,
        /// The line that the link points at, if the text has it. The screen begins there and marks it for a moment.
        line: Option<u64>,
        /// The page of a call has led here, and the line that it had found is neither at its place nor near it. The screen says so above
        /// the text.
        has_changed: bool,
    },
    /// It's Markdown, drawn block by block like a Fonso's words. The blocks are counted from zero, and by these numbers the
    /// notes name them, too.
    Blocks {
        /// How many there are.
        count: u64,
    },
    /// It's one long table, from "Show all". The rows are counted from zero, and the names of the columns stay above them.
    Table {
        /// How each column is set.
        columns: Vec<Align>,
        /// The names of the columns.
        head: Vec<StyledText>,
        /// How many rows there are.
        count: u64,
    },
}

/// Some rows of a text, at most 200 of them and at most 64 KB, but always at least one.
#[derive(Clone, Debug, PartialEq)]
pub enum TextRows {
    /// Lines.
    Lines(Window),
    /// Blocks of Markdown.
    Blocks {
        /// The number of the first one.
        first: u64,
        /// The blocks, in the same form as the words of a chat. The texts of each are those that the notes count.
        blocks: Vec<Block>,
    },
    /// Rows of a table.
    Table {
        /// The number of the first one.
        first: u64,
        /// The rows.
        rows: Vec<TableRow>,
    },
}

/// How the links and pictures of a row stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowShows {
    /// The row.
    pub id: RowId,
    /// Its links, each with its place in the text and what it opens.
    pub links: Vec<(Range<usize>, Opens)>,
    /// Its pictures and videos, in their order.
    pub pictures: Vec<PictureShows>,
}

/// How a picture or video of a row stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureShows {
    /// Its place, and what stands in it.
    pub small: Small,
    /// What a tap opens.
    pub opens: Opening,
}

/// What loading and keeping documents has cost a core since it was opened. For tests, which count it.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DocumentWork {
    /// The most bytes that were in memory at once: those that waited for an earlier piece, and those that were being written.
    pub most_held: u64,
    /// How many calls have no answer now.
    pub open_calls: usize,
    /// How many wait for a file of a page of the web.
    pub waiting: usize,
    /// How many pieces went to the storage, and how many bytes they had.
    pub writes: (u32, u64),
    /// How many notes were written without a file, because one was opened or seen again.
    pub notes: u32,
}

/// Rows of a chat that look different now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowsNews {
    /// The chat.
    pub chat: Chat,
    /// Its rows, each whole.
    pub rows: Vec<RowShows>,
}

/// Whether this can be the name of a file in the folder of documents. A name from outside must never become a path.
pub(crate) fn is_a_name(name: &str) -> bool {
    let is_good = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    let bare = name.strip_suffix(".part").unwrap_or(name);
    !bare.is_empty() && bare.bytes().all(is_good)
}

/// A text for more than one thread.
pub(crate) type Shown = Arc<text::Laid>;

/// Where a text begins to be shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Begins {
    /// The line that somebody has asked for.
    pub line: Option<u64>,
    /// It's the line of a call. Then the text also begins there when it's shorter by now.
    pub is_of_a_call: bool,
    /// What the call had found in that line.
    pub found: Option<Arc<str>>,
}

/// The document that the notes would be on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ShownVersion {
    pub file: FileName,
    pub is_markdown: bool,
}
