//! What comes out: finished rows, one answer in full, and the few facts beside them. No sentences: they're the screen's.

use std::sync::Arc;

use phone_approval::{CardText, Kind, NoCheck, Paragraph, Target};
use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_permissions::{ComputerName, RowKey};

/// The whole page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Newest first. A row keeps its key as long as it's there, and two rows never change places.
    ///
    /// Rows of a computer that has answered late come in at their time, also above others. So the screen has to hold on to the
    /// first row that is visible, by its key, and not to a distance from the top.
    pub rows: Arc<[Arc<Row>]>,
    /// What was chosen above the list.
    pub choices: Choices,
    /// The page shows one Fonso alone, so there's nothing to choose about Fonsos.
    pub is_about_one: bool,
    /// The Fonsos to choose from, by name: those of the phone, and those that the answers have named.
    pub fonsos: Arc<[Named]>,
    /// Nothing can be shown yet, because the computers are being read for the first time.
    pub is_reading: bool,
    /// The computers are being read anew, and what is shown is from before.
    pub is_refreshing: bool,
    /// What comes below the last row.
    pub more: More,
    /// Why there's no row. `None` also if there's none and nobody can say that there is nothing: then see [`notes`](Self::notes).
    pub empty: Option<Empty>,
    /// The computers whose answers are missing or may be, in the order of pairing.
    pub notes: Vec<Note>,
    /// The computers whose history can be deleted now.
    pub can_delete: Vec<Arc<ComputerName>>,
    /// What became of deleting.
    pub deletions: Vec<Deletion>,
}

/// What was chosen above the list. The computers are asked for it, so nothing else is in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choices {
    /// "Answered by".
    pub by: Whose,
    /// One Fonso, or `None` for all.
    pub fonso: Option<FonsoId>,
}

/// Whose answers are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Whose {
    /// The person's own. The page starts with these: nearly all answers are given by Fonsos to their workers, and among them nobody
    /// would find the few of the person.
    #[default]
    You,
    /// Those that a Fonso has given.
    YourFonsos,
    /// All.
    Everybody,
}

/// What comes below the last row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum More {
    /// Nothing.
    None,
    /// There's more, see [`History::more`](crate::History::more).
    Can,
    /// It's being read.
    Loading,
}

/// Why a list without rows is empty. It's only said when every computer that keeps a history has answered to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Empty {
    /// "Nothing here yet. When you answer a request, it appears here."
    NothingYet,
    /// "No answers here.", with "Show all".
    NoneOfThese,
}

/// A computer of which something is missing or may be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The computer.
    pub computer: Arc<ComputerName>,
    /// Why.
    pub why: Missing,
    /// The oldest of its answers that is in the list. Everything older than this is missing, and what is newer than the others'
    /// last reading may be. `None` if nothing of it is in the list.
    pub down_to: Option<Millis>,
}

/// Why answers of a computer are missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Missing {
    /// "studio can't be reached right now, so its answers are missing here."
    Unreached,
    /// "studio needs an update to keep a history."
    NeedsUpdate,
    /// It doesn't show its history to this phone.
    Refused {
        /// Its code, for the record and not for the person. `None` if there's none that can be read.
        code: Option<Arc<str>>,
    },
    /// Its answer can't be read by this version of the app.
    Unreadable,
    /// It hasn't answered yet, or hasn't read down to where the list is.
    Reading,
    /// So many of its entries can't be read. The others are there.
    Entries(u32),
}

/// One answer as a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What it's known by.
    pub key: RowKey,
    /// When it was given, in Unix milliseconds by the clock of its computer.
    pub at: Millis,
    /// Who asked.
    pub who: Who,
    /// The Fonsos that it's for and that didn't ask themselves, as when the Credential Vault asks: "Credential Vault · for Cedar and
    /// Marble".
    pub for_whom: Vec<Named>,
    /// What kind of entry it is, for a symbol.
    pub what: What,
    /// What was asked for, in one line. `None` if the computer has written nothing.
    pub asked: Option<CardText>,
    /// The answer.
    pub given: Given,
    /// Who gave it, and where.
    pub by: By,
    /// The computer that it happened on. It's only there if another row of this Fonso from another computer reads the same.
    pub computer: Option<Arc<ComputerName>>,
    /// What is read instead of the filed text, without changing how this row is matched.
    pub wording: Option<crate::EntryWording>,
}

/// A Fonso. Its picture is found by its id.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Named {
    /// Its id.
    pub id: FonsoId,
    /// Its name. `None` if nobody knows it. It's never an id.
    pub name: Option<Arc<str>>,
}

/// Who asked.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    /// A Fonso.
    Fonso(Named),
    /// A worker of a Fonso.
    Worker {
        /// The Fonso that it works for.
        of: Named,
        /// What it was working on.
        title: Option<CardText>,
    },
    /// Somebody else, as the computer calls them: a quick session, a project, another computer.
    Other(CardText),
    /// The computer doesn't say it.
    NotNamed,
}

/// What kind of entry it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// A request was answered. A kind that this version doesn't know is [`Kind::Other`].
    Request(Kind),
    /// The person has allowed something on a page: with a switch, while installing, or by confirming a permission. Nobody has asked for
    /// it, so [`Row::who`] is [`Who::NotNamed`], and [`Row::for_whom`] has the Fonsos that got it.
    PermissionGiven,
    /// The person has taken back a "Don't allow" of all computers. As above, nobody has asked for it.
    DenialLifted,
    /// The person has ended something that was allowed.
    PermissionRemoved,
    /// The history was deleted up to here.
    HistoryDeleted,
}

/// An answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    /// What it means.
    pub effect: Effect,
    /// The computer's finished word for it, such as "Allowed once", the same in all apps. `None` if there's none. It's never made
    /// from anything else: what stood on the button can say something different.
    pub answer: Option<CardText>,
}

/// What an answer means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Effect {
    /// It was allowed, or a part of it.
    Allowed,
    /// It wasn't allowed.
    NotAllowed,
    /// A refusal was taken back. That alone allows nothing: it's asked for again from then on.
    AllowedAgain,
    /// A permission was ended.
    Revoked,
    /// A "Don't allow" was taken away, or something was ended and the computer is too old to say what it was.
    Removed,
    /// The history was deleted.
    Deleted,
    /// This version can't tell. It must not be shown as allowed.
    NotKnown,
}

/// Who gave an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum By {
    /// The person.
    You(Device),
    /// A Fonso, for its worker.
    Fonso(Named),
    /// The computer uses a word that this version doesn't know. It's never shown as the person.
    NotKnown,
}

/// Where the person gave an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Device {
    /// On this phone.
    ThisPhone,
    /// On another device.
    Other {
        /// Its name.
        name: Arc<str>,
        /// What it is. If it's a computer, the answer was given in Alfonso there: "Alfonso on Laptop".
        kind: DeviceKind,
    },
    /// In Alfonso on the computer itself: "Alfonso on studio".
    AlfonsoOn(Arc<str>),
    /// "A device that's no longer paired".
    NoLongerPaired {
        /// Its last name, if the computer still has it.
        name: Option<Arc<str>>,
        /// What it was.
        kind: DeviceKind,
    },
    /// The computer doesn't name it. That says nothing about whether it's paired.
    NotKnown,
}

/// What a device is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeviceKind {
    /// A computer.
    Computer,
    /// A phone.
    Phone,
    /// The computer doesn't say it, or in a word that this version doesn't know.
    NotKnown,
}

/// One answer in full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// That of its row.
    pub key: RowKey,
    /// When it was given, in Unix milliseconds by the clock of its computer.
    pub at: Millis,
    /// The computer that it happened on.
    pub computer: Arc<ComputerName>,
    /// Who asked.
    pub who: Who,
    /// The Fonsos that it's for and that didn't ask themselves, as when the Credential Vault asks: "Credential Vault · for Cedar and
    /// Marble".
    pub for_whom: Vec<Named>,
    /// What kind of entry it is.
    pub what: What,
    /// What was asked for, in one line.
    pub summary: Option<CardText>,
    /// The title of the request.
    pub title: Option<CardText>,
    /// The question in full.
    pub prompt: Vec<Paragraph>,
    /// What it was about. Its id, which only a plugin has, is its name in the catalog, for its picture.
    pub target: Option<Target>,
    /// The facts.
    pub facts: Vec<Detail>,
    /// What exactly was allowed, or what was asked for if it wasn't.
    pub details: Vec<Detail>,
    /// "Not allowed": what was asked for as well, if only a part was allowed.
    pub refused: Vec<Detail>,
    /// What was chosen on the request.
    pub picked: Vec<CardText>,
    /// "Your answer", or that of the Fonso.
    pub given: Given,
    /// Who gave it, and where.
    pub by: By,
    /// "Verify it's you: Confirmed". Otherwise it wasn't asked, or not confirmed, and nothing is said.
    pub is_verified: bool,
    /// "Shortened when it was saved."
    pub is_shortened: bool,
    /// Something in the entry can't be read by this version, so this isn't all of it.
    pub is_incomplete: bool,
    /// The buttons "Cedar's permissions" lead to these Fonsos: the one that asked, and then those of [`for_whom`](Self::for_whom).
    /// They are only there for an answer that was given to last. Whether it still counts is said by that page alone.
    pub permissions_of: Vec<Named>,
    /// The entry's words in the current language; its original text is still available.
    pub wording: Option<crate::EntryWording>,
}

/// A text with its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    /// Its name.
    pub label: Option<CardText>,
    /// The text, whole.
    pub text: Vec<Paragraph>,
    /// The computer says that it's a command, so it's drawn in letters of one width, with every space.
    pub is_command: bool,
}

/// Which question a yes is for. A screen only gives back the one that it got.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QuestionId(pub u64);

/// "Delete the history on studio?"
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// For [`History::confirm`](crate::History::confirm).
    pub id: QuestionId,
    /// The computer.
    pub computer: Arc<ComputerName>,
}

/// What became of deleting the history of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deletion {
    /// The computer.
    pub computer: Arc<ComputerName>,
    /// How far it is.
    pub state: Deleting,
    /// The delete isn't under way any more, so the person can [put its line away](crate::History::put_away). `true` also for
    /// [`Deleting::NotKnown`], although the computer is asked once more what became of it when it has a new session or the page is read
    /// anew.
    pub is_over: bool,
}

/// How far deleting is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deleting {
    /// Android asks the person who they are. Nothing was sent.
    Verifying,
    /// It's on its way.
    Sending,
    /// The answer was lost, and the computer is asked for its list.
    Checking,
    /// The computer has deleted it.
    Done,
    /// The check of the person didn't complete, or the computer doesn't accept it. Nothing was deleted.
    NotVerified,
    /// The check can't be done on this phone. Nothing was deleted.
    NoCheck(NoCheck),
    /// The computer couldn't be reached. Nothing was deleted.
    NotReached,
    /// The answer was lost, and the list shows that nothing was deleted until then.
    StillThere,
    /// Nobody knows whether it was deleted.
    NotKnown,
    /// The computer has refused it. Nothing was deleted.
    Refused {
        /// Its code, for the record and not for the person. `None` if there's none that can be read.
        code: Option<Arc<str>>,
    },
}

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// The machine id, if it is known and belongs to only this paired computer. For display names only.
    pub machine: Option<Arc<str>>,
    /// What it is.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
    /// Whether it keeps a history, and so offers [the call that reads it](crate::HISTORY). `None` while the phone hasn't heard what
    /// it offers.
    pub keeps_history: Option<bool>,
}
