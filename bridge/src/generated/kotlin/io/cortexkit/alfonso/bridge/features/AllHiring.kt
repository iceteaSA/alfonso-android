// Made by rust/phone-mirror from rust/phone-all/src/hiring.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.SavedForm
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.hiring.CannotHire
import io.cortexkit.alfonso.bridge.hiring.Ended
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.bridge.hiring.HirePage
import io.cortexkit.alfonso.bridge.hiring.InWorkspace
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Opens one of the pages of hiring. */
sealed interface OpenHiring {
    /**
     * The form for a new Fonso. The Fonso here is the one at which the person has begun: its project is chosen, or the
     * workspace that it leads, and there the new one reports to it. Without it nothing is chosen.
     */
    data class New(val fonso: FonsoId?) : OpenHiring

    /** "Change first…" on the page of a question that proposes a hire. */
    data class ChangeFirst(
        /** The computer whose question it is. It hires, too. */
        val computer: ComputerKey,
        /** The question. */
        val question: QuestionId,
    ) : OpenHiring

    /** The form once more as it was, after Android has ended the app. */
    data class Again(
        /** What the page has given to be kept. */
        val saved: SavedForm,
    ) : OpenHiring
}

/** What the person does on these pages. */
sealed interface OnHiring {
    /** They open one of the lists of the form, or close it. */
    data class Look(val picker: Picker?) : OnHiring

    /** They type above the open list. */
    data class Search(
        /** The whole text. */
        val text: String,
    ) : OnHiring

    /** They pick this project. It has to be one that the list has had. */
    data class Project(
        /** Its id. */
        val id: String,
    ) : OnHiring

    /** They pick a workspace, and with that no project yet. The one of the chosen project changes nothing. */
    data class Workspace(
        /** Its id. `null` is for the projects that belong to no workspace. */
        val id: String?,
    ) : OnHiring

    /** They pick a workspace's own head in place of a project. */
    data class WorkspaceHead(
        /** The id of the workspace. */
        val id: String,
    ) : OnHiring

    /** Choose a project or workspace to make with the final press. */
    data class Make(val value: PlaceToMake) : OnHiring

    /** They pick another one of the computers that can hire there. */
    data class Computer(
        /** The computer. */
        val key: ComputerKey,
    ) : OnHiring

    /** The text in a field has changed. */
    data class Typed(
        /** The field. */
        val field: Field,
        /** The number that it had on the screen. */
        val number: Long,
        /** The whole text. */
        val text: Words,
    ) : OnHiring

    /** They choose a persona, by its id. */
    data class Persona(
        /** Its id. */
        val id: String,
    ) : OnHiring

    /** They choose the persona of the proposal again. */
    data object ProposedPersona : OnHiring

    /** They choose whom a workspace head reports to. `null` is the person. */
    data class ReportsTo(val fonso: FonsoId?) : OnHiring

    /** They choose a runner. */
    data class Runner(
        /** Its id. */
        val id: String,
    ) : OnHiring

    /** They choose a model. */
    data class Model(
        /** Who offers it. */
        val provider: String,
        /** The word for it. */
        val model: String,
    ) : OnHiring

    /** They want another creature of the same kind. */
    data object Another : OnHiring

    /** They open the page on which the look of the new Fonso is picked, or close it. */
    data class Looks(
        /** Whether it's open from now on. */
        val open: Boolean,
    ) : OnHiring

    /** They pick a kind of creature on that page. It counts at once, and the page stays open. */
    data class Kind(
        /** It as [LookRow.kind] has it. */
        val kind: String,
    ) : OnHiring

    /** They press "Hire" on the page with this [number][FormPage.number]. */
    data class Hire(
        /** The number. */
        val page: Long,
    ) : OnHiring

    /** They press "Try again" on the page of the form's own hire. */
    data object TryAgain : OnHiring

    /** They press "Back" to the form. */
    data object Back : OnHiring

    /** The page has shown how the hire has ended. **To be said once it has:** the phone keeps a hire until then. */
    data object Seen : OnHiring

    /** "Try again" for one of [HiringPage.hires], which came from another form. */
    data class TryAgainOf(
        /** Its key. */
        val key: String,
    ) : OnHiring

    /** The same as [OnHiring.Seen] for one of these. */
    data class SeenOf(
        /** Its key. */
        val key: String,
    ) : OnHiring
}

/** A list of the form in which the person picks. */
enum class Picker {
    /** The projects of all workspaces. */
    Project,

    /** The workspaces. */
    Workspace,
}

/** The page that is open. */
data class HiringPage(
    /** Which one, and all that is on it. */
    val at: HiringAt,
    /** Every hire that the person hasn't seen the end of. Each has a row on the form, which opens its page. */
    val hires: List<HireOf>,
    /** The pictures of all Fonsos that the page names, in the size of a row. The places and the form have them, too. */
    val faces: List<FaceOf>,
    /**
     * More about the hire over the form, where its page says only that it couldn't be made and the computer has said
     * why.
     */
    val refused: Trouble?,
)

/** One of the pages. */
sealed interface HiringAt {
    /** "Change first…", before its form can open. */
    data class Proposal(val proposal: ProposalNow) : HiringAt

    /** The form, with the page of its hire over it. */
    data class Form(
        /** All of the form. */
        val form: FormPage,
        /** Identifies the purpose field while its form lives, even when the computer changes. */
        val purposeForm: String,
        /** The rows for its place. */
        val place: PlaceRows,
        /** The list that is open over the form. */
        val picker: PickerPage?,
        /** The picture of the new creature. */
        val creature: Face,
        /** The page on which its look is picked, while that is open over the form. */
        val looks: LooksPage?,
        /**
         * How far the models of the runner are. Stays [ReadNow.Yes] during a repeat of a list that is still starting,
         * because that list and its reason stay on the page meanwhile.
         */
        val models: ReadNow,
        /** Why the computer has no models to offer. */
        val modelsTrouble: Trouble?,
        /** The computer that hires. `null` without a place. */
        val computer: ComputerKey?,
        /**
         * **To be given to Android's saved state,** each time the newest. With it [OpenHiring.Again] opens the form as
         * it was.
         */
        val saved: SavedForm,
    ) : HiringAt
}

/** The page on which the person picks how the new Fonso looks. */
data class LooksPage(
    /** The chosen creature, large. Until that picture is drawn, a small one of the same creature stands in for it. */
    val creature: Face,
    /** Every kind that the drawing library offers for new Fonsos, in its order. */
    val kinds: List<LookRow>,
)

/** The new Fonso in one of the kinds. */
data class LookRow(
    /**
     * The kind, as the computers call it: `creature.small-robots`. A newer library can have one that the app has no
     * word for.
     */
    val kind: String,
    /**
     * What this creature is known by. With another genome it's another one, so a picture of the one before is never
     * taken for it.
     */
    val of: String,
    /** Its picture. All kinds are drawn from one genome. */
    val creature: Face,
    /** It's the one that is hired. */
    val isChosen: Boolean,
)

/**
 * What the rows "Project", "Workspace" and "Computer" of the form need beside
 * [FormPage.place][io.cortexkit.alfonso.bridge.hiring.FormPage.place].
 */
data class PlaceRows(
    /** The person can pick. In a form that changes a proposal the place is a fact. */
    val canChange: Boolean,
    /**
     * The workspace, as [FormPage.workspace][io.cortexkit.alfonso.bridge.hiring.FormPage.workspace] has it, or as the
     * computers have said it since.
     */
    val workspace: InWorkspace?,
    /** There's a row for the computer: the phone has more than one, and the place is known. */
    val showsComputer: Boolean,
    /** The computers that can hire there. With one alone there's nothing to pick. */
    val computers: List<ComputerToPick>,
    /** The label for a named project that has not been made yet, such as “Garden (new)”. */
    val newProject: Sentence?,
    /** The label for a workspace that has not been made yet, such as “Harbour (new)”. */
    val newWorkspace: Sentence?,
    /** Words for the current registry step, when the form has one. */
    val register: RegisterWords?,
    /** What Hire will make when the form says “No project”, so the verification prompt isn't a surprise. */
    val projectNote: Sentence?,
)

/** A computer that can hire into the chosen place. */
data class ComputerToPick(
    /** Its key. */
    val key: ComputerKey,
    /** What the person calls it. */
    val name: ComputerName,
    /** It's the one that is chosen. */
    val isChosen: Boolean,
)

/** A list in which the person picks the project or the workspace. */
data class PickerPage(
    /** Which one. */
    val picker: Picker,
    /** What is typed above it. **The rows are those for this text,** and the field can be some letters ahead. */
    val typed: String,
    /** The words in the empty field. */
    val hint: Sentence,
    /** In place of the rows: that they're still read, or can't be. */
    val line: Sentence?,
    /** The rows. Without any and without a [PickerPage.line], nothing fits what is typed, or there's nothing. */
    val sections: List<PickerSection>,
    /** How far each paired computer is. While one is still being read, its projects are missing. */
    val computers: List<ComputerOfPlaces>,
)

/** Rows that belong together. */
data class PickerSection(
    /** Their heading. */
    val title: Sentence?,
    /** The rows. */
    val rows: List<PickerRow>,
)

/** A row in one of the lists. */
data class PickerRow(
    /** What it is. */
    val title: Sentence,
    /** Small, below the title. */
    val detail: Sentence?,
    /**
     * Whether the detail is seen. In a list of hundreds of projects it would say nearly the same in each row, so there
     * only a screen reader says it. A search shows it, and so do two projects of one name, because nothing else tells
     * them apart.
     */
    val showsDetail: Boolean,
    /** It's what the form has now. */
    val isChosen: Boolean,
    /** What a tap on it picks. */
    val picks: Picks,
    /** The Fonso that leads the project, for its picture at the end of the row. */
    val head: FonsoId?,
)

/** What a tap on a row picks. */
sealed interface Picks {
    /** [OnHiring.Project]. */
    data class Project(
        /** Its id. */
        val id: String,
    ) : Picks

    /** [OnHiring.Workspace]. */
    data class Workspace(
        /** Its id. `null` is for the projects that belong to no workspace. */
        val id: String?,
    ) : Picks

    /** [OnHiring.WorkspaceHead]. */
    data class WorkspaceHead(
        /** The id of the workspace. */
        val id: String,
    ) : Picks

    /** Place the caret in the field for a project or workspace name. */
    data object Name : Picks

    /** Choose a project or workspace to make with the final press. */
    data class Make(val value: PlaceToMake) : Picks
}

/** A choice in the project or workspace picker that does not write anything yet. */
sealed interface PlaceToMake {
    /** Make a project called like the Fonso. */
    data object LikeTheFonso : PlaceToMake

    /** Make a project with this exact name. */
    data class Project(val name: String) : PlaceToMake

    /** Make a workspace with this exact name, together with the project. */
    data class Workspace(val name: String) : PlaceToMake
}

/** A computer behind these lists. */
data class ComputerOfPlaces(
    /** Its key. */
    val key: ComputerKey,
    /** What the person calls it. */
    val name: ComputerName,
    /** How far the reading of its places is. */
    val read: ReadNow,
    /** It surely lets nobody hire from a phone, so nothing of it stands there. */
    val cannotHire: Boolean,
)

/** How far something is that has to be read. */
enum class ReadNow {
    /** It's here. */
    Yes,

    /** It's on its way, or the services of the computer are still starting. */
    NotYet,

    /** It couldn't be read. That is tried again. */
    NotRead,

    /** The computer doesn't offer it. */
    NotOffered,

    /** The computer doesn't answer. */
    Away,
}

/** Why there's no form for a proposal, or not yet. */
sealed interface ProposalNow {
    /** It has to be read first. It's never `Yes`. */
    data class Reading(val now: ReadNow) : ProposalNow

    /** Somebody has answered it already. */
    data class Over(val ended: Ended) : ProposalNow

    /** Its page has no "Change first…" either. */
    data class Cannot(val why: CannotHire) : ProposalNow

    /** This version can't read it as a proposal to hire. */
    data object NotAHire : ProposalNow
}

/** A hire and its page. */
data class HireOf(
    /** Its key. */
    val key: String,
    /** The computer that hires. */
    val on: ComputerName,
    /** The page. */
    val page: HirePage,
)
