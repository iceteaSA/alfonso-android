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
import io.cortexkit.alfonso.bridge.hiring.PlaceRow
import io.cortexkit.alfonso.bridge.hiring.Words

/** Opens one of the pages of hiring. */
sealed interface OpenHiring {
    /**
     * "Hire a Fonso…": where the new one belongs. The Fonso is the one at which the person has begun, for "Hire under
     * Tally…".
     */
    data class Places(val fonso: FonsoId?) : OpenHiring

    /** "Change first…" on the page of a question that proposes a hire. */
    data class ChangeFirst(
        /** The computer whose question it is. It hires, too. */
        val computer: ComputerKey,
        /** The question. */
        val question: QuestionId,
    ) : OpenHiring

    /** The page of a hire without its form, by the hire's key. */
    data class Hire(
        /** The key. */
        val key: String,
    ) : OpenHiring

    /** The form once more as it was, after Android has ended the app. */
    data class Again(
        /** The computer that hires, see [HiringAt.Form]. */
        val computer: ComputerKey,
        /** What the page has given to be kept. */
        val saved: SavedForm,
    ) : OpenHiring
}

/** What the person does on these pages. */
sealed interface OnHiring {
    /** They want the list of places once more. */
    data object Look : OnHiring

    /** They choose a place from the list, and its form opens. */
    data class Choose(
        /** The computer of the row. */
        val computer: ComputerKey,
        /** It's a workspace. */
        val isWorkspace: Boolean,
        /** The id of the project or of the workspace. */
        val place: String,
    ) : OnHiring

    /** They go back from the form to the list of places. What was typed is gone then. */
    data object ToPlaces : OnHiring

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

    /** They want another creature. */
    data object Another : OnHiring

    /** They press "Hire" on the page with this [number][FormPage.number]. */
    data class Hire(
        /** The number. */
        val page: Long,
    ) : OnHiring

    /** They press "Try again", on the form or on the page of a hire. */
    data object TryAgain : OnHiring

    /** They press "Back" to the form. */
    data object Back : OnHiring

    /** The page has shown how the hire has ended. **To be said once it has:** the phone keeps a hire until then. */
    data object Seen : OnHiring
}

/** The page that is open. */
data class HiringPage(
    /** Which one, and all that is on it. */
    val at: HiringAt,
    /** Every hire that the person hasn't seen the end of, for the end of the row "Hire a Fonso…". */
    val hires: List<HireOf>,
    /** The pictures of all Fonsos that the page names, in the size of a row. The places and the form have them, too. */
    val faces: List<FaceOf>,
    /**
     * More about the open hire, also about the one over the form, where its page says only that it couldn't be made and
     * the computer has said why.
     */
    val refused: Trouble?,
)

/** One of the pages. */
sealed interface HiringAt {
    /** Where the new Fonso belongs. */
    data class Places(val placesPage: PlacesPage) : HiringAt

    /** "Change first…", before its form can open. */
    data class Proposal(val proposal: ProposalNow) : HiringAt

    /** The form, with the page of its hire over it. */
    data class Form(
        /** All of the form. */
        val form: FormPage,
        /** The picture of the new creature. */
        val creature: Face,
        /**
         * How far the models of the runner are. Stays [ReadNow.Yes] during a repeat of a list that is still starting,
         * because that list and its reason stay on the page meanwhile.
         */
        val models: ReadNow,
        /** Why the computer has no models to offer. */
        val modelsTrouble: Trouble?,
        /** The computer that hires. */
        val computer: ComputerKey,
        /**
         * **To be given to Android's saved state,** each time the newest. With it [OpenHiring.Again] opens the form as
         * it was.
         */
        val saved: SavedForm,
    ) : HiringAt

    /** A hire without its form. `null` when nobody knows of it any more, or doesn't yet, right after the start. */
    data class Hire(val hire: HireOf?) : HiringAt
}

/** The list of places. */
data class PlacesPage(
    /** The projects first, and then the workspaces. */
    val rows: List<PlaceRow>,
    /** How far each paired computer is. While one is still being read, its places are missing. */
    val computers: List<ComputerOfPlaces>,
)

/** A computer behind the list of places. */
data class ComputerOfPlaces(
    /** Its key. */
    val key: ComputerKey,
    /** What the person calls it. */
    val name: ComputerName,
    /** How far the reading of its places is. */
    val read: ReadNow,
    /** It surely lets nobody hire from a phone, so it has no row. */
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
