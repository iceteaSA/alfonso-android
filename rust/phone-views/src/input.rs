//! What goes in and what comes out beside the rows.

use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

use chat_outbox::{Message, RoomShows};
use phone_merge::{BoxId, ComputerKey, FonsoId, Millis, QuestionId, RoomId, SavedMemory};
use phone_rooms::{MarkRead, Ticket};
use phone_wire::{Json, ReadMark};

pub use phone_merge::Now;

use crate::details::{HistoryAsk, HistoryAsked, HistoryNews, HistorySaid, OnDetails};
use crate::faces::NewFace;
use crate::filter::FilterValue;
use crate::home::Unsent;
use crate::room::{KeptRoom, OnRoom, RoomHears, RoomSaid};
use crate::{
    bell::{OfTheAccount, WaitsKey},
    settled::Settled,
};

/// A computer that the person has paired with this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedComputer {
    /// What the computer is known by.
    pub key: ComputerKey,
    /// The name the person sees.
    pub name: String,
    /// What the place service calls it, and every other computer. It comes with the pairing or with the first hello after it and never changes
    /// until the next pairing. An older computer has none.
    ///
    /// **Two can have the same,** after a restore from a backup or because somebody has taken one of them over. Then it names neither of them.
    pub box_id: Option<BoxId>,
}

/// Whether a computer can be talked to. The caller decides it; here it's only shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// It answers.
    Answering,
    /// Nobody can say yet whether it will answer: the first seconds after a start or a long absence. It can also last for
    /// minutes, when the computer is there and none of its services has said anything yet.
    Connecting {
        /// When it has answered last, in Unix milliseconds. `None` if it never has.
        last_answer: Option<Millis>,
    },
    /// It doesn't answer. What it said last stays on the page.
    Silent {
        /// When it has answered last, in Unix milliseconds. `None` if it never has.
        last_answer: Option<Millis>,
        /// A more specific explanation, shown on the computer's own page.
        reason: SilentReason,
    },
    /// One of its services, or the whole computer, is being updated and will be back within two minutes. The computer is
    /// there, so what it said last still counts, but nobody can say what its Fonsos do right now.
    Updating,
    /// It doesn't accept this phone any more, and waiting won't change that. What it said last stays on the page.
    Refused {
        /// When it has answered last, in Unix milliseconds. `None` if it never has.
        last_answer: Option<Millis>,
    },
    /// The phone no longer has a pairing for this computer in this account.
    NotPaired {
        /// When it has answered last, in Unix milliseconds. `None` if it never has.
        last_answer: Option<Millis>,
    },
    /// It and this app can't talk to each other until one of the two is updated, and then it answers by itself again. What it
    /// said last stays on the page. "Update the app to use this computer", or "Update CortexKit on studio".
    TooOld {
        /// Which one needs the update.
        older: Older,
        /// When it has answered last, in Unix milliseconds. `None` if it never has.
        last_answer: Option<Millis>,
    },
}

impl Reach {
    /// Silence without a more specific explanation.
    pub const fn silent(last_answer: Option<Millis>) -> Self {
        Self::Silent {
            last_answer,
            reason: SilentReason::NoAnswer,
        }
    }
}

/// What the phone can say about a computer that isn't answering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SilentReason {
    /// No more specific explanation is known.
    NoAnswer,
    /// The phone couldn't set up a session, for example because the pairing store couldn't be read.
    Failed,
    /// The computer's address has been closing the connection without a reply.
    MayBeUnpaired,
    /// The account connection was down, so the phone couldn't ask for a route.
    AccountUnreachable,
}

/// Which of two sides that can't talk to each other is the older one, and so the one that needs an update.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Older {
    /// This app.
    ThisApp,
    /// The other side: a computer, or the account's service.
    TheOther,
}

/// One of the things that a computer is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    /// Who the Fonsos are: `agent.fleet_identity`.
    Names,
    /// Which computer each Fonso is on: `agent.where_many`.
    Places,
    /// What the Fonsos do: `fleet.status` and `fleet.status_watch`.
    Fleet,
    /// The questions that wait: `ask.list_pending_for_user` and `ask.watch_pending_for_user`.
    Questions,
    /// The approvals that wait: `consent.list_pending` and `consent.watch_pending`.
    Approvals,
    /// The rooms: `rooms.list_for_user` and `rooms.watch_for_user`.
    Rooms,
}

impl Part {
    /// All of them.
    pub const ALL: [Self; 6] = [
        Self::Names,
        Self::Places,
        Self::Fleet,
        Self::Questions,
        Self::Approvals,
        Self::Rooms,
    ];
}

/// Names one reading of a part. [`Views::begin`](crate::Views::begin) makes it, and it's given back with the answer.
///
/// Each page of a list that comes in pages belongs to the same reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    pub(crate) number: u64,
    pub(crate) mark: Option<ReadMark>,
}

/// What a reading that has just begun has to ask for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Begun {
    /// To be given back with the answer.
    pub asked: Asked,
    /// Names what is held already. Send it along if there is one, and a computer where nothing has changed answers with
    /// a few bytes. It's `token` for the names and the fleet, and `if_revision` for the approvals.
    pub if_revision: Option<String>,
    /// For [`Part::Places`] the Fonsos to ask about: all that any computer lists by name. Empty while no names were read
    /// yet, and then there is nothing to ask. The computers take at most 64 in one call, so the caller cuts them into
    /// calls and gives all answers back together. Always empty for the other parts.
    pub fonsos: Vec<FonsoId>,
}

/// Names one reading of a board. [`Views::begin_board`](crate::Views::begin_board) makes it, and it's given back with the
/// answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardAsked {
    pub(crate) number: u64,
    pub(crate) version: Option<Arc<str>>,
    /// When it began, by the time of day.
    pub(crate) at: Millis,
    /// See [`BoardSeen::row`].
    pub(crate) row: Option<Millis>,
}

impl BoardAsked {
    /// Names the board that is held, as `ifVersion`. Send it along if there is one, and a computer where nothing has
    /// changed answers with a few bytes.
    pub fn if_version(&self) -> Option<&str> {
        self.version.as_deref()
    }
}

/// What has happened to one board on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardNews {
    /// Its watch has sent something. [`Output::board`] says what follows from it.
    Notice {
        /// When the watch was opened, by the time of day.
        opened_at: Millis,
        /// See [`Over`](Self::Over).
        lived_until: Option<Millis>,
        /// The notice as it came.
        body: Vec<u8>,
    },
    /// An answer to a reading has come.
    Answer {
        /// The reading.
        asked: BoardAsked,
        /// The answer as it came.
        body: Vec<u8>,
    },
    /// A reading has brought nothing, and is tried again. The end of a session isn't meant.
    Failed,
    /// The same, because the board is larger than the phone takes.
    TooLarge,
    /// The computer doesn't offer boards, or not to this phone.
    NotOffered,
    /// Its watch stands, and has surely stood until this moment. To be said before the app leaves the front and before the
    /// Fonso may be found on another computer. The page says until when the board was right, and nobody else knows it.
    Stands {
        /// The time of day.
        lived_until: Millis,
    },
    /// Its watch doesn't stand any more.
    Over {
        /// The time of day until which it has surely stood. `None` when nobody can say: a phone that wakes up after an
        /// hour finds a dead watch and doesn't know since when.
        lived_until: Option<Millis>,
    },
}

/// What a notice or an answer about a board was worth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardSaid {
    /// Nothing has to be read because of it.
    Right,
    /// The board that is held isn't what the computer has now.
    MustBeRead,
    /// It can't be used. The board has to be read, for the first time or once more. The text is one line for the record. It
    /// names members and positions, and never quotes what was sent.
    Unreadable(String),
}

/// What is written of a board beside the board itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardSeen {
    /// The time of day until which it was surely so.
    pub at: Millis,
    /// When the board had last changed by its row of the fleet, as that stood when the board was asked for. When the row
    /// has another number, the board has changed. It's by the computer's clock, so it's only ever compared with another
    /// one like it.
    pub row: Option<Millis>,
    /// The higher, the later its page was shown or it was read. The lowest goes first when there are too many.
    pub used: i64,
}

/// A board on the disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptBoard {
    /// The computer that has sent it.
    pub computer: ComputerKey,
    /// The Fonso.
    pub fonso: FonsoId,
    /// Its version, if it has one.
    pub version: Option<String>,
    /// The answer as it came.
    pub body: Vec<u8>,
    /// What is known about it.
    pub seen: BoardSeen,
}

/// One thing that has happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    /// What language the app's chosen resources use.
    Language(phone_causes::Language),
    /// The paired computers in the order of pairing: at the start, before everything else, and after each change. What
    /// is known from a computer that isn't in the list any more is gone at once.
    Computers(Vec<PairedComputer>),
    /// What the disk has kept of a computer: a body from [`StoreAction::Part`]. It's ignored once the computer has
    /// answered this part itself.
    Restored {
        /// The computer.
        computer: ComputerKey,
        /// The part. Questions and approvals are never on the disk, and are ignored here.
        part: Part,
        /// The body as it was stored.
        body: Vec<u8>,
        /// When the computer had answered last, in Unix milliseconds.
        last_answer: Millis,
    },
    /// What the disk has kept of a board, from [`StoreAction::Board`] and [`StoreAction::BoardSeen`].
    RestoredBoard(KeptBoard),
    /// The page of this Fonso is shown from now on, or that of none. It counts as looked at, which one that is only
    /// [passed](DockCommand::Passes) doesn't.
    Shown(Option<FonsoId>),
    /// Whether the page of the dock's filter is shown.
    ShownFilter(bool),
    /// Something has happened to the board of a Fonso.
    Board {
        /// The computer that it happened on.
        computer: ComputerKey,
        /// The Fonso.
        fonso: FonsoId,
        /// What it is.
        news: BoardNews,
    },
    /// The session with a computer is over, and with it the watches of all boards there.
    BoardsOver {
        /// The computer.
        computer: ComputerKey,
        /// See [`BoardNews::Over`].
        lived_until: Option<Millis>,
    },
    /// What the disk has kept of a room, from [`StoreAction::Room`] and [`StoreAction::RoomUsed`].
    RestoredRoom(KeptRoom),
    /// The page of this room is shown from now on, or that of none.
    ShownRoom(Option<RoomId>),
    /// The person has done something in the room that is shown.
    OnRoom(OnRoom),
    /// Something has come of a watch or a question of a room.
    Room {
        /// The room.
        room: RoomId,
        /// The watch or the question.
        ticket: Ticket,
        /// What has come. [`Output::room`] says what that was worth.
        hears: RoomHears,
    },
    /// Read once more who is in the room that is shown, and how it stands. For a change of the person whose end isn't known. Nothing
    /// happens if another room is shown by now.
    LookAtRoom {
        /// The room.
        room: RoomId,
        /// Higher each time. [`OpenRoom::looked`](phone_rooms::OpenRoom::looked) has it once an answer is here that was asked for after
        /// this.
        mark: u64,
    },
    /// All posts that the outbox has now, for whichever room.
    Posts(Vec<Message>),
    /// Presentation facts that can change the words of a pending post.
    OutboxWords(phone_causes::outbox::Words),
    /// The person has tapped that they agree to a post, or that has come to nothing. When it's done, the room shows it.
    Agrees {
        /// The room.
        room: RoomId,
        /// The post's number.
        seq: u64,
        /// `false` when it was refused, or when nobody can say what became of it.
        is_under_way: bool,
    },
    /// The draft in the field of this room answers the post with this number now, or none. As the draft was read, kept or sent last.
    Answers {
        /// The room.
        room: RoomId,
        /// The post's number.
        seq: Option<u64>,
    },
    /// A computer has answered a [`MarkRead`] with this body.
    ReadIsTold(Vec<u8>),
    /// A computer has refused a [`MarkRead`] for this room for good.
    ReadIsRefused(RoomId),
    /// The person has read all notices of this computer with one tap, or this is what has become of that.
    NoticesRead(ComputerKey, NoticesRead),
    /// The page of this Fonso's history is shown from now on, or that of none.
    ShownDetails(Option<FonsoId>),
    /// The person has done something on that page.
    OnDetails(OnDetails),
    /// Something has come of a question about a history.
    History {
        /// The computer that was asked.
        computer: ComputerKey,
        /// The question.
        asked: HistoryAsked,
        /// What has come of it. [`Output::history`] says what that was worth.
        news: HistoryNews,
    },
    /// An answer has come.
    Answer {
        /// The computer.
        computer: ComputerKey,
        /// The part.
        part: Part,
        /// The reading it belongs to. Only the last one begun for a part counts.
        asked: Asked,
        /// The answer as it came. For places one body for each call that the Fonsos were cut into, for everything else
        /// exactly one.
        bodies: Vec<Vec<u8>>,
    },
    /// No answer will come to this reading.
    Failed {
        /// The computer.
        computer: ComputerKey,
        /// The part.
        part: Part,
        /// The reading.
        asked: Asked,
    },
    /// A watch has sent something.
    ///
    /// For names and places it's no more than a hint that they have to be read again. Its rows aren't used, because a
    /// reading that began before it could end after it and bring back the older state.
    Notice {
        /// The computer.
        computer: ComputerKey,
        /// The part that is watched.
        part: Part,
        /// The notice as it came.
        body: Vec<u8>,
    },
    /// A computer can be reached now, or can't any more.
    Reach {
        /// The computer.
        computer: ComputerKey,
        /// What holds from now on.
        reach: Reach,
    },
    /// Whether the phone itself has no network. It's one fact beside the rows and changes none of them.
    Offline(bool),
    /// The rows of these Fonsos show other faces from now on. Give all that are known at the same time together, because the
    /// pages are made anew for each input.
    Faces(Vec<NewFace>),
    /// How the person's messages stand that haven't left the phone for sure: all Fonsos that have some, each time that it
    /// changes.
    Unsent(HashMap<FonsoId, Unsent>),
    /// Failures already seen in the chat, named by the computer's timestamp.
    SeenFailures(Vec<(FonsoId, Millis)>),
    /// The person has done something with the dock.
    Dock(DockCommand),
    /// The person has chosen the order of the bell.
    BellOrder(BellOrder),
    /// Whether the bell lists this computer when it doesn't answer, or when its lists can't be read. The caller keeps it, and gives
    /// it back after a start as [`Saved::quiet`].
    Alerts {
        /// The computer. Nothing happens if it isn't paired.
        computer: ComputerKey,
        /// It's listed from now on.
        on: bool,
    },
    /// What waits at the account's service, which is no computer. Until this is said, the bell counts nothing there and lets it
    /// keep nobody from saying that nothing waits.
    Account(OfTheAccount),
    /// What waits at the pages of features: always all of it.
    AtFeatures(Vec<WaitsKey>),
    /// What has actually been shown of reviews and attachment versions in this account.
    ReviewSeen(Option<std::sync::Arc<crate::ReviewSeen>>),
    /// What was settled from this phone, the whole of it. No page shows these versions any more, whatever the lists of the
    /// computers still say.
    Settled(Settled),
    /// The app has come back to the front.
    Front {
        /// How long it was away.
        away: Millis,
    },
    /// The app is about to leave the front. All that isn't on the disk yet is handed out for it now, because Android can
    /// end the app at any time from here on.
    Leaving,
    /// The moment of [`Output::wake_at`] has come, or the phone's time of day was changed.
    Tick,
}

/// How far it is that all notices of a computer were read. See [`BellFacts::notices`](crate::BellFacts::notices).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticesRead {
    /// They count as read here, and the computer hasn't heard it.
    Here,
    /// The computer has done it. The number that it says after this counts again.
    Heard,
    /// It has refused, or can't hear it any more. The number that it said last counts again.
    NotAtAll,
}

/// What the person does with the dock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DockCommand {
    /// `true` when a finger is put on it, `false` when it leaves.
    Touched(bool),
    /// This Fonso has just come into the middle, and the thumb may go on. To be said for each one, however fast they go by.
    ///
    /// Its page is there at once, as the phone has it. Nothing is asked for and nothing is written. When it has stood in the middle for
    /// 300 ms, it's the chosen one, and its board is brought up to date.
    Passes(FonsoId),
    /// The person has picked a Fonso, for example by a tap on an alert. It's the chosen one at once. The dock shows it also when its
    /// filter would hide it, for as long as it's the chosen one.
    Chosen(FonsoId),
    /// The person chooses something in the filter of the dock, or takes it out again.
    Filter {
        /// What.
        value: FilterValue,
        /// Whether it's chosen from now on.
        is_chosen: bool,
    },
    /// Nothing is chosen in the filter any more.
    ClearFilter,
}

/// Which end of the time the bell begins with. Whatever stops a Fonso comes first in both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BellOrder {
    /// What has waited longest comes first.
    #[default]
    OldestFirst,
    /// What came last comes first.
    NewestFirst,
}

/// A page that rows are made for.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ViewId {
    /// The home page.
    Home,
    /// The bell.
    NeedsYou,
    /// The filter of the dock. It has news only while it's [shown](Input::ShownFilter), and begins with all rows each time.
    Filter,
    /// The page of this Fonso. Only the one that is [shown](Input::Shown) has any news, and it begins with all rows each
    /// time it's shown.
    Fonso(FonsoId),
    /// The page of this Fonso's history. Only the one that is [shown](Input::ShownDetails) has any news, and it begins with
    /// all rows each time it's shown.
    Details(FonsoId),
    /// The list of rooms.
    Rooms,
    /// One room. Only the one that is [shown](Input::ShownRoom) has any news, and it begins with all rows each time it's
    /// shown.
    Room(RoomId),
}

/// What the caller has to do after an input. Everything in it is about the moment after that input; nothing has to be
/// kept from an earlier one except [`store`](Self::store), which names each thing once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    /// The pages that have something for [`Views::take`](crate::Views::take).
    pub changed: Vec<ViewId>,
    /// What has to be read, because what is held can't go on from here: a notice was lost or was only a hint, or the
    /// last try has failed.
    ///
    /// A part stays in this list until a reading that began late enough has been answered, except while such a reading
    /// is under way. So the caller begins a reading of whatever stands here, and may wait as long as it sees fit: this
    /// says *what*, not *when*. For [`Part::Fleet`] it may open the watch anew instead.
    ///
    /// What the caller has never asked for isn't in it, because it begins with everything anyway. Only the places can
    /// come unasked, when the names have brought a Fonso that no question about places has named.
    pub read_anew: Vec<(ComputerKey, Part)>,
    /// The answer has more pages. Ask for the one that this names, and give it back with the same [`Asked`].
    pub next_page: Vec<(ComputerKey, Part, Asked, Json)>,
    /// The answer or notice of this input can't be used as a whole. What has to be read because of it is in
    /// [`read_anew`](Self::read_anew) as well.
    ///
    /// Single rows that can't be read aren't meant: they are on the page. A notice about names or places is never here,
    /// because it's only a hint and nobody looks into it. Neither is an answer that nobody waits for any more, nor a body
    /// from the disk.
    pub unreadable: Vec<Unread>,
    /// This computer has just sent another list of names than before. A Fonso can have the picture now that the computer
    /// didn't have yesterday, so it may be asked for pictures again.
    pub new_names: Option<ComputerKey>,
    /// What the notice or answer about a board was worth. `None` for every other input.
    pub board: Option<BoardSaid>,
    /// The same for [`Input::History`].
    pub history: Option<HistorySaid>,
    /// Questions about a history that have to be asked at once, each by itself: somebody has touched something, or the
    /// answer that has just come leaves one work unclear.
    pub asks: Vec<HistoryAsk>,
    /// What the notice or answer of a room was worth. `None` for every other input.
    pub room: Option<RoomSaid>,
    /// What the outbox has to hear, because a room shows it. Nothing while it has no post for that room.
    pub room_shows: Vec<RoomShows>,
    /// How far the person has read a room, for this computer. It only has to hear it some time.
    pub read: Vec<(ComputerKey, MarkRead)>,
    /// What belongs on the disk. Nothing here has to be written before anything else happens.
    pub store: Vec<StoreAction>,
    /// When [`Input::Tick`] is due although nothing happens, on the clock [`Now::steady`].
    pub wake_at: Option<Millis>,
}

/// An answer or a notice that can't be used as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// The computer that sent it.
    pub computer: ComputerKey,
    /// The part it's about.
    pub part: Part,
    /// What it was.
    pub kind: UnreadKind,
    /// What is wrong, in one line for the record. It names fields and positions, and never quotes what was sent.
    pub reason: String,
}

/// What it was that can't be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnreadKind {
    /// The answer to a reading. That reading has failed.
    Answer,
    /// A notice of a watch. It counts as lost.
    Notice,
}

/// Something to be written. Each replaces what was written before under the same name.
#[derive(Clone, Debug, PartialEq)]
pub enum StoreAction {
    /// What a computer said last about a part. Give it back after a start with [`Input::Restored`].
    Part {
        /// The computer.
        computer: ComputerKey,
        /// The part. Never the questions or approvals.
        part: Part,
        /// The body.
        body: Vec<u8>,
    },
    /// When a computer has answered last, in Unix milliseconds. It comes with a written part and when the app leaves the
    /// front. When the app is ended without that, the moment on the disk is older than the truth, but never newer.
    LastAnswer {
        /// The computer.
        computer: ComputerKey,
        /// The moment.
        at: Millis,
    },
    /// The computer isn't paired any more. Everything of it has to go.
    Forget(ComputerKey),
    /// See [`Saved::memory`].
    Memory(SavedMemory),
    /// See [`Saved::dock`] and [`Saved::chosen`].
    Dock {
        /// The Fonsos from left to right.
        order: Vec<FonsoId>,
        /// The one in the middle.
        chosen: Option<FonsoId>,
    },
    /// See [`Saved::bell_order`].
    BellOrder(BellOrder),
    /// See [`Saved::filter`].
    DockFilter(BTreeSet<FilterValue>),
    /// The last board of a Fonso. It takes the place of any other board of this Fonso, also of one from another computer.
    /// Give it back after a start with [`Input::RestoredBoard`].
    Board(KeptBoard),
    /// The board that was written last is still the right one, and more is known about it now. It comes when the app leaves
    /// the front.
    BoardSeen {
        /// The computer that the board is from.
        computer: ComputerKey,
        /// The Fonso.
        fonso: FonsoId,
        /// What is known.
        seen: BoardSeen,
    },
    /// The board of this Fonso has to go.
    ForgetBoard(FonsoId),
    /// The newest events of a room. They take the place of any others of this room. Give them back after a start with
    /// [`Input::RestoredRoom`].
    Room(KeptRoom),
    /// The room was opened once more, and what was written last is still right.
    RoomUsed {
        /// The room.
        room: RoomId,
        /// See [`KeptRoom::used`].
        used: i64,
    },
    /// What is kept of this room has to go.
    ForgetRoom(RoomId),
}

/// What the disk has kept beside the parts of the computers. [`Default`] the very first time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    /// What the merge of several computers has to remember.
    pub memory: SavedMemory,
    /// The dock from left to right.
    pub dock: Vec<FonsoId>,
    /// The Fonso that was chosen.
    pub chosen: Option<FonsoId>,
    /// The person's order of the bell.
    pub bell_order: BellOrder,
    /// What the person has chosen in the filter of the dock.
    pub filter: BTreeSet<FilterValue>,
    /// The computers that the bell never lists as silent or unreadable, because the person has said so with [`Input::Alerts`].
    pub quiet: Vec<ComputerKey>,
}

/// Which paired computer has each thing. See [`Views::whereabouts`](crate::Views::whereabouts). What isn't on a paired
/// computer, or nobody knows where, isn't in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Whereabouts {
    /// The Fonsos.
    pub fonsos: HashMap<FonsoId, ComputerKey>,
    /// The questions that wait.
    pub questions: HashMap<QuestionId, ComputerKey>,
    /// The rooms, each with the computer that serves it. Several can have the same room.
    pub rooms: HashMap<RoomId, ComputerKey>,
}
