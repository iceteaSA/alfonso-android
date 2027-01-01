//! What goes between the screens and the pages that a person types into, and what the person does elsewhere.

use std::fmt;

use chat_files::{File, Limits, Progress};
use chat_outbox::{FileId, FileTrouble, Message, MessageId};
use phone_approval::{Allow, RowsId, Tap as ApprovalTap, TextId, Version};
use phone_chat::{Aim, Goal, Key, Level, Window};
use phone_deletion::HoldId;
use phone_devices::{CardId, Tap as CardTap, Typed, Version as CardVersion};
use phone_join::{Secret, SignInWith};
use phone_question::Field as QuestionField;
use phone_views::{ApprovalKey, ComputerKey, FonsoId, Millis, QuestionId, RoomId};

use crate::chatting::{OnSearch, OnStep};
use crate::commanding::OnCommands;
use crate::documents::{OnDocument, OpenDocument};
use crate::kotlin::CommandId;
use crate::notes::{OnNotes, OpenNotes};
use crate::permissions::{OnPermissions, PermissionsForm};

/// The page of one question, approval or card of the account, of a document or the notes on it, or of the permissions. At most one
/// is open at a time, except that a document and its notes are open together.
#[derive(Clone, PartialEq, Eq)]
pub enum OpenPage {
    /// The page of a question.
    Question {
        /// The question. Its id is the same on every computer.
        question: QuestionId,
        /// The computer that sent the alert, if the page is opened from one. It's asked first.
        sender: Option<ComputerKey>,
    },
    /// The page of an approval.
    Approval(ApprovalKey),
    /// The page of the notes on a document. The document lies under it, on a page of its own.
    Notes(OpenNotes),
    /// The page of a document: something that a chat names, that hangs on a question, or that the open notes are on.
    Document(OpenDocument),
    /// The page of a new device, a removal or the deletion of the account, from its row in the bell. It's in [`View::Account`](crate::View::Account).
    Card(CardId),
    /// The chat of a Fonso.
    Chat(OpenChat),
    /// The transcript of a piece of work that a Fonso has given away. It's a chat that can only be read, on
    /// [`View::Chat`](crate::View::Chat) like every other one, and [`Facts::whose`](phone_chat::Facts::whose) says that it is. Steps and
    /// documents open from it as from a chat. It has no [search](Self::Search) and no commands, and whatever is said about a message in it does
    /// nothing. When its computer isn't paired any more, the page is opened all the same and
    /// [says so](phone_chat::Why::NotPaired).
    Transcript(OpenTranscript),
    /// One step of the work in the chat that is open, over the chat. It's [`Refused::Gone`](crate::Refused::Gone) when the chat isn't
    /// open any more or doesn't have the call. Its page is [`View::Step`](crate::View::Step).
    ///
    /// **After the app was ended, a new core can't open it again,** and neither the search: both name an opening of the chat, and
    /// that ended with the old core. Kotlin begins with the chat.
    Step(OpenStep),
    /// The search in the open chat with this number, over the chat. Its page is [`View::Search`](crate::View::Search). It's
    /// [`Refused::Gone`](crate::Refused::Gone) when that chat isn't open any more, and in the moment before anything of it is there.
    Search(PageNumber),
    /// What may be done without asking, in this form. Its page is [`View::Permissions`](crate::View::Permissions).
    Permissions(PermissionsForm),
    /// The new-device request offered over setup, by the handle of that offer.
    SetupRequest(PageNumber),
}

/// Which chat is opened, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenChat {
    /// Whose chat.
    pub fonso: FonsoId,
    /// Where it opens: where the person left it, at the message of an alert, or at the end.
    pub aim: Aim,
}

/// Which transcript is opened: what the row of a work, its card, one of its sessions or a step of a run names as its transcript.
#[derive(Clone, PartialEq, Eq)]
pub struct OpenTranscript {
    /// The computer of the page that it's opened from.
    pub computer: ComputerKey,
    /// The program under whose name the session is known.
    pub harness: String,
    /// The session.
    pub session: String,
    /// What the work is called on that page. It's the title of this one.
    pub title: String,
    /// Who has given the work away. The way back leads there, and it's whom the worker asks.
    pub fonso: FonsoId,
}

/// Without the title, which is somebody's own words.
impl fmt::Debug for OpenTranscript {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            computer,
            harness,
            session,
            fonso,
            ..
        } = self;
        write!(
            f,
            "OpenTranscript({harness} {session} at {computer}, of {fonso})"
        )
    }
}

/// Which step of the work is opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenStep {
    /// The open chat, by the number that its batches have.
    pub chat: PageNumber,
    /// The call, by the name that its row has ([`Call::call`](phone_chat::Call::call)).
    pub call: String,
}

/// Without what was typed into the search of the permissions.
impl fmt::Debug for OpenPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Question { question, sender } => (f.debug_struct("Question"))
                .field("question", question)
                .field("sender", sender)
                .finish(),
            Self::Approval(key) => f.debug_tuple("Approval").field(key).finish(),
            Self::Notes(notes) => f.debug_tuple("Notes").field(notes).finish(),
            Self::Document(document) => f.debug_tuple("Document").field(document).finish(),
            Self::Card(card) => f.debug_tuple("Card").field(card).finish(),
            Self::SetupRequest(handle) => f.debug_tuple("SetupRequest").field(handle).finish(),
            Self::Chat(chat) => f.debug_tuple("Chat").field(chat).finish(),
            Self::Transcript(work) => f.debug_tuple("Transcript").field(work).finish(),
            Self::Step(step) => f.debug_tuple("Step").field(step).finish(),
            Self::Search(chat) => f.debug_tuple("Search").field(chat).finish(),
            Self::Permissions(form) => f.debug_tuple("Permissions").field(form).finish(),
        }
    }
}

/// Names one opening of a page. Every batch of the page has it, and every input gives it back.
///
/// It's never the same again, also not in another core. So a tap on what the screen still shows of an earlier opening
/// does nothing, although the pages count their versions from the beginning again.
pub type PageNumber = u64;

/// What the person does on an open page.
#[derive(Clone, PartialEq)]
pub enum PageInput {
    /// On the page of a question.
    Question(OnQuestion),
    /// On the page of an approval.
    Approval(OnApproval),
    /// On the page of a document's notes, and on the sheet of an earlier version over it.
    Notes(OnNotes),
    /// On the page of a document.
    Document(OnDocument),
    /// On the page of a card of the account.
    Card(OnCard),
    /// On the page of a chat.
    Chat(OnChat),
    /// With commands in the message field of an open chat. It names the page of the chat.
    Commands(OnCommands),
    /// On the page of a step of the work.
    Step(OnStep),
    /// In the search of a chat.
    Search(OnSearch),
    /// On the page of the permissions.
    Permissions(OnPermissions),
}

/// What the person does on the page of a chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnChat {
    /// They see these rows now. To be said once for each screen that is scrolled and when the page comes to rest, never for
    /// each frame.
    Sees(Window),
    /// These rows are near, for the small pictures and the links in them and for the colors of their code: always both lists whole. To be
    /// said when the page comes to rest and once for each screen that is scrolled, and again when the screen has got other rows. Only
    /// what is near is loaded, asked about and colored. [`Content::ChatPictures`](crate::Content::ChatPictures) says how a picture
    /// looks, [`Content::ChatLinks`](crate::Content::ChatLinks) what a link opens, and colors come as changes of the row.
    Near {
        /// The rows of which some is on the screen, from the top to the bottom.
        on_screen: Vec<Key>,
        /// Those up to a screen away, the nearest first.
        beside: Vec<Key>,
    },
    /// They open or close a stretch of work.
    Folds {
        /// The key of its line.
        line: Key,
        /// Whether it's open now.
        open: bool,
    },
    /// They want to see more or less of the Fonso's work. It's kept for this Fonso, and on a transcript for all transcripts together.
    Shows(Level),
    /// They want to go to this place: a hit of the search, an alert, a link. The page shows the stretch of the chat around it.
    /// [`Batch::opens`](phone_chat::Batch::opens) says where it is, and [`Facts::looking`](phone_chat::Facts::looking) how the
    /// search for it goes. Nothing of the page begins anew.
    LookFor {
        /// The place.
        goal: Goal,
        /// The alert's sealed event time, if there was one: see [`Aim::At`](phone_chat::Aim::At).
        sent: Option<i64>,
    },
    /// "Back to newest messages".
    ToEnd,
    /// They take back a message that couldn't be sent, or of which nobody knows whether it arrived, by the key of its row. It's for
    /// a row that says [`Person`](phone_chat::Says::Person). One that says [`Own`](phone_chat::Says::Own) is still in the outbox,
    /// and [`Kind::OnMessage`](crate::Kind::OnMessage) is for that.
    ///
    /// Also "Delete" for one that waits, when its row [offers](phone_chat::Person::offers_delete) it.
    TakesBack(Key),
}

/// What the person does on the page of a new device or a removal. The meaning of each stands at the event of the same name in
/// `phone_devices::Event`.
#[derive(Clone, PartialEq)]
#[allow(
    missing_docs,
    reason = "each stands in phone_devices::Event under the same name"
)]
pub enum OnCard {
    Tap(CardTap),
    CloseField,
    /// After each keystroke, with the whole text of the field. **Keep it out of every record.**
    Typed(CardVersion, Typed),
    Confirm(CardVersion),
}

/// What the person does on the page on which they ask for the deletion of the account. The meaning of each stands at the event of the same
/// name in [`phone_deletion::Event`]. One for a step that has just ended does nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(
    missing_docs,
    reason = "each stands in phone_deletion::Event under the same name"
)]
pub enum OnDeleting {
    Open,
    Continue,
    SignIn(SignInWith),
    EnterCode(Secret),
    SendAgain,
    /// **Only at the end of the whole hold,** and with the number of the button that was held.
    Held(HoldId),
    LookAgain,
    Back,
}

/// What the person does about new devices beside the page of a card, and about the deletion of the account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnAccount {
    /// An alert of the account was tapped. Show [`View::Account`](crate::View::Account), which says how far it is, and go where
    /// [`Given::Show`](crate::Given::Show) says.
    AlertTapped,
    /// An alert that a computer was added was tapped. Show the bell. Its card comes over it if exactly one addition waits.
    AdditionTapped,
    /// "Try again" or "Check again", also on the page of a card.
    LookAgain,
    /// "Set up approvals", on the page of a card or in the settings.
    SetUp,
    /// The settings with "Set up approvals" are left. The page of a card needs none.
    LeaveSetUp,
    /// "Cancel deletion", in the bell or on the page of the deletion, with its [id](phone_devices::Deletion::id). It goes out at once.
    CancelDeletion(CardId),
    /// Something on the page on which the person asks for the deletion, or its row in the settings. **It can hold secrets: keep it out of
    /// every record.** The return from the browser is the same command as for the first sign-in,
    /// [`OnJoining::Returned`](crate::OnJoining::Returned).
    Delete(OnDeleting),
    /// An account alert was tapped over setup. It can only lead to a new-device request, not the bell.
    SetupAlertTapped,
    /// The phone returned to setup after really leaving the app.
    SetupReturned {
        /// Distinguishes the list of this visit from older ones.
        visit: PageNumber,
    },
}

/// What the person does on the page of a question. The meaning of each stands at the event of the same name in
/// [`phone_question::Event`].
#[derive(Clone, PartialEq, Eq)]
#[allow(
    missing_docs,
    reason = "each stands in phone_question::Event under the same name"
)]
pub enum OnQuestion {
    Typed {
        field: QuestionField,
        number: u32,
        text: String,
    },
    Chose {
        question: Option<String>,
        option: String,
    },
    Ticked {
        question: String,
        option: String,
        on: bool,
    },
    OwnWords {
        question: Option<String>,
        on: bool,
    },
    Stepped {
        question: String,
        up: bool,
    },
    Send {
        page: u64,
    },
    /// What stands in the field of a plain question, also when an option is chosen.
    SendWords {
        page: u64,
    },
    Approve {
        page: u64,
    },
    Decline {
        page: u64,
    },
    AskBack {
        page: u64,
    },
    Keep,
    TakeBack,
    Again {
        page: u64,
        action: phone_question::AgainAction,
        confirm: bool,
    },
    CancelAgain {
        page: u64,
    },
    Dismiss {
        page: u64,
    },
    /// Take back what is on its way, while [`Sending::can_be_taken_back`](phone_question::Sending::can_be_taken_back).
    Recall,
    DeleteWords {
        page: u64,
    },
    WithoutNotes,
    TryNow,
}

/// What the person does on the page of an approval. Android shows the options that allow more unfolded, so it never
/// sends `phone_approval::Event::Folded`.
#[derive(Clone, PartialEq, Eq)]
pub enum OnApproval {
    /// They tap an option.
    Tap(ApprovalTap),
    /// What size the editor holds, without its value.
    FieldChanged {
        /// The version shown on the field, not the page version.
        version: Version,
        /// The editor's UTF-8 byte count.
        bytes: usize,
    },
    /// The person submits the sealed field. The carrier is emptied as soon as the event is handled.
    Send(ApprovalTap, phone_feature::Typed),
    /// They choose a thing, or take it back.
    Pick {
        /// The version of the page on which it was done.
        version: Version,
        /// The section's key.
        section: String,
        /// The thing's id.
        thing: String,
        /// Whether it's chosen now.
        on: bool,
    },
    /// They tap the yes of a card whose yes is a signature. It names what the button said.
    Allow(Allow),
    /// They switch one of several requests on or off.
    Switch {
        /// The version of the page on which it was done.
        version: Version,
        /// The request's id.
        thing: String,
        /// Whether it's on now.
        on: bool,
    },
    /// They choose how long.
    Length {
        /// The version of the page on which it was done.
        version: Version,
        /// The id of the length.
        length: String,
    },
    /// They tick the box "Also in this project's other worktrees", or take the tick back.
    Worktrees {
        /// The version of the page on which it was done.
        version: Version,
        /// Whether it's ticked now.
        on: bool,
    },
    /// The end of the text with this number is on the screen, or was. Until it's said, no yes to its card can be tapped. The page
    /// names the number in [`ToRead`](phone_approval::ToRead). Once is enough, and it's said only of a text that is drawn.
    TextWasRead(TextId),
    /// The last one of these rows is on the screen, or was, on the page or on a sheet of their own. Until it's said, the yes that signs them
    /// can't be tapped. The number is in [`Rows`](phone_approval::Rows).
    RowsWereRead(RowsId),
    /// They want the card to be read again, its text to be opened again, or what the ticks allow to be asked for again.
    LookAgain,
    /// They choose a folder without answering the card.
    ChooseFolder {
        /// The version of the page on which the folder was shown.
        version: Version,
        /// The option id for the folder.
        option: String,
    },
}

/// Without what was typed or chosen.
impl fmt::Debug for PageInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Notes(input) => return write!(f, "Notes({input:?})"),
            Self::Document(input) => return write!(f, "Document({input:?})"),
            Self::Commands(input) => return write!(f, "Commands({input:?})"),
            Self::Step(input) => return write!(f, "Step({input:?})"),
            Self::Search(input) => return write!(f, "Search({input:?})"),
            Self::Question(_) => "Question(..)",
            Self::Approval(_) => "Approval(..)",
            Self::Card(_) => "Card(..)",
            Self::Chat(_) => "Chat(..)",
            Self::Permissions(_) => "Permissions(..)",
        })
    }
}

/// A post in a room. The [`id`](crate::Command::id) of its command is its id for ever, so the same command twice is one
/// post. It names the [`computer`](crate::Command::computer) through which the person reads the room.
#[derive(Clone, PartialEq, Eq)]
pub struct Post {
    /// The room.
    pub room: RoomId,
    /// The words. With them the draft of this room ends.
    pub text: String,
    /// The edition of the field that the words come from, as for a [`Draft`](crate::Kind::Draft). When the core has changed the
    /// field since, it's [`Refused::Changed`](crate::Refused::Changed), and nothing is sent.
    pub edition: u32,
    /// It wakes those whom it addresses at once, also at night: the switch above the field was on. The core sends it only for words with
    /// which [`FieldInRoom::may_be_urgent`](crate::FieldInRoom::may_be_urgent) is true, whatever stands here.
    pub urgent: bool,
    /// The post that it answers, by its [number](phone_rooms::PostRow::seq), as the field of the room has it. It goes out also when that
    /// post is gone or can't be read any more.
    pub answers: Option<u64>,
}

/// Without the words.
impl fmt::Debug for Post {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Post(in {}, {} bytes)", self.room, self.text.len())
    }
}

/// A message to a Fonso, wherever it lives. The [`id`](crate::Command::id) of its command is its id for ever, so the same
/// command twice is one message.
#[derive(Clone, PartialEq, Eq)]
pub struct ToFonso {
    /// The Fonso.
    pub fonso: FonsoId,
    /// The words. With them the draft of this Fonso ends.
    pub text: String,
    /// The edition of the field that they come from, as for a [`Post`].
    pub edition: u32,
    /// The files that go with them, in their order, out of those that the draft has. Files alone are a message, too.
    pub files: Vec<FileId>,
}

/// Without the words.
impl fmt::Debug for ToFonso {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (bytes, files) = (self.text.len(), self.files.len());
        write!(f, "ToFonso({}, {bytes} bytes, {files} files)", self.fonso)
    }
}

/// A message to a Fonso that its chat doesn't show yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unarrived {
    /// The message, how it stands, and what the person can do about it.
    pub message: Message,
    /// Its files, in their order.
    pub files: Vec<File>,
    /// How far they are, while the message says that it waits for them.
    pub progress: Option<Progress>,
    /// It holds words that the person has said on this phone.
    pub is_spoken: bool,
    /// The person has sent it from a message field since this core has started.
    pub is_new: bool,
}

/// What stands in a field and wasn't sent.
#[derive(Clone, PartialEq, Eq)]
pub struct InField {
    /// The words.
    pub text: String,
    /// When they were saved, in Unix milliseconds. `None` when nothing stands there.
    pub at: Option<Millis>,
    /// The edition of the words. It goes up whenever the core itself changes them, and whoever saves or sends the words of this
    /// field names it. Words that a screen has kept itself, with a lower one, count for nothing against these, whatever
    /// [`at`](Self::at) says.
    pub edition: u32,
    /// Where the cursor goes, in UTF-16 units. `None` for the end.
    pub cursor: Option<u32>,
    /// For a room: the number of the post that the words answer. The page of the room says what stands above the field for it, see
    /// [`RoomPageFacts::answers`](phone_views::RoomPageFacts::answers).
    pub answers: Option<u64>,
    /// For a room: the switch "Urgent" is on.
    pub urgent: bool,
    /// The files, in their order.
    pub files: Vec<File>,
    /// What the chat takes in one message, as far as its computer has said it. `None` for a room, which takes no files.
    pub takes: Option<Limits>,
    /// Why these files couldn't be sent together now. Words and files that come back after an [`Edit`](OnMessage::Edit) can be
    /// more than one message carries, and nothing of them is thrown away.
    pub trouble: Option<FileTrouble>,
}

/// Without the words.
impl fmt::Debug for InField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (bytes, files) = (self.text.len(), &self.files);
        write!(f, "InField({bytes} bytes, {files:?}, {:?})", self.trouble)
    }
}

/// What the person does with a message or a post that hasn't arrived for sure. Its [`offers`](chat_outbox::Message::offers)
/// say which of them there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnMessage {
    /// Don't wait for the next try.
    TryNow,
    /// Send it again after it has stopped. If the computer keeps a final answer under its id, it gets that of this command.
    SendAgain,
    /// Give the words back to the field that they came from, and end the message. Words that stand there by now stay below
    /// them. With a post its choices come back, too: which post it answers, unless the field answers another one by now, and that it's
    /// urgent, unless there are other words.
    ///
    /// **For a message that waits at its computer it takes two.** The first one asks the computer to let go of it. When its reply is
    /// [`End::Done`](crate::End::Done), the message has only stopped, and nothing has touched the field. The screen then gives
    /// the second one by itself, as if the person had tapped it. So the words come at a moment that the screen knows, and can't be
    /// overwritten by what the person types meanwhile. **It does the same when it opens a chat with a message that has stopped as
    /// [`TakenBack`](chat_outbox::Why::TakenBack):** the app had ended in between.
    Edit,
    /// End the message. One that waits at its computer goes only when that one has let go of it.
    Delete,
}

/// The content of [`View::Rooms`](crate::View::Rooms): what the person has posted and what the rooms don't show yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoomsFacts {
    /// The posts in their order.
    pub posts: Vec<phone_views::RoomPost>,
    /// Posts of another version of the app, whose words this one can't read. They can only be deleted.
    pub unreadable: Vec<MessageId>,
}

/// A command from before the start that may have run. Nobody can ask what became of it, so the person has to be told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MayHaveRun {
    /// The command. [`Kind::Told`](crate::Kind::Told) names it.
    pub id: CommandId,
    /// What it does.
    pub kind: phone_changes::Kind,
    /// The computer it went to. `None` if it isn't paired any more.
    pub computer: Option<ComputerKey>,
}

/// Messages, posts, notes or the ends of calls still wait although the app has left the front. For half a minute the core stays connected and
/// brings them on their way by itself, so nothing here has an earlier time than the end of that.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waits {
    /// The computers that have to be reached for them, each with the time of day in Unix milliseconds before which nothing can go there. It's
    /// in the past when something could go at once. For a message whose Fonso has no known chat it's the computer that says where the Fonso
    /// is.
    pub computers: Vec<(ComputerKey, Millis)>,
}
