// Made by rust/phone-mirror from rust/phone-connections/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.connections

import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** What the person calls a computer. */
data class ComputerName(
    /** The computer. */
    val key: ComputerKey,
    /** Its name. */
    val name: String,
    /** The first characters of its key. Only there when another paired computer has the same name. */
    val mark: String?,
)

/** What a connection is known by. An id alone means nothing: two computers can use the same one. */
data class ConnectionKey(
    /** The computer. */
    val computer: ComputerKey,
    /** The connection's id on that computer. */
    val id: String,
)

/**
 * To which server, and with which sign-in, a connection leads. Its key can stay the same while both become other ones.
 *
 * It goes from a row to `Event::Open`, so that a page never opens for another sign-in than the one that the person has
 * tapped. It's the beginning of a digest over all of that. **A screen only gives it back and never makes one up.**
 */
@JvmInline
value class Seen(val bytes: Bytes)

/**
 * How something looked when it was made into a row. A tap brings it back, and does nothing when it looks different by
 * now: the person has decided about what stood on the screen.
 */
@JvmInline
value class Stamp(val number: Long)

/**
 * The name of a row, in parts. The screen puts a dot between them. Rows that a person can't tell apart by it have an
 * [Title.address], too.
 */
data class Title(
    /**
     * The plugin's name. `null` when connections of another plugin have the same one: then the row says what it's for.
     */
    val name: TheirWords?,
    /** What the connection is for, such as "Issues". */
    val purpose: TheirWords?,
    /** Whose sign-in it is. */
    val account: TheirWords?,
    /**
     * The address of its server, or the short name of a server on the computer itself. Only there when another row
     * reads the same without it.
     */
    val address: TheirWords?,
)

/** How a connection is. */
enum class State {
    /** It works, and nothing has to be said. */
    Active,

    /** Somebody has switched it off. */
    SwitchedOff,

    /** The person has to sign in again, on that computer. */
    NeedsSignIn,

    /** It doesn't work at the moment. */
    NotWorking,

    /** It's being set up. */
    BeingSetUp,

    /** A word that this version doesn't know, or none. */
    Unknown,
}

/** Why a server on the computer itself hasn't started. */
sealed interface StartError {
    /** A saved key that it needs couldn't be read. */
    data class Credential(
        /** The name of the variable that it's for. */
        val variable: TheirWords?,
    ) : StartError

    /** The program couldn't be started. */
    data object StartFailed : StartError

    /** It's switched off in the settings of the computer. */
    data object SwitchedOff : StartError

    /** It's in the settings of the computer no more. */
    data object NotConfigured : StartError

    /** The program in the settings is another one than the one that the person has looked at. */
    data object Changed : StartError

    /** A word that this version doesn't know. */
    data object Other : StartError
}

/** One connection in the list. */
data class ListRow(
    /** What it's known by. */
    val key: ConnectionKey,
    /** For `Event::Open`. */
    val seen: Seen,
    /** Its name. */
    val title: Title,
    /** Its computer. `null` while there's only one. */
    val computer: ComputerName?,
    /** The id of the plugin, for its picture. */
    val app: String,
    /** For a server that the person has added, its address, for its picture. */
    val site: String?,
    /** How it is. */
    val state: State,
    /** Why it hasn't started, if it's a server on the computer itself. */
    val startError: StartError?,
    /** So many tools wait for the person's approval. */
    val waitingTools: Long,
    /** A Fonso needs more access than the sign-in gives. */
    val needsAccess: Boolean,
)

/** A connection on the page of the sign-in that it uses. */
data class LinkedService(
    /** The connection on its computer. */
    val key: ConnectionKey,
    /** For opening the same connection even if the overview has changed meanwhile. */
    val seen: Seen,
    /** The service's name. */
    val name: TheirWords,
    /** The computer, even if it is the only one. */
    val computer: ComputerName,
    /** The personal account, when the connection names one. */
    val account: TheirWords?,
    /** How the connection stands. */
    val state: State,
)

/** Whether the linked services can be shown in full. An unreadable source takes precedence over a pending one. */
enum class LinkedStatus {
    /** The section can say there are no services if its list is empty. */
    Complete,

    /** The section is still waiting for a list. */
    Reading,

    /** Some services couldn't be read or placed. */
    Unavailable,
}

/** Something that the person has to know about what the list shows. */
sealed interface Note {
    /** This isn't a connection the person can open or a failed read that they can retry. */
    data class GithubEnded(
        /** The computer reporting the change, when the list includes more than one computer. */
        val computer: ComputerName?,
        /** The account and the reason its notices stopped, in the person's language. */
        val explanation: Sentence,
    ) : Note

    /** The computer doesn't answer, and its connections aren't in the list. */
    data class NotAnswering(
        /** The computer. */
        val computer: ComputerName,
    ) : Note

    /** What the computer has answered can't be read, or not all of it. Rows that could be read are in the list. */
    data class CantRead(
        /** The computer. */
        val computer: ComputerName,
    ) : Note
}

/** The connections of all computers. */
data class ListPage(
    /** In the order of pairing, and then in the order of the computer. */
    val rows: List<ListRow>,
    /** Ended accounts and incomplete readings, in the order of pairing. */
    val notes: List<Note>,
    /** Whether the page may say that there are no connections. Only when every computer has answered completely. */
    val nothing: Boolean,
    /** A computer is being read. */
    val reading: Boolean,
)

/** How far a part of a page is read. */
sealed interface PartOfPolicies {
    /** Nothing has come yet. */
    data object Reading : PartOfPolicies

    /** It couldn't be read. "Try again" is an `Event::Pull`. */
    data object CantRead : PartOfPolicies

    /** What the computer has said last. */
    data class Is(val value: Policies) : PartOfPolicies
}

/** How far a part of a page is read. */
sealed interface PartOfSandbox {
    /** Nothing has come yet. */
    data object Reading : PartOfSandbox

    /** It couldn't be read. "Try again" is an `Event::Pull`. */
    data object CantRead : PartOfSandbox

    /** What the computer has said last. */
    data class Is(val value: Sandbox) : PartOfSandbox
}

/** How far a part of a page is read. */
sealed interface PartOfTools {
    /** Nothing has come yet. */
    data object Reading : PartOfTools

    /** It couldn't be read. "Try again" is an `Event::Pull`. */
    data object CantRead : PartOfTools

    /** What the computer has said last. */
    data class Is(val value: Tools) : PartOfTools
}

/** Whether the page of a connection has its connection. */
enum class Standing {
    /** The computer hasn't said yet whether it's still there. */
    Reading,

    /** It's there. */
    Here,

    /**
     * The computer doesn't answer. Nothing can be changed, and what the Fonsos may do isn't shown, because it may be
     * different by now.
     */
    NotAnswering,

    /** What the computer says about its connections can't be read. */
    CantRead,

    /** It isn't there any more, or another server or another sign-in stands under its id. The page is over. */
    Gone,

    /** The computer isn't paired any more. The page is over. */
    Unpaired,
}

/** The page of one connection. */
data class ConnectionPage(
    /** The connection. */
    val key: ConnectionKey,
    /** Whether it's there. */
    val standing: Standing,
    /** The computer is being asked. */
    val reading: Boolean,
    /** Its computer. `null` if it isn't paired any more. */
    val computer: ComputerName?,
    /** More than one computer is paired, so the page names this one. */
    val namesComputer: Boolean,
    /** What the list says about it. `null` until the computer has answered, and when the page is over. */
    val facts: Facts?,
    /** Whether something can be changed now. It can't while a change is on its way: they go one after the other. */
    val canChange: Boolean,
    /** The change that the person has made last on this page. */
    val change: ChangeShown?,
    /** What the Fonsos may do, and the exceptions. */
    val policies: PartOfPolicies,
    /**
     * What the sandbox of a server on the computer itself may reach. `null` for all others, and when the computer
     * doesn't say it.
     */
    val sandbox: PartOfSandbox?,
    /** The last five uses. */
    val uses: List<UseRow>,
    /** What isn't known about these. */
    val usesState: UsesState,
)

/** What the list says about an open connection. */
data class Facts(
    /** Its name. */
    val title: Title,
    /** How it is. */
    val state: State,
    /** Why it hasn't started. */
    val startError: StartError?,
    /**
     * What the computer says about the reason, and about what helps: a finished sentence, to be shown as it is below
     * "Not working right now". It's there when the computer's proxy or a certificate is in the way.
     */
    val problem: TheirWords?,
    /** The id of the plugin, for its picture. */
    val app: String,
    /** For a server that the person has added, its address, for its picture. */
    val site: String?,
    /** The server lists tools of its own. `null` if it doesn't. */
    val tools: ToolCounts?,
    /** Whether a Fonso may ask for access that is missing. `null` if that can't be switched for this connection. */
    val askForAccess: Boolean?,
    /** The access that a Fonso has asked for. */
    val needsAccess: NeedsAccess?,
    /** The permissions that the sign-in doesn't have. The [Facts.state] is [State.Active] all the same. */
    val lacksAccess: LacksAccess?,
    /** How many Fonsos have the plugin. `null` if the computer doesn't say it. */
    val enabledFor: Long?,
)

/** How many tools the server of a connection has. */
data class ToolCounts(
    /** Those that the Fonsos can use. */
    val usable: Long,
    /** Those that wait for the person's approval. */
    val waiting: Long,
)

/** More access is needed than the sign-in gives. The person gives it by signing in, on the computer. */
data class NeedsAccess(
    /** What is missing, in the service's words. Empty if that can't be read. */
    val what: List<TheirWords>,
    /** When a Fonso asked for it. */
    val askedAt: Long?,
    /** The approval that waits for the person, for `Event::OpenCard`. `null` if the computer doesn't name it. */
    val card: String?,
)

/**
 * The sign-in works, and doesn't have all permissions at its service that the plugin is made for. The person can add
 * them on the computer. When a Fonso needs one, it asks for it, and the person gets an approval to answer.
 *
 * Unlike [NeedsAccess], nobody has asked for it yet.
 */
data class LacksAccess(
    /** What is missing, in words for a person. Empty if only that something is missing can be said. */
    val names: List<TheirWords>,
    /** There is more than these, without words for it. */
    val andMore: Boolean,
)

/** What an action may do. */
enum class Effect {
    /** The person is asked each time. */
    AskFirst,

    /** It goes without asking. */
    Allow,

    /** It never goes. */
    Block,
}

/** The settings and the rules of a connection. */
data class Policies(
    /** One for each action, "Other actions" last. */
    val settings: List<SettingRow>,
    /** The exceptions, in the order of the computer. */
    val rules: List<RuleRow>,
    /** The page may say that there are no rules. Only when the whole answer could be read. */
    val noRules: Boolean,
    /** So many rules can't be read by this version. */
    val unreadableRules: Long,
    /** So many rules didn't fit into the computer's answer. */
    val omittedRules: Long,
    /**
     * "Allow" for all actions doesn't cover sending mail here, because that has rules of its own. Also when an action
     * can't be read: it may be the one that sends mail.
     */
    val mailIsApart: Boolean,
    /** "Add a rule" can be offered: there's an action for it. */
    val canAddRule: Boolean,
)

/** The name of a setting. */
sealed interface SettingName {
    /** The action's title. */
    data class Action(
        /** Its title. */
        val title: TheirWords,
    ) : SettingName

    /** All actions without a setting of their own. */
    data object OtherActions : SettingName

    /** An action whose title can't be read. */
    data object Unnamed : SettingName
}

/** What a setting is at the moment. */
sealed interface SettingNow {
    /** This counts. */
    data class Is(val effect: Effect) : SettingNow

    /** "Other actions" without a setting: each has the default of its plugin. */
    data object Default : SettingNow

    /** The action is switched off in the service, so it can't run. The saved setting is still there. */
    data class Unavailable(
        /** The setting. */
        val saved: Effect?,
    ) : SettingNow

    /** "Status unknown". Nothing is offered, unless the computer has said enough for that. */
    data object Unknown : SettingNow
}

/** Where a setting comes from that isn't the action's own. */
enum class SettingFrom {
    /** "Default". */
    Default,

    /** "Same as other actions". */
    OtherActions,

    /** Nobody can say it. */
    Unknown,
}

/** What the Fonsos may do with one action. */
data class SettingRow(
    /** For `Event::Set`. `null` if nothing can be set. */
    val action: String?,
    /** For the same. */
    val stamp: Stamp,
    /** Its name. */
    val name: SettingName,
    /** What counts. */
    val now: SettingNow,
    /** Where that comes from. `null` if it's the action's own, or if there's nothing to say. */
    val from: SettingFrom?,
    /** It sends mail. Its rules name the sending account, and they stand on the page of the permissions. */
    val hasMailRules: Boolean,
    /** What can be chosen. */
    val choices: List<SettingChoice>,
    /** Its change is on its way. */
    val changing: Boolean,
)

/** Something that a setting can be set to. */
data class SettingChoice(
    /** The setting. */
    val effect: Effect,
    /** It's the action's own setting already. */
    val isSet: Boolean,
    /** The computer asks the person who is there before it does this. */
    val asksThePerson: Boolean,
)

/** Whether a rule allows something. */
enum class RuleEffect {
    /** It allows without asking. */
    Allow,

    /** It never lets it through. */
    Deny,
}

/** Who something is about. */
sealed interface Who {
    /** One Fonso. */
    data class Fonso(
        /** Its id. */
        val id: FonsoId,
        /** Its name. `null` if nobody knows one. It's never an id. */
        val name: String?,
    ) : Who

    /** Every Fonso. */
    data object AnyFonso : Who

    /** A service of the computer. */
    data object Module : Who

    /** Another computer of the person. */
    data class OtherComputer(
        /** What the computer calls it. */
        val name: TheirWords?,
    ) : Who

    /** Somebody that this version can't name. */
    data object Unknown : Who
}

/** What a rule or a use reaches. */
enum class TargetKind {
    /** A mail address. */
    Address,

    /** A website. */
    Site,
}

/** How far a rule reaches. */
sealed interface Reach {
    /** Each use of the action, whatever it's for. */
    data object Everything : Reach

    /** One mail address. */
    data class Address(
        /** The address. */
        val address: TheirWords,
    ) : Reach

    /** Everybody at one mail domain. */
    data class AnyoneAt(
        /** What stands behind the `@`. */
        val domain: TheirWords,
    ) : Reach

    /** One website. */
    data class Site(
        /** Its address. */
        val site: TheirWords,
    ) : Reach

    /** One website and everything below its name. */
    data class SiteAndBelow(
        /** Its address. */
        val site: TheirWords,
    ) : Reach

    /** It has a target that this version can't read. It isn't "everything". */
    data object Unknown : Reach
}

/** What a rule is about. */
sealed interface RuleAction {
    /** One action, by its title. */
    data class One(
        /** Its title. */
        val title: TheirWords,
    ) : RuleAction

    /** Every action of the connection. */
    data class Every(
        /** Except sending mail, which such a rule doesn't allow. */
        val exceptMail: Boolean,
    ) : RuleAction
}

/** An exception from the settings. */
data class RuleRow(
    /** For `Event::RemoveRule`. */
    val id: String,
    /** For the same. */
    val stamp: Stamp,
    /** For whom it counts. */
    val who: Who,
    /** What it's about. */
    val action: RuleAction,
    /** How far it reaches. */
    val reach: Reach,
    /** Whether it allows. `null` if this version can't tell what it does. */
    val effect: RuleEffect?,
    /**
     * It allows something, and a rule that says no covers all of it. That one always wins, so this one never counts.
     */
    val stoppedBy: StoppedBy?,
    /** Its action is switched off in the service. */
    val unavailable: Boolean,
    /** It was made when the person answered an approval with "Always allow" or something like it. */
    val fromACard: Boolean,
    /** What the page of the permissions says about removing it. */
    val removal: Removal,
)

/** What keeps a rule from counting. */
data class StoppedBy(
    /** The rule that says no, from the same list. `null` if it isn't there, so that only "another rule" can be said. */
    val rule: RuleRow?,
)

/**
 * Whether a rule can be removed, and how far that is. The page of the permissions decides it and does it; here it's
 * only shown.
 */
sealed interface Removal {
    /** The permissions don't know the rule, or don't offer it. */
    data object NotOffered : Removal

    /** It can be removed. */
    data class Offered(
        /**
         * The computer asks the person who is there before it does that. So it is for a rule that says no, because
         * without it more is allowed.
         */
        val asksThePerson: Boolean,
    ) : Removal

    /** It's being removed. */
    data object Underway : Removal

    /** The removal is kept until the service can do it. The rule still counts. */
    data object Pending : Removal

    /** The computer has said that it's gone. */
    data object Removed : Removal
}

/** What the sandbox of a server may reach. */
data class Sandbox(
    /** How far it's limited. */
    val access: Access,
    /** The folders that it can write to, with [Access.Folders]. */
    val folders: List<TheirWords>,
    /** The folder in which it runs, if the settings say it. */
    val workingFolder: TheirWords?,
    /** How the server is. */
    val server: ServerState,
)

/** How far a server is limited. */
sealed interface Access {
    /** It writes only to its folders, its temporary folder and its package cache. */
    data class Folders(
        /** It can use the internet. */
        val internet: Boolean,
    ) : Access

    /** No sandbox: it can do what the person can do. */
    data class Full(
        /** The computer can't limit programs at all, because it runs Windows. `null` while it hasn't found out yet. */
        val byTheSystem: Boolean?,
    ) : Access
}

/** How a server on the computer itself is. */
sealed interface ServerState {
    /** It runs. */
    data object Running : ServerState

    /** It's being started. */
    data object Starting : ServerState

    /** It starts when somebody needs it. */
    data object Ready : ServerState

    /** It's switched off. */
    data object SwitchedOff : ServerState

    /** It wasn't started, and this is why. */
    data class Refused(val why: NotStarted) : ServerState

    /** It was started and has failed. */
    data class Failed(val why: NotStarted) : ServerState

    /** A word that this version doesn't know. */
    data object Unknown : ServerState
}

/** Why a server didn't start. */
enum class NotStarted {
    /** Its working folder is outside the folders that it can write to. */
    FolderOutside,

    /** The computer can't limit it as it's set. */
    NoSandbox,

    /** The part of the computer that limits programs isn't there. */
    LauncherMissing,

    /** The sandbox couldn't be set up. */
    SandboxFailed,

    /** The program couldn't be run. */
    CantRun,

    /** It didn't answer in time. */
    TooSlow,

    /** A saved key that it needs couldn't be read. */
    Credential,

    /** It has ended right after its start. */
    EndedEarly,

    /** The computer names no reason that this version knows. */
    Other,
}

/** What a tool does to things, by its label. */
sealed interface ToolLabel {
    /** It only reads. */
    data object Reads : ToolLabel

    /** It changes something, or nobody has said that it doesn't. */
    data class Changes(
        /** It can destroy something. */
        val destroys: Boolean,
    ) : ToolLabel
}

/** Names a tool as it was on the screen: another revision is another tool. */
data class ToolKey(
    /** Its name. */
    val name: String,
    /** Its revision. */
    val revision: String,
)

/** Why a tool waits. */
enum class WaitsBecause {
    /** It's new. */
    New,

    /** It isn't the one any more that was approved. */
    Changed,

    /** It gives out keys. No approval lets it through. */
    GivesOutKeys,

    /** Nobody can tell any more whom it reaches. No approval lets it through. */
    RecipientsUnclear,

    /** A word that this version doesn't know. It isn't offered. */
    Other,
}

/** How a tool stands. */
sealed interface ToolStanding {
    /** The Fonsos can use it, as far as the settings and rules let them. */
    data object Usable : ToolStanding

    /** The person has switched it off. */
    data object SwitchedOff : ToolStanding

    /** No Fonso gets it before the person has approved it. */
    data class Waits(
        /** Why. */
        val because: WaitsBecause,
        /** It can be approved here. */
        val canBeApproved: Boolean,
        /** It's among those that a tap on "Approve" is about. */
        val chosen: Boolean,
        /** It has come, or has become another one, while the page was open. So it isn't chosen by itself. */
        val isNewHere: Boolean,
    ) : ToolStanding

    /** "Status unknown". */
    data object Unknown : ToolStanding
}

/** Why no Fonso gets a tool, whatever is approved. */
enum class NotOffered {
    /** Another tool has the same name. */
    NameTaken,

    /** Its name can't be called. */
    BadName,

    /** The form in which it describes its arguments can't be used. */
    BadArguments,

    /** All tools together are too many for one answer to a Fonso. */
    TooLarge,

    /** A reason that this version doesn't know. */
    Other,
}

/** One tool of a server. */
data class ToolRow(
    /** For `Event::Choose` and `Event::SwitchTool`. `null` if its revision can't be read. Then nothing is offered. */
    val key: ToolKey?,
    /** Its name for a person, from its server. */
    val title: TheirWords,
    /** What the server says about it. These are the server's own words, and the page marks them so. */
    val description: TheirWords?,
    /** What it does to things. */
    val label: ToolLabel,
    /** How it stands. */
    val standing: ToolStanding,
    /** Why no Fonso gets it all the same. */
    val notOffered: NotOffered?,
    /** What a tap switches it to. `null` if it can't be switched. */
    val switch: ToolSwitch?,
    /** Its change is on its way. */
    val changing: Boolean,
)

/** What the switch of a tool does. */
enum class ToolSwitch {
    /** It switches it off, at once. */
    Off,

    /** It switches it on. The computer asks the person who is there first. */
    On,
}

/** The tools of a connection's server. */
data class ToolsPage(
    /** The tools, as the computer lists them. */
    val tools: PartOfTools,
    /** As in [ConnectionPage.canChange]. */
    val canChange: Boolean,
    /** As in [ConnectionPage.change]. */
    val change: ChangeShown?,
)

/** What a computer lists. */
data class Tools(
    /** Whether the computer knows the server's list. */
    val listing: Listing,
    /** Those that wait for the person, in the order of the computer. */
    val waiting: List<ToolRow>,
    /** All others, in the same order. */
    val others: List<ToolRow>,
    /** So many can't be read. */
    val unreadable: Long,
    /** What a tap on "Approve" does. */
    val approve: Approve,
)

/** Whether a computer knows what its server lists. */
enum class Listing {
    /** It hasn't asked the server yet, or has no answer. */
    Pending,

    /** The server couldn't be asked. */
    Failed,

    /** These are all. */
    Listed,

    /** A word that this version doesn't know. */
    Unknown,
}

/** The approval of the tools that are chosen. */
data class Approve(
    /** For `Event::Approve`. */
    val stamp: Stamp,
    /** So many tools are chosen. */
    val chosen: Long,
    /**
     * So many of them go with the next tap. It's fewer when more are chosen than the computer takes at once, and the
     * others then stay chosen.
     */
    val goes: Long,
    /**
     * The program of this server has changed on the computer, and only there can the person let it run. Nothing can be
     * approved here then.
     */
    val onlyOnTheComputer: Boolean,
)

/** What a change is about. */
sealed interface ChangeKind {
    /** The setting of an action. */
    data class Set(
        /** The action. */
        val action: String,
        /** What it's set to. */
        val effect: Effect,
    ) : ChangeKind

    /** A new rule. */
    data class AddRule(
        /** Whether it allows. */
        val effect: RuleEffect,
    ) : ChangeKind

    /** The approval of so many tools. */
    data class ApproveTools(
        /** How many. */
        val count: Long,
    ) : ChangeKind

    /** A tool that is switched off or on. */
    data class SwitchTool(
        /** Its name. */
        val tool: String,
        /** It's switched on. */
        val on: Boolean,
    ) : ChangeKind

    /** Whether the Fonsos may ask for more access. */
    data class AskForAccess(
        /** They may. */
        val on: Boolean,
    ) : ChangeKind
}

/** The last change of a page, and what became of it. */
data class ChangeShown(
    /** What it's about. */
    val kind: ChangeKind,
    /** How far it is. */
    val state: ChangeState,
)

/** How far a change is. */
sealed interface ChangeState {
    /** It's on its way. */
    data class Saving(
        /** The computer asks the person who is there, so this can take minutes. */
        val asksThePerson: Boolean,
    ) : ChangeState

    /** Nobody knows whether it was done, and the list is being read, which decides it. */
    data object Checking : ChangeState

    /** It's done, and the list shows it. */
    data object Saved : ChangeState

    /** The computer has done it, and its list couldn't be read or doesn't show it. */
    data object SavedNotShown : ChangeState

    /** Such a rule was there already. */
    data object WasThere : ChangeState

    /** Nothing was changed: the check of who is there didn't complete. */
    data object NotVerified : ChangeState

    /** Nothing was changed: the computer didn't answer. */
    data object NotSent : ChangeState

    /** Nothing was changed: the computer has refused it. */
    data class Refused(val refused: io.cortexkit.alfonso.bridge.connections.Refused) : ChangeState

    /** Nobody knows whether it was done, and the list doesn't show it. The person looks at it before they try again. */
    data object NotKnown : ChangeState
}

/** Why a computer has refused a change. */
sealed interface Refused {
    /** It takes no changes from this phone. */
    data object NotAllowedHere : Refused

    /** The connection has this action no more. */
    data object ActionGone : Refused

    /** The action is switched off in the service, so there is nothing to allow. */
    data object ActionOff : Refused

    /** The action sends mail, and a rule for that has to name the sending account. */
    data object NeedsMailRule : Refused

    /** Many people share this mail domain, so only an address can be allowed. */
    data object PublicMailDomain : Refused

    /** What was typed isn't an address or a site. */
    data object BadTarget : Refused

    /** The action has no targets of this kind. */
    data object WrongTargetKind : Refused

    /**
     * A rule that says no covers everything that this one would allow, so it could never count. The computer hasn't
     * asked who is there.
     */
    data class StoppedByRule(
        /** The sentence of the computer. It's written for a person and is shown as it stands. */
        val message: TheirWords?,
        /** The id of the rule that says no, for the way to its [RuleRow]. */
        val rule: String?,
    ) : Refused

    /** A tool isn't the one any more that stood on the screen. Nothing of the batch was approved. */
    data class ToolChanged(
        /** Which. */
        val tool: TheirWords?,
    ) : Refused

    /** The server doesn't have the tool any more. */
    data object ToolGone : Refused

    /** The tool can't be approved at all, or doesn't wait any more. */
    data object ToolNotApprovable : Refused

    /** It can only be done on the computer itself. */
    data object OnlyOnTheComputer : Refused

    /** Something else. */
    data class Other(
        /** The computer's code, for the record and not for the person. `null` if there's none that can be read. */
        val code: String?,
    ) : Refused
}

/** What the draft of a rule can't be without yet. */
enum class Missing {
    /** For whom it is. Nobody is chosen at first, so that a wide rule is never saved by mistake. */
    Who,

    /** What it's about. */
    Action,

    /** Whether it's about an address or a site. */
    TargetKind,
}

/** The draft of a rule. */
data class DraftPage(
    /** For `Event::AddRule`. */
    val stamp: Stamp,
    /** The connection that it's for. */
    val title: Title,
    /** Whether it allows. */
    val effect: RuleEffect,
    /** For whom it is. */
    val who: Who?,
    /** Who can be chosen: every Fonso, and each one that lives on this computer. */
    val whoChoices: List<Who>,
    /** The chosen action. */
    val action: ActionChoice?,
    /** The actions that can be chosen. One that sends mail isn't among them. */
    val actionChoices: List<ActionChoice>,
    /** What the field is for. `null` if the action has no targets. */
    val kind: TargetKind?,
    /** What it can be for. The page offers the choice when there are several, or when [Missing.TargetKind] says so. */
    val kindChoices: List<TargetKind>,
    /** What the person has typed. */
    val text: String,
    /** The rule is for the whole domain. */
    val wholeDomain: Boolean,
    /** The switch for that can be used. */
    val canBeWholeDomain: Boolean,
    /**
     * The person wanted another action or another kind while something was typed. It has to be cleared first, so that
     * an address never becomes a part of another rule.
     */
    val clearFirst: TargetKind?,
    /** What is missing. */
    val missing: Missing?,
    /** What would be saved, when nothing is missing. */
    val rule: RuleSentence?,
    /** The computer asks the person who is there before it adds it. */
    val asksThePerson: Boolean,
    /** It can be added now. */
    val canAdd: Boolean,
    /** What became of the last try with this draft. It goes with the next change of the rule. */
    val state: ChangeState?,
)

/** An action for a rule. */
data class ActionChoice(
    /** For [Edit.Action]. */
    val id: String,
    /** Its name. */
    val action: RuleAction,
)

/** A rule in parts, for the sentence that the person reads before they save it. */
data class RuleSentence(
    /** For whom. */
    val who: Who,
    /** Whether it allows. */
    val effect: RuleEffect,
    /** What. */
    val action: RuleAction,
    /** The computer's words for the action before its target, such as "send mail to". */
    val to: TheirWords?,
    /** How far. Exactly what was typed. */
    val reach: Reach,
)

/** Whether something was let through. */
enum class Verdict {
    /** It was. */
    Allowed,

    /** It waits for the person. */
    Waits,

    /** It wasn't. */
    Refused,

    /** This version can't tell. */
    Unknown,
}

/** Why something wasn't let through. */
enum class RefusedBecause {
    /** A rule says no. */
    Rule,

    /** The setting of the action says no. */
    Setting,

    /** The person has declined. */
    Person,

    /** The approval expired before it was answered. */
    ConsentExpired,

    /** The computer withdrew the approval. */
    ConsentWithdrawn,

    /** Something else. The code of the use says what. */
    Other,
}

/** What became of something that was let through. */
enum class Ending {
    /** It was done. */
    Completed,

    /** It has failed. */
    Failed,

    /** It was never sent. */
    NotSent,

    /** Nobody has written down how it ended. */
    NotRecorded,

    /** This version can't tell. */
    Unknown,
}

/** What a use reached, in one line. */
sealed interface Reached {
    /** Nothing is named. */
    data object Nothing : Reached

    /** One target. `null` if it can't be read. */
    data class One(
        /** What it's called. */
        val name: TheirWords?,
    ) : Reached

    /** So many addresses. */
    data class Addresses(
        /** How many. */
        val count: Long,
    ) : Reached

    /** So many websites. */
    data class Sites(
        /** How many. */
        val count: Long,
    ) : Reached

    /** So many of several kinds. */
    data class Several(
        /** How many. */
        val count: Long,
    ) : Reached
}

/** Names a use. The numbers grow with each one, on each computer by itself. */
@JvmInline
value class UseId(val number: Long)

/** One thing that was done, or wasn't, in the person's name. */
data class UseRow(
    /** Which. */
    val id: UseId,
    /** The title of the action. */
    val action: TheirWords,
    /** Whom or what it reached. */
    val reached: Reached,
    /** Who did it. */
    val who: Who,
    /** When, by the clock of the computer. */
    val at: Long,
    /** Whether it was let through. */
    val verdict: Verdict,
    /** Why not, if it was refused. */
    val because: RefusedBecause?,
    /** The computer's sentence when it says an approval expired or was withdrawn. */
    val reason: TheirWords?,
)

/** One use whole. */
data class UsePage(
    /** What the row says. */
    val row: UseRow,
    /** Each target. */
    val targets: List<UseTarget>,
    /** The rule that decided about the whole of it. */
    val byRule: ByRule?,
    /** How it ended. */
    val ending: Ending,
    /** The computer's code for why it was refused. */
    val code: TheirWords?,
)

/** One target of a use. */
data class UseTarget(
    /** The kind. `null` for one that this version doesn't know. */
    val kind: TargetKind?,
    /** The address or the site. `null` if it can't be read. */
    val value: TheirWords?,
    /** The rule that decided about it. */
    val byRule: ByRule?,
)

/** The rule behind a use. */
data class ByRule(
    /** Its id. */
    val id: String,
    /** The rule as it is now. `null` if it isn't on the page of the connection any more, or if that isn't read. */
    val now: RuleRow?,
)

/** What isn't known about the uses. */
data class UsesState(
    /** The newest ones are being read. */
    val reading: Boolean,
    /** The last reading of the newest ones has brought nothing. */
    val cantRead: Boolean,
    /** Some can't be read by this version. */
    val someUnreadable: Boolean,
    /** The page may say that nothing was done yet. */
    val nothing: Boolean,
)

/** An entry on the page of all uses. */
sealed interface HistoryItem {
    /** A use. */
    data class Use(val useRow: UseRow) : HistoryItem

    /**
     * There are more at this place that aren't read. It isn't only at the end: when much was done since the last
     * reading, it's in the middle, too.
     */
    data class More(
        /** The use before it, for `Event::MoreUses`. `null` if none could be read. */
        val after: UseId?,
        /** How far it is. */
        val state: MoreState,
    ) : HistoryItem
}

/** How far the reading of older uses is. */
enum class MoreState {
    /** They can be read. The page does it when the person comes near. */
    Waiting,

    /** They're being read. */
    Reading,

    /** They couldn't be read. "Try again" is an `Event::MoreUses`. */
    CantRead,

    /** The computer has named a place twice, so it would never end. "Try again" is an `Event::HistoryAnew`. */
    Circles,
}

/** All uses, the newest first. */
data class HistoryPage(
    /** The uses, and the places where more are. */
    val items: List<HistoryItem>,
    /** What isn't known. */
    val state: UsesState,
)
