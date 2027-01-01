package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AlsoEnds
import io.cortexkit.alfonso.bridge.AskingWords
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.PermissionWarning
import io.cortexkit.alfonso.bridge.PermissionsFacts
import io.cortexkit.alfonso.bridge.PermissionsForm
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.permissions.AskingSheet
import io.cortexkit.alfonso.permissions.HolderScreen
import io.cortexkit.alfonso.permissions.NoReasons
import io.cortexkit.alfonso.permissions.PermissionsScreen
import io.cortexkit.alfonso.permissions.Reasons
import io.cortexkit.alfonso.permissions.ToPermissions
import io.cortexkit.alfonso.permissions.fonso
import io.cortexkit.alfonso.ui.Seen

/**
 * The same for the list and for each holder: they are one page of the core in different forms, and [PermissionsPages] asks for the form. Opening it
 * once more would read the permissions of every computer anew.
 */
internal val itsPermissions = Needs.OfCore(Kind.Open(OpenPage.Permissions(PermissionsForm.Holders)))

/** The same page of the core with nothing but the question about this one permission. */
internal fun removalOf(page: Destination.Removal) = Needs.OfCore(Kind.Open(OpenPage.Permissions(PermissionsForm.Removal(page.computer, page.module, page.id))))

/**
 * The core makes one page of the permissions, in the form that is on top: the list, a search, or one holder. Two of them can lie on each other
 * here, and while one moves away both are seen. So this keeps what stood on each.
 */
internal class PermissionsPages(private val core: Sends) {
    /** One page of the core. An input goes back with its [number]. */
    data class Made(val number: Long, val facts: PermissionsFacts)

    private var isOpen = false
    private val last = HashMap<Destination.Permissions, Made>()

    /** The number of the newest page that stood here. */
    private var newest: Long? = null

    /** The same from an earlier visit. That page is still there until the core has made a new one, and nobody may see it. */
    private var old: Long? = null

    /** The question that lies on top, see [question]. */
    private var removal: Destination.Removal? = null

    /** What [newest] was when that came to the top. */
    private var beforeRemoval: Long? = null

    /** To be told before [on] and [question]. What stood on the pages is kept while the last one of them moves away, and goes with the next visit. */
    fun follows(above: List<Destination>) {
        // The history of all answers is the other tab of the list, and the core's page stays open behind it.
        val isOpen = above.any { it is Destination.Permissions || it is Destination.History && it.fonso == null }
        if (isOpen && !this.isOpen) {
            last.clear()
            old = newest
        }
        this.isOpen = isOpen
        val removal = above.lastOrNull() as? Destination.Removal
        if (removal != null && removal != this.removal) beforeRemoval = newest
        this.removal = removal
    }

    /** The core's page for the question on top. Null until it's there: what the core still has can be the page of another question. */
    fun question(page: Made?): Made? = page?.takeIf { removal != null && it.number != beforeRemoval && it.facts.shown == PermissionsShown.Question }?.also { newest = it.number }

    /** What stands on this page: the newest that was made for it. */
    fun on(place: Destination.Permissions, page: Made?): Made? {
        if (isOpen && page != null && page.number != old && page.isOf(place)) {
            last[place] = page
            newest = page.number
        }
        return last[place]
    }

    /** Asks the core for the form of this page, which is on top, unless it has it already. */
    fun looks(place: Destination.Permissions, page: Made?) {
        if (page != null && page.number != old && !page.isOf(place)) core.send(Kind.OnPage(page.number, PageInput.Permissions(OnPermissions.Look(formOf(place)))))
    }

    private fun Made.isOf(place: Destination.Permissions) = when (val shown = facts.shown) {
        // After a page of another area the core begins anew with the whole list, while the person had left a search.
        is PermissionsShown.Holders -> place.holder == null && (searchOn(place) == null || last[place]?.number == this.number)
        is PermissionsShown.Search -> place.holder == null
        is PermissionsShown.Holder -> shown.page.holder.key == place.holder
        PermissionsShown.Question -> false
    }

    /** Whoever comes back to the list finds the search that they had left. */
    private fun formOf(place: Destination.Permissions): PermissionsForm =
        place.holder?.let(PermissionsForm::Holder) ?: searchOn(place)?.let(PermissionsForm::Search) ?: PermissionsForm.Holders

    private fun searchOn(place: Destination.Permissions) = (last[place]?.facts?.shown as? PermissionsShown.Search)?.found?.text
}

@Composable
internal fun rememberPermissions(core: Core, above: List<Destination>): PermissionsPages {
    val pages = remember(core) { PermissionsPages { core.command(it) } }
    pages.follows(above)
    return pages
}

/** @param isTop nothing lies over it, so a question of the core is about this one. */
@Composable
internal fun AtPermissions(core: Core, navigator: Navigator, pages: PermissionsPages, place: Destination.Permissions, isTop: Boolean, home: HomePage?, says: AndroidSays) {
    val made by core.pages.permissions.collectAsStateWithLifecycle()
    val newest = remember(made) { made?.let { PermissionsPages.Made(it.number, it.facts) } }
    LaunchedEffect(place, isTop, newest?.number) { if (isTop) pages.looks(place, newest) }
    val faces = remember(home?.rows) { home?.rows.orEmpty().associate { it.fonso to it.face } }
    val page = pages.on(place, newest)
    Seen(page) { seen ->
        val does = remember(core, seen) { { what: OnPermissions -> seen()?.let { core.command(Kind.OnPage(it.number, PageInput.Permissions(what))) }; Unit } }
        val goes = remember(navigator) {
            { to: ToPermissions ->
                when (to) {
                    ToPermissions.Back -> navigator.back()
                    ToPermissions.History -> navigator.turnsInto(Destination.History(null))
                    is ToPermissions.Holder -> navigator.open(Destination.Permissions(to.key, to.row))
                }
                Unit
            }
        }
        val holder = place.holder
        val reasons = rememberReasons(page, navigator)
        val headings = page?.facts?.headings.orEmpty()
        if (holder == null) PermissionsScreen(page?.facts?.shown, page?.facts?.words, faces, does, goes, reasons, headings)
        else HolderScreen((page?.facts?.shown as? PermissionsShown.Holder)?.page, page?.facts?.words, holder.fonso?.let(faces::get), place.row, does, goes, reasons, headings)
        val asking = page?.facts?.asking
        if (isTop && page === newest && asking != null) AskingSheet(
            asking, page.facts.words.asking, page.facts.cannotSign, says.means, reasons, page.facts.alsoEnds, page.facts.warnings, does,
        )
    }
}

/** What computers have said about this page. It's the same piece for a page that says the same again, so that nothing is drawn anew for it. */
@Composable
private fun rememberReasons(page: PermissionsPages.Made?, navigator: Navigator): Reasons {
    val actions = rememberCauseActions(navigator)
    val troubles = page?.facts?.troubles.orEmpty()
    return remember(troubles, actions) { if (troubles.isEmpty()) NoReasons else Reasons(troubles, actions) }
}

/**
 * The question about one permission, over the page that has led to it. It comes up at once and reads, and it closes by itself when the core has
 * nothing to ask any more: then the answer is on its way, and the page below says what became of it.
 */
@Composable
internal fun AtRemoval(core: Core, navigator: Navigator, pages: PermissionsPages, says: AndroidSays) {
    val made by core.pages.permissions.collectAsStateWithLifecycle()
    val page = pages.question(remember(made) { made?.let { PermissionsPages.Made(it.number, it.facts) } })
    val isOver = page != null && page.facts.asking == null
    fun closes() {
        // The core forgets a question that isn't answered as soon as it hears that another page is on top.
        if (navigator.where.value.run { sheet == null && above.lastOrNull() is Destination.Removal }) navigator.back()
    }
    if (isOver) LaunchedEffect(Unit) { closes() }
    // While it moves away it shows what it has asked last.
    val last = remember { arrayOf(Asked(Asking.Reading, null, NoReasons, null, emptyList())) }
    val reasons = rememberReasons(page, navigator)
    page?.facts?.run { asking?.let { last[0] = Asked(it, words.asking, reasons, alsoEnds, warnings) } }
    AskingSheet(last[0].asking, last[0].words, page?.facts?.cannotSign, says.means, last[0].reasons, last[0].alsoEnds, last[0].warnings) { what ->
        if (what == OnPermissions.Dismiss) closes() else page?.let { core.command(Kind.OnPage(it.number, PageInput.Permissions(what))) }
    }
}

/** What a sheet asks, with everything that is said beside it. */
private class Asked(val asking: Asking, val words: AskingWords?, val reasons: Reasons, val alsoEnds: AlsoEnds?, val warnings: List<PermissionWarning>)
