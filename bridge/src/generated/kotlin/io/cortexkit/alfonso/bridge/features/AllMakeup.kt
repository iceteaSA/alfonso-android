// Made by rust/phone-mirror from rust/phone-all/src/makeup.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.makeup.Bar
import io.cortexkit.alfonso.bridge.makeup.Frame
import io.cortexkit.alfonso.bridge.makeup.PersonaChange
import io.cortexkit.alfonso.bridge.makeup.RefusedAt
import io.cortexkit.alfonso.bridge.makeup.SignSheet
import io.cortexkit.alfonso.bridge.makeup.Summary
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.makeup.Tap
import io.cortexkit.alfonso.bridge.makeup.ToolPage
import io.cortexkit.alfonso.bridge.permissions.QuestionId

/**
 * Opens what a Fonso is made of.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class OpenMakeup(
    /** Whose. */
    val fonso: FonsoId,
    /**
     * The tab in front. `null` while only Setup is there with its row that leads to the page: then nothing but the
     * numbers of that row is read, and [OnMakeup.Opens] opens the page.
     */
    val tab: Tab?,
    /**
     * What [MakeupPage.draft] had last, from Android's saved state. A draft for another Fonso or another computer is
     * none.
     */
    val draft: Bytes?,
) {
    override fun toString() = "OpenMakeup(..)"
}

/** What the person does on the page. */
sealed interface OnMakeup {
    /** They tap the row of Setup, and the page opens with this tab. */
    data class Opens(val tab: Tab) : OnMakeup

    /** They go back from the page to Setup. */
    data object Leaves : OnMakeup

    /** Another tab comes to the front. */
    data class Shows(val tab: Tab) : OnMakeup

    /** The page of a single tool opens, by its tag, or closes with `null`. */
    data class OpensTool(val tag: String?) : OnMakeup

    /** They change something. Nothing of it leaves before "Save". */
    data class Changes(val tap: Tap) : OnMakeup

    /** They open or close what an ability may reach. */
    data class OpensAbility(
        /** The ability. */
        val id: String,
        /** Whether it's open now. */
        val isOpen: Boolean,
    ) : OnMakeup

    /** They search in a list of an ability. */
    data class Searches(
        /** The ability. */
        val ability: String,
        /** The list. */
        val section: String,
        /** The whole text. An empty one shows everything. */
        val text: String,
    ) : OnMakeup

    /** "Save". */
    data object Save : OnMakeup

    /**
     * "Allow" on the sheet with this id, and Android asks who they are. Nothing happens as long as
     * [MakeupPage.cannotSign] has a reason.
     */
    data class Signs(val question: QuestionId) : OnMakeup

    /**
     * They close the sheet with this id. Everything that they have changed stays marked, and nothing of it has gone
     * out.
     */
    data class ClosesSheet(val question: QuestionId) : OnMakeup

    /** "Discard", after the question. */
    data object Discard : OnMakeup
}

/**
 * The page, or only the row of Setup.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class MakeupPage(
    /** Whose it is. */
    val fonso: Whom,
    /** What the computer says about this Fonso's persona. */
    val persona: PersonaInfo?,
    /** The persona change that is waiting for the next refresh, when the computer has reported it. */
    val personaChange: PersonaChange?,
    /**
     * The computer that has said everything here. `null` while nobody knows where the Fonso is, and when that computer
     * isn't paired any more.
     */
    val computer: MadeOn?,
    /** The numbers for the row of Setup. `null` until they are read. */
    val summary: Summary?,
    /** What stands around the rows. `null` while the page isn't open, or while nobody knows where the Fonso is. */
    val frame: Frame?,
    /** The rows of the tab in front. */
    val rows: io.cortexkit.alfonso.bridge.makeup.Page?,
    /** The page of a single tool that lies over them. */
    val tool: OpenTool?,
    /** What stands at the bottom. */
    val bar: Bar?,
    /**
     * The sheet that lies over all of it when plugins can count on all computers. The same one as for "Confirm…" on the
     * page of the permissions.
     */
    val sheet: SignSheet?,
    /**
     * Why this phone can't sign at the moment what stands on the sheet, with the same sentences as on a signed card.
     * Then the sheet has no button. `null` when it can, and without a sheet.
     */
    val cannotSign: NotHere?,
    /**
     * The card of each flow that runs, with the id of its row in its key. **The name of a flow can have a moment in it,
     * and only the name on the card has that:** the screen writes it in the phone's own zone. The key opens the flow's
     * own page.
     */
    val running: List<Card>,
    /** The Fonsos to whom these flows belong, each once. */
    val owners: List<Whom>,
    /** More about refused changes, where the page says only that they weren't saved and the service has said why. */
    val refused: List<MakeupRefused>,
    /** What the screen gives to Android's saved state, each time anew. `null` deletes what is there. */
    val draft: Bytes?,
) {
    override fun toString() = "MakeupPage(..)"
}

/** A Fonso with its face. */
data class Whom(
    /** Its id. */
    val id: FonsoId,
    /** Its name, if some computer has said it. */
    val name: String?,
    /** Its face: in the size of a head for the one whose page it is, and of a row for the owner of a flow. */
    val face: Face,
)

/** Why a change was refused. */
data class MakeupRefused(
    /** Where the refusal stands. */
    val at: RefusedAt,
    /** Why. */
    val trouble: Trouble,
)

/** The computer that a page is from. */
data class MadeOn(
    /** Its name. */
    val name: ComputerName,
    /** Whether it answers. */
    val reach: Reach,
)

/** The open page of a single tool. */
data class OpenTool(
    /** The tag that it was opened with. */
    val tag: String,
    /** The page. `null` when the computer doesn't list the tool, or not any more. */
    val page: ToolPage?,
)
