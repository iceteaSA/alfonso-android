//! What comes out: finished rows and the few facts beside them. No sentences: they're the screen's.

use std::{fmt, sync::Arc};

use phone_merge::{ComputerKey, FonsoId, Millis};
use serde::{Deserialize, Serialize};

/// Something that a program on a computer wrote: what a permission covers, or what has changed with a revoke.
///
/// It's shown as it stands and never becomes a part of the app's own sentences unmarked. Line ends and characters that turn
/// the direction of the text around are spaces, because with them one permission could read as another. The text is shared,
/// so a copy costs nothing worth counting.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TheirWords(pub(crate) Arc<str>);

impl TheirWords {
    /// The words.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Cleans a text as [`readable`](crate::readable) does, with at most so many characters. `None` if there is nothing to read.
    pub fn of(text: &str, most: usize) -> Option<Self> {
        crate::readable(text, most).map(|text| Self(text.into()))
    }
}

/// What a row is known by. It stays as long as the permission does, also when a second computer sends the same one or
/// another text for it.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowKey(pub(crate) Arc<str>);

impl RowKey {
    /// The key as a text. What it's made of means nothing.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for RowKey {
    fn from(text: &str) -> Self {
        Self(text.into())
    }
}

impl fmt::Debug for RowKey {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.0, to)
    }
}

/// Who may do something without asking, as the first level of the page groups them. It's the key of a [`HolderRow`], too,
/// and doesn't change with a name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HolderKey {
    /// One Fonso. What one of its workers holds is here, too.
    Fonso(FonsoId),
    /// One Fonso together with all its workers.
    FonsoAndWorkers(FonsoId),
    /// Every Fonso.
    AnyFonso,
    /// Everyone who works in the project in this folder, on whichever computers it is.
    Project(Arc<str>),
    /// The services of the computers. All of them are CortexKit's own.
    Modules,
    /// A module that the person has installed, by its id. It isn't one of CortexKit's. **The id always has to be shown,**
    /// because [the name](HolderRow::name) is only what the module says about itself.
    Installed(Arc<str>),
    /// The programs that the person has let in.
    Programs,
    /// Automations.
    Flows,
    /// The person's own.
    Yours,
    /// Somebody that this version of the app can't name. Never the person.
    Others,
}

/// One row of the first level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HolderRow {
    /// Who it is.
    pub key: HolderKey,
    /// The name of the Fonso or of the project, or the one that an installed module claims. `None` for a Fonso whose name
    /// nobody knows, for a module that has different names, and for all kinds that have their name from the screen. It's never
    /// an id.
    pub name: Option<Arc<str>>,
    /// **The page has to show the id beside the name,** or the folder of a project, because the name doesn't say who it is. It's
    /// so for a Fonso that this phone doesn't know by itself: its name is no more than the word of a computer, and that can call
    /// a Fonso like another one. It's also so when the phone knows two Fonsos by one name, when two projects on the page have
    /// one, for a Fonso or a project without a name, and always for an installed module. A group such as [`HolderKey::Programs`]
    /// has no id, and there it's `false`.
    pub needs_id: bool,
    /// How many permissions there are, refusals too. One that is removed on its computer and only waits for the others isn't
    /// among them, nor is one that [doesn't count](Row::counts) at the moment.
    pub count: u32,
}

/// What the person calls a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerName {
    /// The computer.
    pub key: ComputerKey,
    /// Its name.
    pub name: Arc<str>,
    /// The first characters of its key. Only there when another paired computer has the same name.
    pub mark: Option<Arc<str>>,
}

/// A computer as a row speaks about it. It needn't be paired with this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhichComputer {
    /// The computer, if it's paired with this phone and that is known.
    ///
    /// **`None` in a question or on a sheet:** the name is then only somebody's word, or there's none, so the
    /// [`short_id`](Self::short_id) has to stand beside it. It can still be one of the paired computers. `None` everywhere when two paired
    /// ones have this id.
    pub paired: Option<Arc<ComputerName>>,
    /// The name that the row gives it. `None` if the computer that sent the row doesn't know one, and when two paired computers have this id.
    pub name: Option<Arc<str>>,
    /// The first characters of its id, for when there's no name.
    pub short_id: Arc<str>,
}

/// A service on a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    /// Its id.
    pub id: Arc<str>,
    /// Its name from the computer's catalog, or the id if there's none.
    pub name: Arc<str>,
}

/// One permission: one row for the person, whichever computers have sent it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What it's known by.
    pub key: RowKey,
    /// Under whom it stands.
    pub holder: HolderKey,
    /// The name of whoever holds it, where [`holder`](Self::holder) is a whole group: the service, the program, the other
    /// person's Fonso.
    pub held_by: Option<TheirWords>,
    /// A worker of the Fonso holds it, and not the Fonso itself.
    pub through_worker: bool,
    /// What it covers.
    pub subject: TheirWords,
    /// The computer's own sentence about it. `None` if it says the same as [`subject`](Self::subject).
    pub sentence: Option<TheirWords>,
    /// The whole sentence about a refusal of several computers: "No Fonso may send email with Gmail to press@example.com." **It stands in
    /// the place of [`sentence`](Self::sentence) when it's there,** because it says more. It isn't signed, and the sheet of "Allow
    /// again…" makes its own from what is.
    pub line: Option<TheirWords>,
    /// Phrases read in the app's language. The filed row still decides what a tap does.
    pub read: Option<PermissionText>,
    /// The service that watches over it.
    pub module: Arc<Module>,
    /// It allows as much as the broadest choice that there is.
    pub broad: bool,
    /// Whether it allows something at all.
    pub effect: Effect,
    /// It's for all computers of the person, whichever there are, and not for a list of them. How it stands on each is said by
    /// [`places`](Self::places) and [`elsewhere`](Self::elsewhere).
    pub everywhere: bool,
    /// `false` if something keeps it from counting on each of its computers: [a refusal](Place::stopped_by), or that it
    /// [waits](Place::waiting) there. As long as it may count anywhere, also where the phone can't look, this is `true`.
    pub counts: bool,
    /// The methods that it's limited to, such as `GET`. Empty if there's no such limit, or none that can be read.
    pub methods: Arc<[Arc<str>]>,
    /// For a rule about mail, whom it's about.
    pub mail: Option<Mail>,
    /// When it ends by itself.
    pub ends: Ends,
    /// Its Fonso runs on another computer now, and this was left behind.
    pub fonso_is_on: Option<Arc<ComputerName>>,
    /// The paired computers that have it, in the order of pairing. There's always one.
    pub places: Vec<Place>,
    /// Computers on which it counts as well, as far as the others know, and that can't be asked themselves. A revoke
    /// doesn't reach them.
    pub elsewhere: Vec<Elsewhere>,
    /// It's over on every computer, each by its own word. As long as this is `false`, it may still be there somewhere,
    /// whatever a single [`Place`] says.
    pub revoked: bool,
    /// What the person can do with it here.
    pub offer: Offer,
}

/// A replacement for each of the filed texts on a permission row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PermissionText {
    /// What is allowed or refused.
    pub subject: Option<phone_causes::filed::Paragraphs>,
    /// How far the permission extends.
    pub scope: Option<phone_causes::filed::Paragraphs>,
    /// The statement made by a refusal.
    pub line: Option<phone_causes::filed::Paragraphs>,
    /// The reason given for removal.
    pub removal_note: Option<phone_causes::filed::Paragraphs>,
}

/// Whether a permission permits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Effect {
    /// It allows.
    #[serde(rename = "a")]
    Allowed,
    /// It's a lasting refusal.
    #[serde(rename = "r")]
    Refused,
    /// This version of the app can't tell. It may allow something.
    #[serde(rename = "u")]
    Unknown,
}

/// When a permission ends by itself. Both members can be there at once, and then it ends with whichever comes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ends {
    /// At this moment.
    pub at: Option<Millis>,
    /// The moment is over by the phone's clock, which may be wrong. The row stays until its computer says that it's gone.
    pub over: bool,
    /// With whoever holds it.
    pub with: Option<EndsWith>,
}

/// With what a permission ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EndsWith {
    /// The worker that holds it.
    Worker,
    /// The installed version of the automation.
    FlowVersion,
    /// Something else that ends by itself, such as one run of a program.
    Itself,
}

/// Whom a rule about mail is about. It never comes from a caption, which could say less.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mail {
    /// The rule in full.
    Rule(MailRule),
    /// Sender and recipients can't be read.
    Unreadable {
        /// The rule's id, so that the person can find it on the computer.
        id: Arc<str>,
    },
}

/// A rule about mail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailRule {
    /// The address of the account.
    pub account: Arc<str>,
    /// The senders, if there's more than one. Otherwise it's the account's address.
    pub from: Arc<[Arc<str>]>,
    /// The recipients.
    pub to: MailTo,
    /// The id of the connection to Google. `None` for Apple Mail.
    pub connection: Option<Arc<str>>,
    /// The computer that the mail goes out from, if it's another one than the one that sent the row. In the
    /// question "Allow again" and on a sheet it's also there when nobody can tell whether it's another one.
    pub sent_from: Option<WhichComputer>,
    /// Another rule of this holder reads the same and has another [`connection`](Self::connection).
    pub reads_like_another: bool,
}

/// To whom a rule lets somebody write.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MailTo {
    /// One address.
    #[serde(rename = "a")]
    Address(Arc<str>),
    /// Every address of a domain.
    #[serde(rename = "d")]
    AnyoneAt(Arc<str>),
    /// Everybody.
    #[serde(rename = "e")]
    Anyone,
    /// Only answers to mail that was sent to this address.
    #[serde(rename = "r")]
    RepliesTo(Arc<str>),
}

/// A permission on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The computer.
    pub computer: Arc<ComputerName>,
    /// How old this is.
    pub seen: Seen,
    /// How it stands there.
    pub state: PlaceState,
    /// It doesn't count there at the moment, by the newest word of the computer: a refusal covers all of it.
    pub stopped_by: Option<StoppedBy>,
    /// It doesn't count there yet, by the newest word of the computer. It can be revoked like any other.
    pub waiting: Option<Waiting>,
    /// The person can [confirm it](crate::Permissions::press_confirm) for this computer.
    pub can_confirm: bool,
    /// It's in force there, and something keeps it from working at the moment: the computer's own sentence, by its newest word. **It stands
    /// below the row as a warning,** and the row can be revoked as ever. Of several places, only one may have it.
    pub problem: Option<TheirWords>,
    /// This computer's own warning read in the app's language.
    pub read_problem: Option<phone_causes::filed::Paragraphs>,
}

/// Why something is on a computer and doesn't count there yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Waiting {
    /// It was allowed with a tap, and this computer wants to know that it was the person.
    #[serde(rename = "c")]
    NeedsCheck,
    /// For a reason that this version doesn't know.
    #[serde(rename = "o")]
    Other,
}

/// What keeps a permission from counting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoppedBy {
    /// This refusal, which is on the page itself.
    Refusal(OtherRow),
    /// One that isn't on the page, or that nobody can tell.
    Another,
}

/// Another row that a row or a question speaks about, and the way to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtherRow {
    /// Which row.
    pub row: RowKey,
    /// Under whom it stands. It can be another holder than that of the row that speaks about it.
    pub holder: HolderKey,
    /// Its words: [the whole sentence](Row::line), the computer's own one, or what it covers if there's none.
    pub words: TheirWords,
    /// For a rule about mail, whom it's about. The words may say less.
    pub mail: Option<Mail>,
}

/// How old something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seen {
    /// As old as the whole list of its computer, and that one still answers.
    WithTheList,
    /// It wasn't checked since this moment. `None` if the moment isn't known.
    NotSince(Option<Millis>),
}

/// How a row stands on one computer. It's still in force there in every state but [`Revoked`](Self::Revoked) and
/// [`Kept`](Self::Kept): a permission still allows, and **a refusal still forbids**.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaceState {
    /// The list has it, and nothing is under way. Of a refusal this means that it's in force.
    Allowed,
    /// The removal is on its way.
    Revoking {
        /// The computer wants to know who asks before it does that, and waits for it. So it is for every refusal.
        asks_the_person: bool,
    },
    /// The computer has said that it's over. The row goes with the next list.
    Revoked {
        /// What was running with it is being stopped.
        stopping: bool,
    },
    /// The revoke is kept until the module can do it.
    Pending {
        /// Since when, if the computer says it.
        since: Option<Millis>,
        /// What the module says about it.
        message: Option<TheirWords>,
    },
    /// Nobody knows whether it was revoked. The next list says it.
    NotKnown,
    /// The computer didn't answer, so nothing was sent.
    NotReached,
    /// It wasn't revoked.
    NotRevoked(NotRevoked),
    /// It's removed on this computer, and the row only says how far it is on the others.
    Kept(Kept),
    /// The person has signed something for it.
    Signed {
        /// What.
        change: SignedChange,
        /// How far that is. **Until a list says otherwise, everything is as before:** a permission still waits, and a refusal
        /// still forbids.
        state: SignedState,
    },
}

/// What a signature does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SignedChange {
    /// It confirms permissions that wait, so that they count on all their computers.
    Confirm,
    /// It takes refusals away on all their computers. **More is allowed then.**
    AllowAgain,
}

/// How far something is that the person has signed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SignedState {
    /// It goes to a computer as soon as that one is there.
    UnderWay,
    /// It may have arrived, and goes again to find out.
    Unsure,
    /// A computer has it and tells the others. That doesn't mean that it counts anywhere.
    Telling,
    /// The computer hasn't taken it.
    Refused,
    /// It never reached the computer and won't any more.
    NotReached,
    /// Nobody knows whether it has arrived. The next list says it.
    NotKnown,
}

/// Why a permission wasn't revoked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotRevoked {
    /// The computer wanted to know who asks, and that didn't complete.
    NotVerified,
    /// Another permission stands under the same id now. The new row says which.
    RowChanged,
    /// Approvals can't look at the modules for the moment. It has sent nothing.
    Unavailable,
    /// The computer refused it.
    Refused {
        /// Its code, for the record and not for the person. `None` if there's none that can be read.
        code: Option<Arc<str>>,
    },
}

/// How far a removal is that began on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    /// It was only removed here. Where it's still allowed is said by the other places of the row.
    Here,
    /// It's being removed on the others.
    Removing {
        /// How far each computer is.
        on: Arc<[RemovalOn]>,
    },
    /// It's removed on all computers.
    Everywhere {
        /// The computers.
        on: Arc<[RemovalOn]>,
    },
    /// It's removed here, and nobody has confirmed it for the others. The person can remove it there. If the row offers
    /// [`Offer::Revoke`], they can also ask this computer to tell the others once more.
    Failed {
        /// How it stands on each.
        on: Arc<[AllowedOn]>,
    },
    /// How far it is can't be read.
    Unreadable,
}

/// How far a removal is on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovalOn {
    /// The computer.
    pub computer: WhichComputer,
    /// How far.
    pub state: RemovalState,
}

/// The state of a removal on another computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RemovalState {
    /// Done.
    #[serde(rename = "d")]
    Removed,
    /// It waits for the computer.
    #[serde(rename = "q")]
    Queued,
    /// The computer has it.
    #[serde(rename = "p")]
    Pending,
    /// The computer hasn't said anything.
    #[serde(rename = "n")]
    NotConfirmed,
    /// A word that this version doesn't know.
    #[serde(rename = "o")]
    Other,
}

/// How a permission stands on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllowedOn {
    /// The computer.
    pub computer: WhichComputer,
    /// How it stands.
    pub state: AllowedState,
}

/// The state of a permission on another computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AllowedState {
    /// It counts there.
    #[serde(rename = "a")]
    Active,
    /// It was removed there.
    #[serde(rename = "r")]
    Removed,
    /// Its time is over there.
    #[serde(rename = "e")]
    Expired,
    /// Another one has taken its place there.
    #[serde(rename = "s")]
    Replaced,
    /// It waits for the computer.
    #[serde(rename = "q")]
    Queued,
    /// The computer has it.
    #[serde(rename = "p")]
    Pending,
    /// The computer hasn't said anything.
    #[serde(rename = "n")]
    NotConfirmed,
    /// The computer doesn't take it.
    #[serde(rename = "x")]
    Refused,
    /// A word that this version doesn't know.
    #[serde(rename = "o")]
    Other,
}

impl AllowedState {
    /// Whether it surely doesn't count there any more.
    pub fn is_over(self) -> bool {
        matches!(self, Self::Removed | Self::Expired | Self::Replaced)
    }
}

/// A computer on which a permission counts as far as another one knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Elsewhere {
    /// The computer.
    pub computer: WhichComputer,
    /// What is said about it. Never a state that [is over](AllowedState::is_over).
    pub state: AllowedState,
    /// Why it's not one of the [`places`](Row::places).
    pub why: NotHere,
}

/// Why a computer can't be asked about a permission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotHere {
    /// It isn't paired with this phone.
    NotPaired,
    /// It's paired, and its own list can't be read or is old.
    NotRead,
    /// The phone doesn't know the ids of all its computers, so this may be one of them.
    NotKnown,
    /// Only for a refusal: it's paired, and its own complete list doesn't have it, so nothing is forbidden there yet. A
    /// permission that a computer doesn't have is left out instead, because nobody has to be warned of it.
    NotThereYet,
}

/// What the person can do with a row on the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Offer {
    /// End the permission, on at least one computer.
    Revoke,
    /// Take the refusal away, on at least one computer.
    AllowAgain,
    /// Nothing here. It can be changed on a computer.
    OnComputer,
    /// Nothing, because it's being removed, is removed, or can't be read for the moment.
    Nothing,
}

/// Something that the person has to know about what the page shows. Each names a computer, and most a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// It hasn't answered since the app was started. Its rows are the last ones.
    NotYetRead {
        /// The computer.
        computer: Arc<ComputerName>,
        /// When it was read last. `None` if there is nothing of it.
        since: Option<Millis>,
    },
    /// It doesn't answer, or its answer can't be read.
    Silent {
        /// The computer.
        computer: Arc<ComputerName>,
        /// When it was read last. `None` if nothing of it is on the page.
        since: Option<Millis>,
    },
    /// It doesn't show its permissions to this phone.
    NotAllowed {
        /// The computer.
        computer: Arc<ComputerName>,
    },
    /// The module is off, and its rows are those from the last time that Approvals could read them.
    ModuleOff {
        /// The computer.
        computer: Arc<ComputerName>,
        /// The module.
        module: Arc<Module>,
        /// When that was.
        read_at: Option<Millis>,
    },
    /// What the module allows couldn't be read.
    ModuleUnread {
        /// The computer.
        computer: Arc<ComputerName>,
        /// The module.
        module: Arc<Module>,
    },
    /// The phone doesn't keep the module's rows about mail when the app ends, so they're missing until the next reading.
    NotKept {
        /// The computer.
        computer: Arc<ComputerName>,
        /// The module.
        module: Arc<Module>,
        /// How many.
        count: u32,
    },
    /// The module couldn't read some of its permissions. They don't apply until it can.
    ModuleIncomplete {
        /// The computer.
        computer: Arc<ComputerName>,
        /// The module.
        module: Arc<Module>,
    },
    /// This version of the app can't show some of the module's rows.
    RowsUnreadable {
        /// The computer.
        computer: Arc<ComputerName>,
        /// The module.
        module: Arc<Module>,
        /// How many.
        count: u32,
    },
}

/// Something that a module said after a revoke. The row that it belongs to is gone by then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// For [`Permissions::put_away`](crate::Permissions::put_away). Each has another one.
    pub id: u64,
    /// The computer.
    pub computer: Arc<ComputerName>,
    /// What was revoked.
    pub subject: TheirWords,
    /// The module's sentence.
    pub message: TheirWords,
}

/// The first level: who has something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The holders: the Fonsos in the order of their names, each followed by itself with its workers, then the others.
    pub holders: Vec<HolderRow>,
    /// Whether the page may say that nothing is allowed without asking. Only when every computer has answered completely.
    pub nothing: bool,
    /// The oldest moment at which one of the answering computers was read. The others have a [`Note`].
    pub checked_at: Option<Millis>,
    /// What isn't known.
    pub notes: Arc<[Note]>,
    /// What modules said after a revoke.
    pub said: Vec<Said>,
    /// Notices of restored permissions, in pairing order.
    pub went_back: Vec<WentBackNotice>,
}

/// A computer restored an older copy of its permissions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WentBackNotice {
    /// The paired computer named on the card.
    pub computer: Arc<ComputerName>,
    /// The day of the restored copy, in Unix milliseconds.
    pub to_ms: Millis,
    /// When the computer noticed the restore, in Unix milliseconds. This identifies the notice.
    pub noticed_at_ms: Millis,
    /// The computer offers the operation that acknowledges this notice.
    pub can_dismiss: bool,
}

/// The second level: the permissions of one holder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HolderPage {
    /// The holder. Its count is 0 when it has nothing any more.
    pub holder: HolderRow,
    /// The broad ones first, then by name.
    pub rows: Vec<Row>,
    /// As in [`Page::checked_at`].
    pub checked_at: Option<Millis>,
    /// As in [`Page::notes`]. What isn't known may belong to this holder, too.
    pub notes: Arc<[Note]>,
    /// As in [`Page::said`].
    pub said: Vec<Said>,
    /// The next moment at which the rows are other ones although nothing has happened.
    pub changes_at: Option<Millis>,
    /// Where several of these permissions can be [confirmed with one press](crate::Permissions::press_confirm_all).
    pub confirm_all: Vec<ConfirmAll>,
}

/// Several permissions of a holder wait for the person on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmAll {
    /// The computer.
    pub computer: Arc<ComputerName>,
    /// How many can be confirmed there, at least two. Rows that were allowed together are confirmed together and count as one.
    /// One press takes [`MAX_CONFIRMED`](crate::MAX_CONFIRMED) of them.
    pub count: u32,
}

/// What a search has found below one holder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The holder, with the number of all its permissions.
    pub holder: HolderRow,
    /// Those that were found, in the order of the holder's page. There's at least one.
    pub rows: Vec<Row>,
}
