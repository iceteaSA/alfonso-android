// Made by rust/phone-mirror from rust/phone-signins/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signins

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.MemberComputer

/** What the person calls a computer. */
data class ComputerName(
    /** The computer. */
    val key: ComputerKey,
    /** Its name. */
    val name: String,
    /** The first characters of its key. Only there when another paired computer has the same name. */
    val mark: String?,
)

/** One sign-in or key on one computer. It's what a page is opened with, and it stays the same while the row changes. */
@ConsistentCopyVisibility
data class Place internal constructor(
    /** The computer. */
    val computer: ComputerKey,
    /** The id in its vault. */
    val id: String,
    /**
     * Zero, except if a computer lists the same id twice. Then nothing can be changed on either. A screen only gives it
     * back, and never makes one up.
     */
    val nth: Long,
)

/**
 * Exactly the row that was on the screen, with everything that it said. A tap brings it back, so that nothing is
 * changed that the person hasn't seen. A screen only gives it back, and never makes one up.
 */
@ConsistentCopyVisibility
data class Seen internal constructor(
    /** Where it stands. */
    val place: Place,
    /** The state of the row. */
    val revision: Long,
)

/** The page with all sign-ins and keys. */
data class Page(
    /** Only groups that have rows, in the order of the page. */
    val groups: List<Group>,
    /**
     * When the oldest list of the computers that answer was read, on the steady clock. Only there after five minutes.
     */
    val checkedAt: Long?,
    /** When to make the page anew on the steady clock, because [Page.checkedAt] appears then. */
    val changesAt: Long?,
    /** What isn't known, by computer. */
    val notes: List<Note>,
    /** A list is on its way. What is known stays meanwhile. */
    val isReading: Boolean,
    /** All computers have answered, everything could be read, and there's surely nothing. */
    val nothing: Boolean,
)

/** The rows of one kind. */
data class Group(
    /** Which kind. */
    val kind: GroupKind,
    /** The rows, in the order of the computers and of their lists. */
    val rows: List<Row>,
)

/** The groups in the order of the page. */
enum class GroupKind {
    /** AI models. */
    AiModels,

    /** Search. */
    Search,

    /** Cloud services. */
    Cloud,

    /** Communication. */
    Communication,

    /** Everything else, and what two computers put into different groups. */
    Other,
}

/** One sign-in or key, on one or several computers. */
data class Row(
    /**
     * For `SignIns::row`: the first of its computers. With a single line this is also what `SignIns::sign_in` takes.
     */
    val place: Place,
    /** Its name. Several, if the computers call it differently. */
    val names: List<String>,
    /** The provider in the Model Catalog, for a picture. */
    val provider: String?,
    /** The worst state of its computers. */
    val standing: Standing,
    /** The plan, if there's a single computer and it works there. */
    val plan: Plan?,
    /** Its computers in the order of pairing, each at most once. Never empty. */
    val lines: List<Line>,
)

/** What one computer says about a row. */
data class Line(
    /** For `SignIns::sign_in`. */
    val place: Place,
    /** The computer. */
    val computer: ComputerName,
    /** The key is only for this computer. */
    val onlyHere: Boolean,
    /** What it is there. */
    val what: What,
    /** How it stands there. */
    val standing: Standing,
    /** What can only be done at this computer itself. */
    val fix: Fix?,
    /** The plan there. */
    val plan: Plan?,
    /** What becomes of the person's last change to it. */
    val change: Changing?,
)

/** What a row is on a computer. */
sealed interface What {
    /** An account that is signed in. */
    data class Account(
        /** What tells it from others of the same provider. */
        val label: String?,
    ) : What

    /** A key. */
    data class Key(
        /** What tells it from others of the same provider. */
        val label: String?,
        /** When it was added. */
        val addedAt: Long?,
    ) : What

    /** Something of another kind. */
    data class Other(
        /** What tells it from others of the same provider. */
        val label: String?,
    ) : What

    /** A copy of a sign-in that another computer keeps. Nothing can be changed here. */
    data class Copy(
        /** Where changes happen. */
        val home: Home,
        /** Whether that computer has said something about it. */
        val check: HomeCheck,
    ) : What
}

/** The computer that keeps a sign-in. */
data class Home(
    /** Its name, if it's paired with this phone. */
    val computer: ComputerName?,
    /** The page of the sign-in there, if it's paired with this phone. */
    val place: Place?,
)

/** Whether the computer that keeps a sign-in has said something about it. */
enum class HomeCheck {
    /** It has, and all is well. */
    Done,

    /** It reports a problem. */
    Problem,

    /** Nobody has asked it yet. */
    NotYet,
}

/** How a sign-in or key stands. */
sealed interface Standing {
    /** The vault is moving this sign-in; nothing can be changed until the move ends. */
    data class Moving(
        /** Where it's moving, if the vault's destination can be read. */
        val to: MemberComputer?,
        /** When the move began, if the vault says. */
        val sinceMs: Long?,
    ) : Standing

    /** It works. */
    data object Works : Standing

    /** The person has signed it out. */
    data object SignedOut : Standing

    /** The provider has stopped it, although the vault could use it. */
    data class Condition(
        /** Why. */
        val reason: ConditionReason,
        /** Who: the provider, or the name of the row if that isn't known. */
        val provider: String,
    ) : Standing

    /** The computer uses a word that this version doesn't know. */
    data object Unknown : Standing

    /** The provider refuses the key. */
    data object KeyRefused : Standing

    /** Somebody has to sign in again. */
    data object NeedsSignIn : Standing

    /** The vault can't read it. */
    data object Damaged : Standing
}

/** Why a provider has stopped a sign-in. */
enum class ConditionReason {
    /** It wants the person to confirm the account. */
    Verification,

    /** The account can't use this. */
    Ineligible,

    /** A word that this version doesn't know. */
    Other,
}

/** What only the computer itself can do. */
enum class Fix {
    /** Signing in again. */
    SignInAgain,

    /** Putting another key in the place of this one. */
    ReplaceKey,
}

/** A plan of a sign-in or key. */
data class Plan(
    /** The name, or the provider's own word for the plan. */
    val name: String,
    /** The person has set it. Otherwise the vault has found it. */
    val byPerson: Boolean,
)

/** What isn't known, or can't be done, on a computer. */
sealed interface Note {
    /** It hasn't answered since the app was started, and is being asked. */
    data class NotYetRead(val computerName: ComputerName) : Note

    /** It doesn't answer. Its last list stays. */
    data class Silent(
        /** The computer. */
        val computer: ComputerName,
        /** When that list was read. `null` if there's none. */
        val since: Long?,
    ) : Note

    /** It has answered, and not with a list. Its last one stays. */
    data class CantRead(
        /** The computer. */
        val computer: ComputerName,
        /** When that list was read. `null` if there's none. */
        val since: Long?,
    ) : Note

    /** Its vault answers no phone until somebody allows that there. */
    data class PhoneAccessOff(val computerName: ComputerName) : Note

    /** It has no vault that a phone can read. */
    data class NotOffered(val computerName: ComputerName) : Note

    /** Some of its rows can't be read, or some of what they say. */
    data class RowsUnreadable(
        /** The computer. */
        val computer: ComputerName,
        /** How many. */
        val count: Long,
    ) : Note
}

/** The page of one sign-in or key on one computer. */
data class SignInPage(
    /** Which one. */
    val place: Place,
    /** The computer. `null` if it isn't paired any more. */
    val computer: ComputerName?,
    /** What is on it. */
    val shows: Shows,
    /** What becomes of the last change. It's there without a row, too: after "Delete" there is none. */
    val change: Changing?,
    /** What isn't known on this computer. */
    val notes: List<Note>,
    /** Its list is on the way. */
    val isReading: Boolean,
)

/** What the page of a sign-in or key shows. */
sealed interface Shows {
    /** The row. */
    data class Row(val details: Details) : Shows

    /** The computer has said that it isn't there any more, or isn't paired itself. */
    data object Gone : Shows

    /** Nobody can say whether it's there: the list hasn't come yet, or a part of it can't be read. */
    data object NotKnown : Shows
}

/** Everything about one sign-in or key on one computer. */
data class Details(
    /** For each tap on this page. */
    val seen: Seen,
    /** Its name. */
    val name: String,
    /** The provider in the Model Catalog, for a picture. */
    val provider: String?,
    /** What it is, with its label. */
    val what: What,
    /** The mail address or organization of the account, as the vault has it. */
    val account: String?,
    /** Who is signed in: [Details.account], or the label if there's none. Only for accounts. */
    val signedInAs: String?,
    /** The key is only for this computer. */
    val onlyHere: Boolean,
    /** How it stands. */
    val standing: Standing,
    /** What can only be done at the computer itself. */
    val fix: Fix?,
    /** The page of the provider about its condition. It's an `https` address. */
    val link: String?,
    /** The plan. */
    val plan: Plan?,
    /** Another plan can be chosen: `SignIns::open_plans`. */
    val planOpens: Boolean,
    /** How it's paid. `null` for a copy. */
    val cost: ShownCost?,
    /** That can be changed: `SignIns::open_cost`. */
    val costOpens: Boolean,
    /** The computer's list of plans and prices isn't trusted any more. */
    val pricesWithdrawn: Boolean,
    /** How many different keys there are under this name. Zero if there's nothing to choose. */
    val versions: Long,
    /** One of them can be chosen: `SignIns::open_versions`. */
    val versionsOpen: Boolean,
    /** Who may use it because the person has allowed it. */
    val access: List<Access>,
    /** How many more there are whose name the computer didn't say. */
    val accessUnnamed: Long,
    /** The card at the bottom, in its order. */
    val actions: List<Action>,
    /**
     * The actions, the sheets and the removal of access work now. They don't while a change is under way, and while the
     * computer doesn't answer.
     */
    val canChange: Boolean,
    /** The computer lets no phone change anything yet. */
    val readOnly: Boolean,
    /**
     * The person has kept this key on another computer only, or is about to, and this one hasn't heard of it yet. Until
     * it has, "Delete" and "keep it here only" aren't among the [Details.actions].
     */
    val keptOn: KeptOn?,
)

/** The other computer that a key is kept on. */
data class KeptOn(
    /** Which one. */
    val computer: ComputerName,
    /** It has done it. Otherwise the change is still on its way, or nobody knows what became of it. */
    val isDone: Boolean,
)

/** How a sign-in or key is paid. */
data class ShownCost(
    /** `null` if nobody knows it. */
    val cost: Paid?,
    /** The person has chosen it. */
    val byPerson: Boolean,
)

/** The two ways of paying. */
enum class Paid {
    /** For each use. */
    PerUse,

    /** By a plan, or it's free. */
    ByPlan,
}

/** Something that may use a sign-in or key. */
data class Access(
    /** For [Action.RemoveAccess]. It's never shown. */
    val grant: String,
    /** Who. */
    val name: String,
    /** It can be removed now. */
    val canRemove: Boolean,
    /** What becomes of its removal. */
    val change: Changing?,
)

/** The page of one access. */
data class AccessPage(
    /** It. `null` if it isn't there. */
    val access: Access?,
    /** The computer has said that it isn't there any more. */
    val isGone: Boolean,
    /** What becomes of its removal. It's there without the access, too. */
    val change: Changing?,
)

/** What a tap on the page of a sign-in or key does at once. What needs a choice has a [Sheet]. */
sealed interface Action {
    /** Tell the vault that the provider's condition is over. */
    data class ClearCondition(
        /** The person has confirmed the account. Otherwise it's only tried again. */
        val confirmed: Boolean,
    ) : Action

    /** Turn a signed-out one back on. */
    data object TurnBackOn : Action

    /** Sign out. */
    data object SignOut : Action

    /** Keep it on its computer only. The others delete their copies. */
    data object KeepOnlyHere : Action

    /** Share it with all computers again. */
    data object ShareAgain : Action

    /** Delete it. */
    data object Delete : Action

    /** Take this permission back. It's never among [Details.actions], but with the access itself. */
    data class RemoveAccess(val text: String) : Action
}

/** What becomes of a change. */
data class Changing(
    /** Which one. */
    val kind: ChangeKind,
    /** How far it is. */
    val state: ChangeState,
)

/** How far a change is. */
sealed interface ChangeState {
    /** Nothing has left yet: the prices are read once more. */
    data object CheckingPrices : ChangeState

    /** It's on its way, and the computer hasn't said anything. */
    data class UnderWay(
        /** The computer has asked on this phone who is there, and waits for that. */
        val waitsForPerson: Boolean,
    ) : ChangeState

    /** The computer has said that it's done. The row is read anew. */
    data object Done : ChangeState

    /** Nobody knows whether it has arrived. The next list decides. */
    data object NotKnown : ChangeState

    /** The answer was lost, and a list has shown that it happened. */
    data object Happened : ChangeState

    /** The answer was lost, and a list has shown that it hadn't happened. */
    data object DidNotHappen : ChangeState

    /** It surely hasn't happened. */
    data class NotDone(val notDone: io.cortexkit.alfonso.bridge.signins.NotDone) : ChangeState
}

/** Why a change hasn't happened. */
sealed interface NotDone {
    /** The person has declined when the computer asked who is there. */
    data object Declined : NotDone

    /** Nobody has answered when the computer asked who is there. */
    data object NotAnswered : NotDone

    /** It has changed before the change arrived, or before it left. */
    data object RowChanged : NotDone

    /** It isn't there any more. */
    data object Gone : NotDone

    /** It's a copy, and changes happen on another computer. */
    data class HomeElsewhere(val home: Home) : NotDone

    /** Two computers have saved different keys under this name. */
    data object ChooseVersionFirst : NotDone

    /** The computer doesn't share keys with the others yet. */
    data object SyncNotReady : NotDone

    /** Sharing is switched off. Say the vault's plain text, if it gave one, and don't offer to try again. */
    data class SyncDisabled(
        /** The vault's sentence, without control characters or markup interpretation. */
        val message: String?,
    ) : NotDone

    /**
     * A newer CortexKit on another computer has changed the key in a way that this computer can't read. It needs an
     * update.
     */
    data object ComputerTooOld : NotDone

    /** The computers never share something of this kind, so it can't be kept on one of them or shared again. */
    data object NeverShared : NotDone

    /** The computer couldn't check this phone in time. */
    data object PairingNotRead : NotDone

    /** The computer doesn't list this phone. Nothing is registered or sent again by itself: only pairing anew helps. */
    data object PhoneNotListed : NotDone

    /** The computer doesn't accept this app. */
    data object PhoneNotAccepted : NotDone

    /** The vault answers no phone. */
    data object PhoneAccessOff : NotDone

    /** The vault doesn't understand the call. */
    data object NotAccepted : NotDone

    /** The vault couldn't save it. */
    data object StoreFailed : NotDone

    /** It has to be signed in first. */
    data object SignInFirst : NotDone

    /** The computer couldn't be reached, and nothing has left the phone. */
    data object NotReached : NotDone

    /** The plans are others than those on the sheet. */
    data object PricesChanged : NotDone

    /** The plans couldn't be read once more. */
    data object PricesNotChecked : NotDone

    /** The list of plans isn't trusted any more. */
    data object PricesWithdrawn : NotDone

    /** Another refusal. */
    data class Refused(
        /** Its code, for the record. `null` if it doesn't look like one. */
        val code: String?,
    ) : NotDone
}

/** Which sheet a choice is for. Each opening has another one. A screen only gives it back, and never makes one up. */
@JvmInline
value class SheetId internal constructor(val number: Long)

/**
 * The open sheet. It belongs to the row that was on the screen when it was opened, and is over when that one changes.
 */
data class Sheet(
    /** For the choice. */
    val id: SheetId,
    /** The sign-in or key. */
    val place: Place,
    /** Its name. */
    val name: String,
    /** Its label. */
    val label: String?,
    /** What is on it. */
    val shows: SheetShows,
    /** Something can be chosen now. */
    val canChoose: Boolean,
)

/** What is on a sheet. */
sealed interface SheetShows {
    /** The plans of the provider. */
    data class Plans(
        /** In the catalog's order. */
        val plans: List<PlanChoice>,
        /** The plan that the vault has found, by its name. `null` if the person has set one, or there's none. */
        val found: String?,
        /** The person has set one, and can let the vault find it again: `SignIns::choose_plan` without a plan. */
        val canFind: Boolean,
    ) : SheetShows

    /** How it's paid. */
    data class Cost(
        /** All three. */
        val choices: List<CostChoice>,
    ) : SheetShows

    /** The versions of a key. */
    data class Versions(
        /** In the order of the vault. */
        val versions: List<VersionChoice>,
    ) : SheetShows

    /** It has to be closed, and nothing was sent. */
    data class Over(val sheetOver: SheetOver) : SheetShows
}

/** Why a sheet is over. */
enum class SheetOver {
    /** The row has changed. */
    RowChanged,

    /** The row or its computer is gone. */
    Gone,

    /** The plans are others now. */
    PricesChanged,

    /** The list of plans isn't trusted any more. */
    PricesWithdrawn,
}

/** One plan on the sheet. */
data class PlanChoice(
    /** The provider's word for it, for `SignIns::choose_plan`. */
    val tier: String,
    /** Its name. Without one it's called by its provider and its price, or else by its [PlanChoice.tier]. */
    val name: String?,
    /** The provider's name, or its id. */
    val provider: String,
    /** The list price. */
    val price: Price?,
    /** It's the plan that the row has. Choosing it changes nothing. */
    val current: Boolean,
    /** The vault has found this one. */
    val found: Boolean,
)

/** A list price. */
data class Price(
    /** Its three letters. */
    val currency: String,
    /** How many digits of [Price.minorUnits] stand behind the point. */
    val exponent: Long,
    /** The amount without a point. */
    val minorUnits: Long,
    /** For how long, such as `month`. */
    val period: String?,
)

/** What the person can choose for the cost. */
enum class Cost {
    /** The vault uses the plan or the kind of the key. It takes back what the person has chosen. */
    Default,

    /** Pay per use. */
    PayPerUse,

    /** Covered by a plan. */
    CoveredByPlan,
}

/** One choice for the cost. */
data class CostChoice(
    /** Which one. */
    val cost: Cost,
    /** It's chosen already. */
    val current: Boolean,
    /**
     * It can be chosen. The default can't while the list of prices is withdrawn and the person has nothing to take
     * back.
     */
    val available: Boolean,
    /** The monthly allowance that is lost with this choice. */
    val loses: Allowance?,
    /** Nobody will know the cost then, because the list of prices is withdrawn. */
    val leavesUnknown: Boolean,
)

/** What is free each month with a key that is paid per use. */
data class Allowance(
    /** A decimal number, as the vault has it. */
    val amount: String,
    /** The vault's word for what is counted, such as `usd` or `request`. */
    val unit: String,
)

/** One version of a key. */
data class VersionChoice(
    /** For `SignIns::choose_version`. It's never shown. */
    val item: String,
    /** The computer that has saved it. `null` if it isn't paired with this phone. */
    val computer: ComputerName?,
    /** When it was saved. */
    val createdAt: Long?,
    /** This computer uses it. */
    val inUse: Boolean,
)
