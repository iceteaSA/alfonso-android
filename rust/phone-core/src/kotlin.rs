//! What goes between this crate and the screens, in Rust types. How it's written for Java is no matter of this crate.

use std::collections::BTreeSet;
use std::fmt;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;

use chat_files::File;
use chat_outbox::{FileId, FileTrouble};
use phone_alerts::{Gone, Show};
use phone_approval::{Check, Checked, OpenedText};
use phone_changes::{Done, Owed, Tap};
use phone_devices::{Place, PromptFor};
use phone_feature::{AndroidEnd, AskAndroid, CheckFor, GoTo, Parcel, Sentence};
use phone_join::{AndroidAnswer, GivenNames};
use phone_link::WatchEnd;
use phone_pictures::{FileName, Sizes};
use phone_question::{DecimalMark, NoPhoto, PhotosOf};
pub use phone_store::Membership;
use phone_store::{CacheStart, Error, Field, PutAside, Seals, Zeroizing};
use phone_views::{
    ApprovalKey, BellOrder, ComputerKey, DetailsNews, DockCommand, Face, FilterNews, FonsoId,
    FonsoNews, HomeFacts, HomeRow, ListChange, Millis, NeedsRow, OnDetails, OnRoom, QuestionId,
    RoomId, RoomLine, RoomListFacts, RoomNews, RoomsNews, UnreadKind, ViewId,
};
use phone_voice::NotBegun;

use crate::adding::{AddingPrompt, OnAdding};
use crate::alerts::AlertsNote;
use crate::app::AppFacts;
use crate::calling::{CallNumber, CallOrder, CallReport, CallsFacts, OnCall};
use crate::chatting::{ChatLinks, RowPictures, SearchNews, StepNews};
use crate::commanding::CommandsFacts;
use crate::devices::AccountFacts;
use crate::documents::{DocumentNews, RoomLinks};
use crate::driver::ProofAnswer;
use crate::features::OnFeature;
use crate::fields::FieldsFacts;
use crate::joining::{OnJoining, OnLeaving};
use crate::notes::{NotesNews, VersionPage};
use crate::pages::{
    InField, OnAccount, OnMessage, OpenPage, PageInput, PageNumber, Post, RoomsFacts, ToFonso,
};
use crate::permissions::{PermissionsFacts, PermissionsNote};
use crate::record_page::{OnRecord, RecordFacts};
use crate::removing::OnRemoval;
use crate::sharing::{InShare, ShareFacts, ShareNumber, Shortcut, ToShare};
use crate::storage_page::{StorageFacts, StorageRow};
use crate::voicing::{OnVoice, RecorderOrder};

/// Which computers a core has. **It's one or the other for as long as the core lives,** and for its files, too: those of a demo
/// lie in a folder of their own that is deleted with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Computers {
    /// The person's own.
    Real,
    /// Invented ones, for somebody who looks around without a computer. Nothing of it reaches a network, Android's Keystore or the
    /// files of the real app. The core asks Android nothing, and refuses what is about the account or a pairing with
    /// [`Refused::Code`] and `not_in_the_demo`.
    Demo,
}

/// What a new core has to know at once.
#[derive(Clone, Debug)]
pub struct Config {
    /// The phone's boot count, or zero when Android cannot read it.
    pub starts: i32,
    /// Which computers it has.
    pub computers: Computers,
    /// What Android calls the phone, unchanged. The core makes the name of it under which the account and the computers see the phone,
    /// unless the person has typed one, see [`Page::SignIn`](phone_join::Page::SignIn).
    pub phone: GivenNames,
    /// The folder of the store. Only one core at a time can have it.
    pub folder: PathBuf,
    /// Android's cache folder for the app. The finished pictures of the Fonsos are in `pictures` in it, and the rows name
    /// them. The system may empty it at any time.
    pub cache_folder: PathBuf,
    /// How large the pictures are on this display. The look of the app decides it.
    pub sizes: Sizes,
    /// The version of the app with the number of the build, `versionName (versionCode)`, for example `1.1 (553)`. The computers show it beside
    /// this phone, and what another version has kept of their answers isn't read.
    pub app_version: String,
    /// Throws away what the computers said last. For a start after several panics in a row, because a damaged page on the
    /// storage is their most likely cause.
    pub fresh_cache: bool,
    /// Whether the app is in front.
    pub front: bool,
    /// The folder for the files of messages and for the photos of answers, `files/outgoing` in the app's own folder. It has to
    /// be left out of every backup.
    ///
    /// Kotlin only writes new files into it, each under a name that was never used before, and says so with
    /// [`Kind::AddFile`], [`Kind::Stage`] or [`Answer::Smaller`]. **Deleting is up to the core:** a file goes when nothing needs it any more,
    /// one that nobody was told of after an hour, and all of them when the phone leaves its account.
    pub files_folder: PathBuf,
    /// The folder for the recordings of voice messages, `files/voice` in the app's own folder. It has to be left out of every backup,
    /// too, and nothing else may lie in it. Kotlin writes only the files that a [`RecorderOrder`] names.
    pub voice_folder: PathBuf,
    /// The page that is shown.
    pub view: View,
    /// The question or approval that is open, or the form of the permissions, when [`view`](Self::view) is its page. The core opens
    /// it again by itself, as it was saved.
    pub open: Option<OpenPage>,
    /// How this phone's person writes decimals.
    pub decimal_mark: DecimalMark,
    /// The phone has a microphone. Without one no Fonso can be called.
    pub has_microphone: bool,
    /// The network that the phone is in, or `None` when it has none. A home network without internet is one.
    pub network: Option<PhoneNetwork>,
    /// Any number. It should differ from phone to phone, so that they don't all knock at a computer at the same moment
    /// after it was away.
    pub seed: u64,
    /// The tags of this app's notifications that are on the screen, as [`Signal::Front`] names them. For a start in front.
    pub on_screen: Vec<String>,
}

/// A page of the app.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum View {
    /// No page of its own: the few facts that decide which screen there is at all. See [`AppFacts`].
    App,
    /// The home page.
    Home,
    /// The bell.
    Bell,
    /// The filter of the dock: what there is to choose, and what is chosen. The home page goes on under it and follows each tap. To be
    /// [shown](Kind::Show) while its sheet is open. Then show the page of [`HomeFacts::chosen`] again, which can be another Fonso by then.
    ///
    /// Each tap is a [`DockCommand::Filter`]. Its first batch comes at once and has all rows each time the page is shown.
    Filter,
    /// The list of rooms, with the posts that haven't arrived for sure, for whichever room. The posts are always kept up to date.
    /// What is new in the list alone comes while it's shown, or with the next news of a post.
    Rooms,
    /// One room, in which the person reads and posts. The same rules hold as for [`Fonso`](Self::Fonso): its first batch comes at
    /// once, with what the phone has, and has all rows each time the page is shown. While it's shown it's watched, and for 15
    /// seconds after.
    Room(RoomId),
    /// The page of this Fonso. **While the dock moves, say [`DockCommand::Passes`] for each one that comes into the middle, and nothing
    /// else:** its page is this one then, and the core counts how long it stands there. To be [shown](Kind::Show) when it's opened in any other
    /// way, for example by a tap on an alert or when a page over it is closed. Then its board is brought up to date at once, and the Fonso is
    /// the chosen one, also when the filter hides it.
    ///
    /// Its first batch comes at once, with the board as the phone has it, and has all rows each time the page is shown.
    /// When another page is shown, nothing more comes for this one.
    Fonso(FonsoId),
    /// The page of this Fonso's history: its work, its questions and what has happened on its board. The same rules hold as for
    /// [`Fonso`](Self::Fonso). While it's shown it's read, at once and then once a minute.
    Details(FonsoId),
    /// The page of one question. Which one, [`Kind::Open`] says.
    Question,
    /// The page of one approval. Which one, [`Kind::Open`] says.
    Approval,
    /// The notes on a document that is open. Which one, [`Kind::Open`] says.
    Notes,
    /// An earlier version of that document, as a sheet over it. It's never shown by itself:
    /// [`OnNotes::OpenVersion`](crate::OnNotes::OpenVersion) opens it, and it goes with the page of the notes.
    Version,
    /// One document: a file, an artifact or a picture. Which one, [`Kind::Open`] says.
    ///
    /// **It stays open under its notes:** while [`Notes`](Self::Notes) or [`Version`](Self::Version) is shown, it's kept up to
    /// date, and whichever of the two is opened first, the other one can be opened beside it. Every other page closes it, and then
    /// nothing more is loaded for it.
    Document,
    /// New devices, removals and the deletion of the account: the section of the bell, the page of one card or of the deletion, and what
    /// follows a tapped alert. See
    /// [`AccountFacts`]. It's kept up to date whatever page is shown, because the bell shows a part of it.
    ///
    /// To be [shown](Kind::Show) for the page after a tapped alert. A card is opened with [`Kind::Open`].
    Account,
    /// The chat of one Fonso. Whose, [`Kind::Open`] says, and only that opens one: also after another page was shown in its
    /// place. Then its first batch comes at once, with what the phone has.
    ///
    /// **A page that only covers it doesn't take its place:** a [`Document`](Self::Document) with its notes, a [`Step`](Self::Step) and
    /// the [`Search`](Self::Search). Under them the chat keeps its number and its place, and its batches go on coming, fewer of
    /// them. When the page over it is closed, [show](Kind::Show) the chat again, and it goes on without a whole batch.
    Chat,
    /// No page of its own, and never shown: the commands with "/" in the message field of the open [`Chat`](Self::Chat), beside it and
    /// with the number of its page. See [`CommandsFacts`].
    Commands,
    /// One step of the work in the open chat, as a sheet over it. Which one, [`Kind::Open`] says. It stays open under a
    /// [`Document`](Self::Document), and is closed when the chat is shown again.
    Step,
    /// The search in the open chat. [`Kind::Open`] opens it. When a hit was tapped, the [`Chat`](Self::Chat) lies over it, and
    /// [showing](Kind::Show) the search again brings it back with its words and its hits. It's closed when the chat is shown from here,
    /// when the person goes back to the newest messages, and when the chat is left.
    Search,
    /// What may be done without asking, on all computers. In which form, [`Kind::Open`] says, and then the inputs on the page. When
    /// it's only [shown](Kind::Show), it begins with who has something.
    ///
    /// It's read and kept up to date only while it's shown.
    Permissions,
    /// The sheet that lies over another app from which something is shared: to whom it can go, see [`ShareFacts`]. It's there
    /// without a network, from what the computers have said last.
    ///
    /// To be [shown](Kind::Show) when the sheet opens and again after each letter of the search. From then on a page is shown
    /// again as with every other one, so whoever goes back to a question or an approval opens it anew.
    Share {
        /// What stands in the search. Empty finds all.
        query: String,
    },
    /// No page of its own, and never shown: the fields for messages that are on the screen, see [`FieldsFacts`].
    Fields,
    /// No page of its own, and never shown: the call with a Fonso that is there, and who can be called, see [`CallsFacts`]. It comes
    /// whatever page is shown, because a call goes on under each of them.
    Calls,
    /// No page of its own, and never shown: the Fonsos that stand in Android's own share sheet. They come only when they are
    /// others than before, at most four, and none as soon as the phone has left its account.
    Shortcuts,
    /// The record of what the app has done, to look at and to share, see [`RecordFacts`]. It's read each time that it's shown, and doesn't
    /// change until then. It's there also while nothing else can be opened.
    Record,
    /// What the app keeps on the phone and how much room that takes, see [`StorageFacts`]. It's counted when the page is shown and after each
    /// [`Kind::Clear`], and each number comes as soon as it's known.
    Storage,
    /// The page of the feature with this name. It's never [shown](Kind::Show): [`Kind::Feature`] opens and closes it, beside the page
    /// that is shown here.
    Feature(&'static str),
}

impl View {
    pub(crate) fn of(view: ViewId) -> Self {
        match view {
            ViewId::Home => Self::Home,
            ViewId::NeedsYou => Self::Bell,
            ViewId::Filter => Self::Filter,
            ViewId::Fonso(fonso) => Self::Fonso(fonso),
            ViewId::Details(fonso) => Self::Details(fonso),
            ViewId::Rooms => Self::Rooms,
            ViewId::Room(room) => Self::Room(room),
        }
    }

    pub(crate) fn id(self) -> Option<ViewId> {
        match self {
            Self::Home => Some(ViewId::Home),
            Self::Bell => Some(ViewId::NeedsYou),
            Self::Filter => Some(ViewId::Filter),
            Self::Fonso(fonso) => Some(ViewId::Fonso(fonso)),
            Self::Details(fonso) => Some(ViewId::Details(fonso)),
            Self::Rooms => Some(ViewId::Rooms),
            Self::Room(room) => Some(ViewId::Room(room)),
            Self::App
            | Self::Question
            | Self::Approval
            | Self::Notes
            | Self::Version
            | Self::Document
            | Self::Account
            | Self::Chat
            | Self::Commands
            | Self::Step
            | Self::Search
            | Self::Permissions
            | Self::Share { .. }
            | Self::Fields
            | Self::Calls
            | Self::Shortcuts
            | Self::Record
            | Self::Storage
            | Self::Feature(_) => None,
        }
    }
}

/// Something that has happened to the app or the phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signal {
    /// The app is in front now, and these are the tags of its notifications that are on the screen. The core says with
    /// [`Given::TakeAway`] which of them are over.
    Front(Vec<String>),
    /// The app has left the front.
    Back,
    /// The network that the phone is in now, whole, or `None` when it has none at all. To be said after each change and at each
    /// return to the front. One that is the same as before leads to nothing, so Kotlin needn't compare.
    Network(Option<PhoneNetwork>),
    /// Whether Android calls the network metered. To be said after each start of a core, and before
    /// [`Network`](Self::Network) when it's another network. Until it's said, the network counts as metered.
    ///
    /// On such a network nothing is read that nobody has asked for.
    Metered(bool),
    /// Somebody has changed the phone's time of day. Nothing else says so, and the pages compare moments with it.
    TimeChanged,
    /// The language marker from the app's own resource table, not the phone's language setting.
    AppLanguage {
        /// A language tag such as `en` or `zh-Hans`.
        code: String,
    },
    /// Whether Android lets the app connect to devices in the network at home. To be said after each start of a core and
    /// whenever the person has decided about it. Until it's said, it counts as allowed.
    ///
    /// It changes only what the page says when a computer couldn't be reached at a pairing.
    LocalNetwork(bool),
    /// How alerts stand. **To be said after each start of a core, after each [`Front`](Self::Front), and when Google gives the app a
    /// new address,** also when nothing has changed: each of them is an occasion to tell the account's service, and it heals what
    /// was lost there. Until it's said, no computer is asked for its keys, and nobody is told an address.
    Alerts(AlertsAre),
    /// An alert of the account itself has come, whether or not it was shown.
    AccountAlert,
    /// An alert that another device has added a computer has come, whether or not it was shown.
    AdditionAlert,
    /// An alert about answers to notes has come for this review, whether or not it was shown. If its document is open, the
    /// answers are read at once. To open it from the alert, use [`Kind::Open`] with
    /// [`OpenNotes::Review`](crate::OpenNotes::Review).
    ReviewAlert(phone_notes::ReviewId),
    /// Android takes back the time that it has given for [`Kind::SendWhatWaits`]. The command has its reply at once. A message that is just
    /// leaving keeps its line, and the next job or the next start finds out what became of it.
    WorkEnds,
    /// The phone is short of memory.
    LowMemory,
    /// The phone's screen lock has closed. What the person has allowed behind a check of themselves, and what hasn't left
    /// yet, doesn't leave any more.
    Locked,
    /// The phone's screen lock is open. **Only this ends a [`Locked`](Self::Locked):** until it's said, each computer is told that the phone
    /// lies locked somewhere, also while the app is in front, because a call can lie over a closed lock.
    ///
    /// To be said in two cases, each of which finds what the other one misses:
    ///
    /// - when Android tells that the person is there (`ACTION_USER_PRESENT`);
    /// - whenever a screen of the app is started or resumed and `KeyguardManager.isKeyguardLocked` is `false`. `Locked` comes as soon as
    ///   the display is dark. When the person lights it again before the lock has closed, they unlock nothing, and Android tells nothing.
    ///
    /// Saying it again does nothing.
    Unlocked,
    /// The pictures have other sizes from now on, because the person has changed the size of what is on the display.
    Sizes(Sizes),
    /// A row names this file, and it isn't there or isn't a whole picture. The core checks the file itself, so it does no harm to
    /// say it once for each view that shows the picture. The row changes as soon as it's known, and once more when the picture is
    /// drawn again.
    PictureGone(FileName),
    /// The same for a file in the folder of documents: one that the page of a document or the place of a small picture names.
    DocumentGone(phone_documents::FileName),
    /// Android says something about a call.
    Call(CallReport),
}

/// How alerts stand on this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AlertsAre {
    /// They can come, and Google finds this app here.
    Address(PushAddress),
    /// The person doesn't allow notifications, or has switched off both groups that wait for an answer: Asks and Approvals.
    NotAllowed,
    /// The phone has no Google services, or this build of the app has no address there.
    NotAvailable,
}

/// Where Google finds this app: its Firebase Installation ID, as Google gives it. Whoever has it and the right to send could reach
/// this phone, so it isn't in any record.
#[derive(Clone, PartialEq, Eq)]
pub struct PushAddress(pub String);

impl fmt::Debug for PushAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PushAddress(..)")
    }
}

/// The network that new connections of the app use, also when it doesn't reach the internet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneNetwork {
    /// Android's numbers for this network and, when it's a VPN, for the ones below it. A network that was left and joined again
    /// has another number, also when the phone gets the same addresses in it.
    pub connections: BTreeSet<u64>,
    /// The phone's own addresses in these networks, those of a VPN and of Tailscale included, in any order.
    pub addresses: Vec<PhoneAddress>,
    /// What `ConnectivityManager.getDefaultProxy()` says, asked after the news about the network and not in its callback. **`None` says that
    /// there is no proxy.** Nothing goes to the internet before the first network was told, so a phone that can't say it yet says nothing at all.
    pub proxy: Option<PhoneProxy>,
}

impl PhoneNetwork {
    /// Whether the other one is the same network and has every address of this one. So connections that were made here are still
    /// good there. With another proxy they aren't: one that goes past it would live on until it dies, and nobody would know why.
    pub(crate) fn goes_on_in(&self, other: &Self) -> bool {
        let is_there = |address| other.addresses.contains(address);
        self.connections == other.connections
            && self.proxy == other.proxy
            && self.addresses.iter().all(is_there)
    }
}

/// The proxy over which everything to the internet has to go, as Android's `ProxyInfo` says it. For a script that chooses one, that is
/// Android's own small helper on this phone.
#[derive(Clone, PartialEq, Eq)]
pub struct PhoneProxy {
    /// Its name or its address.
    pub host: String,
    /// Its port. 0 for one that Android gives no port for, as it does while its helper is starting. Such a proxy can't be used, and the word
    /// before it goes on counting.
    pub port: u16,
    /// For whom it isn't, in Android's own form: `intranet.example`, `*.intranet.example`, `10.*`.
    pub exceptions: Vec<String>,
}

/// Without a word of it, because it tells where somebody works.
impl fmt::Debug for PhoneProxy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PhoneProxy(..)")
    }
}

/// One address of the phone.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PhoneAddress {
    /// The address.
    pub address: IpAddr,
    /// How many of its first bits name the network.
    pub prefix: u8,
}

/// Without the address, because no record may have one.
impl fmt::Debug for PhoneAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PhoneAddress(../{})", self.prefix)
    }
}

/// The random number that the app gives a command. It stays the same when the command is given to the next core.
pub type CommandId = u64;

/// The number of a [`Question`]. It's never used twice by one core.
pub type QuestionNumber = u64;

/// Something that the person has done, or an answer of Android.
///
/// A command gets one [`Reply`] unless its kind says otherwise. A command still waiting for a reply when its core ends is
/// given to the next core with `again` set.
#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    /// Its number.
    pub id: CommandId,
    /// An earlier core has got it, too, and hasn't replied.
    pub again: bool,
    /// The computer of the row that the person has touched, for a command about something of one computer.
    pub computer: Option<ComputerKey>,
    /// The revision of the page that the person saw. Only where the answer depends on what they saw. Such a command never
    /// runs when it's given again, because the page may be another one by now.
    pub seen_revision: Option<u64>,
    /// What to do.
    pub kind: Kind,
}

/// What a command does.
#[derive(Clone, PartialEq)]
pub enum Kind {
    /// The person looks at this page now. A question, an approval or a card that was open is closed with it.
    Show(View),
    /// Ask an existing link to try reaching this computer now.
    CheckComputer,
    /// The person opens the page of a question, an approval, a card or the permissions, and looks at it now. One that was open is
    /// closed.
    ///
    /// It's done as soon as the core knows of it. The first batch of the page can come a moment later, when what was half
    /// written has been read.
    Open(OpenPage),
    /// The person has done something on an open page: a letter, a choice, a tap.
    ///
    /// **It gets no reply. The page is the answer:** its next batch shows what has come of it, also "sending", "sent" and
    /// "not done, because …". Don't give it to the next core. When a core has ended before it has read one, nothing of it
    /// has happened, and the page comes back as it was saved.
    OnPage(PageNumber, PageInput),
    /// The person has done something on the page [`View::Details`] of this Fonso. It's done at once, and what comes of it is on
    /// the page. Nothing happens if another page is shown by now.
    OnDetails(FonsoId, OnDetails),
    /// The person has done something on the page [`View::Room`] of this room: they want older posts, follow a quote, or have
    /// read up to a row. It's done at once, and what comes of it is on the page. Nothing happens if another page is shown by now.
    ///
    /// What a computer has to do comes as something else: a [`Post`](Self::Post), or the [`Tap`](Self::Tap)
    /// [`AgreeToPost`](Tap::AgreeToPost). Both name the computer of the page, see
    /// [`RoomPageFacts::computer`](phone_views::RoomPageFacts::computer).
    OnRoom(RoomId, OnRoom),
    /// A tap that a [`computer`](Command::computer) does something for. The reply comes at its end, up to two minutes later.
    ///
    /// Not for answering, dismissing or asking back about a question, and not for approvals. Those come from their pages
    /// alone, which ask for a second tap and for the person, and are malformed here.
    ///
    /// For a tap on a row, [`seen_revision`](Command::seen_revision) names the revision of the page. If the row has changed
    /// since, nothing is sent. On the page of a Fonso that counts for what waits there. A tap about the Fonso itself, whose
    /// page is open, names none.
    Tap(Tap),
    /// Something small that the [`computer`](Command::computer) only has to hear some time. It's done at once.
    Owe(Owed),
    /// The person does something about new devices or the deletion of the account that belongs to no open card. It's done at once, and what comes of it is on the
    /// page [`View::Account`].
    Account(OnAccount),
    /// The person has read that a command from before the start may have run, see [`AppFacts::untold`].
    Told(CommandId),
    /// The person posts something in a room.
    Post(Post),
    /// The person sends a message to a Fonso.
    Send(ToFonso),
    /// The person does something with a message or a post that hasn't arrived for sure.
    ///
    /// **The reply to an [`Edit`](OnMessage::Edit) or a [`Delete`](OnMessage::Delete) can take hours,** when the message waits at its
    /// computer: nobody may read that it has worked before that computer has said so. In the meantime
    /// [`Own::taking_back`](phone_chat::Own::taking_back) says what is under way.
    ///
    /// **Also "Edit" and "Send again" for a refused message of another device,** when its row [offers](phone_chat::Person::offers) them, by the
    /// row's [id](phone_chat::Person::id) and while its chat is open. The reply comes in the same way after the computer has let go
    /// of the message. After [`Refused::NotTakenBack`] or [`Refused::HasArrived`] nothing has changed, and nothing was sent. After an
    /// "Edit" that is done, the screen gives the second one, as for a message of this phone.
    OnMessage(chat_outbox::MessageId, OnMessage),
    /// The person does something with the dock.
    Dock(DockCommand),
    /// The person has chosen the order of the bell.
    BellOrder(BellOrder),
    /// Delete what these rows of [`View::Storage`] are about: "Clear" with one row, and "Clear all" with all that
    /// [can be cleared](crate::StorageLine::can_be_cleared). The reply comes when it's done and the page has the new numbers. What is on the
    /// screen at that moment stays, and so do keys, pairings, everything that the person has written, and all that waits to be sent:
    /// [`StorageRow::WaitingToSend`](crate::StorageRow::WaitingToSend) among them makes the command a [`Refused::Malformed`].
    Clear(Vec<StorageRow>),
    /// Something about the page of the record with this number. A number that isn't that of the open page is [`Refused::Gone`].
    OnRecord(PageNumber, OnRecord),
    /// "Alert me when it isn't answering", for one [`computer`](Command::computer). The reply comes when it's on the storage, and the
    /// bell and [`PairedRow::alerts`](crate::PairedRow::alerts) change at that same moment. [`Refused::NotPaired`] for a computer that
    /// isn't paired. When the same computer is paired once more the choice stays, and it goes when the computer is removed.
    AlertsOf(bool),
    /// The words of a field that weren't sent yet, after each pause in typing. Empty words delete the draft, unless it has files or
    /// answers a post. It names the
    /// [`computer`](Command::computer) where the Fonso or the room is.
    ///
    /// **[`Refused::Changed`] when the core has changed the words of the field since the screen has read them.** Nothing is written
    /// then, and the screen reads the field anew with [`ReadDraft`](Self::ReadDraft), as it does when [`View::Fields`] names a
    /// higher edition than its own.
    Draft {
        /// The field.
        field: Field,
        /// The words.
        text: String,
        /// The edition of the words that the screen has read last, from an [`InField`]. Typing doesn't change it. A field that was
        /// never read has none, which is 0.
        edition: u32,
        /// Where the cursor is, in UTF-16 units, or `None` when the person isn't in the field.
        cursor: Option<u32>,
        /// For a room: the number of the post that is answered. It's here from the tap on "Reply" on, and `None` again after the cross
        /// above the field. **Save the draft at once after both,** because the page of the room says only after that what stands above
        /// the field. An answer is kept also without words.
        ///
        /// It and [`urgent`](Self::Draft::urgent) count for nothing in the field of a Fonso.
        answers: Option<u64>,
        /// For a room: the switch "Urgent" is on. It's kept as long as there are words.
        urgent: bool,
    },
    /// The person has attached a file to the message in a field, and it lies in [`Config::files_folder`] as a whole. It stands
    /// behind those that are there. It names the [`computer`](Command::computer) where the Fonso is, as a
    /// [`Draft`](Self::Draft) does.
    ///
    /// **In the chat of a Fonso, or beside an answer or a question back.** A room takes no files, so there it's malformed.
    ///
    /// Beside an answer it names no computer, and the question's page has to be open. It's [`Refused::Photo`] when it may not stand
    /// there. The reply comes when the photo is on the storage together with what is half written, and until then no tap sends
    /// anything without it.
    AddFile {
        /// The field.
        field: FileField,
        /// The file. Its id is a new one that no other file has ever had.
        file: File,
    },
    /// The person takes a file out of a field again. The file is deleted. Beside an answer that is on its way, it's
    /// [`Refused::NotNow`].
    RemoveFile {
        /// The field.
        field: FileField,
        /// The file.
        file: FileId,
    },
    /// Another app has shared a file, and it lies in [`Config::files_folder`] as a whole. It stands behind those that the share
    /// has already. **A name may be empty,** and then it gets one.
    ///
    /// What was staged and not sent is deleted a day later, at the next start.
    Stage {
        /// The share.
        staged: ShareNumber,
        /// The file. Its id is a new one that no other file has ever had.
        file: File,
    },
    /// The person has cancelled the sheet: everything that was staged for it is deleted. A share that was sent stays.
    Unstage {
        /// The share.
        staged: ShareNumber,
    },
    /// Read what stands in a share, when Android has brought its window back, and to be said to each new core while the sheet is
    /// open, after its page is [shown](Self::Show). The answer is an [`End::Staged`]. If it was sent already, [`View::Share`] shows from now on what became of it.
    ReadStaged {
        /// The share.
        staged: ShareNumber,
    },
    /// The person has tapped "Send" in the sheet. [`End::Done`] says that **all** messages are on the disk; any other end, that
    /// none is, and that the share is as it was. What becomes of each target then stands in [`ShareFacts::sent`].
    ///
    /// **A share is sent once.** The same number a second time is answered with [`End::Done`] and sends nothing, whatever it
    /// says by then, because the app may have ended before the person has seen the answer to the first one.
    Share(Box<ToShare>),
    /// Read what stands in a field, when it's opened and after an [`Edit`](OnMessage::Edit). The answer is an [`End::Draft`].
    ///
    /// Save what was just typed there with a [`Draft`](Self::Draft) first. Everything happens in the order in which it's
    /// given.
    ReadDraft(Field),
    /// The person says something into a field, or the recorder has something to say. What comes of it stands in [`View::Fields`].
    Voice(OnVoice),
    /// The person does something about the call with this number.
    Call(CallNumber, OnCall),
    /// The person has read what was lost, see [`AppFacts::lost`] and [`AppFacts::signed_out`].
    ForgetLost,
    /// The person signs in, pairs a computer, or goes on with it, see [`AppFacts::joining`]. It's done at once, and what comes of
    /// it is on the page. **It can hold secrets: keep it out of every record.**
    Joining(OnJoining),
    /// Open, refresh or close the phone's sign-out sheet, or take its numbered local sign-out offer.
    /// "Sign in again" opens the same sheet.
    ///
    /// Given to the next core, a [`Yes`](OnLeaving::Yes) and an [`Anyway`](OnLeaving::Anyway) are only an
    /// [`Ask`](OnLeaving::Ask) again: the person decides about what is true then.
    Leave(OnLeaving),
    /// Confirm only the phone removal shown by this review. A press repeated to a new core only opens the sheet.
    RemovePhone(u64),
    /// The same for removing one [`computer`](Command::computer) from the phone. The reply to [`Yes`](OnLeaving::Yes) comes when
    /// it's on the storage; it's [`Refused::Changed`] when the page names something more now.
    Unpair(OnLeaving),
    /// The person does something about removing a computer from their account, or about a list of the keys that one had, see
    /// [`AppFacts::removal`]. **Never give it to the next core:** it names what the last one had shown.
    Removing(OnRemoval),
    /// An input to the add-computer sheet. It can contain a code: never record or replay it.
    Adding(OnAdding),
    /// Something about the page of a feature.
    Feature(OnFeature),
    /// "Try again", after the storage or the keys couldn't be opened.
    KeysAgain,
    /// Android has started a job for what waits, see [`AppFacts::waits`]. The core connects to the computers of that whose time has come,
    /// lets out what waits, and closes the connections. **Nothing else leaves in it:** a tap, a yes and a signature are over for the
    /// person, who has long looked away.
    ///
    /// The reply is [`End::Done`]: when nothing waits any more that could go now, when nobody can be reached (after 40 seconds), after
    /// four minutes, after [`Signal::WorkEnds`], and at once when the app is in front, shows a demo, isn't signed in, or can't be opened.
    /// **It comes behind the page that says what still waits.** Whether the job has to run again is what that page says, and nothing else.
    ///
    /// A core that gets it as one that an earlier core has had already replies [`End::NotSent`] and does nothing: the job was over with that
    /// core. So whoever waits for the end hears of it, too.
    SendWhatWaits,
    /// An answer to a [`Question`].
    Answer(QuestionNumber, Answer),
    /// It couldn't be read. Whoever turns bytes into commands sends this with the id that could still be read, so that
    /// even such a command is refused by name.
    Malformed,
    /// How the open pages fit in the window. Send at the start of each core and whenever it changes. It is not saved and gets no reply.
    Layout(Layout),
    /// What Android knows about how the phone should word its pages. This does not change what an approval can do.
    PhoneSpeech(PhoneSpeech),
    /// Send only the words and note the person chose to report. This is not a tap on a live row: send it without a computer or page revision.
    /// Never give it to the next core.
    ReportContent(ContentReport),
}

/// A report the person has explicitly submitted. It must not be written to the record or to restart storage.
#[derive(Clone, PartialEq, Eq)]
pub struct ContentReport {
    /// A fresh 16-byte random identifier encoded as 32 lowercase hexadecimal characters.
    pub id: String,
    /// The reason the person selected.
    pub reason: ReportReason,
    /// The selected text exactly as it is to be sent, at most 2,000 Unicode code points and not blank.
    pub words: String,
    /// The optional explanation exactly as entered, at most 1,000 Unicode code points. Empty if none was entered.
    pub note: String,
}

impl fmt::Debug for ContentReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentReport(..)")
    }
}

/// Why the person chose to report the selected text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportReason {
    /// Sexual content.
    Sexual,
    /// Hateful content.
    Hate,
    /// Violent content.
    Violence,
    /// Illegal content.
    Illegal,
    /// Deceptive content.
    Deceptive,
    /// None of the other reasons fit.
    Other,
}

/// The service's answer, without any text from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportStatus {
    /// The service acknowledged the report.
    Sent,
    /// The service refused a report with a retry delay of at least one hour.
    Limited,
    /// The service is temporarily unavailable or refused a report with no long retry delay.
    Later,
    /// The report was not allowed locally, was refused by the service, or was not acknowledged.
    Failed,
}

/// Device information used only when writing app sentences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhoneSpeech {
    /// How Android checks the person, if it has said so.
    pub check: Option<ApprovalCheck>,
}

/// What Android uses in a prompt, for wording only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalCheck {
    /// A fingerprint.
    Fingerprint,
    /// A face scan.
    Face,
    /// The phone's screen lock.
    ScreenLock,
}

/// How many pages the window can show together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// One page at a time.
    #[default]
    One,
    /// The board and chat can stand beside each other.
    Desk {
        /// The chat field has the cursor, or the person touched or scrolled the chat in the last two minutes.
        at_chat: bool,
    },
}

impl Layout {
    pub(crate) fn is_desk(self) -> bool {
        matches!(self, Self::Desk { .. })
    }
}

/// A field that a file stands beside.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FileField {
    /// A message that isn't sent yet.
    Draft(Field),
    /// The answer to a question, or the question back about it.
    Question(QuestionId, PhotosOf),
}

impl From<Field> for FileField {
    fn from(field: Field) -> Self {
        Self::Draft(field)
    }
}

/// Without words of the person and without keys.
impl fmt::Debug for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Show(view) => write!(f, "Show({view:?})"),
            Self::Open(page) => write!(f, "Open({page:?})"),
            Self::OnPage(page, input) => write!(f, "OnPage({page}, {input:?})"),
            // The ids of a work say nothing to anybody else.
            Self::OnDetails(_, what) => write!(f, "OnDetails({what:?})"),
            Self::OnRoom(_, what) => write!(f, "OnRoom({what:?})"),
            Self::Tap(tap) => write!(f, "Tap({:?})", tap.kind()),
            Self::Owe(owed) => write!(f, "Owe({owed:?})"),
            Self::Account(input) => write!(f, "Account({input:?})"),
            Self::Told(id) => write!(f, "Told({id})"),
            Self::Post(post) => write!(f, "{post:?}"),
            Self::Send(message) => write!(f, "{message:?}"),
            Self::OnMessage(post, what) => write!(f, "OnMessage({post}, {what:?})"),
            // A label is a word of the person's.
            Self::Dock(DockCommand::Filter { is_chosen, .. }) => {
                write!(f, "Dock(Filter(.., {is_chosen}))")
            }
            Self::Dock(command) => write!(f, "Dock({command:?})"),
            Self::BellOrder(order) => write!(f, "BellOrder({order:?})"),
            Self::Clear(rows) => write!(f, "Clear({rows:?})"),
            Self::OnRecord(page, what) => write!(f, "OnRecord({page}, {what:?})"),
            Self::AlertsOf(on) => write!(f, "AlertsOf({on})"),
            Self::Draft { field, text, .. } => {
                write!(f, "Draft({field:?}, {} bytes)", text.len())
            }
            Self::AddFile { field, file } => write!(f, "AddFile({field:?}, {file:?})"),
            Self::RemoveFile { field, file } => write!(f, "RemoveFile({field:?}, {file})"),
            Self::Stage { staged, file } => write!(f, "Stage({staged}, {file:?})"),
            Self::Unstage { staged } => write!(f, "Unstage({staged})"),
            Self::ReadStaged { staged } => write!(f, "ReadStaged({staged})"),
            Self::Share(share) => write!(f, "{share:?}"),
            Self::ReadDraft(field) => write!(f, "ReadDraft({field:?})"),
            Self::Voice(input) => write!(f, "Voice({input:?})"),
            Self::Call(call, input) => write!(f, "Call({call:?}, {input:?})"),
            Self::ForgetLost => f.write_str("ForgetLost"),
            Self::Joining(input) => write!(f, "Joining({input:?})"),
            Self::Leave(step) => write!(f, "Leave({step:?})"),
            Self::RemovePhone(review) => write!(f, "RemovePhone({review})"),
            Self::Unpair(step) => write!(f, "Unpair({step:?})"),
            Self::Removing(input) => write!(f, "Removing({input:?})"),
            Self::Adding(_) => f.write_str("Adding(..)"),
            Self::Feature(on) => write!(f, "Feature({on:?})"),
            Self::KeysAgain => f.write_str("KeysAgain"),
            Self::SendWhatWaits => f.write_str("SendWhatWaits"),
            Self::Answer(number, answer) => write!(f, "Answer({number}, {answer:?})"),
            Self::CheckComputer => f.write_str("CheckComputer"),
            Self::Malformed => f.write_str("Malformed"),
            Self::Layout(layout) => write!(f, "Layout({layout:?})"),
            Self::PhoneSpeech(speech) => write!(f, "PhoneSpeech({speech:?})"),
            Self::ReportContent(_) => f.write_str("ReportContent(..)"),
        }
    }
}

/// What Android has answered.
#[derive(Clone, PartialEq, Eq)]
pub enum Answer {
    /// The key, unwrapped or wrapped as it was asked for. It's wiped from memory when it's dropped.
    Key(Zeroizing<Vec<u8>>),
    /// It didn't work this time.
    Failed,
    /// Android doesn't have its own key any more, so what was wrapped with it can never be opened again. Only to be said
    /// when Android says exactly this: the person has to sign in again after it.
    Gone,
    /// How the check of the person has ended.
    Checked(Checked),
    /// What has come of [`Ask::SignIn`].
    SignIn(AndroidAnswer),
    /// A signature or the certificates of a new key. [`Failed`](Self::Failed) or [`Gone`](Self::Gone) when there is none; then
    /// everything goes on without the proof.
    Proof(ProofAnswer),
    /// The key isn't there any more. Also to be said when there was none with this name.
    Deleted,
    /// The smaller photo, whole and **under another name in the folder** than the one that it was made of, with the same id.
    /// `None` when it can't be made smaller, and then it goes as it is.
    Smaller(Option<File>),
    /// What there is of the approval key, for [`Ask::LookAtApprovalKey`] and [`Ask::ApprovalKey`], or the key that was made for
    /// [`Ask::TapKey`].
    ApprovalKey(ApprovalKeyIs),
    /// The signature of the approval key, in the binary form in which Android gives it (DER). For [`Ask::SignApproval`], as the two
    /// below, and for [`Ask::SignByTap`].
    Signed(Vec<u8>),
    /// The person has closed Android's prompt. When the key can't be used any more, it's [`Gone`](Self::Gone).
    Cancelled,
    /// How the page has ended that [`Ask::ForAFeature`] has asked for.
    ForAFeature(AndroidEnd),
}

/// What Android says about the approval key.
#[derive(Clone, PartialEq, Eq)]
pub enum ApprovalKeyIs {
    /// It's there and can be used.
    There {
        /// Its public half as Android encodes it: `PublicKey.getEncoded()`, which is X.509.
        key: Vec<u8>,
        /// Its certificates in Android's order, the key's own first, as `KeyStore.getCertificateChain` gives them. They're there as
        /// long as the key is, so also for one that was made long ago. Not a byte of them may be changed.
        chain: Vec<Vec<u8>>,
    },
    /// There's none, or it can't be used any more because the person has changed the phone's lock.
    Missing,
    /// There is no screen lock, so the phone cannot make or use the key.
    NoScreenLock,
    /// Android 10 has a screen lock but no fingerprint or face is enrolled.
    NoFinger,
    /// Android 10 has a screen lock but no sensor for the check.
    NoSensor,
}

impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Key(_) => "Key(..)",
            Self::Failed => "Failed",
            Self::Gone => "Gone",
            Self::Checked(checked) => return write!(f, "Checked({checked:?})"),
            Self::SignIn(answer) => return write!(f, "SignIn({answer:?})"),
            Self::Proof(_) => "Proof(..)",
            Self::Deleted => "Deleted",
            Self::Smaller(made) => return write!(f, "Smaller({made:?})"),
            Self::ApprovalKey(ApprovalKeyIs::There { .. }) => "ApprovalKey(There(..))",
            Self::ApprovalKey(ApprovalKeyIs::Missing) => "ApprovalKey(Missing)",
            Self::ApprovalKey(ApprovalKeyIs::NoScreenLock) => "ApprovalKey(NoScreenLock)",
            Self::ApprovalKey(ApprovalKeyIs::NoFinger) => "ApprovalKey(NoFinger)",
            Self::ApprovalKey(ApprovalKeyIs::NoSensor) => "ApprovalKey(NoSensor)",
            Self::Signed(_) => "Signed(..)",
            Self::Cancelled => "Cancelled",
            Self::ForAFeature(end) => return write!(f, "ForAFeature({end:?})"),
        })
    }
}

/// Something that only Android can do. The answer is a [`Kind::Answer`] with the same number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// Its number.
    pub number: QuestionNumber,
    /// What to do.
    pub ask: Ask,
}

/// What Android has to do.
#[derive(Clone, PartialEq, Eq)]
pub enum Ask {
    /// Open the key of the store with the key that never leaves Android.
    UnwrapKeys(Vec<u8>),
    /// Wrap a new key for the store, or for the file of the alerts. Both with the same key of Android's.
    WrapKey(Zeroizing<Vec<u8>>),
    /// Find out whether it's the person: by a fingerprint, a face or the screen lock. They take as long as they like. The
    /// words for Android's page are those that the person has on the screen. [`Given::TakeBack`] closes it.
    Check {
        /// The check the page has asked for.
        check: Box<Check>,
        /// The title and second line to show in Android's prompt.
        words: Box<approval_words::CheckWords>,
    },
    /// The same for something on the open page of a feature, with what it's for. The app has a sentence for each.
    CheckFor(CheckFor),
    /// Check the person for an addition without using the account's signing key.
    CheckAdding(AddingPrompt),
    /// Open one of Android's own pages for the open page of a feature: a passkey, a new file, or a file that the person chooses. The answer
    /// is an [`Answer::ForAFeature`].
    ///
    /// **It's the one question that wants its answer also after [`Given::TakeBack`].** That only closes the page, and somebody may have
    /// made a passkey or written the file a moment before. So say what really happened, and [`AndroidEnd::Cancelled`] only when nothing
    /// did. The bytes in both directions are secret: they're overwritten after use, and stand in no log.
    ForAFeature(AskAndroid),
    /// The same check before a command runs in a chat that costs something or can't be undone. It has the command's title in the words of
    /// its service; the preview stands behind Android's page. The answer is an [`Answer::Checked`], too, and
    /// [`Given::TakeBack`] closes it.
    CheckToRun(String),
    /// Sign in with a passkey or with Google, or open the browser. Each is a page over the app, at the person's pace. The answer
    /// is [`Answer::SignIn`].
    ///
    /// **The browser's own way back is a command of its own,** [`OnJoining::Returned`], because it may come to a new process. The
    /// question gets an answer only when the browser can't be opened or the person has come back without it. When the return
    /// address has arrived, [`Given::TakeBack`] ends the question.
    SignIn(phone_join::Ask),
    /// Make a new key in Android's Keystore that proves to a computer that this is the genuine app. The answer is a
    /// [`ProofAnswer::Chain`]. **Answer in any case, also late:** the pairing waits 15 seconds, and a key that comes too late is
    /// deleted again only when somebody hears of it.
    NewProofKey {
        /// Its name. Should there be one with it already, it's replaced.
        key: String,
        /// The attestation challenge, unchanged.
        challenge: [u8; 32],
    },
    /// Sign with such a key, `SHA256withECDSA`. The answer is a [`ProofAnswer::Signature`]. A new session waits two seconds for it.
    Sign {
        /// The name of the key.
        key: String,
        /// What has to be signed.
        challenge: [u8; 32],
    },
    /// Delete such a key. Nobody needs it any more. The answer is [`Answer::Deleted`]; after any other one, the same is asked
    /// again some time later. **Never delete a key that isn't named here or in [`Given::DeleteTheOld`].**
    DeleteKey(String),
    /// Say whether the approval key with this name is there and can be used, **without a prompt.** The answer is an
    /// [`Answer::ApprovalKey`]. When Android can't say it, [`Answer::Failed`].
    LookAtApprovalKey(String),
    /// Make the approval key with this name **if there's none yet that can be used,** and say its public half and its certificates.
    /// It's a key on P-256 that never leaves Android and signs only after a check of the person, one check for each signature. The
    /// answer is the same. Nobody sees anything of it, and it can take seconds on a cheap phone: never do it on the main thread.
    ///
    /// The name is another one for each account that the phone has belonged to. Never keep it as a constant.
    ApprovalKey {
        /// The name of the key.
        key: String,
        /// The attestation challenge, unchanged. Android writes it into the certificate when it makes the key, and never later. It's
        /// the same each time for this name, and with another one no computer would take the key.
        challenge: [u8; 32],
    },
    /// Show Android's prompt and sign with the approval key, `SHA256withECDSA`. The approval page supplies prompt wording from
    /// what is signed and the app's computer names; other prompts use fixed app sentences. The answer is [`Answer::Signed`],
    /// [`Answer::Cancelled`], [`Answer::Gone`] when the key can't be used any more, or [`Answer::Failed`]. The person takes as long as
    /// they like, and [`Given::TakeBack`] closes the prompt.
    SignApproval {
        /// The name of the key.
        key: String,
        /// What the prompt is for.
        what: Prompt,
        /// The wording of a signed approval card, if it supplied the request.
        words: Option<Box<approval_words::CheckWords>>,
        /// What has to be signed, unchanged.
        message: Vec<u8>,
    },
    /// Make a second key on P-256 with this name that signs **without asking the person,** and say its public half and its certificates. It
    /// signs everyday approvals after a tap. **Always make a new one,** also when there's one with this name: that one is replaced. The
    /// answer is an [`Answer::ApprovalKey`]. Nobody sees anything of it, and a slow answer only means that the finger is asked for once
    /// more.
    TapKey {
        /// The name of the key.
        key: String,
        /// The attestation challenge, unchanged.
        challenge: [u8; 32],
    },
    /// Sign with that key, `SHA256withECDSA`, **without a prompt.** The answer is [`Answer::Signed`], [`Answer::Gone`] when the key can't be
    /// used any more, or [`Answer::Failed`]. Mostly the person has tapped and waits for it. It also comes once right after
    /// [`TapKey`](Self::TapKey), when nobody has tapped anything: the new key shows with it that this phone has it.
    SignByTap {
        /// The name of the key.
        key: String,
        /// What has to be signed, unchanged.
        message: Vec<u8>,
    },
    /// Make a smaller one of a photo, because the model of its Fonso takes no larger one. The answer is an
    /// [`Answer::Smaller`]. The message waits five minutes for it, and then the photo goes as it is. Leave the old file where it
    /// is.
    MakeSmaller(Box<SmallerPhoto>),
}

/// A photo that has to be made smaller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmallerPhoto {
    /// The photo as it is now.
    pub file: File,
    /// The new one has at most so many bytes.
    pub max_bytes: Option<u64>,
    /// Its longest side has at most so many pixels.
    pub max_side: Option<u64>,
}

impl fmt::Debug for Ask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnwrapKeys(_) => "UnwrapKeys(..)",
            Self::WrapKey(_) => "WrapKey(..)",
            Self::Check { .. } => "Check(..)",
            Self::CheckFor(_) => "CheckFor(..)",
            Self::CheckAdding(_) => "CheckAdding(..)",
            Self::ForAFeature(what) => return write!(f, "ForAFeature({what:?})"),
            Self::CheckToRun(_) => "CheckToRun(..)",
            Self::SignIn(ask) => return write!(f, "SignIn({ask:?})"),
            Self::NewProofKey { key, .. } => return write!(f, "NewProofKey({key})"),
            Self::Sign { key, .. } => return write!(f, "Sign({key})"),
            Self::DeleteKey(key) => return write!(f, "DeleteKey({key})"),
            Self::MakeSmaller(photo) => return write!(f, "MakeSmaller({photo:?})"),
            Self::LookAtApprovalKey(key) => return write!(f, "LookAtApprovalKey({key})"),
            Self::ApprovalKey { key, .. } => return write!(f, "ApprovalKey({key})"),
            Self::SignApproval { what, .. } => return write!(f, "SignApproval({what:?})"),
            Self::TapKey { key, .. } => return write!(f, "TapKey({key})"),
            Self::SignByTap { key, .. } => return write!(f, "SignByTap({key})"),
        })
    }
}

/// What a signature of the approval key is for. Android's prompt has a sentence of the app for each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prompt {
    /// Something about the account's devices, with fixed wording. A device's own
    /// name could otherwise misrepresent what the person is approving.
    Account(PromptFor),
    /// The addition is the exception: the remote name is quoted only in the question.
    Adding(AddingPrompt),
    /// The yes to a card of this kind. What it allows stands on the page behind the prompt. A card takes one prompt, whatever it
    /// asks for.
    Card(CardPrompt),
    /// Something that a feature wants signed, on its open page.
    Feature(Sentence),
}

/// The kinds of cards whose yes is a signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardPrompt {
    /// A permission.
    Permission,
    /// A Fonso wants to use saved keys, `sudo` or SSH.
    SavedKey,
    /// The settings of the computer change.
    Settings,
    /// An automation is installed.
    Automation,
    /// A program wants into the vault.
    VaultAccess,
}

/// The answer to a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// The command.
    pub id: CommandId,
    /// What became of it.
    pub end: End,
}

/// What became of a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// It's done, and what has to outlast the app is on the storage.
    Done,
    /// A tap is done, and there's something to say about it. Never [`Done::Plain`].
    Did(Done),
    /// What stands in the field, the answer to [`Kind::ReadDraft`].
    Draft(Box<InField>),
    /// What stands in a share, the answer to [`Kind::ReadStaged`].
    Staged(Box<InShare>),
    /// A piece of the record, the answer to [`OnRecord::Piece`](crate::OnRecord::Piece).
    RecordPiece(String),
    /// The file with the record is here, for another app. The answer to [`OnRecord::Share`](crate::OnRecord::Share). It lies where the copies
    /// of documents lie, see [`CopyIs::There`](crate::CopyIs::There), and goes after a day.
    Shared(PathBuf),
    /// It wasn't done.
    Refused(Refused),
    /// Surely nothing has happened. The person may try again.
    NotSent,
    /// Surely nothing has happened: the computer is being brought back from a backup and takes nothing until that's done. The person may
    /// try again then.
    Restoring,
    /// Nobody can say whether a tap was done. The page of the thing shows how it is.
    MaybeArrived {
        /// The computer was asked after the last try, and it wasn't done there. It could still be done later.
        looked: bool,
        /// A code or a word with which the computer has answered, and which doesn't settle it.
        word: Option<String>,
    },
    /// The end of an explicit content report, whether or not a request went out.
    ContentReported(ReportStatus),
}

/// Why a command was refused. The screens have the sentences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// It couldn't be read, or something in it is missing. That's a mistake in the app.
    Malformed,
    /// The phone's storage is full.
    StorageFull,
    /// The storage has refused for another reason.
    Storage,
    /// The question that it answers isn't open any more.
    TooLate,
    /// The row isn't what the person saw any more, so nothing was sent. They decide again. The same when the core has changed the words
    /// of a field: nothing was saved or sent, and the screen reads the field anew.
    Changed,
    /// Its computer isn't paired.
    NotPaired,
    /// The Fonso that it's about is moving to another computer, and that has taken longer than anybody waits. Nothing was sent.
    Moving,
    /// The Fonso that it's about runs on a computer now that this phone isn't paired with. Nothing was sent.
    MovedAway,
    /// Its photos couldn't be brought to the computer, so nothing was sent.
    WithoutPhotos,
    /// The computer has said no, with this code.
    Code(String),
    /// These files can't go in one message to this Fonso, or one of them isn't on the phone. Nothing was sent, and the words
    /// and the files are still in the field.
    Files(FileTrouble),
    /// This photo can't stand beside the answer or the question back, or no more can.
    Photo(NoPhoto),
    /// The words are too long for one message: more than 100,000 characters to a Fonso, or more than 16 KB in a room. Nothing was sent, and
    /// they stay in the field. For a share it's what the other app has given together with the note.
    TooLong,
    /// The chat message is larger than the computer takes as a JSON request.
    MessageTooLong(chat_outbox::RequestTooLong),
    /// The message or post doesn't offer this just now, for example because it has just left. Or the phone is being taken off its account,
    /// and nothing new goes out.
    NotNow,
    /// There's no such message or post any more. It has arrived, or another command has ended it. Also when nothing waits any more behind
    /// a row of a feature in the bell.
    Gone,
    /// To [`OnMessage::Edit`] and [`OnMessage::Delete`] of a message that waited at its computer: "The Fonso has it already."
    /// Nothing has come into the field.
    HasArrived,
    /// To [`OnVoice::Begin`]: nothing is recorded, for this reason.
    Voice(NotBegun),
    /// The same as [`HasArrived`](Self::HasArrived), but it goes on waiting, as far as anybody knows. The person can try again when it's offered.
    NotTakenBack,
    /// The computer could not recover the complete message. This retry did not send anything.
    RetryIncomplete,
}

/// What is new on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    /// The page.
    pub view: View,
    /// Rises with each batch of the page in one core.
    pub revision: u64,
    /// The news.
    pub content: Content,
}

/// The content of a page, or what has changed in it.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// For [`View::App`]. Always whole.
    App(Box<AppFacts>),
    /// For [`View::Home`].
    Home(ListChange<HomeRow>, HomeFacts),
    /// For [`View::Bell`].
    Bell(ListChange<NeedsRow>, phone_views::BellFacts),
    /// For [`View::Filter`].
    Filter(FilterNews),
    /// For [`View::Fonso`].
    Fonso(Box<FonsoNews>),
    /// For [`View::Details`].
    Details(Box<DetailsNews>),
    /// For [`View::Rooms`].
    Rooms {
        /// The rooms.
        rooms: ListChange<RoomLine>,
        /// What stands beside them.
        facts: RoomListFacts,
        /// The person's posts that haven't arrived for sure. Always all of them, also of rooms that aren't in the list. Those of
        /// one room stand in that room, too.
        posts: RoomsFacts,
    },
    /// For [`View::Room`].
    Room(Box<RoomNews>),
    /// For [`View::Room`], too: what the links to files, artifacts and questions in its posts open now, for the posts that were near
    /// ([`OnRoom::Near`](crate::OnRoom::Near)). It has only posts of which something is new, each with all of its links. **After a
    /// whole batch of the room nothing counts any more that was said before,** and it's said again.
    RoomLinks(Box<RoomLinks>),
    /// For [`View::Question`], with the number that each input on this page gives back. Always whole.
    Question(PageNumber, Box<phone_question::Page>),
    /// For [`View::Approval`]. Always whole.
    Approval {
        /// Each input on this page gives it back.
        number: PageNumber,
        /// The computer and the card, exactly as [`Kind::Open`] named them. It's always there: also while the card is being read, when it's
        /// gone, and when it can't be read. **A screen draws only a page that was opened with its own card.** There's a yes on it, and a
        /// page that comes late must not stand in the place of the next one, not even for a moment.
        ///
        /// It never changes, while [`Page::id`](phone_approval::Page::id) names the card that is on the page now: when somebody changes the
        /// settings once more, a newer card takes over the page.
        opened: ApprovalKey,
        /// The page.
        page: Box<phone_approval::Page>,
        /// The app's wording, separate from the page's facts and actions.
        words: Box<approval_words::Shown>,
        /// How to allow this phone to use the vault, when the approval needs that first.
        vault_hold: Option<approval_words::standing::VaultWords>,
        /// The face of the Fonso that asks, or for whose worker it is. It has nothing to do with the version of the page, so
        /// a new face never refuses a tap.
        face: Face,
        /// The text that has to be read before a yes. **It comes once for each opening,** together with the first page that names
        /// its number, and again only when the page was lost. Keep it as long as the page names this number, and drop it then,
        /// also from the screen. It's in memory only: no file, no log, no state that Android saves, no clipboard.
        text: Option<Arc<OpenedText>>,
        /// The computer said that it no longer knows this phone when the app tried to answer.
        computer_refuses_phone: bool,
    },
    /// For [`View::Notes`]. The first one is whole, and later ones have only what is new.
    Notes(Box<NotesNews>),
    /// For [`View::Version`]. Always whole.
    Version(Box<VersionPage>),
    /// For [`View::Document`]. Only rows of its text come piece by piece, everything else is always there.
    Document(Box<DocumentNews>),
    /// For [`View::Account`]. Always whole.
    Account(Box<AccountFacts>),
    /// For [`View::Chat`], with the number that each input on this page gives back. It's a whole page when it
    /// [says so](phone_chat::Batch::is_new), and else the steps that lead on from the last one. **A batch with another number
    /// than the page on the screen belongs to a chat that was open before,** and nothing is done with it.
    Chat(PageNumber, Box<phone_chat::Batch>),
    /// For [`View::Chat`], too: how the small pictures of rows look now, with the number of the page. It has only rows whose pictures
    /// look different, each with all of its pictures. A row that was named by no
    /// [`OnChat::Near`](crate::OnChat::Near) has empty places, in the form that its files say.
    ChatPictures(PageNumber, Vec<RowPictures>),
    /// For [`View::Chat`], too: how the Fonsos look that are named in the rows ([`Facts::fonsos`](phone_chat::Facts::fonsos)), with the number
    /// of the page. It has all of them each time, and comes when something in it is new, and once more after a whole page. One without a
    /// finished picture has its color, if that is known, and the screen draws the quiet circle in its place.
    ChatFaces(PageNumber, Vec<(FonsoId, Face)>),
    /// For [`View::Chat`], too: what the links to files, artifacts and questions open now, with the number of the page. It has only what is
    /// new or different, and names a link by what it leads to, wherever that stands in the chat.
    ChatLinks(PageNumber, ChatLinks),
    /// For [`View::Commands`], with the number of the chat's page, which each [`OnCommands`](crate::OnCommands) gives back. Always whole.
    /// As long as none has come for a page, there's nothing to show. One with another number than the chat on the screen belongs to a chat
    /// that was open before.
    Commands(PageNumber, Box<CommandsFacts>),
    /// For [`View::Step`]. Only the lines of its texts come piece by piece, everything else is always there.
    Step(Box<StepNews>),
    /// For [`View::Search`]. Only its hits come piece by piece.
    Search(Box<SearchNews>),
    /// For [`View::Permissions`], with the number that each input on this page gives back. Always whole.
    Permissions(PageNumber, Box<PermissionsFacts>),
    /// For [`View::Share`]. Always whole.
    Share(Box<ShareFacts>),
    /// For [`View::Fields`]. Always whole.
    Fields(Box<FieldsFacts>),
    /// For [`View::Calls`]. Always whole.
    Calls(Box<CallsFacts>),
    /// For [`View::Shortcuts`]. Always whole. They take the place of all that Kotlin has given to Android, and an empty list
    /// takes them away.
    Shortcuts(Vec<Shortcut>),
    /// For [`View::Record`]. Always whole.
    Record(Box<RecordFacts>),
    /// For [`View::Storage`]. Always whole.
    Storage(Box<StorageFacts>),
    /// For [`View::Feature`]. Always whole.
    Feature {
        /// The number of the page. When it isn't that of the page on the screen, nothing is done with it.
        number: PageNumber,
        /// The page, which only its feature can read.
        page: Option<Parcel>,
        /// The page has ended by itself. What stands in `page` then is its last word, if it has one. It's closed in the core.
        is_over: bool,
    },
}

impl From<phone_views::Batch> for Batch {
    fn from(batch: phone_views::Batch) -> Self {
        Self {
            view: View::of(batch.view),
            revision: batch.revision,
            content: match batch.content {
                phone_views::Content::Home(rows, facts) => Content::Home(rows, facts),
                phone_views::Content::NeedsYou(rows, facts) => Content::Bell(rows, facts),
                phone_views::Content::Filter(news) => Content::Filter(news),
                phone_views::Content::Fonso(news) => Content::Fonso(news),
                phone_views::Content::Details(news) => Content::Details(news),
                phone_views::Content::Rooms(RoomsNews { rooms, facts }) => Content::Rooms {
                    rooms,
                    facts,
                    // Whoever has them puts them in.
                    posts: RoomsFacts::default(),
                },
                phone_views::Content::Room(news) => Content::Room(news),
            },
        }
    }
}

impl Batch {
    /// Whether the screen can take it without having any earlier one.
    pub(crate) fn is_whole(&self) -> bool {
        match &self.content {
            Content::App(_)
            | Content::Question(..)
            | Content::Approval { .. }
            | Content::Account(_)
            | Content::Permissions(..)
            | Content::Commands(..)
            | Content::Share(_)
            | Content::Fields(_)
            | Content::Calls(_)
            | Content::Shortcuts(_)
            | Content::Record(_)
            | Content::Storage(_)
            | Content::Feature { .. }
            | Content::Version(_) => true,
            Content::Notes(news) => news.is_whole,
            Content::Document(news) => news.is_whole,
            Content::Chat(_, batch) => batch.is_new,
            // They come again after the whole page.
            Content::ChatPictures(..)
            | Content::ChatFaces(..)
            | Content::ChatLinks(..)
            | Content::RoomLinks(_) => false,
            Content::Step(news) => news.is_whole,
            Content::Search(news) => news.is_whole,
            Content::Home(rows, _) => matches!(rows, ListChange::Fresh(_)),
            Content::Bell(rows, _) => matches!(rows, ListChange::Fresh(_)),
            Content::Filter(news) => matches!(news.rows, ListChange::Fresh(_)),
            // Its two lists begin together.
            Content::Fonso(news) => matches!(news.lanes, ListChange::Fresh(_)),
            Content::Details(news) => matches!(news.work, ListChange::Fresh(_)),
            Content::Rooms { rooms, .. } => matches!(rooms, ListChange::Fresh(_)),
            Content::Room(news) => matches!(news.rows, ListChange::Fresh(_)),
        }
    }
}

/// What [`Cores::next_batch`](crate::Cores::next_batch) returns.
#[derive(Clone, Debug, PartialEq)]
pub struct Next {
    /// What there is.
    pub given: Given,
    /// When the work loop last ran, on [`Time::awake`](crate::Time::awake). When the newest one that the app has heard of
    /// is more than 40 seconds old while the app is in front, the loop hangs.
    pub loop_ran: Millis,
}

/// One thing for the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Given {
    /// A question to Android. It comes once.
    Question(Question),
    /// The answer to this question isn't needed any more. Close what is on the screen for it. No answer is expected,
    /// except for [`Ask::ForAFeature`].
    TakeBack(QuestionNumber),
    /// The answer to a command.
    Reply(Reply),
    /// News of a page.
    Batch(Batch),
    /// Something for the recorder. Each comes once, in its order. **When a core ends, its recorder has to be off,** because nobody would
    /// tell it to stop: the next core offers what was said until then.
    Recorder(RecorderOrder),
    /// Something for Android about a call. Each comes once, in its order. **What waits here must never wait behind a slow page:** give each
    /// one on at once.
    Call(CallOrder),
    /// Go there: a tapped alert of the account has led to one card or to several. A card's page is open in the core by then, and its
    /// batch, see [`AccountFacts::card`], can come just before this or right behind it. It comes once and needs no answer.
    Show(Place),
    /// Go to this page, because the person has tapped something on the page of a feature. It comes once and needs no answer. Opening the
    /// page is a command, as always.
    GoTo(GoTo),
    /// A place the add-computer sheet leads to. When `destination` is absent, discard any pending place of that life.
    AddingPlace {
        /// The addition that requested the move.
        life: u64,
        /// Where the app goes next, if the request still stands.
        destination: Option<AddingDestination>,
    },
    /// This feature wants its page opened now, over whatever is there. **Open it with a command, [`OnFeature::Open`],** as if the person
    /// had. It comes once.
    Opens {
        /// The name of the feature.
        feature: &'static str,
        /// Which page of it. Only the feature can read it.
        what: Parcel,
    },
    /// These alerts are over: what they were about doesn't wait any more, or its computer isn't paired any more. Take each from the
    /// screen **only if the notification with this tag still carries this ticket.** Otherwise a new alert has taken its place a
    /// moment ago. Some of them may be gone already. No answer is needed.
    TakeAway(Vec<Gone>),
    /// An alert that the app makes itself: a message to a Fonso has stopped for good, and the person doesn't have its chat in front. Show it
    /// like one that has come through Google. **Only after that** say so, with the receipt, to the one
    /// [`Alerts`](phone_alerts::Alerts) of the process. If the app ends before, the next core gives it once more.
    Alert {
        /// What to show.
        show: Box<Show>,
        /// For [`Alerts::done_with`](phone_alerts::Alerts::done_with).
        receipt: u64,
    },
    /// This phone belongs to no account, or doesn't any more. Whatever Kotlin still has of an earlier one has to go now: the
    /// alerts on the screen, pictures in memory, and these keys in Android's Keystore. **Do it before the next call.** The file of the
    /// alerts is deleted by then: the core and the alerts share one [`Alerts`](phone_alerts::Alerts).
    /// Nobody waits for an answer.
    ///
    /// It comes when the phone has signed out, when a `sent.db` was put aside, and at each start without an account, because
    /// the app may have ended in the middle of the last time. Then the list of keys is empty. A key that stays costs nothing.
    DeleteTheOld {
        /// The names of the keys: those of the proof, the approval key, and the one that signs after a tap if there may be one.
        keys: Vec<String>,
    },
    /// The phone has left its account, and this core has ended. Close it and open the next one at once, with the home page.
    /// This counts as no failure.
    ///
    /// **Forget everything that Kotlin has of this core:** its pages, all words in fields, and all commands, also those without a
    /// reply. Nothing of the old account may appear in the new one.
    StartOver,
    /// Nothing has happened. Only the time of the work loop is news.
    Nothing,
    /// The core has stopped after a panic and does nothing any more.
    Stopped {
        /// All of its threads have ended. Close it and open the next one. Until then this one may still write.
        gone: bool,
        /// What the panic said, for the record.
        why: String,
    },
    /// There's no core with this number, or it was closed.
    Closed,
}

/// Where the app goes when the person leaves the addition sheet by one of its buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddingDestination {
    /// Permissions for this app in Android's settings.
    AndroidSettings,
    /// The account's list of computers.
    Computers,
    /// The page of the exact computer from the addition.
    Computer(ComputerKey),
}

/// Something for the record about signed approvals. No signature, no word of a card and no name of a thing is in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SigningNote {
    /// What the page itself has to note.
    Page(phone_approval::Note),
    /// A computer doesn't take the phone's approval key.
    KeyRefused {
        /// The computer.
        computer: ComputerKey,
        /// It's its vault, and not the computer itself.
        by_the_vault: bool,
        /// Its code.
        code: String,
        /// A word that it gives for the reason.
        reason: Option<String>,
    },
    /// A computer doesn't take the phone's second key, which signs after a tap. In this session everything is signed with the first one there.
    SecondKeyRefused {
        /// The computer.
        computer: ComputerKey,
        /// Its code.
        code: String,
        /// A word that it gives for the reason.
        reason: Option<String>,
    },
    /// A vault has refused a whole yes, with this code.
    VaultRefused(String),
    /// Nobody knows whether a vault has allowed something. This is the last code that it has said, if there was one.
    VaultUnsure(Option<String>),
    /// A vault has allowed something, and the card's computer doesn't take the yes, with this code. Somebody has made a mistake
    /// there.
    CardRefused(String),
}

/// Something for the app's record of what has happened. None of them holds a word of a message, a name or a key of the
/// phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// What became of the answers that the last run of the app had kept.
    Cache(CacheStart),
    /// `sent.db` was put aside.
    PutAside(PutAside),
    /// The store has refused something.
    Store(Error),
    /// The account couldn't be opened although the key is the right one, so `sent.db` was put aside. If all other sealed values are
    /// whole, the storage is probably innocent, and the mistake is in this app.
    AccountUnreadable(Seals),
    /// The phone leaves its account.
    SignsOut(crate::joining::WhySignedOut),
    /// Something of a computer couldn't be read.
    Unreadable {
        /// The computer.
        computer: ComputerKey,
        /// What it was about.
        part: phone_views::Part,
        /// An answer or a notice.
        kind: UnreadKind,
        /// Why, without a word of it.
        reason: String,
    },
    /// The same for the board of a Fonso.
    UnreadableBoard {
        /// The computer.
        computer: ComputerKey,
        /// An answer or a notice.
        kind: UnreadKind,
        /// Why, without a word of it.
        reason: String,
    },
    /// The same for an answer about the history of a Fonso.
    UnreadableHistory {
        /// The computer.
        computer: ComputerKey,
        /// Why, without a word of it.
        reason: String,
    },
    /// The same for a room.
    UnreadableRoom {
        /// The computer.
        computer: ComputerKey,
        /// An answer or a notice.
        kind: UnreadKind,
        /// Why, without a word of it.
        reason: String,
    },
    /// A watch has ended by itself.
    WatchEnded(ComputerKey, phone_link::Thing, WatchEnd),
    /// A command couldn't be read. That's a mistake in the app.
    Malformed(CommandId),
    /// A computer has refused a post with a code that this version doesn't know.
    UnknownCode {
        /// The service.
        service: &'static str,
        /// The operation.
        operation: &'static str,
        /// The code.
        code: String,
    },
    /// Something about a yes that is a signature.
    Signing(SigningNote),
    /// Names of members in the open approval that this version doesn't know. Never a value.
    UnknownInCard(Vec<String>),
    /// The app couldn't read a batch of this page and has asked for the whole page. That's a mistake in the app.
    Again(View),
    /// The account's service has refused a call about new devices for a reason that isn't the end of the account.
    AccountRefuses,
    /// Something about alerts and their keys.
    Alerts(AlertsNote),
    /// A computer doesn't want to hear where the person is, with this code. It's asked again in its next session.
    PresenceRefused(ComputerKey, String),
    /// Something odd in a call. It holds nothing of what was said.
    Call(phone_call::Note),
    /// A line of the feature with this name.
    Feature(&'static str, String),
    /// Something about the permissions of a computer. It has codes in it and never what is allowed to whom.
    Permissions(ComputerKey, PermissionsNote),
    /// The library that draws has refused a picture of this kind and version, or it has panicked. The same picture isn't
    /// tried again before the next start.
    CannotBeDrawn {
        /// The kind, as the computers call it.
        kind: String,
        /// Its version.
        version: u32,
    },
    /// A finished picture couldn't be written, for this reason. The page goes on without it.
    PictureNotWritten(String),
    /// Android has refused to put the drawing thread behind all others, for this reason. It draws all the same, and the
    /// screen may stutter meanwhile. Told once by each core.
    DrawsAmongTheOthers(String),
}
