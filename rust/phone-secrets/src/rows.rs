//! What the page shows, as finished rows. There are no sentences here, only words for them, names, moments and numbers.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, MemberComputer, Millis};
use sentences::Sentence;

pub use crate::{
    address::{AddressTrouble, PathTrouble},
    editing::{EditPage, FieldId, OnEdit, SeenEdit, WebsiteField},
    home::{Kept, Line, Says},
    place::{Place, PlaceKind, PlaceTrouble},
    seal::{LinkTrouble, Looked, ValueTrouble},
    why::{NoChanges, Why},
};

/// A computer that is paired with this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct At {
    /// Which one.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
}

/// Which secret a tap on a card is about: its name, which life of that name, and at which vault. Everything on the card goes there.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CardKey {
    /// Its name.
    pub name: Arc<str>,
    /// The vault gives a new secret under an old name another one.
    pub incarnation: Arc<str>,
    /// The computer whose list the card comes from.
    pub vault: ComputerKey,
}

/// Which permission a tap on "Revoke" is about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowKey {
    /// The vault's id for the permission.
    pub id: Arc<str>,
    /// The digest of its signed record. Two versions of one permission are two rows.
    pub digest: Option<Arc<str>>,
    /// The vault for whose computer it counts.
    pub on: Arc<str>,
    /// The computer whose list the row comes from. Its vault is asked to end it.
    pub vault: ComputerKey,
}

/// Which sheet something is about. A question whose words change becomes another one, and a yes to the old one does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SheetId(pub u64);

/// Which saving the open form is about. The vault sees the same id on each attempt.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SavingId(pub Arc<str>);

/// The page of the secrets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Where the secrets are.
    pub kept: Kept,
    /// Paired computers that are still being asked where the secrets are.
    pub asking: Vec<At>,
    /// Paired computers that couldn't be asked.
    pub silent: Vec<At>,
    /// Why nothing can be changed from this phone. Then nothing on the page offers it either.
    pub no_changes: Option<NoChanges>,
    /// The list. `None` until there's one.
    pub list: Option<Shown>,
    /// The list is being read.
    pub is_reading: bool,
    /// Why the last reading has brought nothing. A list that is there stays.
    pub trouble: Option<ListTrouble>,
    /// The "+" is there.
    pub can_add: bool,
    /// What the page says about something that has ended, the oldest first.
    pub said: Vec<Said>,
    /// When a row changes by itself, so that the page has to be made anew.
    pub changes_at: Option<Millis>,
}

/// Why a list couldn't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListTrouble {
    /// The computer hasn't answered.
    NoAnswer,
    /// It has refused.
    Refused(Why),
    /// It has answered something that this version of the app can't read.
    Unreadable,
}

/// The list of one vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// When it was read.
    pub checked_at: Millis,
    /// The computer is still catching up with the others. Until then no permission is shown at all, because some could be
    /// missing.
    pub is_catching_up: bool,
    /// One for each secret, by name. With a search only those that fit.
    ///
    /// A secret that is kept on another computer only has its card here, too, from the list of that computer. So one name can have
    /// two cards, with two values.
    pub cards: Vec<Card>,
    /// SSH keys that somebody may use.
    pub ssh_keys: Vec<SshKey>,
    /// Secrets that only other computers have.
    pub elsewhere: Vec<Elsewhere>,
    /// Passwords reported by other computers when their own lists aren't known.
    pub programs_elsewhere: Vec<ProgramElsewhere>,
    /// What other computers say that they allowed, one section for each of them. The page's vault can't check any of it, so it
    /// stands apart from the permissions on the cards. **An empty list doesn't mean that there's no such permission.**
    pub reported: Vec<ReportedBy>,
    /// So many rows can't be shown.
    pub unreadable: u32,
    /// There's no secret at all, whatever is searched for.
    pub is_empty: bool,
    /// The page's vault couldn't read which revocations still need confirmation from another computer.
    pub shown_grants_incomplete: bool,
}

/// A password row reported by another vault, identified by both computer and name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramElsewhere {
    /// The computer where the password works.
    pub computer: MemberComputer,
    /// The name on that computer's list.
    pub name: Arc<str>,
    /// The program and users for which it can be used.
    pub targets: Vec<Program>,
    /// What a tap must name to delete this exact row; absent when the reporting vault can't do that.
    pub delete: Option<ElsewhereKey>,
}

/// The versions shown by one vault for a password saved on another computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElsewhereKey {
    /// The vault from whose list the row came.
    pub vault: ComputerKey,
    /// The id where the password works.
    pub computer: Arc<str>,
    /// What the password is called on that computer.
    pub name: Arc<str>,
    /// Exactly the versions in the reporting vault's list, sorted by item id.
    pub items: Vec<phone_signed::SyncedVersion>,
}

/// One secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// For every tap on it.
    pub key: CardKey,
    /// What it is.
    pub kind: SecretKind,
    /// Where it's used.
    pub used: Used,
    /// The computer can't use it any more.
    pub broken: Option<Broken>,
    /// It's kept on this computer only.
    pub only_on: Option<At>,
    /// The computer that has it is another one than the page lives from, and doesn't answer. What stands here is its last word, and
    /// nothing can be done with it.
    pub is_silent: bool,
    /// Its computer is still catching up with the others, so no permission is shown.
    pub is_catching_up: bool,
    /// Paired computers that don't have it yet, because CortexKit there is too old. `None` in the list: one that isn't paired
    /// with this phone.
    pub waiting: Vec<Option<At>>,
    /// The permissions on the vault's own computer.
    pub here: Vec<Row>,
    /// The permissions on other computers.
    pub others: Vec<OnOther>,
    /// So many permissions can't be shown. Then nobody can say that no Fonso may use it.
    pub unreadable: u32,
    /// Computers that still have an older value of it, or the one that this computer waits for.
    pub on_the_way: Vec<Sentence>,
    /// "Edit…". `None` if this phone can't change it at all.
    pub edit: Option<EditButton>,
    /// "Keep on one computer" and "Share again".
    pub keeping: Keeping,
    /// "Delete".
    pub delete: Delete,
}

/// The button that opens the page of a saved key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditButton {
    /// What it says.
    pub label: Sentence,
    /// It can be tapped now.
    pub can: bool,
    /// Why not, if there's something to say about it.
    pub why: Option<Sentence>,
}

/// How it stands with keeping a secret on one computer only, and with sharing it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keeping {
    /// What the card offers.
    pub offers: KeepOffer,
    /// It can be tapped now, or why not.
    pub works: Result<(), ChangeBlocked>,
    /// What becomes of such a change. Until it's over, nothing else is offered for this secret, not even "Delete".
    pub change: Option<KeepChange>,
}

/// What a card offers about where the secret is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeepOffer {
    /// Nothing.
    Nothing,
    /// The computers have different values under this name. One has to be chosen first, at a computer: keeping the secret on one of
    /// them would delete the other value everywhere.
    ChooseVersionFirst,
    /// Several computers could keep it: [`Secrets::press_keep`](crate::Secrets::press_keep) opens the sheet for it.
    Choose,
    /// Only this one could, so there's no sheet: [`Secrets::keep_on`](crate::Secrets::keep_on).
    KeepOn(At),
    /// It's kept on one computer, and can be shared with all of them again: [`Secrets::share`](crate::Secrets::share).
    Share,
}

/// A secret is being kept on one computer, or shared again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeepChange {
    /// The computer that keeps it, or that shares it.
    pub computer: At,
    /// It's kept there only. Otherwise it's shared.
    pub is_kept: bool,
    /// How far it is.
    pub how_far: HowFar,
}

/// How far a [`KeepChange`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HowFar {
    /// Nothing has left yet: that computer is asked for its own row.
    Checking,
    /// It's on its way.
    UnderWay {
        /// The computer has asked on this phone who is there, and waits for that.
        waits_for_person: bool,
    },
    /// The computer has done it. Its list is read anew.
    Done,
    /// The computer keeps it, and the one that this card comes from hasn't heard of that yet. It still has its copy.
    NotHeardHere,
    /// Nobody knows whether it has arrived. The next list says it.
    NotKnown,
}

/// What a secret is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SecretKind {
    /// A key for a service.
    Key,
    /// A login for a website.
    Login,
    /// The password for `sudo`.
    Sudo,
    /// Something that this version doesn't know.
    Other,
}

/// Where a secret is used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Used {
    /// A key.
    Key {
        /// Where it may be sent to.
        to: Vec<Destination>,
        /// Where in the request it goes. `None`: a place that this version doesn't know.
        place: Option<Place>,
    },
    /// A login for these websites.
    Login(Vec<Arc<str>>),
    /// `sudo` as these users.
    Sudo(Vec<Arc<str>>),
    /// This version can't show it.
    Unreadable,
}

/// One place that a key may be sent to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    /// The address as a person reads it, with its port if it isn't the usual one.
    pub address: Arc<str>,
    /// The path that it's limited to.
    pub path: Option<Arc<str>>,
    /// It counts for any one name directly below this one.
    pub any_below: Option<Arc<str>>,
}

/// Why the computer can't use a secret any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Broken {
    /// It can't read it. It has to be deleted and saved again.
    CantRead,
    /// It doesn't send a key to such an address any more. It has to be deleted and saved again, too.
    AddressRefused,
    /// The password was restored on a computer where it can't be used.
    OtherComputer,
    /// It says why, in a word that this version doesn't know. For the record.
    Because(Arc<str>),
}

/// The permissions that count on another computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnOther {
    /// Which one. `None` if it isn't paired with this phone.
    pub computer: Option<At>,
    /// The secret of this name there may be another one.
    pub may_differ: bool,
    /// The permissions.
    pub rows: Vec<Row>,
    /// So many can't be shown.
    pub unreadable: u32,
}

/// A secret that only other computers have. There's nothing to delete here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Elsewhere {
    /// Its name.
    pub name: Arc<str>,
    /// Who may use it there.
    pub others: Vec<OnOther>,
}

/// An SSH key that somebody may use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshKey {
    /// The vault's name for it.
    pub id: Arc<str>,
    /// Its fingerprint, as SSH shows it.
    pub fingerprint: Arc<str>,
    /// Who may use it.
    pub rows: Vec<Row>,
    /// So many permissions can't be shown.
    pub unreadable: u32,
}

/// One permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// For "Revoke".
    pub key: RowKey,
    /// Who may use the secret.
    pub holder: Holder,
    /// For how long.
    pub lasts: Lasts,
    /// When it ends.
    pub ends_at: Option<Millis>,
    /// That moment has passed, and the next list may not have the row any more. The page changes by itself then, see
    /// [`Page::changes_at`].
    pub has_ended: bool,
    /// When it was used last. `None`: not yet, or the computer can't say.
    pub used_at: Option<Millis>,
    /// The HTTP methods that an automation is limited to.
    pub methods: Vec<Arc<str>>,
    /// It covers fewer websites than the secret does, because some were added since. This names those that it covers.
    pub covers: Option<Sentence>,
    /// The permission covers signing in, not only filling the login.
    pub sign_in: bool,
    /// The program that it's for.
    pub program: Option<Program>,
    /// How it stands.
    pub state: RowState,
    /// "Revoke" is there.
    pub can_revoke: bool,
}

/// The permissions that one other computer says it allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedBy {
    /// The computer that says so.
    pub computer: ReportedComputer,
    /// The secrets there, by name. One with the same name on a card is another one.
    pub secrets: Vec<ReportedSecret>,
}

/// A computer that reports permissions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedComputer {
    /// Which one, with its name from the pairing or from the account. It needn't be paired with this phone.
    pub member: MemberComputer,
    /// The end of its fingerprint. It's there when the computer has no name, or when another one has the same.
    pub mark: Option<Arc<str>>,
}

/// One secret of a computer that reports permissions for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedSecret {
    /// Its name there.
    pub name: Arc<str>,
    /// The permissions, each in a row of its own.
    pub rows: Vec<ReportedRow>,
}

/// Which report a tap on "Revoke" is about, and in which reading of which vault it stood.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReportKey {
    /// The computer from whose list the report comes. Its vault is asked to end the permission.
    pub vault: ComputerKey,
    /// The reading of that list. A tap on a row of an earlier one does nothing.
    pub reading: u64,
    /// The vault of the computer that says it allowed this.
    pub computer: Arc<str>,
    /// The id of the permission.
    pub id: Arc<str>,
    /// The digest of its signed record.
    pub digest: Arc<str>,
}

/// One permission that another computer says it allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedRow {
    /// For "Revoke".
    pub key: ReportKey,
    /// Who may use the secret there.
    pub holder: Holder,
    /// What for, and for how long.
    pub scope: ReportedScope,
    /// What is known of ending it.
    pub state: ReportState,
    /// "Revoke" is there.
    pub can_revoke: bool,
}

/// How far a reported permission reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedScope {
    /// For how long.
    pub lasts: Lasts,
    /// When it ends.
    pub ends_at: Option<Millis>,
    /// The HTTP methods that it's limited to. Empty without a limit.
    pub methods: Vec<Arc<str>>,
    /// It covers signing in.
    pub sign_in: bool,
    /// The program that it's for.
    pub program: Option<Program>,
    /// The installation of the automation, only when nothing else tells this permission from another one on the page.
    pub install: Option<Arc<str>>,
}

/// What is known of ending a reported permission. **None of these says that it has ended:** only its own computer could.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReportState {
    /// Nobody has asked for it, as far as this phone knows.
    Reported,
    /// The request is on its way.
    Asking,
    /// The vault has begun to end it. It may still work on the other computer.
    Started,
    /// Nobody knows whether the request has arrived.
    NotKnown,
}

/// Who may use a secret. A name for the id has the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holder {
    /// A Fonso.
    Fonso {
        /// Which one. `None` if the computer has named none.
        id: Option<FonsoId>,
        /// Its workers may, too.
        workers: bool,
    },
    /// One worker of a Fonso.
    Worker {
        /// Of which Fonso.
        of: Option<FonsoId>,
    },
    /// One version of an automation. It ends with that version, so there's no "Revoke", only the way to the automation.
    Automation {
        /// Its id.
        id: Arc<str>,
        /// The version.
        version: i64,
    },
    /// Something that this version doesn't know.
    Other,
}

/// How long a permission lasts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lasts {
    /// For one use.
    Once,
    /// For an hour.
    Hour,
    /// For a day.
    Day,
    /// Until it's revoked.
    UntilRevoked,
    /// As long as this version of the automation is installed.
    Version,
    /// Something that this version doesn't know.
    Other,
}

/// What a permission for a program lets it do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Program {
    /// Run `sudo` as this user.
    Sudo {
        /// The user.
        user: Arc<str>,
    },
    /// Log in to another computer.
    Ssh {
        /// The user there.
        user: Arc<str>,
        /// The other computer, as a person reads it, with its port if it isn't the usual one.
        address: Arc<str>,
    },
}

/// How a permission stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowState {
    /// It counts.
    Active,
    /// It's there and doesn't count yet.
    NotYet,
    /// It's for another computer, and that one hasn't said lately that it has it.
    NotConfirmed,
    /// The person has just taken it back, and it's on its way.
    Revoking,
    /// It's being removed. On another computer it still counts until that one has heard of it.
    Removing,
    /// The other computer hasn't confirmed the removal for ten minutes. "Revoke" is there again.
    RemovalNotConfirmed,
    /// The computer has said that it doesn't count any more.
    Removed,
    /// Nobody knows whether the "Revoke" has arrived.
    NotKnown,
    /// The "Revoke" came to nothing, for this reason. It still counts.
    NotRevoked(Why),
    /// A word that this version doesn't know.
    Other,
}

/// How it stands with "Delete" on a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delete {
    /// It's there.
    Offered,
    /// Not at the moment, for this reason.
    NotNow(ChangeBlocked),
    /// The vault is asked what it would delete.
    Checking,
    /// It's being deleted.
    Deleting,
    /// Nobody knows whether it was deleted. The next list says it.
    NotKnown,
}

/// Why a card doesn't offer a change now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeBlocked {
    /// A delete is under way.
    Deleting,
    /// A change to keep the secret on one computer is under way.
    Keeping,
    /// A change to share the secret again is under way.
    Sharing,
    /// The computer isn't answering.
    NoAnswer,
    /// The phone is still waiting for its first reading of the vault.
    Reading,
    /// The phone still doesn't know enough about this vault to make the change.
    NotKnownYet,
    /// The computer doesn't allow changes from this phone.
    NoChanges(NoChanges),
    /// Nothing on the card can be tapped for this change.
    NotOffered,
    /// The person must first choose which version of this secret to keep.
    ChooseVersionFirst,
}

/// Something that has ended, for the page to say once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// For [`Secrets::put_away`](crate::Secrets::put_away).
    pub id: u64,
    /// The secret. For an SSH key its id.
    pub name: Arc<str>,
    /// The computer that it was about.
    pub computer: Arc<str>,
    /// What has ended.
    pub what: Ended,
}

/// How something has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The vault has deleted the secret, on all computers that had it.
    Deleted,
    /// Nothing was deleted, because the secret isn't what the person had in front of them any more.
    NotDeletedChanged,
    /// Nothing was deleted, because of this.
    NotDeleted(Why),
    /// Nothing was deleted, because the check of the person didn't complete.
    NotDeletedNotVerified,
    /// Nothing was deleted, because this phone couldn't sign.
    NotDeletedNotSigned,
    /// The computer hasn't confirmed it, and the secret is still there.
    NotConfirmedStillThere,
    /// Nobody can say whether it was deleted.
    NotKnown,
    /// The permission had ended already.
    RevokedBefore,
    /// The vault surely hasn't begun to end a permission that another computer reports.
    RevocationNotStarted,
    /// After the last attempt ended, the vault's list didn't have the secret.
    NotSaved,
    /// It was saved, and somebody has deleted it since.
    DeletedSince,
    /// The person has left its page, and then the vault refused it. The bytes are gone.
    SavingRefused(Why),
    /// The person has left the page of a saved key, and nobody knows whether their change was saved.
    LeftUnclear(Sentence),
    /// Keeping it on this computer only has ended like this.
    KeptOnOne(KeepEnd),
    /// Sharing it with all computers again has ended like this.
    SharedAgain(KeepEnd),
}

/// How keeping a secret on one computer has ended, or sharing it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeepEnd {
    /// The computer has done it.
    Done,
    /// The answer was lost, and the list shows that nothing has happened.
    NotConfirmedStillAsBefore,
    /// Nothing has happened, because the secret isn't what the person had in front of them any more.
    RowChanged,
    /// Nothing has left, because that computer's own row is another one.
    NotTheSame(NotTheSame),
    /// Nothing has happened: the computer doesn't have the secret any more.
    Gone,
    /// Nothing has happened, because of this.
    NotDone(Why),
    /// Nobody can say what became of it.
    NotKnown,
}

/// Why the row of a computer isn't the one on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotTheSame {
    /// It doesn't have the secret.
    Gone,
    /// It has something else under this name, or another version of it.
    Another,
    /// It's kept only there already.
    OnlyThereAlready,
    /// It sees different values under this name.
    ChooseVersionFirst,
    /// It has it and can't use it, or this version of the app can't read what it says. The others would delete their good copies.
    CantBeRead,
}

/// The sheet over the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sheet {
    /// The question before a "Revoke".
    Revoke(RevokeQuestion),
    /// The question before a "Revoke" of a permission that another computer reports.
    RevokeReported(Box<ReportQuestion>),
    /// The question before a "Delete".
    Delete(DeleteQuestion),
    /// Which computer keeps the secret.
    Keep(KeepQuestion),
    /// A new secret.
    Add(Box<FormPage>),
    /// Changing the websites of a saved key, or the key itself. It takes the place of the whole page.
    Edit(Box<EditPage>),
    /// The key that an automation waits for.
    Service(Box<ServicePage>),
}

/// The question before a permission is taken back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevokeQuestion {
    /// For [`Secrets::confirm`](crate::Secrets::confirm).
    pub id: SheetId,
    /// The secret, or the id of the SSH key.
    pub name: Arc<str>,
    /// Who loses it.
    pub holder: Holder,
    /// Where it counts. `None` for a computer that isn't paired with this phone.
    pub computer: Option<At>,
    /// It counts on the computer whose vault is asked, so it ends at once.
    pub is_here: bool,
    /// So many versions of it end together.
    pub versions: usize,
}

/// The question before the page's vault is asked to end a permission that another computer reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportQuestion {
    /// For [`Secrets::confirm`](crate::Secrets::confirm).
    pub id: SheetId,
    /// The secret on the other computer.
    pub name: Arc<str>,
    /// Who loses it.
    pub holder: Holder,
    /// The computer that says it allowed this.
    pub computer: ReportedComputer,
    /// The computer whose vault is asked.
    pub vault: At,
    /// That vault has a secret of its own with the same name, and nothing happens to it.
    pub has_same_name: bool,
    /// Which one it is, when the page has another report for the same secret and holder. `None` when there's nothing to confuse.
    pub scope: Option<ReportedScope>,
}

/// The question before a secret is deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteQuestion {
    /// For [`Secrets::confirm`](crate::Secrets::confirm).
    pub id: SheetId,
    /// The secret.
    pub name: Arc<str>,
    /// The computer whose vault does it.
    pub computer: At,
    /// All computers remove it, and so many saved versions of it go. `None`: only this one has it.
    pub everywhere: Option<usize>,
    /// The computer where the password works, if it isn't the vault doing the deletion.
    pub of_another: Option<MemberComputer>,
    /// When the vault forgets that it was asked, by its own clock.
    pub ends_at: Millis,
    /// The person has said yes, and the check is open.
    pub is_signing: bool,
}

/// The question which computer keeps a secret. All others delete theirs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeepQuestion {
    /// For [`Secrets::pick`](crate::Secrets::pick) and [`Secrets::keep_picked`](crate::Secrets::keep_picked).
    pub id: SheetId,
    /// The secret.
    pub name: Arc<str>,
    /// The computers, in the order of pairing. Nothing is picked before the person has done so.
    pub computers: Vec<KeepChoice>,
    /// The picked one can keep it, and the button works. It's called by that computer.
    pub can_keep: bool,
}

/// One computer that could keep a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeepChoice {
    /// Which one.
    pub computer: At,
    /// The person has picked it.
    pub is_picked: bool,
    /// How it stands with it.
    pub state: ChoiceState,
}

/// How it stands with a computer that could keep a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChoiceState {
    /// It can be picked. What it has is looked at then.
    Free,
    /// It isn't connected, so it can't be picked.
    NotConnected,
    /// It's connected and hasn't said yet whether it can do this.
    NotKnownYet,
    /// Nothing can be changed there from this phone.
    NoChanges(NoChanges),
    /// It's picked, and is asked for its own row.
    Checking,
    /// It's picked, and has the same as the page. It can keep it.
    Ready,
    /// It's picked, and its row isn't the one on the page. Nothing goes out.
    NotTheSame(NotTheSame),
    /// It's picked, and hasn't said what it has. Picking it once more asks again.
    NoList(Why),
}

/// A text field whose content isn't sealed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextField {
    /// What stands in it.
    pub text: Arc<str>,
    /// What is wrong with it. An empty field isn't wrong, but nothing can be saved without it.
    pub trouble: Option<TextTrouble>,
}

/// What is wrong with a text, by what the field is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextTrouble {
    /// It's the field for a name.
    Name(NameTrouble),
    /// For an address or a website.
    Address(AddressTrouble),
    /// For the path below an address.
    Path(PathTrouble),
    /// For the name of the place that a key goes to.
    Place(PlaceTrouble),
}

/// What is wrong with a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameTrouble {
    /// It doesn't begin with a letter or a digit, or it holds more than these, dots, hyphens and underscores.
    Form,
    /// It's too long.
    TooLong {
        /// So many characters are taken.
        most: usize,
    },
    /// The vault has a secret with this name, or is about to get one.
    Taken,
}

/// One address of a key, with its path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddressField {
    /// The address.
    pub address: TextField,
    /// The path that it's limited to.
    pub path: TextField,
    /// It counts for any one name directly below this one.
    pub any_below: Option<Arc<str>>,
}

/// A field whose content is sealed.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    /// The API key.
    Key,
    /// The user name of a login.
    User,
    /// The password of a login.
    Password,
    /// The link for one-time codes. It may stay empty.
    Link,
    /// The password for `sudo`.
    Sudo,
    /// A field of a service's key.
    Part(FieldName),
}

/// A field of a service's key. The vault says which there are.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FieldName {
    /// Its name for the vault.
    pub name: Arc<str>,
    /// So many bytes are taken.
    pub most: usize,
}

/// What the page knows of a sealed field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedField {
    /// Which one.
    pub field: Field,
    /// Something stands in it.
    pub is_filled: bool,
    /// What is wrong with it.
    pub trouble: Option<ValueTrouble>,
    /// The vault's own word for it, for a field of a service.
    pub label: Option<Arc<str>>,
    /// It takes a file, for example a private key.
    pub is_a_file: bool,
    /// The vault describes it as text, so it can be read while editing it.
    pub is_plain: bool,
}

/// How far a saving is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Saving {
    /// The fields can be edited. If something came to nothing before, this is why.
    Editing(Option<Why>),
    /// It's being saved.
    Under,
    /// The save wasn't confirmed. "Try again" sends the same bytes; "Start over" throws them away.
    Waits(Why),
}

/// The form for a new secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormPage {
    /// For all calls about it.
    pub id: SheetId,
    /// The computer whose vault gets it.
    pub computer: At,
    /// What it is.
    pub kind: SecretKind,
    /// Its name.
    pub name: TextField,
    /// Where a key is used.
    pub addresses: Vec<AddressField>,
    /// There can be one more.
    pub can_add_address: bool,
    /// One of the addresses is a number. The computer there needs a certificate that this one trusts.
    pub needs_certificate: bool,
    /// Where a key goes.
    pub place: PlaceKind,
    /// The name of the place. Nothing for a bearer token.
    pub place_name: TextField,
    /// The websites of a login.
    pub sites: Vec<TextField>,
    /// There can be one more.
    pub can_add_site: bool,
    /// The fields that are sealed.
    pub sealed: Vec<SealedField>,
    /// "Save" can be tapped.
    pub can_save: bool,
    /// How far it is.
    pub saving: Saving,
    /// For "Try again" and "Start over".
    pub saving_id: Option<SavingId>,
}

/// The sheet for the key that an automation waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServicePage {
    /// For all calls about it.
    pub id: SheetId,
    /// The computer whose vault gets it.
    pub computer: At,
    /// What the vault says about the service. `None` until it has.
    pub about: Option<About>,
    /// Why it hasn't.
    pub trouble: Option<Why>,
    /// The fields that are sealed.
    pub sealed: Vec<SealedField>,
    /// "Save" can be tapped.
    pub can_save: bool,
    /// How far it is.
    pub saving: Saving,
    /// For "Try again" and "Start over".
    pub saving_id: Option<SavingId>,
    /// The vault has it, and the sheet can be closed.
    pub is_saved: bool,
}

/// A service, in the vault's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct About {
    /// Its name.
    pub name: Arc<str>,
    /// The page where somebody gets such a key. Always `https`.
    pub key_page: Option<Arc<str>>,
    /// The vault's own sentence for the place above the field, whole and word for word.
    pub note: Option<Arc<str>>,
    /// Voice and media can't use this key until the person allows it on the computer.
    pub media_choice: bool,
}
