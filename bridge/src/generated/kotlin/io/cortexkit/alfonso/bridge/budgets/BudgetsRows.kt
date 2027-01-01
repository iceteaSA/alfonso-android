// Made by rust/phone-mirror from rust/phone-budgets/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.budgets

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId

/** The page. */
data class Page(
    /**
     * No computer could be read the last time that it was asked. What is [Page.shown] then, if anything, is from
     * before.
     */
    val cannotRead: CannotRead?,
    /** There's nothing to show yet, and the first answer is on its way. */
    val isReading: Boolean,
    /** The reply that counts. */
    val shown: Shown?,
)

/** Why nothing can be read. */
data class CannotRead(
    /** The reason. */
    val why: Why,
    /** The computer that it's about. For [Why.NotAnswering] with several computers it's about all of them. */
    val computer: ComputerName,
    /** How many computers are paired. */
    val computers: Long,
)

/** Why a computer can't be read. */
enum class Why {
    /** It doesn't answer, or nobody understands its answer. */
    NotAnswering,

    /** Its Spending Tracker isn't running. */
    TrackerDown,

    /** Its Spending Tracker is too old for this. */
    Older,

    /** It doesn't show this to the phone. */
    NotOffered,
}

/** One computer's reply, whole. It says what all computers have reported to each other. */
data class Shown(
    /**
     * The computer whose reply it is. Its limits are the ones on the page, and it's the one on which they're changed.
     */
    val computer: ComputerName,
    /** When the phone read it, in Unix milliseconds, for the date on the last known amounts. */
    val readAt: Long,
    /** When the phone read it on the steady clock, for the age of the reply. */
    val readAtSteady: Long,
    /** When that computer has last exchanged its totals with the others, by its own clock. `null` if it hasn't yet. */
    val syncedAt: Long?,
    /**
     * That computer has answered the last time that it was asked. If not, its numbers are still the newest that there
     * are.
     */
    val answers: Boolean,
    /** All sections, one after the other. */
    val rows: List<Row>,
    /** The next moment, on the clock of the day, at which the rows are other ones although nothing has happened. */
    val changesAt: Long?,
)

/** What the person calls a computer. */
data class ComputerName(
    /** The computer. */
    val key: ComputerKey,
    /** Its name. */
    val name: String,
)

/** A computer as a reply speaks about it. It needn't be paired with this phone. */
data class WhichComputer(
    /** The computer, if it's paired. `null` also when two paired ones have the id that is meant. */
    val paired: ComputerName?,
    /**
     * The name that it has given itself. `null` in that case, too, because it says nothing about which of the two it
     * is.
     */
    val reported: String?,
)

/** What a row is known by, as long as the thing is there that it's about. */
@JvmInline
value class RowKey(val text: String)

/** The parts of the page, in their order. One without rows isn't there. */
enum class Section {
    /** What counts here. */
    About,

    /** The keys that nobody counts. */
    Uncounted,

    /** Everything together. */
    Overall,

    /** Each computer's part. */
    Computers,

    /** The Fonsos. */
    Fonsos,

    /** The projects. */
    Projects,

    /** The sign-ins that charge per use. */
    SignIns,

    /** The rules for generated media. Below them stands the way to the check of one Fonso. */
    Media,

    /** The limits that were reached. */
    Reached,

    /** What happens at a limit. */
    AtLimit,
}

/** The lists in which those who haven't spent this month are one row. */
enum class ShortList {
    /** The Fonsos. */
    Fonsos,

    /** The projects. */
    Projects,

    /** The sign-ins. */
    SignIns,
}

/** One row. */
data class Row(
    /** What it's known by. */
    val key: RowKey,
    /** Where it stands. */
    val section: Section,
    /** What it is. */
    val what: What,
    /** Today and this month. `null` for a row that isn't about amounts. */
    val amounts: Amounts?,
    /** What stands below the amounts, in this order. */
    val notes: List<Note>,
)

/** What a row is. */
sealed interface What {
    /** What counts here. */
    data class About(
        /** The zone in which the days and months begin, by its name in the time zone database. */
        val timeZone: String,
        /** There are no limits but those for generated media. */
        val noLimits: Boolean,
        /** The computers on which something is set differently. */
        val differ: List<WhichComputer>,
    ) : What

    /** A key whose calls no limit counts, because nobody has said how it's paid. */
    data class Uncounted(
        /** Its id, to open the page on which one says it. Never shown. */
        val credential: String,
        /** `null` if nobody knows it. */
        val name: SignInName?,
        /** Its calls this month. */
        val calls: Long,
    ) : What

    /** All paid usage. */
    data object Overall : What

    /** One computer's part. Its amounts have no limits. */
    data class Computer(
        /** The computer. */
        val computer: WhichComputer,
        /** What it has reported. */
        val report: Reported,
        /** What is set differently there. Empty if nothing is, as far as it's known. */
        val differs: List<Difference>,
    ) : What

    /** The limits for a Fonso without its own. It has no amounts. */
    data object EveryFonso : What

    /** A Fonso. */
    data class Fonso(
        /** Its id, for its picture. Never shown. */
        val id: FonsoId,
        /** `null` if nobody knows it. */
        val name: String?,
        /** It has limits of its own, and not the ones for every Fonso. */
        val ownLimits: Boolean,
        /** It stands below the row that counts those without spending, and only its name is shown. */
        val folded: Boolean,
    ) : What

    /** A project. */
    data class Project(
        /** `null` if nobody knows it. */
        val name: String?,
        /** The name of its workspace. */
        val workspace: String?,
        /** As for a Fonso. */
        val folded: Boolean,
    ) : What

    /** A sign-in that charges per use. */
    data class SignIn(
        /** `null` if nobody knows it. */
        val name: SignInName?,
        /** As for a Fonso. */
        val folded: Boolean,
    ) : What

    /** Those of this list that haven't spent this month and have no limits of their own. A tap opens or closes them. */
    data class More(
        /** The list. */
        val list: ShortList,
        /** How many there are. */
        val count: Long,
        /** Their rows follow. */
        val isOpen: Boolean,
    ) : What

    /** Before the rules for generated media. */
    data class AboutMedia(
        /** Whether the computers count together. `null` if that can't be said for all rules at once. */
        val acrossComputers: Boolean?,
        /** How many rules this version of the app can't read. */
        val unreadable: Long,
        /** It can't read any of them. */
        val isUnreadable: Boolean,
    ) : What

    /** There are no rules for generated media, so the person is asked every time. */
    data object NoMediaRule : What

    /** A rule for generated media. */
    data class MediaRule(val mediaRule: io.cortexkit.alfonso.bridge.budgets.MediaRule) : What

    /** What happens at a limit. */
    data class AtLimit(val atLimit: io.cortexkit.alfonso.bridge.budgets.AtLimit) : What

    /** What happens when the computer can't reach the others. */
    data class WhenUnreachable(
        /** What it does. */
        val does: io.cortexkit.alfonso.bridge.budgets.WhenUnreachable,
        /** Generated media goes on with the last known totals, also when other paid work stops. */
        val mediaGoesOn: Boolean,
    ) : What

    /** A limit was reached. */
    data class Reached(
        /** Whose limit. */
        val whose: Who,
        /** The limit of a day or of a month. */
        val span: Span,
        /** The limit. */
        val limit: Long,
        /** When. */
        val at: Long,
        /** What came of it. */
        val outcome: Outcome,
    ) : What
}

/** How a sign-in is called. */
data class SignInName(
    /** The id of its provider, for the picture. */
    val provider: String,
    /** The name of its provider. */
    val name: String,
    /** What the person has called it. */
    val label: String?,
)

/** Somebody or something that has a limit. */
sealed interface Who {
    /** Everybody together. */
    data object Everyone : Who

    /** A Fonso. */
    data class Fonso(
        /** Its id, for its picture. Never shown. */
        val id: FonsoId?,
        /** `null` if nobody knows it. */
        val name: String?,
    ) : Who

    /** A project. */
    data class Project(
        /** `null` if nobody knows it. */
        val name: String?,
    ) : Who

    /** A workspace. */
    data class Workspace(
        /** `null` if nobody knows it. */
        val name: String?,
    ) : Who

    /** A sign-in. */
    data class SignIn(
        /** `null` if nobody knows it. */
        val name: SignInName?,
    ) : Who

    /** Some that this version of the app doesn't know. */
    data object Some : Who
}

/** Both columns of a row. */
data class Amounts(
    /** Today. */
    val today: Amount,
    /** This month. */
    val month: Amount,
    /** What stands beside the name when one of the limits is reached. */
    val mark: AtLimit?,
)

/** One column of a row. */
data class Amount(
    /** What was spent. **`null` means that nobody has reported it. It's a dash, and never $0.** */
    val spent: Long?,
    /** The limit. `null` if there is none. */
    val limit: Long?,
    /**
     * The amount fills the limit now, with what is set aside for running work. That something didn't fit earlier stands
     * among the limits that were reached.
     */
    val reached: Boolean,
    /** The bar. `null` without an amount or a limit. */
    val bar: Bar?,
)

/** How full a limit is. */
data class Bar(
    /** In thousandths, at most 1,000. */
    val filled: Long,
    /** Its colour. */
    val tone: Tone,
)

/** The colour of a bar. */
enum class Tone {
    /** There's enough left. */
    Green,

    /** Four fifths are spent. */
    Amber,

    /** The limit is reached. */
    Red,
}

/** What happens at a limit. */
enum class AtLimit {
    /** Paid work is refused. */
    Refuses,

    /** The person is asked first. */
    AsksFirst,
}

/** What a computer does when it can't reach the others. */
enum class WhenUnreachable {
    /** It goes on with the last totals. */
    KeepsGoing,

    /** It stops paid work. */
    StopsPaidWork,
}

/** A day or a month. */
enum class Span {
    /** The day. */
    Day,

    /** The month. */
    Month,
}

/** Something about the amounts of a row. */
sealed interface Note {
    /** So much of today's amount is held for jobs that are running. */
    data class HeldToday(
        /** How much. */
        val nanoUsd: Long,
    ) : Note

    /** So many paid calls have no price yet. */
    data class NotPriced(
        /** How many. */
        val calls: Long,
    ) : Note

    /** The parts of one amount, when not all of it is charged. */
    data class Parts(
        /** Of which amount. */
        val of: Span,
        /** Charged. */
        val charged: Long,
        /** Held for jobs that are running. */
        val held: Long,
        /** Estimated. */
        val estimated: Long,
    ) : Note

    /** The computer's report counts for this one but not for the other. */
    data class CountsOnlyFor(val span: Span) : Note

    /** The computer's report counts for neither. */
    data object CountsForNothing : Note

    /** The report is old, and what it says is in the total. */
    data object IncludesLastReport : Note
}

/** What a computer has reported to the others. */
sealed interface Reported {
    /** The computer stops paid work without the others, and hasn't heard of them yet. */
    data object NotSynced : Reported

    /** It has, at this moment. */
    data class At(
        /** When. */
        val at: Long,
    ) : Reported

    /** It hasn't for more than five minutes. This was the last time. */
    data class OutOfDate(
        /** The last time. */
        val at: Long,
    ) : Reported

    /** Nothing. */
    data object Nothing : Reported
}

/** What is set differently on another computer. "Here" is the computer whose reply is on the page. */
sealed interface Difference {
    /** At least one limit. */
    data object Limits : Difference

    /** What happens at a limit. */
    data class AtLimit(
        /** Here. */
        val here: io.cortexkit.alfonso.bridge.budgets.AtLimit,
        /** On the other one. */
        val there: io.cortexkit.alfonso.bridge.budgets.AtLimit,
    ) : Difference

    /** What it does without the others. */
    data class WhenUnreachable(
        /** Here. */
        val here: io.cortexkit.alfonso.bridge.budgets.WhenUnreachable,
        /** On the other one. */
        val there: io.cortexkit.alfonso.bridge.budgets.WhenUnreachable,
    ) : Difference

    /** When a day begins. */
    data class TimeZone(
        /** Here. */
        val here: String,
        /** On the other one. */
        val there: String,
    ) : Difference

    /** Something, and this version of the app can't say what. */
    data object Something : Difference
}

/** A rule for generated media. */
data class MediaRule(
    /** For whom it is. */
    val who: Who,
    /** For what it is. */
    val covers: Covers,
    /** What it allows. */
    val allowance: Allowance,
)

/** What a rule for generated media is about. */
sealed interface Covers {
    /** All kinds. */
    data object Everything : Covers

    /** One kind. */
    data class Only(val media: Media) : Covers

    /** A kind that this version of the app doesn't know. */
    data object Other : Covers
}

/** A kind of generated media. */
enum class Media {
    /** Images. */
    Images,

    /** Video. */
    Video,

    /** Speech. */
    Speech,

    /** Transcription. */
    Transcription,

    /** Music. */
    Music,
}

/** What a rule for generated media allows. */
sealed interface Allowance {
    /** The person is asked every time. */
    data object AsksEveryTime : Allowance

    /** So much. */
    data class Limit(
        /** The limit. */
        val limit: Long,
        /** For how long. */
        val per: Per,
        /** What is left of it. `null` if nobody knows it for this very period. */
        val left: Long?,
    ) : Allowance

    /** This version of the app can't read it. */
    data object Unreadable : Allowance
}

/** How long an allowance counts. */
enum class Per {
    /** For a day. */
    Day,

    /** For a month. */
    Month,

    /** Once, until it's used up. */
    Once,
}

/** What came of a limit that was reached. */
sealed interface Outcome {
    /** It was refused. */
    data object Refused : Outcome

    /** The person was asked, and that is over. */
    data object AskedFirst : Outcome

    /** The person is asked, and the card still waits. */
    data class Waits(
        /** The computer that has the card. */
        val computer: ComputerKey,
        /** The card's id. */
        val card: String,
    ) : Outcome
}

/** The check of one Fonso: which rule decides about each kind of media. */
data class CheckPage(
    /** The computer that is asked. It's the one whose reply is on the page. */
    val computer: ComputerName?,
    /** The chosen Fonso. */
    val fonso: ChosenFonso?,
    /** The chosen project. `null` for the check without one. */
    val project: ChosenProject?,
    /** Everyone who can be chosen, by name. */
    val fonsos: List<Pair<FonsoId, String>>,
    /** The projects that can be chosen, by name. */
    val projects: List<Project>,
    /** How far it is. */
    val state: CheckState,
)

/** Which Fonso is checked. */
data class ChosenFonso(
    /** Its id. Never shown. */
    val id: FonsoId,
    /** `null` if nobody knows it. */
    val name: String?,
)

/** In which project the Fonso is checked. */
data class ChosenProject(
    /** Its id. Never shown. */
    val id: String,
    /** `null` if nobody knows it. */
    val name: String?,
)

/** How far the check is. */
sealed interface CheckState {
    /** No computer's spending could be read, so there's none to ask. */
    data object NoComputer : CheckState

    /** The app knows no Fonso yet. */
    data object NoFonsos : CheckState

    /** A Fonso has to be chosen. */
    data object NotChosen : CheckState

    /** The computer is asked. */
    data object Checking : CheckState

    /** The answer can't be read. */
    data object Unreadable : CheckState

    /** There's no answer. */
    data class CannotRead(val why: Why) : CheckState

    /** The answer to the question that stands there now. */
    data class Checked(
        /** When it was read. */
        val at: Long,
        /** All five kinds. */
        val kinds: List<Kind>,
    ) : CheckState
}

/** What counts for one kind of media. */
data class Kind(
    /** The kind. */
    val media: Media,
    /** What decides. */
    val decides: Decides,
    /** Other limits that apply as well. */
    val also: List<MediaRule>,
    /** How many more limits there are that this version of the app can't show. */
    val unreadable: Long,
)

/** What decides about one kind of media. */
sealed interface Decides {
    /** No rule, so the person is asked every time. */
    data object Nothing : Decides

    /** This rule. */
    data class Rule(val mediaRule: MediaRule) : Decides

    /** A rule that asks every time. Whose it is isn't known. */
    data object SomeRuleThatAsks : Decides

    /** This version of the app can't say. */
    data object Unreadable : Decides
}
