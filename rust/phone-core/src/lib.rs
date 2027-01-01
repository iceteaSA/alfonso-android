//! The whole app without its screens: one loop that joins the crates below.
//!
//! | Crate | Decides |
//! |---|---|
//! | [`phone_views`] | what the pages show |
//! | [`phone_link`] | what is connected, watched and read, and when. Its heart is the *keeper* |
//! | [`phone_question`], [`phone_approval`] | what the page of one question or approval shows, and what a tap on it means |
//! | [`phone_notes`] | what becomes of a person's notes on a document |
//! | [`phone_documents`] | what a link leads to, what is loaded of a document and what is kept, and which bytes of it a selection means |
//! | [`phone_changes`] | how a tap gets to its computer, and what happens when nobody knows whether it did |
//! | [`chat_outbox`] | when a message or a post goes, and when it has arrived |
//! | [`chat_files`] | how a file gets to its computer piece by piece, before its message goes |
//! | [`phone_chat`] | what an open chat shows, and what it asks its computer for |
//! | [`phone_commands`] | the commands with "/" in a chat: the list, the card with its preview, and one run for each press |
//! | [`phone_join`] | what comes next while the person signs in or pairs a computer |
//! | [`phone_deletion`] | asking for the deletion of the account from this phone |
//! | [`phone_devices`] | who else wants to join the account, and what an answer to that needs |
//! | [`phone_alerts`] | what an alert says that arrives while no core runs, and which alerts are over |
//! | [`phone_pictures`] | which picture of a Fonso is fetched, drawn and shown |
//! | [`phone_permissions`] | what may be done without asking, and what became of ending it |
//! | [`phone_store`] | how things are kept |
//! | [`phone_feature`] | what a page is that this crate carries without knowing it |
//!
//! None of them has a thread, and they don't know each other; only [`phone_question`] uses what [`phone_notes`] says about
//! notes. Here is the only place where they meet: **one loop on one thread owns every decision.** Everything else hands it
//! messages and gets orders. A second thread waits for the storage, so that the loop never does. The others are there only while
//! they have something to do: one draws the Fonsos' pictures, one has the folder of the documents, one reads documents, and
//! one lays them out for the notes.
//!
//! # How it's used
//!
//! Five functions, those of [`Cores`]:
//!
//! 1. [`open`](Cores::open) with a [`Config`], and from [`Outside`] a clock, something that makes a [`Driver`], and a place
//!    for the record. It returns a number at once.
//! 2. One thread calls [`next_batch`](Cores::next_batch) again and again, and does what it's [given](Given): draws a batch,
//!    takes a reply, has Android answer a question. The page [`View::App`] says which screen there is at all.
//! 3. [`command`](Cores::command) and [`signal`](Cores::signal) from any thread. Both return at once.
//! 4. After [`Given::StartOver`], [`close`](Cores::close) it and open the next one with nothing of the old one.
//! 5. After [`Given::Stopped`] with `gone`, [`close`](Cores::close) it, open the next one, and give it all commands that
//!    have no reply yet, with `again` set.
//!
//! # What must hold
//!
//! - **The loop never waits**, neither for the storage nor for the driver.
//! - **No clock is read but the one that was given.** So hours pass in a test in no time.
//! - **Nothing from outside can cause a panic**: no body, no order of messages, no failure of the storage. One that happens
//!   all the same ends the core in an orderly way, and the app opens the next one.
//!
//! # The way through the crate
//!
//! `meeting` has the table of who tells whom what for everything that is read, and `doing` the one for everything that the
//! person does, `chatting` the one for the page of a chat, `commanding` the one for the commands in its message field, `documents` the
//! one for files and pictures, `features` the one for the pages that this crate doesn't know; begin there. The board of the page that is shown has a table of its
//! own, in `meeting/boards`, and so have the Fonsos' pictures, in `meeting/faces`, the permissions, in
//! `meeting/permissions`, and the notes on documents, in `doing/notes`; `reader` is the thread that lays out their texts. `calls`
//! has the table of the calls to the computers. `joining` signs in, pairs, removes a computer and signs out. `devices` has the
//! account's own approvals, `removing` the removal of a lost computer from the account, and `alerts` what has to be so before an alert can come. `work` has the start and the signals,
//! `commands` the commands, `work_loop` the loop itself, `storing` the jobs for
//! the storage. `sharing` has what another app shares and the two pages about it. `outgoing` decides what the app gets next,
//! `back_job` is a job of Android's for what still waits, and `coloring` is the thread for the colors of code, in chats and in documents. `shared` has the waiting call, `core` the threads and the five functions. `demo` has what is different in a core with invented computers. `presence` tells the computers where the person is. `kotlin`, `pages`, `notes` and `permissions` are
//! what goes between this crate and the screens. `record_page` is the page with the record of the app, and `noting` has the words in which a note
//! stands there. `storage_page` is the page with what is kept on the phone, and deletes it. `pictures` has what draws, and the folder of the finished pictures.

mod adding;
mod alerts;
mod app;
mod approval_keys;
mod asking;
mod back_job;
mod calling;
mod calls;
mod chatting;
mod clock;
mod coloring;
mod commanding;
mod commands;
mod content_reporting;
mod core;
mod demo;
mod devices;
mod documents;
mod doing;
mod driver;
mod features;
mod fields;
mod joining;
mod kotlin;
mod left;
mod meeting;
mod notes;
mod noting;
mod outgoing;
mod pages;
mod permissions;
mod pictures;
mod presence;
mod reader;
mod record_page;
mod removing;
mod replies;
mod shared;
mod sharing;
mod signing;
mod storage_page;
mod storing;
mod voicing;
mod work;
mod work_loop;

pub use adding::{
    AddingButton, AddingFacts, AddingMark, AddingOnce, AddingOrder, AddingPage, AddingPrompt,
    AddingReport, AddingRoster, AddingScope, AddingTicket, BeforeAdding, Country, OnAdding,
    PendingAddRemoval, can_add_computers_by_code,
};
pub use alerts::AlertsNote;
pub use app::{
    AccountComputers, AccountRow, AppFacts, Closed, DepartureWork, Lacks, PairedRow, Stage,
};
pub use calling::{CallConsent, CallNumber, CallOrder, CallPage, CallReport, CallsFacts, OnCall};
pub use calls::Call;
pub use chatting::{
    ChatLinks, ChatOrder, ChatRefusal, ChatReport, OnSearch, OnStep, RowPictures, SearchGapWords,
    SearchNews, StepNews, TextLines,
};
pub use clock::{Alarm, Clock, Moment, Time};
pub use commanding::{CommandsFacts, OnCommands};
pub use content_reporting::ContentReportOrder;
#[doc(hidden)]
pub use core::Stepped;
pub use core::{Cores, Handle, Outside, Record};
pub use demo::DemoKeys;
pub use devices::{AccountFacts, SetupRequest};
pub use documents::{
    CopyIs, DocumentNews, DocumentText, DocumentWork, Filled, LinkIn, Offers, OnDocument,
    OpenDocument, PictureShows, PostLinks, RoomLinks, RowShows, RowsFrom, RowsNews, TextColors,
    TextNumber, TextRows, TextStands, Video, VideoIsOver,
};
pub use driver::{
    AccountComputer, AccountEnd, AccountTrouble, Announced, Carries, ChangeEnd, ChangeNumber,
    DEPARTS, DepartureNumber, Driver, FilePiece, LeavePreparationFailure, Leaving, LookNumber,
    MakeDriver, NotRun, NotTaken, Order, PairingIdentity, PostNumber, ProofAnswer, ProofNumber,
    ProxyTrouble, RemovingOrder, RemovingReport, Report, Reports, RouteEnd, SessionId,
    UnknownCause, WebNumber,
};
#[doc(hidden)]
pub use driver::{Heard, Told};
pub use features::{MakeFeatures, OnFeature};
pub use fields::{FieldFacts, FieldInRoom, FieldsFacts};
pub use joining::{
    Beginning, Leaves, LeavingFacts, LeavingStep, LostAnswer, LostChange, LostDraft, LostMessage,
    LostNotes, LostPost, OnJoining, OnLeaving, SignedOut, WhySignedOut, WouldBeLost,
};
pub use kotlin::{
    AddingDestination, AlertsAre, Answer, ApprovalCheck, ApprovalKeyIs, Ask, Batch, CardPrompt,
    Command, CommandId, Computers, Config, Content, ContentReport, End, FileField, Given, Kind,
    Layout, Membership, Next, Note, PhoneAddress, PhoneNetwork, PhoneProxy, PhoneSpeech, Prompt,
    PushAddress, Question, QuestionNumber, Refused, Reply, ReportReason, ReportStatus, Signal,
    SigningNote, SmallerPhoto, View,
};
#[doc(hidden)]
pub use meeting::permissions_in_words;
pub use notes::{
    NoteRow, NotesAbout, NotesNews, OnNotes, OpenNotes, OpenVersion, OpenedNotes, Selected,
    ShownText, TextIs, VersionIs, VersionPage, VersionShows,
};
pub use pages::{
    InField, MayHaveRun, OnAccount, OnApproval, OnCard, OnChat, OnDeleting, OnMessage, OnQuestion,
    OpenChat, OpenPage, OpenStep, OpenTranscript, PageInput, PageNumber, Post, RoomsFacts, ToFonso,
    Unarrived, Waits,
};
pub use permissions::{
    AboutPermission, AlsoEnding, AlsoEndingWords, AlsoEnds, AskingWords, ChoiceWords,
    ConfirmAllWords, ConfirmWords, EndsWithChoice, HolderPageWords, HolderWords, InsteadWords,
    LeftOutWords, LinkedHeading, ListWords, OnPermissions, PartWords, PermissionLines,
    PermissionTrouble, PermissionWarning, PermissionWords, PermissionsFacts, PermissionsForm,
    PermissionsFound, PermissionsNote, PermissionsShown, PermissionsWords, ProblemWords,
    QuestionWords, SheetWords, StateWords, StoppedWords, WentBackWords,
};
pub use record_page::{OnRecord, RecordFacts, RecordText, record_clock, record_folder, recorder};
pub use removing::{KeysReminder, KeysToChange, OnRemoval, RemovalFacts, RemovalOffer};
#[doc(hidden)]
pub use shared::Look;
pub use sharing::{
    Became, InShare, SentShare, ShareFacts, ShareNumber, ShareTo, Shared, Shortcut, ToShare,
};
pub use storage_page::{StorageFacts, StorageLine, StorageRow};
pub use voicing::{OnVoice, RecorderOrder, WritingField};

#[doc(hidden)]
pub use pictures::drawing::{Library, Painter};
#[doc(hidden)]
pub use presence::ToldPerson;
/// The crates whose types stand on the pages and in the commands. Many names are in more than one of them, such as `Page`.
pub use {
    chat_files, chat_outbox, phone_alerts, phone_approval, phone_call, phone_changes, phone_chat,
    phone_commands, phone_deletion, phone_details, phone_devices, phone_documents, phone_feature,
    phone_join, phone_notes, phone_permissions, phone_question, phone_record, phone_rooms,
    phone_voice, phone_words, remove_computer,
};

pub use chat_files::PieceForm;
/// The types of the crates below that the ones here are made of.
pub use phone_changes::{Answer as Said, Order as Sequence};
pub use phone_link::{
    Away, FonsoNumber, LinkId, ReadingId, Refusal, RefusalDetail, RoomNumber, Thing, WatchEnd,
    WatchId,
};
pub use phone_merge::RoomId;
pub use phone_pictures::{FileName, Sizes};
pub use phone_store::{CacheStart, Error, Field, LibraryStore, PutAside, Reason, Seals, Zeroizing};
pub use phone_views::{
    ApprovalId, ApprovalKey, Asker, Badge, Bead, BellFacts, BellOrder, BoardFacts, BoardLane,
    BoardState, BoardTrouble, BoxId, ChainEnd, ChainTarget, Change, ClosedLine, ComputerKey,
    ComputerName, DetailsFacts, DetailsNews, DockCommand, DockFilter, EventLine, Face, FilterFacts,
    FilterNews, FilterRow, FilterValue, FonsoFacts, FonsoId, FonsoNews, Goal, HeldBack, HomeFacts,
    HomeRow, Item, Keyed, Lane, LaneRow, Lanes, ListChange, ListFacts, Meta, Millis, Mood,
    NeedsKey, NeedsRow, Older, OnDetails, OnRoom, OwnAgreement, OwnWords, PairedComputer, Parked,
    Part, Program, QuestionId, Quiet, Reach, RoomEntry, RoomLine, RoomListFacts, RoomNews,
    RoomPageFacts, RoomPageRow, RoomPart, RowPart, Running, ShareFonso, ShareRoom, SilentComputer,
    Speech, Standing, Target, UnreadKind, Unsent, WaitsKey, WhichFonso, Words, WorkFacts, WorkKind,
    WorkLine, WorkPart,
};
