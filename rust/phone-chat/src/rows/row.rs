//! What a row of the page says, finished and flat.

use std::sync::Arc;

use chat_outbox::{ComputerId, FileId, MessageId, State, TakingBack};
use phone_causes::outbox::MessageStanding;
use phone_display::{Form, RowCard};
use phone_words::Written;

use crate::events::Millis;

pub use alfonso_chat::opens::Opens as ArrivalOpens;
pub use alfonso_chat::sign::Sign;

/// Names a row of a page for as long as the page has it.
pub type Key = Arc<str>;

/// One row of a chat's page.
///
/// It holds words that are ready to be drawn, and no size and no color. What a Fonso has written is [`Written`], in blocks. What the
/// person has typed, and the lines of the app, are texts as they are.
/// It doesn't name its stored message. [`Chats::message_of`](crate::Chats::message_of) says it when it's needed.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Its name.
    pub key: Key,
    /// Language of the finished app text. Drawing caches also use their stable name for this row.
    pub language: &'static str,
    /// When it happened, in Unix milliseconds. A stretch takes its first part's moment.
    pub at: Option<Millis>,
    /// What stands between it and the row before it.
    pub above: Above,
    /// The line of the stretch that it's shown under, if it's inside an opened one.
    pub under: Option<Key>,
    /// The person has stopped the Fonso in the middle of these words, and the model doesn't have them. They are drawn grey and can only be
    /// copied: there's no other menu, no quote, no reply and no link. A line below the last of such rows says so in words. When the chat goes
    /// on, all of them go.
    pub is_stopped: bool,
    /// What it says.
    pub says: Says,
}

/// What stands between a row and the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Above {
    /// The usual room between two things of a chat.
    Apart,
    /// The smaller room between a stretch's line and the first row under it.
    UnderLine,
    /// Nothing. It goes on in the same block of work as the row before it.
    SameBlock,
}

/// What a row says, by its kind.
#[derive(Clone, Debug, PartialEq)]
pub enum Says {
    /// What the person wrote.
    Person(Person),
    /// What the person wrote and the Fonso doesn't have yet.
    Own(Box<Own>),
    /// What the Fonso said to the person.
    Words(Words),
    /// What the Fonso wrote to nobody, between its calls.
    Aside {
        /// The words.
        words: Written,
        /// How they arrive.
        flow: Flow,
    },
    /// The line of a stretch of work.
    Stretch(Stretch),
    /// One call of a tool.
    Call(Box<Call>),
    /// What the Fonso thought.
    Thinking {
        /// The words.
        words: Written,
        /// They have left what the Fonso keeps in mind.
        dropped: bool,
        /// How they arrive.
        flow: Flow,
    },
    /// A line of the app about the chat, or a module's own line to the Fonso.
    Note(Note),
    /// What reached the Fonso from elsewhere: posts in rooms, work that was delivered, notices.
    Arrivals {
        /// How they came together, such as "Woken" and the time, when they did.
        delivery: Option<(String, String)>,
        /// Each of them.
        rows: Vec<Letter>,
    },
    /// A message of a module that has a view of its own. It stands in the place of [`Arrivals`](Self::Arrivals), with everything that is
    /// there.
    Notice(Box<Notice>),
    /// A voice call with the Fonso that is over.
    VoiceCall(Box<VoiceCall>),
    /// A message between two Fonsos. This one has sent it or got it, and the letter says which.
    BetweenFonsos(Box<Letter>),
    /// A question of the Fonso to the person.
    Question(Question),
    /// What the Fonso added to a question of its own.
    Answer(Answer),
    /// A set of changes that the Fonso shows the person.
    Changes(Changes),
    /// Pictures, videos, files and links that the Fonso sent.
    Pictures(Vec<Picture>),
    /// The Fonso works. It's the last row while it does.
    Now {
        /// What it's doing, for a page that doesn't show its work. Without the dots at the end.
        doing: Option<String>,
    },
}

/// Whether a text still grows, and which part of it is new.
///
/// Words come at the pace of reading already, so the screen draws them at once. It can let the new ones fade in by drawing alone:
/// this says where they begin and when they came.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flow {
    /// More may come.
    pub grows: bool,
    /// The part from here on is new to the screen, and has waited since that moment. None when all of it was there
    /// before the page was opened.
    pub fresh: Option<Fresh>,
}

/// Where the new part of a text begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fresh {
    /// So many units of UTF-16 of the row's words stand before it, over all of its texts in the order in which one reads
    /// ([`Block::texts`](phone_words::Block::texts)).
    pub from: u32,
    /// When the first of these words came, on the clock of the display.
    pub since: Millis,
}

/// What the person wrote.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    /// The words.
    pub text: String,
    /// The Fonso's words that they quote.
    pub quote: Option<String>,
    /// What they are about, when they weren't written to the chat itself.
    pub about: Option<String>,
    /// What is attached.
    pub files: Vec<File>,
    /// How the message stands.
    pub stands: Stands,
    /// The same in words, for one that hasn't reached the Fonso. The outbox of this phone doesn't have such a message: it was
    /// written on another device, or the app was installed anew since.
    pub says: Option<String>,
    /// Why it couldn't be sent, in words.
    pub why: Option<String>,
    /// Whether to say so under it. Of several that wait alike only the last one does.
    pub shows_stands: bool,
    /// The message, for what the person does about one that couldn't be sent. `None` when nothing is [offered](Self::offers).
    pub id: Option<MessageId>,
    /// What the person can do about a message that couldn't be sent, in the order of the buttons. Empty for every other one.
    pub offers: Vec<OnRefused>,
    /// It waits, another device has sent it, and the person can delete it now ([`Event::TakesBack`](crate::Event::TakesBack)).
    pub offers_delete: bool,
    /// The person has deleted it, and nobody has said yet whether that has worked. The row goes when it has.
    pub is_taken_back: bool,
    /// The person has deleted it, and it's still there. It stands here until they try it again or the message stands otherwise.
    pub stays: Option<Stays>,
    /// When it was sent, in words.
    pub time: String,
}

/// What the person can do about a message that couldn't be sent and that this phone's outbox doesn't have: another device has sent it.
///
/// **"Send again" and "Edit" are commands about the message,** by its [`id`](Person::id), as for one of this phone. The computer lets
/// go of the message first, and only then something happens. Until then the row says [`Own`] with
/// [`taking_back`](Own::taking_back), and when it comes to nothing, it's this row again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnRefused {
    /// Its words go as a new message of this phone. Not offered when the list has only the beginning of them, or when files belong to
    /// it, which are on the other device.
    SendAgain,
    /// The Fonso's model can't answer any more: the list of models opens. That changes nothing about the message.
    ChooseModel,
    /// Its words go into the field, in front of what stands there. Files don't come along. Not offered when the list has only the
    /// beginning of the words.
    Edit,
    /// It goes, by [`Event::TakesBack`](crate::Event::TakesBack) with the key of its row.
    Delete,
}

/// Why a message that the person has deleted is still there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stays {
    /// The Fonso has it already.
    HasArrived,
    /// It didn't work, and the message goes on waiting.
    StillWaits,
    /// The same, and no message can be taken back in this chat now.
    CannotBe,
}

/// How a message of the person stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// The computer has it, and the Fonso hasn't read it yet.
    Waiting,
    /// The Fonso has it.
    Sent,
    /// It couldn't be sent. The person can take it back ([`Event::TakesBack`](crate::Event::TakesBack)).
    Failed,
    /// Nobody can say whether it arrived. The person can take it back, too.
    Unknown,
}

/// A message of the person that hasn't reached the Fonso, as the outbox has it.
///
/// When the Fonso has it, the same row says [`Person`], with the same words and files.
#[derive(Clone, Debug, PartialEq)]
pub struct Own {
    /// The message, for whatever the person does with it.
    pub id: MessageId,
    /// The words.
    pub text: String,
    /// The Fonso's words that they quote.
    pub quote: Option<String>,
    /// What is attached.
    pub files: Vec<File>,
    /// What the row says and does while the message is still in the outbox.
    pub standing: MessageStanding,
    /// The `phone-probe` scripting tool reads the original reason codes here. Android renders `standing` instead.
    pub state: State,
    /// The computer on which the reason's action would be taken.
    pub help_on: Option<ComputerId>,
    /// The program card to show in place of the usual reason, when one can be read.
    pub program_card: Option<ProgramCard>,
    /// The person has taken it back while it waited at its computer, and nobody has said yet whether that has worked.
    pub taking_back: Option<TakingBack>,
    /// Whether to say so under it. Of several that wait alike only the last one does.
    pub shows_state: bool,
    /// What the shared account-wait rules say under it, when it needs an account.
    pub account_wait: Option<String>,
    /// The explanation stands below the row, not just behind the warning mark.
    pub shows_wait_strip: bool,
    /// The timed account or spending wait stands below the row without opening an action card.
    pub shows_wait_summary: bool,
    /// Edit or Delete first asks the computer to release the message.
    pub take_back_first: bool,
    /// Finish an interrupted Edit when the chat opens again.
    pub finish_edit: bool,
    /// Editing the words is the primary way to recover.
    pub edit_first: bool,
    /// A second copy may arrive if the person sends this again.
    pub warn_two_copies: bool,
    /// It has stopped because the Fonso's model can't answer any more, so beside the others there's the way to the list of models.
    pub offers_models: bool,
    /// When it was written, in words.
    pub time: String,
}

impl Own {
    /// Whether a command stands on the row now.
    pub fn offers(&self, wanted: chat_outbox::Command) -> bool {
        self.standing
            .buttons
            .iter()
            .any(|(command, _)| *command == wanted)
    }
}

/// Identifies the program that a computer couldn't use to receive a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramCard {
    /// The computer that refused it. It may not be the Fonso's current computer.
    pub computer: ComputerId,
    /// The program named in the refusal, if any.
    pub program: Option<String>,
    /// The program used by the refused chat.
    pub harness: String,
    /// A copy is installed but can't run.
    pub is_broken: bool,
    /// A retry can result in a fresh refusal for the same program.
    pub since: Millis,
}

/// A file with a message of the person.
#[derive(Clone, Debug, PartialEq)]
pub struct File {
    /// Its name.
    pub name: String,
    /// Its type, when it's known.
    pub mime: Option<String>,
    /// Its size.
    pub bytes: Option<u64>,
    /// How large it's drawn, for a picture or a video, so that its place can be kept before it's there.
    pub size: Option<(u32, u32)>,
    /// By which its picture is fetched from the computer.
    pub sha256: Option<String>,
    /// The phone's own copy, as long as the page knows it. It's shown until the computer's picture is there, so nothing
    /// blinks.
    pub own: Option<FileId>,
    /// How much of it the computer has, in bytes, while it's on its way there.
    pub sent: Option<u64>,
    /// What a tap on it opens. None when nobody can give it out: it has gone into the project as a file, or it's still on its way.
    pub opens: Option<Box<FileOpens>>,
}

/// What a tap on a file of a chat opens. **The screen only hands it back as it is.**
///
/// It doesn't name the computer, because the chat can have moved since the row was made. Whoever opens it asks where the chat is
/// at that moment ([`Chats::drawn_at`](crate::Chats::drawn_at)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileOpens {
    /// By what the computer knows it.
    pub by: FileKey,
    /// What the row calls it.
    pub name: Option<String>,
    /// Its type, when the row says it.
    pub mime: Option<String>,
}

/// By what a file of a chat is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileKey {
    /// The SHA-256 of its bytes: something that the person has sent or that a tool has returned.
    Checksum(String),
    /// The artifact as which the Fonso has sent it.
    Artifact {
        /// Its id.
        id: String,
        /// The stored message that sent it. A small picture of it is asked for with both.
        message: Option<String>,
    },
}

impl FileOpens {
    /// A file with this checksum, if there is one.
    pub(crate) fn sent(
        sha256: Option<&String>,
        name: &str,
        mime: Option<&String>,
    ) -> Option<Box<Self>> {
        Some(Box::new(Self {
            by: FileKey::Checksum(sha256?.clone()),
            name: Some(name.to_owned()).filter(|name| !name.is_empty()),
            mime: mime.cloned(),
        }))
    }

    fn weight(&self) -> usize {
        96 + self.name.as_ref().map_or(0, String::len)
    }
}

/// What the Fonso said to the person.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    /// The words.
    pub words: Written,
    /// They were sent as a message and stand in a bubble. Others stand on the page.
    pub bubble: bool,
    /// The person's words that they answer.
    pub quote: Option<String>,
    /// What they are about, when that isn't the chat itself.
    pub about: Option<String>,
    /// When they were said, in words. Empty while they are being written.
    pub time: String,
    /// How they arrive.
    pub flow: Flow,
}

/// The line of a stretch of work.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    /// What was done: "Read 3 files", "Ran 2 commands".
    pub done: Vec<String>,
    /// How many of its calls failed.
    pub failed: u32,
    /// How long it took, in words.
    pub took: String,
    /// From when to when it went on, in milliseconds since 1970, if it was long.
    pub from_to: Option<(i64, i64)>,
    /// What its results cost the Fonso, in tokens.
    pub tokens: Option<u64>,
    /// Whether its rows are shown under it.
    pub open: bool,
}

/// One call of a tool.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    /// What stands before it.
    pub sign: Sign,
    /// What it did it to: a file's name, a command.
    pub title: String,
    /// The quieter second part: a file's folder, an app's name.
    pub detail: String,
    /// The title is code.
    pub code: bool,
    /// A title that is too long is cut in its middle, so that its end stays.
    pub cut_middle: bool,
    /// How it stands.
    pub state: CallState,
    /// It failed.
    pub failed: bool,
    /// It ended without a result, rather than returning an error.
    pub unanswered: bool,
    /// Its result has left what the Fonso keeps in mind, or is about to.
    pub dropped: bool,
    /// What it has to say under its line: the question that it asked, the post that it wrote.
    pub body: Option<Written>,
    /// How long it took, in words.
    pub took: String,
    /// When it began, in milliseconds since 1970. Zero when it isn't running or the start isn't known.
    pub began: i64,
    /// How high the row is: its line, and the box below. **It stays for as long as the row is on the screen,** whatever comes meanwhile, and
    /// it's the same for the card and for the plain form.
    pub form: Form,
    /// How the tool's maker draws this call. `None` is the plain form, which everything else here is for. A card can leave parts of it
    /// to the plain form, too: the end of the line, and what stands below.
    pub card: Option<Arc<RowCard>>,
    /// The name with which its page is opened ([`StepAct::Open`](crate::StepAct::Open)). None when there is nothing to
    /// open: the call has no id, or its message has two with the same.
    pub call: Option<String>,
}

/// A message of a module that has a view of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    /// How it came, such as "Woken" and the time, when that is said.
    pub delivery: Option<(String, String)>,
    /// The message in its plain form.
    pub letter: Letter,
    /// How high the row is, as for a [`Call`].
    pub form: Form,
    /// How the module draws it. `None` is the plain form.
    pub card: Option<Arc<RowCard>>,
    /// The name with which its page is opened ([`StepAct::Open`](crate::StepAct::Open)).
    pub call: String,
}

/// A voice call with the Fonso that is over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceCall {
    /// "Call · 6 min".
    pub title: String,
    /// When it began, and what a tap opens, or why there's nothing to open.
    pub under: String,
    /// The name with which the page with the whole conversation is opened ([`StepAct::Open`](crate::StepAct::Open)). `None` when nothing of it was
    /// kept: then the row has no arrow.
    pub call: Option<String>,
}

/// How a call stands.
#[derive(Clone, Debug, PartialEq)]
pub enum CallState {
    /// It's over, and there's nothing more to say.
    Over,
    /// It runs.
    Runs,
    /// It runs on in the background.
    RunsBehind,
    /// It changed lines of a file.
    Changed {
        /// Lines that are new.
        added: u64,
        /// Lines that went.
        removed: u64,
    },
    /// It ended in a way that has a word.
    Ended(Remark),
}

/// A few words and what they mean.
#[derive(Clone, Debug, PartialEq)]
pub struct Remark {
    /// The words.
    pub text: String,
    /// What they mean.
    pub tone: Tone,
}

/// What a few words mean, for their color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Nothing much.
    Quiet,
    /// Ordinary words.
    Plain,
    /// It went well.
    Good,
    /// It waits, or needs a look.
    Careful,
    /// It went wrong.
    Bad,
    /// Another model has answered.
    Model,
}

/// A line of the app about the chat, or a module's own line to the Fonso.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// The module that said it. None for a line of the app.
    pub from: Option<String>,
    /// The line.
    pub text: String,
    /// What it means.
    pub tone: Tone,
    /// A second sentence.
    pub more: Option<String>,
    /// What somebody else said about it, and who. It stays folded until the person asks for it.
    pub said: Option<(String, String)>,
    /// When, in words.
    pub time: String,
}

/// Something that reached the Fonso or that it sent.
#[derive(Clone, Debug, PartialEq)]
pub struct Letter {
    /// Names it among those that came together.
    pub key: String,
    /// Who it's from.
    pub from: Who,
    /// Who it's to, when that is said.
    pub to: Option<Who>,
    /// What it's about: a room's name, the title of a piece of work.
    pub subject: Option<String>,
    /// What its words begin with, such as who wrote a post.
    pub lead: Option<String>,
    /// The words.
    pub words: Written,
    /// When, in words.
    pub time: String,
    /// It was sent as urgent.
    pub urgent: bool,
    /// How the thing ended that it's about.
    pub ended: Option<Remark>,
    /// How it stands now.
    pub status: Option<Remark>,
    /// Where a tap leads.
    pub opens: ArrivalOpens,
    /// The conversation a tap opens, if both Fonsos can be identified.
    pub peer: Option<PeerThread>,
}

/// A conversation linked from a message card. The chat supplies the first Fonso and computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerThread {
    /// The stable agent id of the other Fonso, not its display name.
    pub other: String,
    /// The peer message id to open at, if known.
    pub message: Option<String>,
}

/// Who has sent something or gets it.
#[derive(Clone, Debug, PartialEq)]
pub enum Who {
    /// A Fonso, by its name, and by its id when that is known.
    Fonso(String, Option<String>),
    /// A worker, by its kind.
    Worker(String),
    /// Something else: what it is, and its name.
    Other(String, Option<String>),
    /// An envelope with the complete notice in the letter itself, not a sender to open.
    Mail,
}

/// A question of the Fonso, to the person or to the Fonso that it reports to.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    /// Its id, with which its page is opened, also to read one that has ended or that went to another Fonso. `None` while nobody has said
    /// how it stands, or when its computer doesn't keep it any more: then a tap opens nothing.
    pub id: Option<String>,
    /// Whom the Fonso asks or has asked, over the question: "Asks you", "Asked you", "Asked Ada". An [earlier](Self::is_earlier) card is
    /// one line, and this is all of it, with the question: "Asked Ada: Which build?".
    pub heading: String,
    /// The question on one line, without the marks of its Markdown.
    pub question: String,
    /// The newer card of the same question stands further down, so this one is a quiet line, with the words of the
    /// [`heading`](Self::heading).
    pub is_earlier: bool,
    /// How many questions it holds, in words, when it's more than one.
    pub count: Option<String>,
    /// The answers, each with its own question for a form.
    pub answers: Vec<(Option<String>, String)>,
    /// Whether it waits for the person, when that is known. One that waits for another Fonso doesn't.
    pub waits: Option<bool>,
    /// How it stands, in words, when it has no answer. Empty when the heading has said all that is known.
    pub stands: String,
}

/// What the Fonso added to a question of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    /// The question's id.
    pub question: Option<String>,
    /// The words that were added.
    pub words: Option<Written>,
    /// The question itself, if the chat still has it.
    pub earlier: Option<String>,
}

/// A set of changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Changes {
    /// The repository.
    pub repo: String,
    /// Which change: "Commit 5d20c8a".
    pub change: String,
    /// Lines that are new.
    pub added: u64,
    /// Lines that went.
    pub removed: u64,
    /// The first files, each with a letter for what happened to it, its path, and its new and removed lines.
    pub files: Vec<(String, String, u64, u64)>,
    /// How many files aren't listed, in words.
    pub more: Option<String>,
    /// By which the changes themselves are read.
    pub artifact: Option<String>,
}

/// A picture, a video, a file or a link that the Fonso sent.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// The kind, as the service names it: `image`, `video`, `file`, `link`, or one that this app doesn't know.
    pub kind: String,
    /// What to call it.
    pub name: Option<String>,
    /// Its type.
    pub mime: Option<String>,
    /// Its size in bytes.
    pub bytes: Option<u64>,
    /// How large it's drawn, so that its place can be kept before it's there.
    pub size: Option<(u32, u32)>,
    /// How long a video is.
    pub length: Option<Millis>,
    /// Where a link leads.
    pub url: Option<String>,
    /// By which its bytes are read.
    pub artifact: Option<String>,
    /// What a tap on it opens. None for a link, which opens in the browser.
    pub opens: Option<Box<FileOpens>>,
    /// A few words of the app about it.
    pub note: Option<String>,
}

impl Row {
    /// How the text of this row arrives, for the kinds whose text can grow.
    pub fn flow(&self) -> Option<Flow> {
        match &self.says {
            Says::Words(Words { flow, .. })
            | Says::Aside { flow, .. }
            | Says::Thinking { flow, .. } => Some(*flow),
            _ => None,
        }
    }

    pub(crate) fn flow_mut(&mut self) -> Option<&mut Flow> {
        match &mut self.says {
            Says::Words(Words { flow, .. })
            | Says::Aside { flow, .. }
            | Says::Thinking { flow, .. } => Some(flow),
            _ => None,
        }
    }

    /// The words in blocks that can grow, which [`Change::Words`](super::Change::Words) goes on with.
    pub fn words(&self) -> Option<&Written> {
        match &self.says {
            Says::Words(Words { words, .. })
            | Says::Aside { words, .. }
            | Says::Thinking { words, .. } => Some(words),
            _ => None,
        }
    }

    /// Everything in it that a Fonso has written, also what doesn't grow: letters, answers, and what a call has given.
    pub fn all_words(&self) -> Vec<&Written> {
        match &self.says {
            Says::Arrivals { rows, .. } => rows.iter().map(|letter| &letter.words).collect(),
            Says::BetweenFonsos(letter) => vec![&letter.words],
            Says::Answer(answer) => answer.words.iter().collect(),
            Says::Call(call) => call.body.iter().collect(),
            _ => self.words().into_iter().collect(),
        }
    }

    pub(crate) fn words_mut(&mut self) -> Option<&mut Written> {
        match &mut self.says {
            Says::Words(Words { words, .. })
            | Says::Aside { words, .. }
            | Says::Thinking { words, .. } => Some(words),
            _ => None,
        }
    }

    /// The text that [`Change::Typed`](super::Change::Typed) adds to: what the person has written, or a line of the app.
    pub fn typed(&self) -> Option<&str> {
        match &self.says {
            Says::Person(Person { text, .. }) | Says::Note(Note { text, .. }) => Some(text),
            Says::Own(own) => Some(&own.text),
            _ => None,
        }
    }

    pub(crate) fn typed_mut(&mut self) -> Option<&mut String> {
        match &mut self.says {
            Says::Person(Person { text, .. }) | Says::Note(Note { text, .. }) => Some(text),
            Says::Own(own) => Some(&mut own.text),
            _ => None,
        }
    }

    /// About how many bytes it takes on its way to the screen.
    pub(crate) fn weight(&self) -> usize {
        let some = |text: &Option<String>| text.as_ref().map_or(0, String::len);
        let of_words = |words: &Written| {
            words
                .blocks
                .iter()
                .map(|its| its.block.weight())
                .sum::<usize>()
        };
        let opens = |opens: &Option<Box<FileOpens>>| opens.as_ref().map_or(0, |its| its.weight());
        let of_files = |files: &[File]| -> usize {
            let files = files.iter();
            files
                .map(|file| 96 + file.name.len() + opens(&file.opens))
                .sum()
        };
        let letter = |letter: &Letter| {
            128 + of_words(&letter.words) + some(&letter.subject) + some(&letter.lead)
        };
        // Its box has three lines at most, so its parts are few and short.
        let of_card = |card: &Option<Arc<RowCard>>| {
            card.as_ref().map_or(0, |card| {
                let end = card.end.as_ref().map_or(0, |end| end.parts.len());
                let below = card.below.as_ref().map_or(0, Vec::len);
                64 + card.title.len() + card.detail.len() + 200 * (end + below)
            })
        };
        64 + self.key.len()
            + match &self.says {
                Says::Person(person) => {
                    let stands = some(&person.says) + some(&person.why);
                    person.text.len() + some(&person.quote) + of_files(&person.files) + stands
                }
                Says::Own(own) => {
                    128 + own.text.len()
                        + some(&own.quote)
                        + some(&own.account_wait)
                        + of_files(&own.files)
                }
                Says::Words(words) => of_words(&words.words) + some(&words.quote),
                Says::Aside { words, .. } | Says::Thinking { words, .. } => of_words(words),
                Says::Stretch(stretch) => stretch.done.iter().map(|done| 8 + done.len()).sum(),
                Says::Call(call) => {
                    let body = call.body.as_ref().map_or(0, of_words);
                    let card = of_card(&call.card);
                    64 + call.title.len() + call.detail.len() + body + some(&call.call) + card
                }
                Says::Notice(notice) => {
                    letter(&notice.letter) + notice.call.len() + of_card(&notice.card)
                }
                Says::VoiceCall(call) => call.title.len() + call.under.len() + some(&call.call),
                Says::Note(note) => {
                    let said = note.said.as_ref();
                    note.text.len()
                        + some(&note.more)
                        + said.map_or(0, |(who, words)| who.len() + words.len())
                }
                Says::Arrivals { rows, .. } => rows.iter().map(letter).sum(),
                Says::BetweenFonsos(one) => letter(one),
                Says::Question(question) => {
                    let answers = question.answers.iter();
                    let answers = answers.map(|(asked, answer)| some(asked) + answer.len() + 8);
                    question.heading.len() + question.question.len() + answers.sum::<usize>()
                }
                Says::Answer(answer) => {
                    answer.words.as_ref().map_or(0, of_words) + some(&answer.earlier)
                }
                Says::Changes(changes) => changes.files.iter().map(|file| 24 + file.1.len()).sum(),
                Says::Pictures(pictures) => {
                    let names = pictures
                        .iter()
                        .map(|one| some(&one.name) + some(&one.url) + opens(&one.opens));
                    names.map(|names| 128 + names).sum()
                }
                Says::Now { doing } => some(doing),
            }
    }
}
