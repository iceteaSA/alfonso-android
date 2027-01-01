//! Finished rows and notes for the connections screen.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};

use crate::words::TheirWords;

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

/// What a connection is known by. An id alone means nothing: two computers can use the same one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnectionKey {
    /// The computer.
    pub computer: ComputerKey,
    /// The connection's id on that computer.
    pub id: Arc<str>,
}

/// To which server, and with which sign-in, a connection leads. Its key can stay the same while both become other ones.
///
/// It goes from a row to [`Event::Open`](crate::Event::Open), so that a page never opens for another sign-in than the one that
/// the person has tapped. It's the beginning of a digest over all of that. **A screen only gives it back and never makes one up.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seen(pub [u8; 16]);

/// How something looked when it was made into a row. A tap brings it back, and does nothing when it looks different by now: the
/// person has decided about what stood on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Stamp(pub u64);

/// The name of a row, in parts. The screen puts a dot between them. Rows that a person can't tell apart by it have an
/// [`address`](Self::address), too.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Title {
    /// The plugin's name. `None` when connections of another plugin have the same one: then the row says what it's for.
    pub name: Option<TheirWords>,
    /// What the connection is for, such as "Issues".
    pub purpose: Option<TheirWords>,
    /// Whose sign-in it is.
    pub account: Option<TheirWords>,
    /// The address of its server, or the short name of a server on the computer itself. Only there when another row reads the
    /// same without it.
    pub address: Option<TheirWords>,
}

/// How a connection is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    /// It works, and nothing has to be said.
    Active,
    /// Somebody has switched it off.
    SwitchedOff,
    /// The person has to sign in again, on that computer.
    NeedsSignIn,
    /// It doesn't work at the moment.
    NotWorking,
    /// It's being set up.
    BeingSetUp,
    /// A word that this version doesn't know, or none.
    Unknown,
}

/// Why a server on the computer itself hasn't started.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum StartError {
    /// A saved key that it needs couldn't be read.
    Credential {
        /// The name of the variable that it's for.
        variable: Option<TheirWords>,
    },
    /// The program couldn't be started.
    StartFailed,
    /// It's switched off in the settings of the computer.
    SwitchedOff,
    /// It's in the settings of the computer no more.
    NotConfigured,
    /// The program in the settings is another one than the one that the person has looked at.
    Changed,
    /// A word that this version doesn't know.
    Other,
}

/// One connection in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRow {
    /// What it's known by.
    pub key: ConnectionKey,
    /// For [`Event::Open`](crate::Event::Open).
    pub seen: Seen,
    /// Its name.
    pub title: Title,
    /// Its computer. `None` while there's only one.
    pub computer: Option<Arc<ComputerName>>,
    /// The id of the plugin, for its picture.
    pub app: Arc<str>,
    /// For a server that the person has added, its address, for its picture.
    pub site: Option<Arc<str>>,
    /// How it is.
    pub state: State,
    /// Why it hasn't started, if it's a server on the computer itself.
    pub start_error: Option<StartError>,
    /// So many tools wait for the person's approval.
    pub waiting_tools: u64,
    /// A Fonso needs more access than the sign-in gives.
    pub needs_access: bool,
}

/// A connection on the page of the sign-in that it uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedService {
    /// The connection on its computer.
    pub key: ConnectionKey,
    /// For opening the same connection even if the overview has changed meanwhile.
    pub seen: Seen,
    /// The service's name.
    pub name: TheirWords,
    /// The computer, even if it is the only one.
    pub computer: Arc<ComputerName>,
    /// The personal account, when the connection names one.
    pub account: Option<TheirWords>,
    /// How the connection stands.
    pub state: State,
}

/// Whether the linked services can be shown in full. An unreadable source takes precedence over a pending one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkedStatus {
    /// The section can say there are no services if its list is empty.
    #[default]
    Complete,
    /// The section is still waiting for a list.
    Reading,
    /// Some services couldn't be read or placed.
    Unavailable,
}

/// Something that the person has to know about what the list shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// This isn't a connection the person can open or a failed read that they can retry.
    GithubEnded {
        /// The computer reporting the change, when the list includes more than one computer.
        computer: Option<Arc<ComputerName>>,
        /// The account and the reason its notices stopped, in the person's language.
        explanation: phone_causes::Sentence,
    },
    /// The computer doesn't answer, and its connections aren't in the list.
    NotAnswering {
        /// The computer.
        computer: Arc<ComputerName>,
    },
    /// What the computer has answered can't be read, or not all of it. Rows that could be read are in the list.
    CantRead {
        /// The computer.
        computer: Arc<ComputerName>,
    },
}

/// The connections of all computers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListPage {
    /// In the order of pairing, and then in the order of the computer.
    pub rows: Vec<ListRow>,
    /// Ended accounts and incomplete readings, in the order of pairing.
    pub notes: Vec<Note>,
    /// Whether the page may say that there are no connections. Only when every computer has answered completely.
    pub nothing: bool,
    /// A computer is being read.
    pub reading: bool,
}

/// How far a part of a page is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part<T> {
    /// Nothing has come yet.
    Reading,
    /// It couldn't be read. "Try again" is an [`Event::Pull`](crate::Event::Pull).
    CantRead,
    /// What the computer has said last.
    Is(T),
}

impl<T> Part<T> {
    /// The content, if there is one.
    pub fn content(&self) -> Option<&T> {
        match self {
            Self::Is(content) => Some(content),
            Self::Reading | Self::CantRead => None,
        }
    }
}

/// Whether the page of a connection has its connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The computer hasn't said yet whether it's still there.
    Reading,
    /// It's there.
    Here,
    /// The computer doesn't answer. Nothing can be changed, and what the Fonsos may do isn't shown, because it may be different by
    /// now.
    NotAnswering,
    /// What the computer says about its connections can't be read.
    CantRead,
    /// It isn't there any more, or another server or another sign-in stands under its id. The page is over.
    Gone,
    /// The computer isn't paired any more. The page is over.
    Unpaired,
}

/// The page of one connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionPage {
    /// The connection.
    pub key: ConnectionKey,
    /// Whether it's there.
    pub standing: Standing,
    /// The computer is being asked.
    pub reading: bool,
    /// Its computer. `None` if it isn't paired any more.
    pub computer: Option<Arc<ComputerName>>,
    /// More than one computer is paired, so the page names this one.
    pub names_computer: bool,
    /// What the list says about it. `None` until the computer has answered, and when the page is over.
    pub facts: Option<Facts>,
    /// Whether something can be changed now. It can't while a change is on its way: they go one after the other.
    pub can_change: bool,
    /// The change that the person has made last on this page.
    pub change: Option<ChangeShown>,
    /// What the Fonsos may do, and the exceptions.
    pub policies: Part<Policies>,
    /// What the sandbox of a server on the computer itself may reach. `None` for all others, and when the computer doesn't say it.
    pub sandbox: Option<Part<Sandbox>>,
    /// The last five uses.
    pub uses: Vec<UseRow>,
    /// What isn't known about these.
    pub uses_state: UsesState,
}

/// What the list says about an open connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// Its name.
    pub title: Title,
    /// How it is.
    pub state: State,
    /// Why it hasn't started.
    pub start_error: Option<StartError>,
    /// What the computer says about the reason, and about what helps: a finished sentence, to be shown as it is below "Not working right
    /// now". It's there when the computer's proxy or a certificate is in the way.
    pub problem: Option<TheirWords>,
    /// The id of the plugin, for its picture.
    pub app: Arc<str>,
    /// For a server that the person has added, its address, for its picture.
    pub site: Option<Arc<str>>,
    /// The server lists tools of its own. `None` if it doesn't.
    pub tools: Option<ToolCounts>,
    /// Whether a Fonso may ask for access that is missing. `None` if that can't be switched for this connection.
    pub ask_for_access: Option<bool>,
    /// The access that a Fonso has asked for.
    pub needs_access: Option<NeedsAccess>,
    /// The permissions that the sign-in doesn't have. The [`state`](Self::state) is [`State::Active`] all the same.
    pub lacks_access: Option<LacksAccess>,
    /// How many Fonsos have the plugin. `None` if the computer doesn't say it.
    pub enabled_for: Option<u64>,
}

/// How many tools the server of a connection has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ToolCounts {
    /// Those that the Fonsos can use.
    pub usable: u64,
    /// Those that wait for the person's approval.
    pub waiting: u64,
}

/// More access is needed than the sign-in gives. The person gives it by signing in, on the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeedsAccess {
    /// What is missing, in the service's words. Empty if that can't be read.
    pub what: Vec<TheirWords>,
    /// When a Fonso asked for it.
    pub asked_at: Option<Millis>,
    /// The approval that waits for the person, for [`Event::OpenCard`](crate::Event::OpenCard). `None` if the computer doesn't name it.
    pub card: Option<Arc<str>>,
}

/// The sign-in works, and doesn't have all permissions at its service that the plugin is made for. The person can add them on the
/// computer. When a Fonso needs one, it asks for it, and the person gets an approval to answer.
///
/// Unlike [`NeedsAccess`], nobody has asked for it yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LacksAccess {
    /// What is missing, in words for a person. Empty if only that something is missing can be said.
    pub names: Vec<TheirWords>,
    /// There is more than these, without words for it.
    pub and_more: bool,
}

/// What an action may do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Effect {
    /// The person is asked each time.
    AskFirst,
    /// It goes without asking.
    Allow,
    /// It never goes.
    Block,
}

/// The settings and the rules of a connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policies {
    /// One for each action, "Other actions" last.
    pub settings: Vec<SettingRow>,
    /// The exceptions, in the order of the computer.
    pub rules: Vec<RuleRow>,
    /// The page may say that there are no rules. Only when the whole answer could be read.
    pub no_rules: bool,
    /// So many rules can't be read by this version.
    pub unreadable_rules: u32,
    /// So many rules didn't fit into the computer's answer.
    pub omitted_rules: u64,
    /// "Allow" for all actions doesn't cover sending mail here, because that has rules of its own. Also when an action can't be
    /// read: it may be the one that sends mail.
    pub mail_is_apart: bool,
    /// "Add a rule" can be offered: there's an action for it.
    pub can_add_rule: bool,
}

/// The name of a setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingName {
    /// The action's title.
    Action {
        /// Its title.
        title: TheirWords,
    },
    /// All actions without a setting of their own.
    OtherActions,
    /// An action whose title can't be read.
    Unnamed,
}

/// What a setting is at the moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingNow {
    /// This counts.
    Is(Effect),
    /// "Other actions" without a setting: each has the default of its plugin.
    Default,
    /// The action is switched off in the service, so it can't run. The saved setting is still there.
    Unavailable {
        /// The setting.
        saved: Option<Effect>,
    },
    /// "Status unknown". Nothing is offered, unless the computer has said enough for that.
    Unknown,
}

/// Where a setting comes from that isn't the action's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingFrom {
    /// "Default".
    Default,
    /// "Same as other actions".
    OtherActions,
    /// Nobody can say it.
    Unknown,
}

/// What the Fonsos may do with one action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingRow {
    /// For [`Event::Set`](crate::Event::Set). `None` if nothing can be set.
    pub action: Option<Arc<str>>,
    /// For the same.
    pub stamp: Stamp,
    /// Its name.
    pub name: SettingName,
    /// What counts.
    pub now: SettingNow,
    /// Where that comes from. `None` if it's the action's own, or if there's nothing to say.
    pub from: Option<SettingFrom>,
    /// It sends mail. Its rules name the sending account, and they stand on the page of the permissions.
    pub has_mail_rules: bool,
    /// What can be chosen.
    pub choices: Vec<SettingChoice>,
    /// Its change is on its way.
    pub changing: bool,
}

/// Something that a setting can be set to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingChoice {
    /// The setting.
    pub effect: Effect,
    /// It's the action's own setting already.
    pub is_set: bool,
    /// The computer asks the person who is there before it does this.
    pub asks_the_person: bool,
}

/// Whether a rule allows something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuleEffect {
    /// It allows without asking.
    Allow,
    /// It never lets it through.
    Deny,
}

/// Who something is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// One Fonso.
    Fonso {
        /// Its id.
        id: FonsoId,
        /// Its name. `None` if nobody knows one. It's never an id.
        name: Option<Arc<str>>,
    },
    /// Every Fonso.
    AnyFonso,
    /// A service of the computer.
    Module,
    /// Another computer of the person.
    OtherComputer {
        /// What the computer calls it.
        name: Option<TheirWords>,
    },
    /// Somebody that this version can't name.
    Unknown,
}

/// What a rule or a use reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TargetKind {
    /// A mail address.
    Address,
    /// A website.
    Site,
}

/// How far a rule reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Each use of the action, whatever it's for.
    Everything,
    /// One mail address.
    Address {
        /// The address.
        address: TheirWords,
    },
    /// Everybody at one mail domain.
    AnyoneAt {
        /// What stands behind the `@`.
        domain: TheirWords,
    },
    /// One website.
    Site {
        /// Its address.
        site: TheirWords,
    },
    /// One website and everything below its name.
    SiteAndBelow {
        /// Its address.
        site: TheirWords,
    },
    /// It has a target that this version can't read. It isn't "everything".
    Unknown,
}

/// What a rule is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleAction {
    /// One action, by its title.
    One {
        /// Its title.
        title: TheirWords,
    },
    /// Every action of the connection.
    Every {
        /// Except sending mail, which such a rule doesn't allow.
        except_mail: bool,
    },
}

/// An exception from the settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleRow {
    /// For [`Event::RemoveRule`](crate::Event::RemoveRule).
    pub id: Arc<str>,
    /// For the same.
    pub stamp: Stamp,
    /// For whom it counts.
    pub who: Who,
    /// What it's about.
    pub action: RuleAction,
    /// How far it reaches.
    pub reach: Reach,
    /// Whether it allows. `None` if this version can't tell what it does.
    pub effect: Option<RuleEffect>,
    /// It allows something, and a rule that says no covers all of it. That one always wins, so this one never counts.
    pub stopped_by: Option<StoppedBy>,
    /// Its action is switched off in the service.
    pub unavailable: bool,
    /// It was made when the person answered an approval with "Always allow" or something like it.
    pub from_a_card: bool,
    /// What the page of the permissions says about removing it.
    pub removal: Removal,
}

/// What keeps a rule from counting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoppedBy {
    /// The rule that says no, from the same list. `None` if it isn't there, so that only "another rule" can be said.
    pub rule: Option<Box<RuleRow>>,
}

/// Whether a rule can be removed, and how far that is. The page of the permissions decides it and does it; here it's only shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Removal {
    /// The permissions don't know the rule, or don't offer it.
    #[default]
    NotOffered,
    /// It can be removed.
    Offered {
        /// The computer asks the person who is there before it does that. So it is for a rule that says no, because without it
        /// more is allowed.
        asks_the_person: bool,
    },
    /// It's being removed.
    Underway,
    /// The removal is kept until the service can do it. The rule still counts.
    Pending,
    /// The computer has said that it's gone.
    Removed,
}

/// What the sandbox of a server may reach.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sandbox {
    /// How far it's limited.
    pub access: Access,
    /// The folders that it can write to, with [`Access::Folders`].
    pub folders: Vec<TheirWords>,
    /// The folder in which it runs, if the settings say it.
    pub working_folder: Option<TheirWords>,
    /// How the server is.
    pub server: ServerState,
}

/// How far a server is limited.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Access {
    /// It writes only to its folders, its temporary folder and its package cache.
    Folders {
        /// It can use the internet.
        internet: bool,
    },
    /// No sandbox: it can do what the person can do.
    Full {
        /// The computer can't limit programs at all, because it runs Windows. `None` while it hasn't found out yet.
        by_the_system: Option<bool>,
    },
}

/// How a server on the computer itself is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ServerState {
    /// It runs.
    Running,
    /// It's being started.
    Starting,
    /// It starts when somebody needs it.
    Ready,
    /// It's switched off.
    SwitchedOff,
    /// It wasn't started, and this is why.
    Refused(NotStarted),
    /// It was started and has failed.
    Failed(NotStarted),
    /// A word that this version doesn't know.
    Unknown,
}

/// Why a server didn't start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotStarted {
    /// Its working folder is outside the folders that it can write to.
    FolderOutside,
    /// The computer can't limit it as it's set.
    NoSandbox,
    /// The part of the computer that limits programs isn't there.
    LauncherMissing,
    /// The sandbox couldn't be set up.
    SandboxFailed,
    /// The program couldn't be run.
    CantRun,
    /// It didn't answer in time.
    TooSlow,
    /// A saved key that it needs couldn't be read.
    Credential,
    /// It has ended right after its start.
    EndedEarly,
    /// The computer names no reason that this version knows.
    Other,
}

/// What a tool does to things, by its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolLabel {
    /// It only reads.
    Reads,
    /// It changes something, or nobody has said that it doesn't.
    Changes {
        /// It can destroy something.
        destroys: bool,
    },
}

/// Names a tool as it was on the screen: another revision is another tool.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ToolKey {
    /// Its name.
    pub name: Arc<str>,
    /// Its revision.
    pub revision: Arc<str>,
}

/// Why a tool waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WaitsBecause {
    /// It's new.
    New,
    /// It isn't the one any more that was approved.
    Changed,
    /// It gives out keys. No approval lets it through.
    GivesOutKeys,
    /// Nobody can tell any more whom it reaches. No approval lets it through.
    RecipientsUnclear,
    /// A word that this version doesn't know. It isn't offered.
    Other,
}

/// How a tool stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolStanding {
    /// The Fonsos can use it, as far as the settings and rules let them.
    Usable,
    /// The person has switched it off.
    SwitchedOff,
    /// No Fonso gets it before the person has approved it.
    Waits {
        /// Why.
        because: WaitsBecause,
        /// It can be approved here.
        can_be_approved: bool,
        /// It's among those that a tap on "Approve" is about.
        chosen: bool,
        /// It has come, or has become another one, while the page was open. So it isn't chosen by itself.
        is_new_here: bool,
    },
    /// "Status unknown".
    Unknown,
}

/// Why no Fonso gets a tool, whatever is approved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotOffered {
    /// Another tool has the same name.
    NameTaken,
    /// Its name can't be called.
    BadName,
    /// The form in which it describes its arguments can't be used.
    BadArguments,
    /// All tools together are too many for one answer to a Fonso.
    TooLarge,
    /// A reason that this version doesn't know.
    Other,
}

/// One tool of a server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRow {
    /// For [`Event::Choose`](crate::Event::Choose) and [`Event::SwitchTool`](crate::Event::SwitchTool). `None` if its revision
    /// can't be read. Then nothing is offered.
    pub key: Option<ToolKey>,
    /// Its name for a person, from its server.
    pub title: TheirWords,
    /// What the server says about it. These are the server's own words, and the page marks them so.
    pub description: Option<TheirWords>,
    /// What it does to things.
    pub label: ToolLabel,
    /// How it stands.
    pub standing: ToolStanding,
    /// Why no Fonso gets it all the same.
    pub not_offered: Option<NotOffered>,
    /// What a tap switches it to. `None` if it can't be switched.
    pub switch: Option<ToolSwitch>,
    /// Its change is on its way.
    pub changing: bool,
}

/// What the switch of a tool does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolSwitch {
    /// It switches it off, at once.
    Off,
    /// It switches it on. The computer asks the person who is there first.
    On,
}

/// The tools of a connection's server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolsPage {
    /// The tools, as the computer lists them.
    pub tools: Part<Tools>,
    /// As in [`ConnectionPage::can_change`].
    pub can_change: bool,
    /// As in [`ConnectionPage::change`].
    pub change: Option<ChangeShown>,
}

/// What a computer lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tools {
    /// Whether the computer knows the server's list.
    pub listing: Listing,
    /// Those that wait for the person, in the order of the computer.
    pub waiting: Vec<ToolRow>,
    /// All others, in the same order.
    pub others: Vec<ToolRow>,
    /// So many can't be read.
    pub unreadable: u32,
    /// What a tap on "Approve" does.
    pub approve: Approve,
}

/// Whether a computer knows what its server lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Listing {
    /// It hasn't asked the server yet, or has no answer.
    Pending,
    /// The server couldn't be asked.
    Failed,
    /// These are all.
    Listed,
    /// A word that this version doesn't know.
    Unknown,
}

/// The approval of the tools that are chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Approve {
    /// For [`Event::Approve`](crate::Event::Approve).
    pub stamp: Stamp,
    /// So many tools are chosen.
    pub chosen: usize,
    /// So many of them go with the next tap. It's fewer when more are chosen than the computer takes at once, and the others then
    /// stay chosen.
    pub goes: usize,
    /// The program of this server has changed on the computer, and only there can the person let it run. Nothing can be approved
    /// here then.
    pub only_on_the_computer: bool,
}

/// What a change is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// The setting of an action.
    Set {
        /// The action.
        action: Arc<str>,
        /// What it's set to.
        effect: Effect,
    },
    /// A new rule.
    AddRule {
        /// Whether it allows.
        effect: RuleEffect,
    },
    /// The approval of so many tools.
    ApproveTools {
        /// How many.
        count: usize,
    },
    /// A tool that is switched off or on.
    SwitchTool {
        /// Its name.
        tool: Arc<str>,
        /// It's switched on.
        on: bool,
    },
    /// Whether the Fonsos may ask for more access.
    AskForAccess {
        /// They may.
        on: bool,
    },
}

/// The last change of a page, and what became of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeShown {
    /// What it's about.
    pub kind: ChangeKind,
    /// How far it is.
    pub state: ChangeState,
}

/// How far a change is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeState {
    /// It's on its way.
    Saving {
        /// The computer asks the person who is there, so this can take minutes.
        asks_the_person: bool,
    },
    /// Nobody knows whether it was done, and the list is being read, which decides it.
    Checking,
    /// It's done, and the list shows it.
    Saved,
    /// The computer has done it, and its list couldn't be read or doesn't show it.
    SavedNotShown,
    /// Such a rule was there already.
    WasThere,
    /// Nothing was changed: the check of who is there didn't complete.
    NotVerified,
    /// Nothing was changed: the computer didn't answer.
    NotSent,
    /// Nothing was changed: the computer has refused it.
    Refused(Refused),
    /// Nobody knows whether it was done, and the list doesn't show it. The person looks at it before they try again.
    NotKnown,
}

impl ChangeState {
    /// Whether it still goes on.
    pub fn is_open(&self) -> bool {
        matches!(self, Self::Saving { .. } | Self::Checking)
    }
}

/// Why a computer has refused a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// It takes no changes from this phone.
    NotAllowedHere,
    /// The connection has this action no more.
    ActionGone,
    /// The action is switched off in the service, so there is nothing to allow.
    ActionOff,
    /// The action sends mail, and a rule for that has to name the sending account.
    NeedsMailRule,
    /// Many people share this mail domain, so only an address can be allowed.
    PublicMailDomain,
    /// What was typed isn't an address or a site.
    BadTarget,
    /// The action has no targets of this kind.
    WrongTargetKind,
    /// A rule that says no covers everything that this one would allow, so it could never count. The computer hasn't asked who is
    /// there.
    StoppedByRule {
        /// The sentence of the computer. It's written for a person and is shown as it stands.
        message: Option<TheirWords>,
        /// The id of the rule that says no, for the way to its [`RuleRow`].
        rule: Option<Arc<str>>,
    },
    /// A tool isn't the one any more that stood on the screen. Nothing of the batch was approved.
    ToolChanged {
        /// Which.
        tool: Option<TheirWords>,
    },
    /// The server doesn't have the tool any more.
    ToolGone,
    /// The tool can't be approved at all, or doesn't wait any more.
    ToolNotApprovable,
    /// It can only be done on the computer itself.
    OnlyOnTheComputer,
    /// Something else.
    Other {
        /// The computer's code, for the record and not for the person. `None` if there's none that can be read.
        code: Option<Arc<str>>,
    },
}

/// What the draft of a rule can't be without yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Missing {
    /// For whom it is. Nobody is chosen at first, so that a wide rule is never saved by mistake.
    Who,
    /// What it's about.
    Action,
    /// Whether it's about an address or a site.
    TargetKind,
}

/// The draft of a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftPage {
    /// For [`Event::AddRule`](crate::Event::AddRule).
    pub stamp: Stamp,
    /// The connection that it's for.
    pub title: Title,
    /// Whether it allows.
    pub effect: RuleEffect,
    /// For whom it is.
    pub who: Option<Who>,
    /// Who can be chosen: every Fonso, and each one that lives on this computer.
    pub who_choices: Vec<Who>,
    /// The chosen action.
    pub action: Option<ActionChoice>,
    /// The actions that can be chosen. One that sends mail isn't among them.
    pub action_choices: Vec<ActionChoice>,
    /// What the field is for. `None` if the action has no targets.
    pub kind: Option<TargetKind>,
    /// What it can be for. The page offers the choice when there are several, or when [`Missing::TargetKind`] says so.
    pub kind_choices: Vec<TargetKind>,
    /// What the person has typed.
    pub text: Arc<str>,
    /// The rule is for the whole domain.
    pub whole_domain: bool,
    /// The switch for that can be used.
    pub can_be_whole_domain: bool,
    /// The person wanted another action or another kind while something was typed. It has to be cleared first, so that an address
    /// never becomes a part of another rule.
    pub clear_first: Option<TargetKind>,
    /// What is missing.
    pub missing: Option<Missing>,
    /// What would be saved, when nothing is missing.
    pub rule: Option<RuleSentence>,
    /// The computer asks the person who is there before it adds it.
    pub asks_the_person: bool,
    /// It can be added now.
    pub can_add: bool,
    /// What became of the last try with this draft. It goes with the next change of the rule.
    pub state: Option<ChangeState>,
}

/// An action for a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionChoice {
    /// For [`Edit::Action`](crate::Edit::Action).
    pub id: Arc<str>,
    /// Its name.
    pub action: RuleAction,
}

/// A rule in parts, for the sentence that the person reads before they save it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSentence {
    /// For whom.
    pub who: Who,
    /// Whether it allows.
    pub effect: RuleEffect,
    /// What.
    pub action: RuleAction,
    /// The computer's words for the action before its target, such as "send mail to".
    pub to: Option<TheirWords>,
    /// How far. Exactly what was typed.
    pub reach: Reach,
}

/// Whether something was let through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verdict {
    /// It was.
    Allowed,
    /// It waits for the person.
    Waits,
    /// It wasn't.
    Refused,
    /// This version can't tell.
    Unknown,
}

/// Why something wasn't let through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefusedBecause {
    /// A rule says no.
    Rule,
    /// The setting of the action says no.
    Setting,
    /// The person has declined.
    Person,
    /// The approval expired before it was answered.
    ConsentExpired,
    /// The computer withdrew the approval.
    ConsentWithdrawn,
    /// Something else. The code of the use says what.
    Other,
}

/// What became of something that was let through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ending {
    /// It was done.
    Completed,
    /// It has failed.
    Failed,
    /// It was never sent.
    NotSent,
    /// Nobody has written down how it ended.
    NotRecorded,
    /// This version can't tell.
    Unknown,
}

/// What a use reached, in one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reached {
    /// Nothing is named.
    Nothing,
    /// One target. `None` if it can't be read.
    One {
        /// What it's called.
        name: Option<TheirWords>,
    },
    /// So many addresses.
    Addresses {
        /// How many.
        count: usize,
    },
    /// So many websites.
    Sites {
        /// How many.
        count: usize,
    },
    /// So many of several kinds.
    Several {
        /// How many.
        count: usize,
    },
}

/// Names a use. The numbers grow with each one, on each computer by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UseId(pub u64);

/// One thing that was done, or wasn't, in the person's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseRow {
    /// Which.
    pub id: UseId,
    /// The title of the action.
    pub action: TheirWords,
    /// Whom or what it reached.
    pub reached: Reached,
    /// Who did it.
    pub who: Who,
    /// When, by the clock of the computer.
    pub at: Millis,
    /// Whether it was let through.
    pub verdict: Verdict,
    /// Why not, if it was refused.
    pub because: Option<RefusedBecause>,
    /// The computer's sentence when it says an approval expired or was withdrawn.
    pub reason: Option<TheirWords>,
}

/// One use whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsePage {
    /// What the row says.
    pub row: UseRow,
    /// Each target.
    pub targets: Vec<UseTarget>,
    /// The rule that decided about the whole of it.
    pub by_rule: Option<ByRule>,
    /// How it ended.
    pub ending: Ending,
    /// The computer's code for why it was refused.
    pub code: Option<TheirWords>,
}

/// One target of a use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseTarget {
    /// The kind. `None` for one that this version doesn't know.
    pub kind: Option<TargetKind>,
    /// The address or the site. `None` if it can't be read.
    pub value: Option<TheirWords>,
    /// The rule that decided about it.
    pub by_rule: Option<ByRule>,
}

/// The rule behind a use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByRule {
    /// Its id.
    pub id: Arc<str>,
    /// The rule as it is now. `None` if it isn't on the page of the connection any more, or if that isn't read.
    pub now: Option<Box<RuleRow>>,
}

/// What isn't known about the uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UsesState {
    /// The newest ones are being read.
    pub reading: bool,
    /// The last reading of the newest ones has brought nothing.
    pub cant_read: bool,
    /// Some can't be read by this version.
    pub some_unreadable: bool,
    /// The page may say that nothing was done yet.
    pub nothing: bool,
}

/// An entry on the page of all uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryItem {
    /// A use.
    Use(UseRow),
    /// There are more at this place that aren't read. It isn't only at the end: when much was done since the last reading, it's in
    /// the middle, too.
    More {
        /// The use before it, for [`Event::MoreUses`](crate::Event::MoreUses). `None` if none could be read.
        after: Option<UseId>,
        /// How far it is.
        state: MoreState,
    },
}

/// How far the reading of older uses is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoreState {
    /// They can be read. The page does it when the person comes near.
    Waiting,
    /// They're being read.
    Reading,
    /// They couldn't be read. "Try again" is an [`Event::MoreUses`](crate::Event::MoreUses).
    CantRead,
    /// The computer has named a place twice, so it would never end. "Try again" is an
    /// [`Event::HistoryAnew`](crate::Event::HistoryAnew).
    Circles,
}

/// All uses, the newest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryPage {
    /// The uses, and the places where more are.
    pub items: Vec<HistoryItem>,
    /// What isn't known.
    pub state: UsesState,
}
