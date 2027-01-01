package io.cortexkit.alfonso.flows

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.KeyNeeded
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.bridge.features.ReviewAction
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.things.TroubleActions

/** Where the pages of the flows lead. */
sealed interface ToFlows {
    data object Back : ToFlows

    /** A kind, what is paused or was removed, or what can be set up: a page on top of this one. */
    data class Deeper(val view: View) : ToFlows

    /** The place for a key that a flow on this computer waits for. It lies over the sheet of the flow. */
    data class AddKey(val computer: ComputerKey, val key: KeyNeeded) : ToFlows

    /** The request this computer filed because resuming the automation requires fresh approval. */
    data class Approval(val computer: ComputerKey, val id: ApprovalId) : ToFlows
}

/** Nothing is hidden. */
internal val noFilter = Filter(emptyList(), emptyList())

/** The list with nothing narrowed. The whole area begins here. */
val allFlows = View.All("", noFilter)

/**
 * What each of the open pages has shown last. The core has only one page of the flows and makes it for the one on top. So the page below shows
 * what it had while the one on top is moved aside, and keeps its place in the list.
 *
 * One for as long as any of the pages is open.
 */
@Stable
class LastFlows {
    private val pages = HashMap<Any, AutomationsPage>()

    /** The list has to show the review of this computer, because something on a page above it has led there. */
    internal var leadsTo by mutableStateOf<ComputerKey?>(null)

    /** The page for what is looked at: the new one if it's about that, and otherwise the last one that was. */
    internal fun of(wanted: View, new: AutomationsPage?): AutomationsPage? {
        if (new != null && sortOf(new.view) == sortOf(wanted)) pages[sortOf(wanted)] = new
        return pages[sortOf(wanted)]
    }

    /** Another search is the same page, and what was found for the last letter stays until the next one is answered. */
    private fun sortOf(view: View): Any = when (view) {
        is View.All -> "all"
        is View.Templates -> "templates"
        is View.Kind, is View.Paused, is View.Template, View.Removed -> view
    }
}

/**
 * One of the pages of the flows, by what it's about.
 *
 * @param page what the core says, whatever it's about just now. Null until it has said something.
 * @param isOnTop whether it's the page that the person sees. Only that one tells the core what it's about.
 * @param core another number when the core began anew. It then knows only what the area was opened with, and hears once more what is looked at.
 * @param computers what the person calls a computer. Null for one that isn't paired any more.
 */
@Composable
fun FlowsArea(
    about: View, page: AutomationsPage?, last: LastFlows, isOnTop: Boolean, core: Long, computers: (ComputerKey) -> ComputerName?, does: (OnAutomations) -> Unit,
    actions: TroubleActions? = null, goes: (ToFlows) -> Unit,
) {
    var wanted by rememberSaveable(stateSaver = ViewSaver) { mutableStateOf(about) }
    LaunchedEffect(wanted, isOnTop, core) { if (isOnTop) does(OnAutomations.Look(wanted)) }
    val shown = last.of(wanted, page)
    val names = rememberNames(shown, computers)
    // Kept here, so that the list is where it was after a page of a review has lain over it.
    val list = rememberPage()
    var open by rememberSaveable(stateSaver = OpenReviewSaver) { mutableStateOf(null) }
    val detail = if (wanted is View.All) open?.on(shown) else null
    var hasOpened by remember(open) { mutableStateOf(false) }
    // The core has closed it, because the review is another one or over. It must not come back by itself later.
    LaunchedEffect(open, detail == null) { if (detail != null) hasOpened = true else if (hasOpened) open = null }
    val leadsTo = last.leadsTo
    LaunchedEffect(leadsTo, isOnTop) {
        if (leadsTo == null || !isOnTop) return@LaunchedEffect
        if (wanted !is View.All) return@LaunchedEffect
        open = null
        val place = shown?.placeOfReview(leadsTo) ?: 0
        if (place == 0) list.beginsAnew() else list.holds(ABOVE_REVIEWS + place, 0)
        last.leadsTo = null
    }
    when (val view = wanted) {
        is View.All -> {
            val review = shown?.reviews?.find { it.computer == open?.computer }
            if (detail == null || review == null) FlowsScreen(view, shown, names, list, actions, { wanted = it }, { open = it }, does, goes)
            else ReviewDetailScreen(checkNotNull(open), detail, names, does, { review.presses(it, does) }) { open = null }
        }
        is View.Kind -> {
            KindScreen(shown, names, does, goes)
            // The last one is gone, or waits in a review now, whose card stands on the first page. As long as a computer hasn't said it, nobody knows.
            val isGone = shown != null && shown.facts.head is Head.Kind && shown.facts.empty == Empty.Nothing && shown.sheet == null
            LaunchedEffect(isGone, isOnTop) { if (isGone && isOnTop) goes(ToFlows.Back) }
        }
        is View.Paused -> PausedScreen(shown, names, does, goes)
        is View.Templates -> TemplatesScreen(view, shown, names, { wanted = it }, does, goes)
        is View.Template -> TemplateScreen(shown, names, does, goes)
        View.Removed -> RemovedScreen(shown, names, does, goes)
    }
    val sheet = shown?.sheet ?: return
    // While the page above it opens, this one can still have a sheet of before.
    if (isOnTop) FlowSheet(sheet, shown, names, actions, does, goes) { held ->
        does(OnAutomations.CloseSheet)
        val computer = held.key.computer
        if (!held.isOnCard) shown.reviews.find { it.computer == computer }?.presses(ReviewAction.Refresh, does)
        last.leadsTo = computer
        if (wanted !is View.All) goes(ToFlows.Deeper(allFlows))
    }
}

/** The search. */
private const val ABOVE_REVIEWS = 1

/** Only what is typed and what the filter lets through changes on a page. Everything else is what it was opened with. */
internal val ViewSaver = listSaver<View, Any?>(
    save = { view ->
        when (view) {
            is View.All -> listOf("all", view.search, view.filter.fonsos.size) + view.filter.fonsos.map { it.text } + view.filter.workspaces
            is View.Templates -> listOf("templates", view.search)
            is View.Kind, is View.Paused, is View.Template, View.Removed -> emptyList()
        }
    },
    restore = {
        when (it.firstOrNull()) {
            "all" -> {
                val ids = it.drop(3).map { id -> id as String }
                val fonsos = it[2] as Int
                View.All(it[1] as String, Filter(ids.take(fonsos).map(::FonsoId), ids.drop(fonsos)))
            }
            "templates" -> View.Templates(it[1] as String)
            else -> null
        }
    },
)
