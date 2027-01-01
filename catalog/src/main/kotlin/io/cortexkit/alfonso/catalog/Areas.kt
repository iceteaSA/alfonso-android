package io.cortexkit.alfonso.catalog

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.catalog.View
import io.cortexkit.alfonso.bridge.connections.ConnectionKey
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.features.OnConnections
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.words.Means

// The core has one page for the whole catalog and one for all connections, and the app has a page for each thing that lies over another one. So
// the one on top tells the core what is looked at, and each keeps what it has shown last for as long as it moves away.

/** The catalog with nothing searched for. The whole area begins here. */
val wholeCatalog = View(Filter.All, "", null)

/** What a page knows of the app around it. */
class Around(
    /** Whether it's the page that the person sees. */
    val isOnTop: Boolean,
    /** Another number when the core began anew. It then knows only what the area was opened with. */
    val core: Long,
    val means: Means?,
    val fonsos: List<KnownFonso>,
    /** Whether the page on which something is turned on for one Fonso can be opened. */
    val leadsToMadeOf: Boolean,
)

/**
 * The list, or one package of it.
 *
 * @param about the package. Null for the list.
 * @param page what the core says, whatever it's about just now. Null until it has said something.
 */
@Composable
fun CatalogArea(about: PackageId?, page: CatalogPage?, around: Around, does: (OnCatalog) -> Unit, goes: (ToCatalog) -> Unit) {
    val open = page?.`package`?.id
    if (around.isOnTop && page != null) LaunchedEffect(open == about, around.core) {
        if (open != about) does(if (about == null) OnCatalog.ClosePackage else OnCatalog.OpenPackage(about))
    }
    val pictures = rememberPictures(page?.pictures.orEmpty())
    if (about == null) TheList(page, pictures, around, does, goes)
    else {
        var last by remember { mutableStateOf<CatalogPage?>(null) }
        if (open == about) last = page
        PackageScreen(last, pictures, if (around.leadsToMadeOf) around.fonsos else emptyList(), does, goes)
    }
    // It lies over the page that has led there, and over no other.
    if (around.isOnTop && page != null && open == about) InstallSheet(page, pictures, around.fonsos, around.means, does, goes)
}

@Composable
private fun TheList(page: CatalogPage?, pictures: Pictures, around: Around, does: (OnCatalog) -> Unit, goes: (ToCatalog) -> Unit) {
    var view by rememberSaveable(stateSaver = ViewSaver) { mutableStateOf(wholeCatalog) }
    // A new core has the whole catalog, and not what the person is looking for.
    LaunchedEffect(around.core) { if (view != wholeCatalog && page != null) does(OnCatalog.Looks(view)) }
    CatalogScreen(page, view, pictures, { what ->
        if (what is OnCatalog.Looks) view = what.view
        does(what)
    }, goes, isOnTop = around.isOnTop)
}

private val ViewSaver = listSaver<View, String?>(
    save = { listOf(it.filter.name, it.search, it.top?.kind, it.top?.name) },
    restore = { (filter, search, kind, name) -> View(Filter.valueOf(filter!!), search!!, if (kind == null || name == null) null else PackageId(kind, name)) },
)

/** Where the pages of the connections lead. */
sealed interface ToConnections {
    data object Back : ToConnections

    /** One connection, its tools, or everything that was done with it: a page on top of this one. */
    data class Deeper(val at: ConnectionsAt) : ToConnections
}

/** One of the pages of the connections, by what it's about. */
@Composable
fun ConnectionsArea(about: ConnectionsAt, page: ConnectionsPage?, around: Around, does: (OnConnections) -> Unit, actions: TroubleActions? = null, goes: (ToConnections) -> Unit) {
    if (around.isOnTop && page != null) LaunchedEffect(page.at == about, around.core) { if (page.at != about) does(OnConnections.Goes(about)) }
    val back = { goes(ToConnections.Back) }
    if (about == ConnectionsAt.List) return ConnectionsScreen(page, does, goes)
    var last by remember { mutableStateOf<ConnectionsPage?>(null) }
    if (page != null && (page.at == about || last == null && page.one?.key == keyOf(about))) last = page
    val shown = last
    when (about) {
        is ConnectionsAt.One -> ConnectionScreen(shown, around.isOnTop, around.means, does, goes, actions)
        is ConnectionsAt.Tools -> ToolsScreen(shown, around.means, does, back, actions)
        is ConnectionsAt.History -> ConnectionHistoryScreen(shown, does, back)
    }
}

private fun keyOf(at: ConnectionsAt): ConnectionKey? = when (at) {
    ConnectionsAt.List -> null
    is ConnectionsAt.One -> at.openConnection.key
    is ConnectionsAt.Tools -> at.openConnection.key
    is ConnectionsAt.History -> at.openConnection.key
}
