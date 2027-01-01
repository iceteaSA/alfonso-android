// Made by rust/phone-mirror from rust/phone-automations/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.automations

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * Something that a program on a computer or a Fonso wrote: what an automation does, or what somebody is to be reminded
 * of.
 *
 * It's shown as it stands and never becomes a part of the app's own sentences unmarked. Characters that turn the
 * direction of the text around are spaces. The text is shared, so a copy costs nothing worth counting.
 */
@JvmInline
value class TheirWords(val text: String)

/** What the person calls a computer. */
data class ComputerName(
    /** The computer. */
    val key: ComputerKey,
    /** Its name. */
    val name: String,
    /** The first characters of its key. Only there when another paired computer has the same name. */
    val mark: String?,
)

/** What an automation is known by. The same id on two computers is two automations: each belongs to its computer. */
data class AutomationKey(
    /** The computer that runs it. */
    val computer: ComputerKey,
    /** Its id there. */
    val id: String,
)

/** Which page is looked at. The sheet of one automation lies over it; see `Automations::open`. */
sealed interface View {
    /** The first page: what needs the person and what runs. With words typed it's what a search has found. */
    data class All(
        /** The whole text of the search. */
        val search: String,
        /** The filter. */
        val filter: Filter,
    ) : View

    /** Everything of one kind, such as all reminders. */
    data class Kind(
        /** The id of the kind. It's the same on all computers. */
        val id: String,
        /** The filter of the first page, so that this one has as many rows as the number there says. */
        val filter: Filter,
    ) : View

    /** What somebody has paused. */
    data class Paused(
        /** The filter of the first page, for the same reason. */
        val filter: Filter,
    ) : View

    /** The templates: what Fonsos can set up. */
    data class Templates(
        /** The whole text of the search. */
        val search: String,
    ) : View

    /** One template, by its name. The lines are its newest copies. */
    data class Template(val text: String) : View

    /** What was uninstalled, for each computer by itself, because no computer says when. */
    data object Removed : View
}

/**
 * What the page is narrowed to. An empty list lets everything through. One that reaches every Fonso is never hidden,
 * and one that belongs to no Fonso always is.
 */
data class Filter(
    /** Only what belongs to one of these Fonsos. */
    val fonsos: List<FonsoId>,
    /** Only what belongs to one of these workspaces, by their ids. */
    val workspaces: List<String>,
)

/** What holds an automation up until the person does something. */
enum class Need {
    /** It waits for the person's approval. */
    Approval,

    /** It runs, and an update of it waits for the approval. */
    UpdateApproval,

    /** It waits for a key, or its update does. */
    Key,

    /** Its last run failed. */
    RunFailed,

    /** Nobody knows how a run ended, and the person decides how it goes on. */
    Decision,

    /** The computer has turned it off. */
    StoppedByComputer,

    /** It's off since its Fonso moved to another computer. */
    StoppedByMove,
}

/**
 * What an automation is called.
 *
 * A moment in it is written by the screen, in the zone of the phone. The parts are put one behind the other as they
 * are: a space between them is in the texts. There's always at least one.
 */
data class Name(
    /** They are put one behind the other as they are. */
    val parts: List<NamePart>,
)

/** A piece of a name. */
sealed interface NamePart {
    /** A text. */
    data class Text(val theirWords: TheirWords) : NamePart

    /** A moment. */
    data class At(
        /** When. */
        val at: Long,
    ) : NamePart
}

/** How an automation stands: the first that fits, in the order in which they are here. */
sealed interface Standing {
    /** It was uninstalled. */
    data object Removed : Standing

    /** The switch of its persona is off. */
    data class TurnedOff(
        /** For whom. */
        val fonso: FonsoId?,
    ) : Standing

    /** It's paused. */
    data class Paused(
        /** Its owner, if the owner did it. */
        val by: FonsoId?,
    ) : Standing

    /** It came here from another computer with its Fonso, and waits until the person approves it on this one. */
    data object WaitsAfterMove : Standing

    /** It has moved here with its Fonso, and is off for another reason. */
    data class AfterMove(
        /** Why, and what helps: a finished sentence of the computer for the person. */
        val says: TheirWords,
    ) : Standing

    /** The first install was declined. */
    data class NotInstalled(val decline: Decline) : Standing

    /** The first install waits for access to a key. */
    data object WaitsForKey : Standing

    /** The first install waits for an approval. */
    data object WaitsForApproval : Standing

    /** The last run failed. */
    data object LastRunFailed : Standing

    /** It runs once at a fixed moment, and hasn't yet. */
    data object Waiting : Standing

    /** It runs as written. */
    data object Running : Standing

    /** Nobody knows how a call of one of its runs has ended, and somebody has to look at it. */
    data object NeedsReconciling : Standing

    /** A state that this version doesn't know. */
    data class Other(
        /** The computer's word for it. `null` if it's no word. */
        val word: String?,
    ) : Standing
}

/** Why an install came to nothing. */
enum class Decline {
    /** Access to a key that it needs has ended or was refused. */
    KeysRefused,

    /** The time to get access to a key was over. */
    KeysTooLate,

    /** Any other reason. */
    Other,
}

/** Whom an automation serves. */
sealed interface Reaches {
    /** Every Fonso on its computer. */
    data object EveryFonso : Reaches

    /** One. */
    data class Fonso(val fonso: FonsoId) : Reaches

    /** All in one workspace. */
    data class Workspace(
        /** Its id. */
        val id: String?,
        /** Its name. `null` if the computer couldn't read it. */
        val name: TheirWords?,
    ) : Reaches

    /** It names nobody. */
    data object Nobody : Reaches

    /** This version can't read it. */
    data object Unknown : Reaches
}

/** The last run that has ended. */
data class LastRun(
    /** When it ended. */
    val at: Long,
    /** How. */
    val outcome: Outcome,
)

/** How a run has ended or stands. */
sealed interface Outcome {
    /** Well. */
    data object Succeeded : Outcome

    /** Not well. */
    data object Failed : Outcome

    /** It was stopped. */
    data object Cancelled : Outcome

    /** Nobody knows how one of its calls has ended. */
    data object NeedsReconciling : Outcome

    /** It waits to run. */
    data object Pending : Outcome

    /** A word that this version doesn't know. */
    data class Other(
        /** The computer's word. `null` if it's no word. */
        val word: String?,
    ) : Outcome
}

/** A newer version that isn't installed. */
sealed interface Update {
    /** It waits for access to a key. */
    data class WaitsForKey(
        /** Its number. */
        val version: Long,
    ) : Update

    /** It waits for an approval. */
    data class WaitsForApproval(
        /** Its number. */
        val version: Long,
    ) : Update

    /** Nobody was asked yet, because it needs a key from the vault first. */
    data class NeedsKey(
        /** Its number. */
        val version: Long,
    ) : Update

    /** The approval couldn't be asked for. */
    data class NotAsked(
        /** Its number. */
        val version: Long,
    ) : Update

    /** It wasn't installed. */
    data class NotInstalled(val decline: Decline) : Update
}

/** Nothing runs for now, although it isn't paused. */
data class Hold(
    /** It waits for its computer to confirm the version. Otherwise it's a reason that this version doesn't know. */
    val waitsForComputer: Boolean,
    /** Since when, if the computer says it. */
    val since: Long?,
)

/** What a person can do with an automation. */
enum class Action {
    /** Pause it. */
    Pause,

    /** Let it go on. */
    Resume,

    /** Take it away. */
    Uninstall,
}

/** What can be done with an automation now. While something is under way it's nothing. */
data class Offer(
    /** [Action.Pause]. */
    val pause: Boolean,
    /** [Action.Resume]. */
    val resume: Boolean,
    /** [Action.Uninstall]. */
    val uninstall: Boolean,
)

/** What became of a tap. It's gone as soon as the computer has said that it's done: then the card says it. */
sealed interface Tapped {
    /** It's on its way, or its computer is being asked what became of it. */
    data class UnderWay(val action: Action) : Tapped

    /** Nobody can tell whether it worked. Another try does no harm. */
    data class NotKnown(val action: Action) : Tapped

    /** The computer wasn't there, and nothing was changed. */
    data class NotReached(val action: Action) : Tapped

    /** The computer has refused it. */
    data class Refused(val action: Action, val refusal: Refusal) : Tapped
}

/** Why a computer has refused something. */
sealed interface Refusal {
    /** It comes with a persona or a package, and would be put back. */
    data object ManagedByCore : Refusal

    /** The switch of its persona is off. */
    data object PersonaOff : Refusal

    /** Its Fonso has retired. */
    data object FonsoRetired : Refusal

    /** It was uninstalled. */
    data object Removed : Refusal

    /** The computer has it no more. */
    data object NotFound : Refusal

    /** The computer lets only its owner do this, and took this phone for somebody else. */
    data object NotPermitted : Refusal

    /** The computer couldn't confirm that the request came from a paired phone. */
    data object NotConfirmed : Refusal

    /** Any other reason. */
    data class Other(
        /** The code, for the record and not for the person. `null` if there's none that can be read. */
        val code: String?,
    ) : Refusal
}

/** One automation, as it stands in a list. */
data class Card(
    /** What it's known by. */
    val key: AutomationKey,
    /** Its computer. Only there with more than one paired computer. */
    val computer: ComputerName?,
    /** What it's called. */
    val name: Name,
    /** The name of an icon of Lucide's. It can be any, also one that the app doesn't have. */
    val icon: String?,
    /** What it does. `null` also if that already is its name. */
    val does: TheirWords?,
    /** What somebody has written into this copy, for example what a reminder is about. */
    val words: List<TheirWords>,
    /** Whom it serves. */
    val reaches: Reaches,
    /**
     * The Fonso that it belongs to, whose face stands in its row: the one that it wakes, and else the one that has it.
     */
    val fonso: FonsoId?,
    /** The Fonso that the list says installed a standalone flow. */
    val installedBy: FonsoId?,
    /** The installer's name from the phone's list of Fonsos. Without a name there is no installer badge. */
    val installerName: String?,
    /** How it stands. */
    val standing: Standing,
    /** The version that runs. `null` if none does. */
    val version: Long?,
    /** `null` if it hasn't run yet. */
    val lastRun: LastRun?,
    /** The line about a newer version. */
    val update: Update?,
    /** The line about why nothing runs for now. */
    val hold: Hold?,
    /** What can be done. */
    val offer: Offer,
    /** What became of the last tap. */
    val tapped: Tapped?,
)

/** Several automations of one kind in one row. */
data class KindCard(
    /** The id of the kind. */
    val id: String,
    /** What it's called. */
    val title: TheirWords,
    /** As in [Card.icon]. */
    val icon: String?,
    /** What stands below its name. The first is cut to one line, and the kind's own page has all of it. */
    val below: Below?,
    /** How many of them are on. `null` in a row about what needs the person: there [KindCard.below] says how many. */
    val count: Long?,
    /** What all of them need from the person, in a row about that. */
    val need: Need?,
)

/** What stands below the name of a kind. */
sealed interface Below {
    /** What it's for, by whoever made it. */
    data class Theirs(val theirWords: TheirWords) : Below

    /** How many of them need the person, or when the next one comes. */
    data class Ours(val sentence: Sentence) : Below
}

/** What stands beside the name of an automation in this list. In another list it can be something else. */
data class Beside(
    /**
     * Why it stands among those that need the person. The screen puts it into words, in the place of [Beside.below].
     */
    val need: Need?,
    /** What stands below its name. */
    val below: TheirWords?,
    /** What stands at the end of its row. */
    val end: AtEnd?,
)

/** What stands at the end of the row of an automation. */
sealed interface AtEnd {
    /** How long ago its last run was, which the screen keeps right. */
    data class Ran(
        /** When it ended. */
        val at: Long,
    ) : AtEnd

    /** When it runs, or that it's paused. */
    data class Says(val sentence: Sentence) : AtEnd
}

/** Something of which copies can be made. */
data class TemplateCard(
    /** Its name on the computers. It's the same thing on each of them. */
    val key: String,
    /** What it's called. */
    val title: TheirWords,
    /** As in [Card.icon]. */
    val icon: String?,
    /** What a copy does. */
    val does: TheirWords?,
    /** Who may make one. */
    val makers: Makers,
    /** How many copies there are, as the computers count them. */
    val made: Long,
    /** The newest version. */
    val version: Long?,
    /** Its computer, if only one has it and more than one is paired. */
    val computer: ComputerName?,
)

/** Who may make a copy of a template. */
sealed interface Makers {
    /** Every Fonso. */
    data object EveryFonso : Makers

    /** Every Fonso with one of these personas. */
    data class Personas(val list: List<PersonaName>) : Makers

    /** None. */
    data object NoFonso : Makers
}

/** A persona. */
data class PersonaName(
    /** Its id. */
    val id: String,
    /** Its title, if its computer has one. */
    val title: TheirWords?,
)

/** One thing that a template asks for. */
data class AsksFor(
    /** What it's called: its title, or its name if it has none. */
    val title: TheirWords,
    /** What kind of thing it is. */
    val kind: ParamKind,
    /** Whether a copy needs it. */
    val required: Boolean,
)

/** The kind of a parameter. */
sealed interface ParamKind {
    /** One of these. */
    data class Choice(val list: List<TheirWords>) : ParamKind

    /** A whole number between these. */
    data class Number(
        /** The least. */
        val min: Long?,
        /** The greatest. */
        val max: Long?,
    ) : ParamKind

    /** A moment. */
    data class Moment(
        /** How far ahead at most, in seconds. */
        val within: Long?,
    ) : ParamKind

    /** A duration between these bounds, including both endpoints. */
    data class Duration(
        /** The least. */
        val min: DurationBound,
        /** The greatest. */
        val max: DurationBound,
    ) : ParamKind

    /** Anything else. */
    data class Other(
        /** The computer's word. `null` if it's no word. */
        val word: String?,
    ) : ParamKind
}

/** One endpoint of a duration range, in the unit supplied by its computer. */
data class DurationBound(
    /** How many of the unit. */
    val count: Long,
    /** The unit used for this endpoint. */
    val unit: DurationUnit,
)

/** The units that a computer can use for a duration bound. */
enum class DurationUnit {
    /** Seconds. */
    Seconds,

    /** Minutes of 60 seconds. */
    Minutes,

    /** Hours of 60 minutes. */
    Hours,

    /** Days of 24 hours. */
    Days,
}

/** What is known about the removed ones of one computer. */
data class RemovedOn(
    /** The computer. */
    val computer: ComputerName,
    /** How many there are, by its last word. */
    val total: Long?,
    /** How many of them are here. */
    val here: Long,
    /** Whether there are more. */
    val more: More,
)

/** Whether there's more of something. */
enum class More {
    /** No. */
    No,

    /** Yes. `Automations::more_removed` asks for it. */
    Yes,

    /** It's being asked for, or it is as soon as the computer is there. */
    OnItsWay,

    /** It couldn't be read. The same call tries it once more. */
    NotRead,
}

/** What a line is known by. */
sealed interface LineKey {
    /** What stands over some of the lines. */
    data class Heading(val heading: io.cortexkit.alfonso.bridge.automations.Heading) : LineKey

    /** Those of a kind that are on, by the id of the kind. */
    data class Kind(val text: String) : LineKey

    /** Those of a kind that need the same from the person. */
    data class KindInNeed(
        /** The id of the kind. */
        val id: String,
        /** What they need. */
        val need: Need,
    ) : LineKey

    /** One automation. */
    data class Automation(val automation: AutomationKey) : LineKey

    /** One automation among what needs the person. It can stand among what runs as well. */
    data class AutomationInNeed(val automation: AutomationKey) : LineKey

    /** A template. */
    data class Template(val text: String) : LineKey

    /** What stands over the removed ones of this computer. */
    data class Computer(val computer: ComputerKey) : LineKey
}

/** Which heading it is. */
enum class Heading {
    /** Over what needs the person. */
    NeedsYou,

    /** Over what is on. */
    Running,

    /** Over what runs once today, or is late. */
    Today,

    /** Over what runs once tomorrow. */
    Tomorrow,

    /** Over what runs once on a later day. */
    Later,

    /** Over what somebody has paused. */
    Paused,
}

/** One line of a page. */
data class Line(
    /** What it's known by. No two lines of a page have the same key. */
    val key: LineKey,
    /** What stands there. */
    val shows: Shows,
)

/** What a line shows. */
sealed interface Shows {
    /** The words of a heading, in capitals. */
    data class Heading(val sentence: Sentence) : Shows

    /** Several of one kind. */
    data class Kind(val kindCard: KindCard) : Shows

    /** One automation. */
    data class Automation(val card: Card, val beside: Beside) : Shows

    /** A template. */
    data class Template(val templateCard: TemplateCard, val marks: Marks) : Shows

    /** What stands over the removed ones of a computer. */
    data class Removed(val removedOn: RemovedOn) : Shows
}

/** Where the words of a search stand, to be set in bold. */
data class Marks(
    /** In [TemplateCard.title]. */
    val name: List<Mark>,
    /** In [TemplateCard.does]. */
    val does: List<Mark>,
)

/** One found word. */
data class Mark(
    /** Where it begins, in the units of UTF-16. */
    val from: Long,
    /** Where it ends. */
    val to: Long,
)

/** Something that the person has to know about what the page shows. */
sealed interface Note {
    /** It hasn't told its list since the app was started. */
    data class NotYetRead(
        /** The computer. */
        val computer: ComputerName,
    ) : Note

    /** It doesn't answer, or its answer can't be read. */
    data class Silent(
        /** The computer. */
        val computer: ComputerName,
        /** When its list was right last. `null` if there is none. */
        val since: Long?,
    ) : Note

    /** It doesn't show its automations to this phone. */
    data class NotAllowed(
        /** The computer. */
        val computer: ComputerName,
        /** Why. */
        val why: Refusal,
    ) : Note

    /** It has nothing that could show them. */
    data class NotOffered(
        /** The computer. */
        val computer: ComputerName,
    ) : Note

    /** Some of its automations can't be read. */
    data class Unreadable(
        /** The computer. */
        val computer: ComputerName,
        /** How many. */
        val count: Long,
    ) : Note

    /** Its templates can't be shown. */
    data class NoTemplates(
        /** The computer. */
        val computer: ComputerName,
    ) : Note

    /** Some of its templates can't be read. */
    data class TemplatesUnreadable(
        /** The computer. */
        val computer: ComputerName,
        /** How many. */
        val count: Long,
    ) : Note
}

/** Why a page has no line. */
sealed interface Empty {
    /** It's being read. */
    data object Reading : Empty

    /** There is nothing. Said only when every computer has told its whole list. */
    data object Nothing : Empty

    /**
     * There isn't a single automation, and none was removed either. Also said only when every computer has told its
     * whole list.
     */
    data class NothingYet(val sentence: Sentence) : Empty

    /** There is something, and it doesn't have the words that were typed. */
    data object NoHits : Empty

    /** There is something, and the filter hides it. */
    data object Hidden : Empty

    /** It can't be said. The notes say why. */
    data object NotKnown : Empty
}

/** What a page has beside its lines. It always comes whole. */
data class Facts(
    /** What stands over the lines. */
    val head: Head,
    /**
     * When the lists were right last, if no watch keeps them so: the oldest moment on the steady clock of the computers
     * that answer. The others have a [Note].
     */
    val checkedAt: Long?,
    /** What isn't known. */
    val notes: List<Note>,
    /**
     * `null` if there is a line. On the first page also when all that there is lies behind its [links][Links] or waits
     * in a review.
     */
    val empty: Empty?,
)

/** What a page has over its lines. */
sealed interface Head {
    /** For [View.All]. */
    data class All(
        /** The rows below everything else. `null` while something is typed. */
        val links: Links?,
    ) : Head

    /**
     * For [View.Kind]. `null` once there's no automation of this kind any more, or as long as nobody has told of one.
     */
    data class Kind(val kindHead: KindHead?) : Head

    /** For [View.Paused]. */
    data class Paused(
        /** The title of the page, as in the row that leads there. */
        val title: Sentence,
    ) : Head

    /** For [View.Templates]. */
    data class Templates(
        /** The title of the page. */
        val title: Sentence,
    ) : Head

    /** For [View.Template]. `null` if no computer has it. */
    data class Template(val templatePage: TemplatePage?) : Head

    /** For [View.Removed]. */
    data class Removed(
        /** The title of the page, as in the row that leads there. */
        val title: Sentence,
    ) : Head
}

/** Where the first page leads, below everything else. */
data class Links(
    /** To [View.Paused]. `null` if nothing is paused. */
    val paused: PausedLink?,
    /** To [View.Removed]. `null` if no computer has said that something was removed there. */
    val removed: Sentence?,
    /** To [View.Templates]. */
    val canSetUp: Sentence,
)

/** The row that leads to what is paused. */
data class PausedLink(
    /** Its words. */
    val label: Sentence,
    /** How many there are. */
    val count: Long,
)

/** What the page of a kind has over its lines. */
data class KindHead(
    /** The name of the kind. */
    val title: TheirWords,
    /** What it's for. */
    val does: TheirWords?,
    /**
     * Whether that is the whole purpose, which can be long. Otherwise it's only a short line, and there's no more
     * behind it.
     */
    val isWhole: Boolean,
)

/** The page of a template, without its newest copies, which are the lines. */
data class TemplatePage(
    /** Its card. */
    val card: TemplateCard,
    /** What it asks for. */
    val asksFor: List<AsksFor>,
    /** The kind whose page has its copies. `null` if there are none. */
    val kind: String?,
)

/** One automation in full. */
data class Sheet(
    /** Its card, with its name, how it stands, what it does and what can be done. */
    val card: Card,
    /** Its computer. */
    val computer: ComputerName,
    /** Where it came from. */
    val cameFrom: CameFrom,
    /** When or on what it runs. */
    val fires: Fires,
    /** It ends by itself after the first match. */
    val endsWithFirstMatch: Boolean,
    /** It ends by itself at this moment. */
    val endsAt: Long?,
    /** Keys that somebody has to add on its computer before it, or its update, can run. */
    val keys: List<KeyNeeded>,
    /** How the last runs went. `null` as long as nobody has told of them. */
    val runs: RunsInShort?,
    /** Who would put it back if it were uninstalled. */
    val keptBy: KeptBy?,
    /** What only its own page has. */
    val details: Details,
    /** The question before it's uninstalled, while it's asked. */
    val asking: Question?,
)

/** How the last runs of an automation went. */
data class RunsInShort(
    /** The words of the heading, in capitals. */
    val heading: Sentence,
    /** What stands below it. */
    val says: LastRuns,
)

/** The runs that the computer has told of, in a few words. */
sealed interface LastRuns {
    /** It hasn't run yet, in these words. */
    data class Never(val sentence: Sentence) : LastRuns

    /** It has run. */
    data class Ran(
        /** How many of them are looked at. */
        val label: Sentence,
        /** How they went: all is fine, or how many failed. */
        val result: Sentence,
        /** Not all is fine. */
        val hasFailed: Boolean,
        /** When the last one of these failed. */
        val lastFailure: Long?,
    ) : LastRuns
}

/** Where an automation came from. */
sealed interface CameFrom {
    /** It comes with a persona. */
    data class Persona(val personaName: PersonaName) : CameFrom

    /** It's a copy of a template. */
    data class Template(
        /** The template's name on the computer. */
        val name: String,
        /** Its title, if that is known. */
        val title: TheirWords?,
        /** Who made the copy. `null` also for a program. */
        val by: Maker?,
    ) : CameFrom

    /** A Fonso has installed it. */
    data class Installed(
        /** The Fonso. */
        val by: FonsoId,
        /** When the person approved the version that runs. Only known with the details. */
        val approvedAt: Long?,
    ) : CameFrom

    /** Nobody has recorded it. */
    data object NotKnown : CameFrom
}

/** Who did something. */
sealed interface Maker {
    /** The person. */
    data object You : Maker

    /** A Fonso. */
    data class Fonso(val fonso: FonsoId) : Maker
}

/** Who keeps an automation in its place. */
sealed interface KeptBy {
    /** A persona. */
    data class Persona(val personaName: PersonaName) : KeptBy

    /** A service of the computer, by its id. */
    data class Module(val text: String) : KeptBy

    /** Something that this version doesn't know. */
    data object Other : KeptBy
}

/** When or on what an automation runs. */
data class Fires(
    /** As far as it's understood. */
    val on: FiresOn,
    /**
     * The computer's own line about it, for when [Fires.on] can't be written: it isn't understood, or the phone doesn't
     * know the zone.
     */
    val line: TheirWords?,
)

/** A day of the week. */
enum class Weekday {
    /** The first one. */
    Monday,

    /** The second one. */
    Tuesday,

    /** The third one. */
    Wednesday,

    /** The fourth one. */
    Thursday,

    /** The fifth one. */
    Friday,

    /** The sixth one. */
    Saturday,

    /** The last one. */
    Sunday,
}

/** When or on what an automation runs, in a form that the screen can write. */
sealed interface FiresOn {
    /** Once, at this moment. */
    data class Once(
        /** The moment. */
        val at: Long,
    ) : FiresOn

    /**
     * Every day or every weekday at this time **in this zone**. It stays in its zone: written in another one it would
     * be wrong as soon as one of them changes its clocks.
     */
    data class Daily(
        /** Only Monday to Friday. */
        val onWeekdays: Boolean,
        /** The hour. */
        val hour: Long,
        /** The minute. */
        val minute: Long,
        /** The name of the zone, as `Europe/Madrid`. */
        val zone: String,
    ) : FiresOn

    /** Every week on this day at this time **in this zone**, where it stays like [a daily one][FiresOn.Daily]. */
    data class Weekly(
        /** The day. */
        val day: Weekday,
        /** The hour. */
        val hour: Long,
        /** The minute. */
        val minute: Long,
        /** The name of the zone, as `Europe/Madrid`. */
        val zone: String,
    ) : FiresOn

    /** Every so many seconds. Also for a schedule such as "every 15 minutes", "every hour" or "every 6 hours". */
    data class Every(
        /** So many. */
        val seconds: Long,
    ) : FiresOn

    /** On an event of a service. */
    data class Event(
        /** The service's id. */
        val module: String,
        /** The event's name. */
        val name: String,
    ) : FiresOn

    /** Only the computer's own line says it. */
    data object AsItSays : FiresOn
}

/** A key that somebody has to add. */
data class KeyNeeded(
    /** Whose key it is, as `openai`. */
    val provider: String,
    /** The name of the connection. */
    val connection: TheirWords,
    /** Until when it can be added. */
    val until: Long?,
)

/** What only the page of one automation has. */
sealed interface Details {
    /** They are being read, or are as soon as the computer is there. */
    data object Reading : Details

    /** They couldn't be read. `Automations::try_again`. */
    data object NotRead : Details

    /** There are none, because it isn't installed yet. */
    data object NotYet : Details

    /** The computer has it no more. */
    data object Gone : Details

    /** Here they are. */
    data class Here(val full: Full) : Details
}

/** The details of an automation. */
data class Full(
    /** What its author says is new in this version. With its lines. */
    val changes: TheirWords?,
    /** What its author says that it does. With its lines. */
    val explanation: TheirWords?,
    /** The last runs, the newest first. */
    val runs: List<Run>,
    /** The versions, the newest first. */
    val installs: List<Install>,
    /** How many runs and installs can't be read. */
    val unreadable: Long,
    /** The manifest, laid out for reading. */
    val manifest: TheirWords?,
)

/** One run. */
data class Run(
    /** Its id. */
    val id: String,
    /** Why it began. */
    val began: Began,
    /** When it was let in. It may have waited since. */
    val at: Long?,
    /** When it ended. */
    val endedAt: Long?,
    /** How it ended or stands. `null` if the computer doesn't say it. */
    val outcome: Outcome?,
    /** Its error, in one line. */
    val error: TheirWords?,
)

/** Why a run began. */
sealed interface Began {
    /** Its time had come. */
    data object Schedule : Began

    /** Somebody has started it. */
    data object ByHand : Began

    /** This event. */
    data class Event(val theirWords: TheirWords) : Began

    /** The computer doesn't say it. */
    data object NotKnown : Began
}

/** One version that was to be installed. */
data class Install(
    /** Its number. */
    val version: Long,
    /** Who asked for it. `null` if it's nobody that means something to the person. */
    val askedBy: Maker?,
    /** When. */
    val askedAt: Long?,
    /** How it was approved. `null` if nobody has recorded it. */
    val approval: Approval?,
    /** How it stands. */
    val state: InstallState,
    /** When that was decided. */
    val decidedAt: Long?,
)

/** How a version was approved. */
sealed interface Approval {
    /** With a card. */
    data object Card : Approval

    /** With the card of this earlier version, because it asks for nothing more. */
    data class EarlierCard(
        /** The version before it. */
        val from: Long?,
    ) : Approval

    /** By a rule. */
    data class Rule(val theirWords: TheirWords?) : Approval

    /** In a way that this version doesn't know. */
    data object Other : Approval
}

/** How a version stands. */
sealed interface InstallState {
    /** It waits. */
    data object Pending : InstallState

    /** It was approved. */
    data object Approved : InstallState

    /** It was declined. */
    data object Declined : InstallState

    /** It came to nothing because of a key, and nobody has declined it. */
    data class NotInstalled(val decline: Decline) : InstallState

    /** Nobody has answered in time. */
    data object Expired : InstallState

    /** The computer has rejected it. */
    data object Rejected : InstallState

    /** A newer one came before it. */
    data object Stale : InstallState

    /** A word that this version doesn't know. */
    data class Other(
        /** The computer's word. `null` if it's no word. */
        val word: String?,
    ) : InstallState
}

/** Which question an answer is for. A question whose words change becomes another one. A screen only gives it back. */
@JvmInline
value class QuestionId internal constructor(val number: Long)

/** The question before something is uninstalled. */
data class Question(
    /** For `Automations::confirm`. */
    val id: QuestionId,
    /** What it's about. */
    val key: AutomationKey,
    /** What that is called. */
    val name: Name,
    /** Where it stops. */
    val computer: ComputerName,
    /** It stops for every Fonso there, and not only for one. */
    val forEveryFonso: Boolean,
)
