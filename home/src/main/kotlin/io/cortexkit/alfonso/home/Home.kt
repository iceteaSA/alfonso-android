package io.cortexkit.alfonso.home

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.FilterFacts
import io.cortexkit.alfonso.bridge.FilterPage
import io.cortexkit.alfonso.bridge.FilterRow
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.FonsoPage
import io.cortexkit.alfonso.bridge.HomeFacts
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.LaneRow
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.artifacts.Opens
import io.cortexkit.alfonso.bridge.artifacts.Page as ArtifactsPage
import io.cortexkit.alfonso.bridge.features.OnArtifacts
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.RoomInFrame
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.things.Offers
import io.cortexkit.alfonso.words.R

/** All Fonsos, as [HomePage] has them. */
@Immutable
data class Home(val rows: List<HomeRow>, val facts: HomeFacts)

/** What is known of the one in the middle, as [FonsoPage] has it. It can come a moment after the dock. */
@Immutable
data class Board(val of: FonsoId, val needs: List<NeedsRow>, val lanes: List<LaneRow>, val facts: BoardFacts, val row: HomeRow? = null)

fun HomePage.shown() = Home(rows, facts)

/** Null when the page isn't that of a Fonso, which the core never says. */
fun FonsoPage.shown(): Board? = (view as? View.Fonso)?.let { Board(it.fonso, needs, lanes, facts.board, facts.row) }

/** The tab beside the board, for whom the core has made it: it comes a moment after the dock, as the board does. */
@Immutable
data class Artifacts(val of: FonsoId, val page: ArtifactsPage)

/** What there is to choose the Fonsos of the dock by. */
@Immutable
data class Choices(val rows: List<FilterRow>, val facts: FilterFacts)

fun FilterPage.shown() = Choices(rows, facts)

/** What the person does on the home page. */
sealed interface OnHome {
    /**
     * This one has come into the middle, and its board is on the screen. Also once when the page opens. At most one in a frame, and all of them: the
     * core has each of their boards ready and chooses the one that stays.
     */
    data class Passes(val fonso: FonsoId) : OnHome

    /** The person wants this one, and doesn't only pass by. */
    data class Chooses(val fonso: FonsoId) : OnHome

    /** A finger is put on the dock, or leaves it. */
    data class Touches(val isOn: Boolean) : OnHome
    data class WithArtifacts(val what: OnArtifacts) : OnHome

    /** All Fonsos are to be in the dock again. */
    data object ClearsFilter : OnHome

    /** Some of the chat has come into sight beside the board, or all of it has gone again. */
    data class NearsChat(val isNear: Boolean) : OnHome
}

/** Where the home page leads. */
sealed interface ToHome {
    data class Menu(val way: Way) : ToHome
    data object Filter : ToHome
    data class Question(val question: QuestionId) : ToHome
    data class Approval(val approval: ApprovalKey) : ToHome

    /** A link in the words of this Fonso. */
    data class Linked(val fonso: FonsoId, val target: Target) : ToHome

    /** Something in the list of the artifacts. */
    data class Artifact(val opens: Opens) : ToHome

    /** Something that waits at a page of its own. */
    data class Waiting(val waits: WaitsKey) : ToHome

    /** One of the pages beside the board, or back to it. */
    data class Beside(val pane: Pane) : ToHome
}

/**
 * The entries of the menu, in the iPhone's order.
 *
 * @property part what a computer has to offer for it. Null for what is always there.
 */
enum class Way(internal val words: Int, internal val sign: Sign, internal val part: AppPart? = null) {
    Fonsos(R.string.menu_fonsos, Sign.People),
    Rooms(R.string.menu_rooms, Sign.Room, AppPart.Rooms),
    Flows(R.string.flows_title, Sign.Flow, AppPart.Flows),
    Catalog(R.string.menu_catalog, Sign.Box, AppPart.Catalog),
    Computers(R.string.menu_computers, Sign.Computer),
    SignIns(R.string.sign_ins_title, Sign.Key, AppPart.SignIns),
    Quotas(R.string.quotas_title, Sign.Dial, AppPart.Quotas),
    Budgets(R.string.budgets_title, Sign.Purse, AppPart.Budgets),
    Permissions(R.string.menu_permissions, Sign.Shield, AppPart.Permissions),
    Settings(R.string.menu_settings, Sign.Gear),
    Hiring(R.string.setup_hire_fonso, Sign.PersonPlus, AppPart.Hiring),
}

/**
 * What exists beside the home page in this app.
 *
 * @property ways the entries that lead somewhere. The menu has no others: nothing grey, and nothing that is still to come.
 */
@Immutable
data class Around(val ways: Set<Way>, val hasVaultHold: Boolean = false)

/** The entries of the menu for what the paired computers offer. */
fun Around.shown(offers: Offers): List<Way> = Way.entries.filter {
    it in ways && (it.part == null || offers.has(it.part) || it == Way.SignIns && hasVaultHold)
}

/**
 * What the details get of the home page. Bar, color and dock stand around them already, as around the board, and the same dock turns both.
 *
 * @property room for `ListOfFonso`, in which the details have to stand: it keeps away from the bar and the dock, and fades below them.
 * @property head the creature, how it stands, and where. To be the first piece of that list, so that it's scrolled away with the rest.
 */
@Immutable
class InFrame(val fonso: FonsoId, val room: RoomInFrame, private val showHead: @Composable (HomeRow?) -> Unit) {
    @Composable
    fun Head(row: HomeRow? = null) = showHead(row)
}

/**
 * The two pages at the sides of the board. They are made only when they are needed, because a chat costs more than all of the rest, and none of them
 * while the dock turns.
 *
 * @property isSpare the phone has little memory, so nothing is made before the finger begins to drag.
 * @property details stand in the frame of the home page.
 * @property chat has the whole screen and a bar of its own, with the button for the home page's menu at its start.
 */
@Immutable
class Beside(val isSpare: Boolean, val details: @Composable (InFrame) -> Unit, val chat: @Composable (FonsoId, menu: @Composable () -> Unit) -> Unit)
