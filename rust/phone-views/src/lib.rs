//! Finished rows for the home page and the bell, made of what several computers said.
//!
//! A person's Fonsos run on one or more computers, and each computer tells the phone what it knows. This crate holds
//! what every one of them said last. [`phone_wire`] reads the answers, [`phone_merge`] makes one list out of them, and
//! this crate turns that list into rows that a screen only has to draw. The screen never asks what an answer means.
//!
//! It has no connection, clock, file or thread. Its caller has them, and works through this circle:
//!
//! 1. Make [`Views`] with what the disk has kept, and [`handle`](Views::handle) the paired computers and their parts from
//!    the disk. The pages are complete now, before any connection exists.
//! 2. When a computer can be reached, open its watches, each with its [`cursor`](Views::cursor), and read the parts. Call
//!    [`begin`](Views::begin) before each reading, and give its [`Asked`] back with the answer.
//! 3. Give everything that happens to [`handle`](Views::handle) and do what its [`Output`] says: read a part anew, ask for
//!    another page, write something, come back at a certain time.
//! 4. When a page has changed and the screen can take it, fetch a [`Batch`] with [`take`](Views::take).
//!
//! # The page of one Fonso
//!
//! It shows more than the lists have: the Fonso's board, which its computer gives for each Fonso alone. So while that page
//! is open there is one more circle:
//!
//! 1. Say with [`Input::Shown`] whose page it is. The page is complete at once, with the board as the phone has it.
//! 2. Watch the board on the computer that [`computer_of`](Views::computer_of) names, and look there again after each input:
//!    a Fonso moves. Give each notice to [`handle`](Views::handle). It names a version, and [`Output::board`] says whether
//!    that board is held already or has to be read.
//! 3. Call [`begin_board`](Views::begin_board) before each reading, and give its [`BoardAsked`] back with the answer.
//! 4. Say when a watch is over, and until when it surely stood ([`BoardNews::Over`], [`BoardNews::Stands`],
//!    [`Input::BoardsOver`]). The page says how old the board is, and only the caller can know that.
//!
//! While the dock moves, say with [`DockCommand::Passes`] who is in the middle. The page is there at once, too, and none of the steps
//! above follows from it. [`Input::Shown`] comes when the thumb rests.
//!
//! # The page of a Fonso's history
//!
//! It's read while it's shown, and never watched:
//!
//! 1. Say with [`Input::ShownDetails`] whose page it is. What the phone still has of it is there at once.
//! 2. Now and then, ask what [`newest_history`](Views::newest_history) gives, and sooner when
//!    [`history_is_outdated`](Views::history_is_outdated).
//! 3. Give whatever comes of each question to [`handle`](Views::handle) with [`Input::History`], and ask what
//!    [`Output::history`] and [`Output::asks`] name.
//!
//! # One room
//!
//! 1. Say with [`Input::ShownRoom`] which room is shown. What was kept of it is there at once.
//! 2. Look after each input at the [rooms that are open](Views::open_rooms): each is read from its
//!    [computer](Views::computer_of_room), and [`room_needs`](Views::room_needs) says whether it needs another watch or has a
//!    question. A room stays open for 15 seconds after the person has left it.
//! 3. Just before a watch is opened take it from [`watch_room`](Views::watch_room), and a question from
//!    [`read_room`](Views::read_room). After each answer ask what [`read_room_on`](Views::read_room_on) gives.
//! 4. Give whatever comes to [`handle`](Views::handle) with [`Input::Room`], and carry [`Output::room_shows`] and
//!    [`Output::read`] to those who send the posts and the small things.
//! 5. Say with [`Input::Posts`] which posts are on their way. Each stands on the page until the room shows it.
//!
//! # The faces
//!
//! A row has the name of a finished picture, its [`Face`], and somebody else makes the pictures. After each input, look
//! with [`portraits_revision`](Views::portraits_revision) whether others are needed now, take them from
//! [`portraits`](Views::portraits), and say with [`Input::Faces`] what the rows may show.
//!
//! # What a row is
//!
//! A row has everything that its page shows and nothing else. Each change of a row is drawn, on phones for which that
//! is hard work, so a row must not change while it looks the same. That's why no row holds when its computer answered
//! last, as long as it answers.
//!
//! "Not read yet", "couldn't be read", "empty" and "not there" are different things for a person who waits for
//! something. No row takes one for the other.
//!
//! # A tap on a row
//!
//! A command names the revision of the page that the person saw. [`is_current`](Views::is_current) says whether the row is
//! still the same. A change of another row never refuses a tap, and neither does a new face.

mod bell;
mod boards;
mod computers;
mod details;
mod disk;
mod faces;
mod facts;
mod filter;
mod fonso;
mod home;
mod input;
mod looks;
mod now;
mod page;
mod review_news;
mod room;
mod rooms;
mod said;
mod settled;
mod share;
mod slot;
mod views;

pub use bell::{
    Asker, BellFacts, BellPart, NeedsKey, NeedsRow, OfTheAccount, SilentComputer,
    UnreadableComputer, WaitsKey,
};
pub use computers::{ComputerName, names_among};
pub use details::{
    ClosedLine, DetailsFacts, DetailsNews, EventLine, HistoryAsk, HistoryAsked, HistoryNews,
    HistorySaid, ListFacts, OnDetails, WorkFacts, WorkLine, WorkPart,
};
pub use faces::{Face, FaceIn, NewFace, Portraits, Portrayed};
pub use facts::{HeldBack, Lane, Lanes, Picture, Quiet, RowPart, Speech, Words};
pub use filter::{DockFilter, FilterFacts, FilterNews, FilterRow, FilterValue};
pub use fonso::{BoardFacts, BoardState, BoardTrouble, FonsoFacts, FonsoNews, LaneRow};
pub use home::{HomeFacts, HomeRow, Mood, PauseWords, Standing, Unsent};
pub use input::{
    Asked, Begun, BellOrder, BoardAsked, BoardNews, BoardSaid, BoardSeen, DockCommand, Input,
    KeptBoard, NoticesRead, Now, Older, Output, PairedComputer, Part, Reach, Saved, SilentReason,
    StoreAction, Unread, UnreadKind, ViewId, Whereabouts,
};
pub use looks::{ChatOf, KnownFonso, ListedQuestion, Runs, WholeList};
pub use now::{OnTheWay, WhereNow};
pub use page::{Batch, Content, ListChange};
pub use review_news::{ReadDocument, ReadReview, ReviewSeen};
pub use room::{
    Goal, KeptRoom, NameInRoom, OnRoom, OwnAgreement, PostNear, RoomHears, RoomNews, RoomPageFacts,
    RoomPageRow, RoomPost, RoomSaid,
};
pub use rooms::{RoomEntry, RoomLine, RoomListFacts, RoomPart, RoomsNews};
pub use settled::Settled;
pub use share::{ShareFonso, ShareRoom, ShareTargets};
pub use views::{ApprovalPlaces, Views};

/// The types of the crates below that the rows and inputs are made of. The lane of a board is another one than the
/// [`Lane`] of the home page, which has only its title and the numbers.
pub use phone_board::{
    Bead, ChainEnd, ChainTarget, Item, Lane as BoardLane, Meta, OwnWords, Parked, Running, Target,
    WhichFonso, WorkKind,
};
pub use phone_details::{Card as WorkCard, Doing, WorkKey};
pub use phone_merge::{
    ApprovalId, ApprovalKey, Badge, BoxId, Change, ComputerKey, FonsoId, Keyed, Millis, QuestionId,
    RoomId, SavedMemory,
};
pub use phone_programs::Program;
pub use phone_wire::Json;
pub use phone_words::StyledText;
