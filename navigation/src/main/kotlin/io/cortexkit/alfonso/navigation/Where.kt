package io.cortexkit.alfonso.navigation

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.OpenTranscript
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.bridge.features.OpenRecovery
import io.cortexkit.alfonso.bridge.features.OpenThread
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.setup.Place

/**
 * Which page is open. It counts only while the core lets pages be shown at all, see `AppFacts.stage`: signing in and the like take
 * the whole screen, and this waits behind them.
 *
 * Which Fonso is chosen isn't here. The core knows it, see `HomeFacts.chosen`.
 *
 * @property above the pages on top of the home page. The last one is seen. No two of them have the same [Destination.name].
 * @property sheet what lies over all of them.
 * @property underBell how many of [above] lay below the bell when the next one was opened from it. Whoever leaves that one comes to the bell
 *   again, because often more than one thing waits there. Null when no page was opened from the bell.
 * @property notices why the bell begins at its notices. It stays as long as the bell [is there][hasBell], so that whoever comes back to the bell finds
 *   what they had open. Null when the bell was opened by its own button.
 * @property isAll the desk's list of all Fonsos is open instead of the chosen Fonso. The phone still shows [pane].
 */
data class Where(
    val pane: Pane = Pane.Board, val above: List<Destination> = emptyList(), val sheet: Sheet? = null, val underBell: Int? = null, val notices: AtNotices? = null,
    /** A sheet about installing or setting up a program, which can lie over any page or over the creature's panel. */
    val program: ProgramPlace? = null,
    val isAll: Boolean = false,
) {
    /** The bell is open, or "back" leads to it again from a page that was opened from it. */
    val hasBell: Boolean get() = sheet == Sheet.Bell || underBell != null

    /** Something lies over the pages and hears Back in their place. The creature's panel is a part of the chat, so it only hears Back when the pages do. */
    val isCovered: Boolean get() = sheet != null && sheet != Sheet.Creature || program != null

    /** Where "back" leads, also for the preview while a finger drags. Null when it leads out of the app. */
    fun back(isDesk: Boolean = false): Where? = when {
        program != null -> copy(program = null)
        sheet != null -> copy(sheet = null)
        underBell == above.lastIndex && above.isNotEmpty() -> copy(above = above.dropLast(1), sheet = Sheet.Bell, underBell = null)
        above.isNotEmpty() -> copy(above = above.dropLast(1))
        isDesk && !isAll && pane == Pane.Details -> copy(pane = Pane.Chat)
        isDesk -> if (isAll) null else copy(isAll = true)
        pane != Pane.Board -> copy(pane = Pane.Board)
        else -> null
    }
}

/**
 * A tapped alert has opened the bell at its notices.
 *
 * @property notice the one that the alert was about. Null for an alert that sums up several, which leads to the list.
 * @property visit another number for each alert. A second one about the same notice opens it again, also when the bell is still open and the person has
 *   gone on from there.
 */
data class AtNotices(val notice: NoticeKey?, val visit: Int)

/** The three pages that lie beside each other on the home page, from left to right. */
enum class Pane { Details, Board, Chat }

/** What opens over the page and leaves some of it visible. */
enum class Sheet {
    Bell, Menu, Filter,

    /** The panel that the creature beside the message field opens, over its chat. */
    Creature,
}

/** A page on top of the home page. */
sealed interface Destination {
    /** What it's called among the open pages. The tabs of one page have the same one, so that nothing moves when one of them turns into another. */
    val name: String get() = toString()

    /** @property computer the one that sent the alert, if the page is opened from one. The core asks it first. */
    data class Question(val id: QuestionId, val computer: ComputerKey?) : Destination
    data class Approval(val computer: ComputerKey, val id: ApprovalId) : Destination

    /** A new device of the account, or one that is being removed. It belongs to no computer. */
    data class Device(val card: CardId, val setupHandle: Long? = null, val overSetup: Boolean = setupHandle != null) : Destination

    /** After a tapped alert of the account, which names nothing: it stands there until the account has said what waits, and says so when nothing does. */
    data object Arrived : Destination

    /** The same checking page when the person tapped an alert before pairing, where there's no bell. */
    data object SetupArrival : Destination

    /** @property fonso whose page it is. Null for the answers to all of them. */
    data class History(val fonso: FonsoId?) : Destination {
        // The one of all of them is a tab beside what is allowed now.
        override val name get() = if (fonso == null) Permissions.LIST else toString()
    }

    /** The catalog. A package of it lies over the list. */
    data object Catalog : Destination
    data class CatalogPackage(val id: PackageId) : Destination
    data object Computers : Destination
    data class Computer(val key: ComputerKey) : Destination

    /** Which version of each part of CortexKit runs there. */
    data class Parts(val computer: ComputerKey) : Destination

    /** The updates for all computers, and what they bring. */
    data object Updates : Destination

    /** Its projects and workspaces, and in which of them Fonsos may work. */
    data class Folders(val computer: ComputerKey) : Destination

    /** What this phone may use there. */
    data class Reach(val computer: ComputerKey) : Destination
    data object AddComputer : Destination

    /** The connections of plugins: the list of all, one of them, its tools, or everything that was done with it. */
    data class Connections(val at: ConnectionsAt) : Destination

    /** @property project its id on this computer. */
    data class Project(val computer: ComputerKey, val project: String) : Destination
    /** The form for a new Fonso. */
    data class Hiring(val opens: OpenHiring = OpenHiring.New(null)) : Destination {
        override val name get() = "hiring"
    }
    data object Budgets : Destination
    data object Quotas : Destination

    /** The list of the rooms. */
    data object Rooms : Destination

    /** The same with the sheet over it that makes a new one. */
    data object NewRoom : Destination {
        override val name get() = Rooms.name
    }

    /** @property post the one for which somebody comes, from an alert. Once the page has gone there, it turns into the same without it. */
    data class Room(val id: RoomId, val post: Long? = null) : Destination {
        override val name get() = "room ${id.text}"
    }

    /** What two Fonsos have written to each other. */
    data class Thread(val open: OpenThread) : Destination

    /** The same without the page that says how a computer shows its code: the person has just been told. */
    data object ScanCode : Destination

    /**
     * A file, a picture, or anything else that somebody has made or named.
     *
     * @property notes how the notes on it are opened. Null when it takes none, such as a picture or a text without a file.
     * @property isLastCopy the document itself has gone, and this is the copy that was kept with the last notes on it.
     */
    data class Document(val file: OpenDocument, val notes: OpenNotes? = null, val isLastCopy: Boolean = false) : Destination {
        // Neither says in its text what it holds, and the notes stay on the screen while another version of the document comes below them.
        override val name get() = if (notes == null) "document ${file.hashCode()}" else "notes ${notes.hashCode()}"
    }

    /**
     * The notes on a document, from an alert that the Fonso has answered. Which document it is, the core finds out.
     *
     * @property computer the one that sent the alert.
     */
    data class Notes(val review: ReviewId, val computer: ComputerKey?) : Destination {
        val open get() = OpenNotes.Review(review, computer)

        // It turns into the page of the document as soon as that one is known.
        override val name get() = "notes ${open.hashCode()}"
    }
    data class Settings(val page: SettingsPage) : Destination

    /**
     * The search in the chat with [fonso].
     *
     * @property chat the number of the chat's page. It counts only for the opening of the chat that is there now.
     */
    data class SearchInChat(val fonso: FonsoId, val chat: Long) : Destination

    /** The chat with [fonso] at a message that the search below it has found. */
    data class FoundInChat(val fonso: FonsoId, val message: String) : Destination {
        // Nothing of the search gets into a record.
        override fun toString() = "FoundInChat(${hashCode()})"
    }

    /**
     * The transcript of a piece of a Fonso's work, only to read. It lies over whatever page opened it, so "back" returns there.
     * Its title is somebody's own words, so it never goes into the note that a next process reads.
     */
    data class WorkTranscript(val open: OpenTranscript) : Destination {
        override val name get() = "work transcript ${open.hashCode()}"
        override fun toString() = "WorkTranscript(${hashCode()})"
    }

    /**
     * The sign-ins and keys of all computers, and the secrets beside them.
     *
     * @property isSecrets the secrets are in front.
     * @property hasLooked somebody has looked at the secrets since the page was opened, so the core keeps them open behind the sign-ins, too.
     * @property seeks the page was opened for this one, which the core finds by its id. Null for the list.
     */
    data class SignIns(
        val isSecrets: Boolean = false, val hasLooked: Boolean = isSecrets, val seeks: SignInsAt.Credential? = null, val provider: SignInsAt.Provider? = null,
    ) : Destination {
        override val name get() = if (seeks == null) "SignIns" else "SignIns ${seeks.hashCode()}"
    }

    /** Making the recovery file that a computer asks for, or "Vault recovery" for opening one. */
    data class Recovery(val opens: OpenRecovery) : Destination

    /** The page behind the chat with [fonso]: its team, its setup, and what fills its context. */
    data class Behind(val fonso: FonsoId, val place: Place) : Destination {
        override val name get() = "behind the chat with ${fonso.text}"
    }

    /**
     * What [fonso] is made of, and where that is changed.
     *
     * @property tab the one with which it opens. From then on the core knows which one is in front.
     * @property visit another one opens the page anew. The core's page stays with the computer on which it was opened, also when the Fonso has moved.
     */
    data class MadeOf(val fonso: FonsoId, val tab: Tab, val visit: Int = 0) : Destination {
        override val name get() = "what ${fonso.text} is made of"
    }

    /** The addresses whose mail [fonso] hears of. Which of its pages is open, and what was typed there, only the core knows, and nothing keeps it. */
    data class Mail(val fonso: FonsoId) : Destination {
        override val name get() = "mail of ${fonso.text}"
    }

    /** What a Fonso with this [persona] would be made of, on top of the form with which somebody is hired on [computer]. */
    data class Persona(val computer: ComputerKey, val persona: PersonaPreview) : Destination {
        // Its text says nothing about what somebody is about to hire.
        override fun toString() = "Persona(${hashCode()})"
    }

    /**
     * The flows, which the core calls automations: all of them, those of one kind, what is paused or was removed, the templates, or one of them.
     *
     * @property key the place for this key lies over it. The core knows that place as a page of the secrets.
     */
    data class Flows(val view: View, val key: FlowKey? = null) : Destination {
        // The flows stay where they are when the place for a key opens over them and closes again.
        override val name get() = "Flows($view)"
    }

    /**
     * How a consult or a campaign ran.
     *
     * @property run its id on that computer.
     * @property fonso who has started it, if the page that leads there knows it.
     */
    data class Run(val computer: ComputerKey, val run: String, val fonso: FonsoId?) : Destination
    /**
     * One step of the work in the chat with [fonso]. It's drawn as a sheet over that chat.
     *
     * @property chat the number of the chat's page. It counts only for the opening of the chat that is there now.
     * @property call the name that the row of the call has.
     */
    data class Step(val fonso: FonsoId, val chat: Long, val call: String) : Destination {
        override val name get() = "step"
    }

    /**
     * What may be done without asking.
     *
     * @property holder what this one may do. Null for the list of all that may do something.
     * @property row the permission at which the page begins, if somebody comes for that one.
     */
    data class Permissions(val holder: HolderKey? = null, val row: RowKey? = null) : Destination {
        override val name get() = if (holder == null) LIST else toString()

        // The two hide what they are, so that nothing private gets into a record, and the pages of two holders still need two names.
        override fun toString() = "Permissions(${hashCode()})"

        internal companion object {
            const val LIST = "permissions"
        }
    }

    /**
     * The question before one permission or refusal is taken back that the page below has named. It's drawn as a sheet over that page.
     *
     * @property module the one that keeps it on this computer.
     * @property id its id there.
     */
    data class Removal(val computer: ComputerKey, val module: String, val id: String) : Destination {
        override val name get() = "removal"
        override fun toString() = "Removal(..)"
    }
}

/**
 * A key that a flow waits for.
 *
 * @property provider the service, and [connection] the flow's connection to it, both as [computer] calls them.
 */
data class FlowKey(val computer: ComputerKey, val provider: String, val connection: String)

/** Which program's sheet lies over the page, on which computer. Ids only, so it can be kept for a next process. */
data class ProgramPlace(val computer: ComputerKey, val program: Program)

/** The settings, and the pages behind their rows. */
enum class SettingsPage { All, Personalization, LookAndFeel, Notifications, Storage, Diagnostics, Licenses, DeleteAccount }

/** Where something outside of the app wants to lead: a tap on an alert, or a link. */
sealed interface Target {
    data class Page(val page: Destination) : Target

    /**
     * Something that a Fonso has written.
     *
     * @property message its id in the chat. Null for the end of the chat.
     * @property sent when it was sent, in milliseconds since 1970, as an alert says it. The core then waits for a message that hasn't come yet.
     */
    data class Message(val fonso: FonsoId, val message: String?, val sent: Long? = null) : Target

    data object Bell : Target

    /** The bell at its notices. @property notice the one to open there. Null for the list. */
    data class Notices(val notice: NoticeKey?) : Target
}
