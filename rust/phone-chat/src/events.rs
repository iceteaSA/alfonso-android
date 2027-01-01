//! What goes in and what comes out.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

pub use alfonso_chat::chat_levels::{Level, View as Detail};
pub use alfonso_chat::list::follow::Failure;
use chat_outbox::{Message, MessageId};
use phone_display::{Found, Stored};
pub use phone_link::{ComputerId, Millis};
use serde_json::Value;

use crate::cards::CardJob;
use crate::open::{Ready, Recipe};
use crate::rows::{File, Key};
use crate::search::SearchAct;
use crate::step::StepAct;

/// Whose page it is: the id of a Fonso, or of a worker.
pub type PageId = Arc<str>;

/// A call or a watch of this crate. Numbers go up and are never used twice, so an answer to something that was given up
/// is told from the one that is waited for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub u64);

/// A session with a computer, by the number that the driver has given it. An order names the one that it's for, because
/// the session may change while the order is on its way.
pub type Session = u64;

/// The three clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// The clock by which the display draws its frames. It stands still while the phone sleeps and never goes back. Whatever
    /// this crate waits for is counted on it, and so is the pace of words.
    pub display: Millis,
    /// A clock that goes on while the phone sleeps, and never goes back. By it the shared rules know that a watch has been silent
    /// for too long.
    pub steady: Millis,
    /// The time of day, in milliseconds since 1970.
    pub real: i64,
}

/// Where a chat is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Address {
    /// The computer that has it. None while nobody knows. Then nothing is asked, and what is kept of it still shows.
    pub computer: Option<ComputerId>,
    /// The program that the session runs in.
    pub harness: String,
    /// The session.
    pub session: String,
}

/// Where a page should open, or where an open one should go.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Aim {
    /// Where the person left it, or at the newest message. The rule is in [`Place`].
    #[default]
    Usual,
    /// At one place, because the person has tapped an alert about it, or a link.
    At {
        /// The place.
        goal: Goal,
        /// When the alert was sent, in milliseconds since 1970, if there was one. An alert can be faster than its message. So as
        /// long as the chat has nothing that is newer than the alert, a message that isn't there is still on its way.
        sent: Option<i64>,
    },
    /// At the end, because the person has just sent something.
    End,
}

/// What a page can go to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Goal {
    /// A message, by its stored name.
    Message {
        /// Its name.
        message: String,
    },
    /// What a call has made: the call itself, or what the Fonso has sent the person with it. By its key, which is all that an alert
    /// about a message knows.
    Call {
        /// The key.
        key: String,
    },
}

/// A place on a page.
///
/// A chat opens, in this order: at the message of an alert that was tapped, or at the end after the person has sent
/// something; where the person left it, if that was less than an hour ago, in this run of the app, and not at the end,
/// and if the row is still there; else at the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// The newest message.
    End,
    /// This row.
    Row {
        /// The row.
        key: Key,
        /// How far its top is from the top of the screen, in the unit in which [`Event::Sees`] has said it.
        offset: i32,
    },
}

/// Where a page opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opens {
    /// The place.
    pub at: Place,
    /// Something new has come below it since the person left. The page doesn't go there by itself.
    pub has_news_below: bool,
}

/// A message of the person as the outbox has it, with what is known of its files.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnMessage {
    /// The message.
    pub message: Message,
    /// Its files, in their order, each with the phone's own copy.
    pub files: Vec<File>,
    /// The chat that has it or may have it, by [`Message::went_to`]. The chat on the page is asked about it, also when its Fonso has
    /// moved there since.
    pub went_to: Option<Address>,
    /// The person has sent it since the app has started, and from this chat. They wait for its answer.
    pub is_new: bool,
}

/// A selection on a live watch. Neither a default effort nor a temporary
/// fallback is a choice the person made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetrySelection<'a> {
    /// The provider's identifier.
    pub provider: &'a str,
    /// The model's identifier.
    pub model: &'a str,
    /// Only an explicit choice of effort.
    pub variant: Option<&'a str>,
    /// The tier on the chat, not on the running turn.
    pub service_tier: Option<&'a str>,
}

/// A refused entry from another device. Only an edit needs its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedElsewhere {
    /// The entry's refusal, never inferred from what the row says.
    pub refusal: chat_outbox::Unsent,
    /// All the words for an edit. A retry leaves them on the computer.
    pub edit: Option<String>,
    /// When it was sent, in milliseconds since 1970.
    pub written: Option<i64>,
    /// The chat that lists it. `None` while moving or if a quota refusal is only a saved copy.
    pub at: Option<Address>,
}

/// What the chat says of the outbox's messages, for [`chat_outbox::ChatShows`]. It comes only when one of them stands otherwise
/// than before, and only when its computer has said so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// Where the chat is.
    pub at: Address,
    /// The messages, and how each stands.
    pub messages: Vec<(MessageId, chat_outbox::Shows)>,
}

/// The work whose transcript a page shows.
#[derive(Clone, PartialEq, Eq)]
pub struct OfAWork {
    /// What it's called.
    pub title: String,
    /// The Fonso that has given it away, by its id. It's whom the worker asks, and among the commands of this Fonso's workers the
    /// computer lists those of the work.
    pub fonso: String,
}

/// Without the title, which is somebody's own words.
impl fmt::Debug for OfAWork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OfAWork(of {})", self.fonso)
    }
}

/// Something that has happened.
#[derive(Debug)]
pub enum Event {
    /// The app's language changed without closing the chat.
    Language(sentences::Language),
    /// The person opens a page. Another one that is open is left.
    Open {
        /// Whose page.
        page: PageId,
        /// Where its chat is. None while not even its session is known.
        at: Option<Address>,
        /// How much of the Fonso's work it shows.
        level: Level,
        /// Where it should open.
        aim: Aim,
    },
    /// The person opens the transcript of a work. Another page that is open is left. Where a transcript is never changes, but its computer
    /// can be paired or not: [`Moved`](Self::Moved) says that, too.
    OpenWork {
        /// The page. No Fonso has this id.
        page: PageId,
        /// What it's the transcript of.
        work: OfAWork,
        /// Where it is.
        at: Address,
        /// How much of the work it shows.
        level: Level,
        /// Where it should open.
        aim: Aim,
    },
    /// The answer to [`Order::Load`]: the kept chat, read by [`Recipe::read`], or none if there is nothing to use.
    Loaded {
        /// The order's number.
        number: Number,
        /// What was read.
        ready: Option<Box<Ready>>,
    },
    /// The person has gone to another place of the app, and no page of a chat is shown any more.
    ///
    /// **A page that only covers the chat isn't that:** see [`Covered`](Self::Covered).
    Left,
    /// Something lies over the shown chat, or nothing does any more: a picture, a file or a step that was opened from a row, or the
    /// search. The chat goes on under it and keeps its watch and its place. It's only drawn less often, because nobody looks: four
    /// times a second at most.
    Covered(bool),
    /// A chat is somewhere else: on another computer, in another harness, or in another session.
    Moved {
        /// Whose chat.
        page: PageId,
        /// Where it is now.
        at: Option<Address>,
    },
    /// There is a session with a computer, or none any more. Whatever was open in the last one is over without a report.
    Session {
        /// The computer.
        computer: ComputerId,
        /// The session.
        session: Option<Session>,
    },
    /// What the phone calls a computer. A chat names it when it says why nothing comes from there.
    ComputerName {
        /// The computer.
        computer: ComputerId,
        /// None when the current list of computers no longer names it.
        name: Option<Arc<str>>,
    },
    /// Whether a computer answers, as the keeper has decided. No Fonso of one that doesn't looks busy.
    Answers {
        /// The computer.
        computer: ComputerId,
        /// Whether it answers.
        answers: bool,
    },
    /// Whether a computer has said that it doesn't know this phone any more.
    RefusesPhone {
        /// The computer.
        computer: ComputerId,
        /// Whether it has said so. It's over when it lets the phone in again.
        refuses: bool,
    },
    /// A call was answered.
    Answer {
        /// The call.
        number: Number,
        /// The body, or why there is none.
        result: Result<Vec<u8>, Failure>,
    },
    /// A call got no answer in the time that its order has named, and the driver has ended it.
    TooSlow {
        /// The call.
        number: Number,
    },
    /// A call has surely never reached its service, and the driver has ended it.
    DidNotRun {
        /// The call.
        number: Number,
    },
    /// A watch stands.
    WatchStands {
        /// The watch.
        number: Number,
    },
    /// A watch has brought something.
    Notice {
        /// The watch.
        number: Number,
        /// The body.
        body: Vec<u8>,
    },
    /// A watch is over, or was refused.
    ///
    /// When it ended because the way to the service was lost, as when the service restarts, that is [`Failure::RouteDead`].
    WatchEnded {
        /// The watch.
        number: Number,
        /// How it ended.
        result: Result<(), Failure>,
    },
    /// The person wants to see more or less of the Fonso's work.
    Shows {
        /// The page.
        page: PageId,
        /// How much.
        level: Level,
    },
    /// The person has opened or closed a stretch of work.
    Folds {
        /// The page.
        page: PageId,
        /// The stretch's line.
        key: Key,
        /// Whether it's open now.
        open: bool,
    },
    /// What the person sees. Sent once for each screen that is scrolled, never for each frame.
    Sees {
        /// The page.
        page: PageId,
        /// What it is.
        window: Window,
    },
    /// The person's messages for this page's chat that the outbox has, all of them in their order. To be said each time that
    /// they change, and before the page is opened.
    Own {
        /// The page.
        page: PageId,
        /// The messages.
        messages: Vec<OwnMessage>,
    },
    /// The outbox sends nothing under these ids any more, because the messages have arrived, were deleted, or were sent again under
    /// another id. Give the stored ids before the first page opens. A refused entry under one of these ids is hidden and taken
    /// back from the computer.
    Settled(Vec<MessageId>),
    /// The complete set of pending replacements, by original chat and message id.
    RetryPairs(Vec<(Address, MessageId, MessageId)>),
    /// The session's current operation list permits or no longer permits retry.
    RetryAvailable {
        /// The paired computer.
        computer: ComputerId,
        /// The connection whose operation list this is.
        session: Session,
        /// Both retry and ordinary enqueue are permitted.
        offered: bool,
    },
    /// Whether this computer gives files to this phone now, and by which id the calls name it. To be said whenever any of it changes. On the
    /// page of a call only a file of the chat's own computer has a button.
    Files {
        /// The computer.
        computer: ComputerId,
        /// What it can do.
        reader: phone_display::FileReader,
    },
    /// Ask about the two ids of a replacement, including an entry outside the visible stretch.
    ReadRetry {
        /// The original chat, not a new one after a move.
        at: Address,
        /// The refused entry.
        previous: MessageId,
        /// The id reserved for this retry.
        replacement: MessageId,
    },
    /// The page that is open should go to this place: a hit of the search, an alert, a link. The page shows the stretch of the
    /// chat around it, reads on from there on both sides, and [`Batch::opens`](crate::Batch::opens) says where it is.
    /// [`Facts::looking`](crate::Facts::looking) says how that goes.
    LookFor {
        /// The page.
        page: PageId,
        /// The place.
        goal: Goal,
        /// When the alert about it was sent, as in [`Aim::At`].
        sent: Option<i64>,
    },
    /// "Back to newest messages": the page goes to the chat's end.
    ToEnd(PageId),
    /// The person takes back a message that couldn't be sent, or of which nobody knows whether it arrived. It's for a row that says
    /// [`Person`](crate::Says::Person), so this phone's outbox doesn't have the message. The row goes at once, and comes back when
    /// the computer refuses.
    ///
    /// Or they delete one that waits, when its row [offers](crate::Person::offers_delete) it. That row stays until the message is
    /// surely gone, and says in the meantime [that it's being taken back](crate::Person::is_taken_back), or
    /// [why it's still there](crate::Person::stays).
    TakesBack {
        /// The page.
        page: PageId,
        /// The message's row.
        key: Key,
    },
    /// Names of Fonsos, by their ids. None takes a name back.
    Names(Vec<(String, Option<String>)>),
    /// What waits for the person has changed, or was looked up for the questions that rows name. All of it comes at once, because a list
    /// that is there counts only with the questions that are in it.
    Waiting(Waiting),
    /// Which Fonso is called like this, for the names behind an `@`. None says that nobody is.
    Called(Vec<(String, Option<String>)>),
    /// The repository of the project that the page's Fonso works in, if there is one. With it, "PR 12" is a link.
    WorksOn {
        /// The page.
        page: PageId,
        /// The repository.
        repository: Option<Repository>,
    },
    /// Whether this Fonso still has the person's sleep hold after the last wake attempt. The screen can offer the same
    /// Wake tap as the page where the person sets up the Fonso.
    StillAsleep {
        /// The chat of the Fonso this wake was for.
        page: PageId,
        /// Whether to show the wake failure.
        still_asleep: bool,
    },
    /// The pieces of work that the app can show of the page's Fonso, by their ids. On the page of a call only these have a button. To be said
    /// whenever they change; [`Unknown::Work`] asks for them.
    Works {
        /// The page.
        page: PageId,
        /// The works.
        works: Arc<BTreeSet<String>>,
    },
    /// What `cache.db` has of the cards that the makers of the tools have drawn. To be said once, before the first page is opened.
    CardsFound(Found),
    /// What was read for [`CardJob::Read`], whatever of it was there.
    CardsRead(Box<Stored>),
    /// All Fonsos whose page the app can open, by their ids. To be said whenever they change. On the page of a tool's maker a tap can lead to
    /// what one of them and the Fonso of the chat have written to each other.
    Fonsos(BTreeSet<String>),
    /// The person does something on the page of one step of the work.
    Step(StepAct),
    /// The person does something in the search of the open chat.
    Search(SearchAct),
    /// The screen has lost this page and needs all of it.
    Lost(PageId),
    /// The app comes to the front. The shown chat is watched again, and goes on from what it holds.
    Front,
    /// The app goes to the back. No chat has a watch from now on. Android may stop the app any moment, so what isn't kept yet is
    /// given out now.
    Back,
    /// A computer isn't paired any more.
    Unpaired(ComputerId),
    /// The moment that [`Chats::wake_at`](crate::Chats::wake_at) has named has come.
    Tick,
}

/// The list of what waits for the person, as far as rows name questions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Waiting {
    /// Questions by their ids, and whether each is in the list. One whose answer is on its way from this phone counts as being in it: its
    /// computer can take it out of the list before the phone hears that the answer has arrived.
    pub questions: Vec<(String, bool)>,
    /// The computers whose whole list has come in this session and isn't just being read anew. For chats of others no question is read.
    pub lists: BTreeSet<ComputerId>,
}

/// What the person sees of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    /// The first visible row.
    pub first: Key,
    /// How far its top is from the top of the screen, in whatever unit the screen likes. It's only handed back.
    pub offset: i32,
    /// The last visible row.
    pub last: Key,
    /// The page stands at its end and follows it.
    pub is_at_end: bool,
    /// The person has moved the page, so nothing may do it any more.
    pub by_hand: bool,
}

/// Something to do.
#[derive(Debug)]
pub enum Order {
    /// Read what is kept of this chat, hand the bytes to [`Recipe::read`] on a thread that may take its time, and report
    /// [`Event::Loaded`]. Also when there is nothing, with none.
    Load {
        /// For the report.
        number: Number,
        /// What to read.
        recipe: Box<Recipe>,
    },
    /// Send a request.
    Ask {
        /// For the report.
        number: Number,
        /// To which computer.
        computer: ComputerId,
        /// In which session. When that is over, the order is void.
        session: Session,
        /// What.
        request: Request,
        /// How long the service may take. The driver measures it, because only there it is known whether a long answer is
        /// arriving just then.
        patience: Millis,
    },
    /// Nobody waits for this call any more. End it, or it would keep one of the few places for calls.
    Forget(Number),
    /// Open a watch.
    Watch {
        /// For the reports.
        number: Number,
        /// At which computer.
        computer: ComputerId,
        /// In which session.
        session: Session,
        /// The service.
        service: Service,
        /// The operation.
        operation: &'static str,
        /// Its parameters.
        params: Value,
    },
    /// Close a watch.
    Close(Number),
    /// Keep this of a chat.
    Keep(Kept),
    /// Something for the two tables with the cards of the tools.
    Cards(CardJob),
}

/// A call to a computer. [`Event::Answer`] brings the body of its answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    /// The service.
    pub service: Service,
    /// The operation.
    pub operation: &'static str,
    /// Its parameters.
    pub params: Value,
}

/// A service of a computer that chats ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Service {
    /// It knows which runner a session has.
    Entorhinal,
    /// It serves the chats. In front of the person it's called "Chat Views".
    Occipital,
    /// It runs the commands of the Fonsos (`aft`). In front of the person it's called "Agent Foundational Toolkit".
    CodeTools,
    /// It keeps the questions of the Fonsos.
    Prefrontal,
    /// It finds messages by their words. In front of the person it's called "Magic Context".
    MagicContext,
}

/// What is to be kept of one chat, or that nothing is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// Whose chat.
    pub page: PageId,
    /// Which chat.
    pub at: Address,
    /// Its bytes, at most about 512 KB. None deletes what is kept: no app may read this chat any more.
    pub bytes: Option<Vec<u8>>,
}

/// What a chat has heard of its computer, for the keeper of the connections.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Life {
    /// An answer or a notice has come. The computer is there.
    Heard(ComputerId),
    /// A request has been open for ten seconds, or ten more, and nothing has come from the computer meanwhile. Or the Fonso
    /// of the open chat works, and nothing has come for as long. The link should be checked.
    Waits(ComputerId),
}

/// A piece of code whose colors somebody has to work out, for [`Chats::colored`](crate::Chats::colored).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToColor {
    /// Goes back with the colors.
    pub number: Number,
    /// The word that stands behind the first fence. It can be one that isn't a language.
    pub language: String,
    /// The code, as far as the row has it.
    pub text: String,
}

/// Something that a row or the page of a call names and that nobody has told yet. What rows name is said once.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unknown {
    /// The name of the Fonso with this id.
    Name(String),
    /// Whether the question with this id waits for the person. Whoever is asked goes on telling it, with [`Event::Waiting`].
    Ask(String),
    /// Which Fonso is called like this, in small letters.
    Called(String),
    /// The pieces of work of the page's Fonso: the page of an open call names one that isn't among the [known ones](Event::Works). It's said
    /// once for each opening of such a page, and until somebody answers, the page has no button for the work.
    Works,
}

/// A repository of a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository {
    /// Such as `github.com`.
    pub host: String,
    /// The account or organization.
    pub owner: String,
    /// The repository's name.
    pub name: String,
}

/// What an event leads to.
#[derive(Debug, Default)]
pub struct Output {
    /// What to do, in this order.
    pub orders: Vec<Order>,
    /// For the keeper of the connections.
    pub signs: Vec<Life>,
    /// What nobody has told yet, each with the page whose rows name it.
    pub unknown: Vec<(PageId, Unknown)>,
    /// What the outbox has to hear of its messages, in this order.
    pub shown: Vec<Shown>,
    /// Whether messages that wait in a chat can be taken back, for [`chat_outbox::Event::ChatTakesBack`]. It comes before what is
    /// [`shown`](Self::shown) of them, once for each time that the chat's watch is opened, and when it changes.
    pub gives_back: Vec<(Address, bool)>,
    /// Whether a message to a chat can join the turn that is running. It's said when it's known and when it changes.
    pub steers: Vec<(PageId, bool)>,
    /// Lines for the record. They name sessions and codes and never hold what somebody has written.
    pub log: Vec<String>,
}

/// Why a service has refused something, in its own words.
pub fn refused(
    code: impl Into<String>,
    message: impl Into<String>,
    detail: Option<Value>,
) -> Failure {
    Failure::Refused {
        code: code.into(),
        message: message.into(),
        detail,
    }
}
