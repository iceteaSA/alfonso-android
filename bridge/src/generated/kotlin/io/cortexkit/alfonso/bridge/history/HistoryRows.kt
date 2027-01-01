// Made by rust/phone-mirror from alfonso-rules/crates/phone-history/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.history

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Kind
import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approval.Target
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.permissions.RowKey

/** The whole page. */
data class Page(
    /**
     * Newest first. A row keeps its key as long as it's there, and two rows never change places.
     *
     * Rows of a computer that has answered late come in at their time, also above others. So the screen has to hold on
     * to the first row that is visible, by its key, and not to a distance from the top.
     */
    val rows: List<Row>,
    /** What was chosen above the list. */
    val choices: Choices,
    /** The page shows one Fonso alone, so there's nothing to choose about Fonsos. */
    val isAboutOne: Boolean,
    /** The Fonsos to choose from, by name: those of the phone, and those that the answers have named. */
    val fonsos: List<Named>,
    /** Nothing can be shown yet, because the computers are being read for the first time. */
    val isReading: Boolean,
    /** The computers are being read anew, and what is shown is from before. */
    val isRefreshing: Boolean,
    /** What comes below the last row. */
    val more: More,
    /**
     * Why there's no row. `null` also if there's none and nobody can say that there is nothing: then see [Page.notes].
     */
    val empty: Empty?,
    /** The computers whose answers are missing or may be, in the order of pairing. */
    val notes: List<Note>,
    /** The computers whose history can be deleted now. */
    val canDelete: List<ComputerName>,
    /** What became of deleting. */
    val deletions: List<Deletion>,
)

/** What was chosen above the list. The computers are asked for it, so nothing else is in the list. */
data class Choices(
    /** "Answered by". */
    val by: Whose,
    /** One Fonso, or `null` for all. */
    val fonso: FonsoId?,
)

/** Whose answers are shown. */
enum class Whose {
    /**
     * The person's own. The page starts with these: nearly all answers are given by Fonsos to their workers, and among
     * them nobody would find the few of the person.
     */
    You,

    /** Those that a Fonso has given. */
    YourFonsos,

    /** All. */
    Everybody,
}

/** What comes below the last row. */
enum class More {
    /** Nothing. */
    None,

    /** There's more, see `History::more`. */
    Can,

    /** It's being read. */
    Loading,
}

/**
 * Why a list without rows is empty. It's only said when every computer that keeps a history has answered to its end.
 */
enum class Empty {
    /** "Nothing here yet. When you answer a request, it appears here." */
    NothingYet,

    /** "No answers here.", with "Show all". */
    NoneOfThese,
}

/** A computer of which something is missing or may be. */
data class Note(
    /** The computer. */
    val computer: ComputerName,
    /** Why. */
    val why: Missing,
    /**
     * The oldest of its answers that is in the list. Everything older than this is missing, and what is newer than the
     * others' last reading may be. `null` if nothing of it is in the list.
     */
    val downTo: Long?,
)

/** Why answers of a computer are missing. */
sealed interface Missing {
    /** "studio can't be reached right now, so its answers are missing here." */
    data object Unreached : Missing

    /** "studio needs an update to keep a history." */
    data object NeedsUpdate : Missing

    /** It doesn't show its history to this phone. */
    data class Refused(
        /** Its code, for the record and not for the person. `null` if there's none that can be read. */
        val code: String?,
    ) : Missing

    /** Its answer can't be read by this version of the app. */
    data object Unreadable : Missing

    /** It hasn't answered yet, or hasn't read down to where the list is. */
    data object Reading : Missing

    /** So many of its entries can't be read. The others are there. */
    data class Entries(val number: Long) : Missing
}

/** One answer as a row. */
data class Row(
    /** What it's known by. */
    val key: RowKey,
    /** When it was given, in Unix milliseconds by the clock of its computer. */
    val at: Long,
    /** Who asked. */
    val who: Who,
    /**
     * The Fonsos that it's for and that didn't ask themselves, as when the Credential Vault asks: "Credential Vault ·
     * for Cedar and Marble".
     */
    val forWhom: List<Named>,
    /** What kind of entry it is, for a symbol. */
    val what: What,
    /** What was asked for, in one line. `null` if the computer has written nothing. */
    val asked: CardText?,
    /** The answer. */
    val given: Given,
    /** Who gave it, and where. */
    val by: By,
    /**
     * The computer that it happened on. It's only there if another row of this Fonso from another computer reads the
     * same.
     */
    val computer: ComputerName?,
    /** What is read instead of the filed text, without changing how this row is matched. */
    val wording: EntryWording?,
)

/** A Fonso. Its picture is found by its id. */
data class Named(
    /** Its id. */
    val id: FonsoId,
    /** Its name. `null` if nobody knows it. It's never an id. */
    val name: String?,
)

/** Who asked. */
sealed interface Who {
    /** A Fonso. */
    data class Fonso(val named: Named) : Who

    /** A worker of a Fonso. */
    data class Worker(
        /** The Fonso that it works for. */
        val of: Named,
        /** What it was working on. */
        val title: CardText?,
    ) : Who

    /** Somebody else, as the computer calls them: a quick session, a project, another computer. */
    data class Other(val text: CardText) : Who

    /** A part of CortexKit has asked by itself, such as `astrocyte`. This is its id and not its name. */
    data class Part(val text: String) : Who

    /** The computer doesn't say it. */
    data object NotNamed : Who
}

/** What kind of entry it is. */
sealed interface What {
    /**
     * A request was answered. A kind that this version doesn't know is
     * [Kind.Other][io.cortexkit.alfonso.bridge.approval.Kind.Other].
     */
    data class Request(val kind: Kind) : What

    /**
     * The person has allowed something on a page: with a switch, while installing, or by confirming a permission.
     * Nobody has asked for it, so [Row.who] is [Who.NotNamed], and [Row.forWhom] has the Fonsos that got it.
     */
    data object PermissionGiven : What

    /** The person has taken back a "Don't allow" of all computers. As above, nobody has asked for it. */
    data object DenialLifted : What

    /** The person has ended something that was allowed. */
    data object PermissionRemoved : What

    /** The history was deleted up to here. */
    data object HistoryDeleted : What
}

/** An answer. */
data class Given(
    /** What it means. */
    val effect: Effect,
    /**
     * The computer's finished word for it, such as "Allowed once", the same in all apps. `null` if there's none. It's
     * never made from anything else: what stood on the button can say something different.
     */
    val answer: CardText?,
)

/** What an answer means. */
enum class Effect {
    /** It was allowed, or a part of it. */
    Allowed,

    /** It wasn't allowed. */
    NotAllowed,

    /** A refusal was taken back. That alone allows nothing: it's asked for again from then on. */
    AllowedAgain,

    /** A permission was ended. */
    Revoked,

    /** A "Don't allow" was taken away, or something was ended and the computer is too old to say what it was. */
    Removed,

    /** The history was deleted. */
    Deleted,

    /** This version can't tell. It must not be shown as allowed. */
    NotKnown,
}

/** Who gave an answer. */
sealed interface By {
    /** The person. */
    data class You(val device: Device) : By

    /** A Fonso, for its worker. */
    data class Fonso(val named: Named) : By

    /** The computer uses a word that this version doesn't know. It's never shown as the person. */
    data object NotKnown : By
}

/** Where the person gave an answer. */
sealed interface Device {
    /** On this phone. */
    data object ThisPhone : Device

    /** On another device. */
    data class Other(
        /** Its name. */
        val name: String,
        /** What it is. If it's a computer, the answer was given in Alfonso there: "Alfonso on Laptop". */
        val kind: DeviceKind,
    ) : Device

    /** In Alfonso on the computer itself: "Alfonso on studio". */
    data class AlfonsoOn(val text: String) : Device

    /** "A device that's no longer paired". */
    data class NoLongerPaired(
        /** Its last name, if the computer still has it. */
        val name: String?,
        /** What it was. */
        val kind: DeviceKind,
    ) : Device

    /** The computer doesn't name it. That says nothing about whether it's paired. */
    data object NotKnown : Device
}

/** What a device is. */
enum class DeviceKind {
    /** A computer. */
    Computer,

    /** A phone. */
    Phone,

    /** The computer doesn't say it, or in a word that this version doesn't know. */
    NotKnown,
}

/** One answer in full. */
data class Answer(
    /** That of its row. */
    val key: RowKey,
    /** When it was given, in Unix milliseconds by the clock of its computer. */
    val at: Long,
    /** The computer that it happened on. */
    val computer: ComputerName,
    /** Who asked. */
    val who: Who,
    /**
     * The Fonsos that it's for and that didn't ask themselves, as when the Credential Vault asks: "Credential Vault ·
     * for Cedar and Marble".
     */
    val forWhom: List<Named>,
    /** What kind of entry it is. */
    val what: What,
    /** What was asked for, in one line. */
    val summary: CardText?,
    /** The title of the request. */
    val title: CardText?,
    /** The question in full. */
    val prompt: List<Paragraph>,
    /** What it was about. Its id, which only a plugin has, is its name in the catalog, for its picture. */
    val target: Target?,
    /** The facts. */
    val facts: List<Detail>,
    /** What exactly was allowed, or what was asked for if it wasn't. */
    val details: List<Detail>,
    /** "Not allowed": what was asked for as well, if only a part was allowed. */
    val refused: List<Detail>,
    /** What was chosen on the request. */
    val picked: List<CardText>,
    /** "Your answer", or that of the Fonso. */
    val given: Given,
    /** Who gave it, and where. */
    val by: By,
    /** "Verify it's you: Confirmed". Otherwise it wasn't asked, or not confirmed, and nothing is said. */
    val isVerified: Boolean,
    /** "Shortened when it was saved." */
    val isShortened: Boolean,
    /** Something in the entry can't be read by this version, so this isn't all of it. */
    val isIncomplete: Boolean,
    /**
     * The buttons "Cedar's permissions" lead to these Fonsos: the one that asked, and then those of [Answer.forWhom].
     * They are only there for an answer that was given to last. Whether it still counts is said by that page alone.
     */
    val permissionsOf: List<Named>,
    /** The entry's words in the current language; its original text is still available. */
    val wording: EntryWording?,
)

/** A text with its name. */
data class Detail(
    /** Its name. */
    val label: CardText?,
    /** The text, whole. */
    val text: List<Paragraph>,
    /** The computer says that it's a command, so it's drawn in letters of one width, with every space. */
    val isCommand: Boolean,
)

/** Which question a yes is for. A screen only gives back the one that it got. */
@JvmInline
value class QuestionId internal constructor(val number: Long)

/** "Delete the history on studio?" */
data class Question(
    /** For `History::confirm`. */
    val id: QuestionId,
    /** The computer. */
    val computer: ComputerName,
)

/** What became of deleting the history of one computer. */
data class Deletion(
    /** The computer. */
    val computer: ComputerName,
    /** How far it is. */
    val state: Deleting,
    /**
     * The delete isn't under way any more, so the person can put its line away. `true` also for [Deleting.NotKnown],
     * although the computer is asked once more what became of it when it has a new session or the page is read anew.
     */
    val isOver: Boolean,
)

/** How far deleting is. */
sealed interface Deleting {
    /** The phone asks the person who they are. Nothing was sent. */
    data object Verifying : Deleting

    /** It's on its way. */
    data object Sending : Deleting

    /** The answer was lost, and the computer is asked for its list. */
    data object Checking : Deleting

    /** The computer has deleted it. */
    data object Done : Deleting

    /** The check of the person didn't complete, or the computer doesn't accept it. Nothing was deleted. */
    data object NotVerified : Deleting

    /** The check can't be done on this phone. Nothing was deleted. */
    data class NoCheck(val why: io.cortexkit.alfonso.bridge.approval.NoCheck) : Deleting

    /** The computer couldn't be reached. Nothing was deleted. */
    data object NotReached : Deleting

    /** The answer was lost, and the list shows that nothing was deleted until then. */
    data object StillThere : Deleting

    /** Nobody knows whether it was deleted. */
    data object NotKnown : Deleting

    /** The computer has refused it. Nothing was deleted. */
    data class Refused(
        /** Its code, for the record and not for the person. `null` if there's none that can be read. */
        val code: String?,
    ) : Deleting
}
