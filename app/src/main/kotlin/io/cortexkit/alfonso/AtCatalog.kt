package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.catalog.Around
import io.cortexkit.alfonso.catalog.CatalogArea
import io.cortexkit.alfonso.catalog.ConnectionsArea
import io.cortexkit.alfonso.catalog.KnownFonso
import io.cortexkit.alfonso.catalog.ProjectScreen
import io.cortexkit.alfonso.catalog.ToCatalog
import io.cortexkit.alfonso.catalog.ToConnections
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.rememberOffers

/** The catalog, or one package of it, in its place. */
@Composable
internal fun AtCatalog(core: Core, navigator: Navigator, open: OpenPages, home: HomePage?, says: AndroidSays, about: PackageId?, isTop: Boolean) {
    val activity = LocalActivity.current
    // The page of a package lists the Fonsos only as ways to what each of them is made of, so one whose computer can't show that isn't listed.
    val offers = rememberOffers()
    val fonsos = remember(home?.rows, offers) { home?.rows.orEmpty().filter { offers.has(AppPart.MadeOf, it.on) }.map { KnownFonso(it.fonso, it.named()) } }
    AtFeature(core, open, itsCatalog, core.pages.catalog) { page, does ->
        val number = page?.number ?: 0
        val means = says.means
        val around = remember(isTop, number, means, fonsos) { Around(isTop, number, means, fonsos, leadsToMadeOf = true) }
        CatalogArea(about, page?.page, around, remember(does) { { does(Input.Catalog(it)) } }) {
            when (it) {
                ToCatalog.Back -> navigator.back()
                is ToCatalog.Package -> navigator.open(Destination.CatalogPackage(it.id))
                is ToCatalog.Fonso -> navigator.showFonso(it.id)
                is ToCatalog.MadeOf -> navigator.open(Destination.MadeOf(it.id, tabFor(about)))
                ToCatalog.LockSettings -> activity?.opensLockSettings()
            }
        }
    }
}

/** The tab on which this package is turned on for a Fonso. The kinds are those of the registry. */
private fun tabFor(about: PackageId?) = when (about?.kind) {
    "flow" -> Tab.Flows
    "skill" -> Tab.Skills
    "plugin" -> Tab.Plugins
    "ability" -> Tab.Abilities
    else -> Tab.Tools
}

/** One of the pages of the connections in its place. */
@Composable
internal fun AtConnections(core: Core, navigator: Navigator, open: OpenPages, says: AndroidSays, about: ConnectionsAt, isTop: Boolean) =
    AtFeature(core, open, itsConnections, core.pages.connections) { page, does ->
        val number = page?.number ?: 0
        val means = says.means
        val around = remember(isTop, number, means) { Around(isTop, number, means, emptyList(), leadsToMadeOf = false) }
        ConnectionsArea(about, page?.page, around, remember(does) { { does(Input.Connections(it)) } }, rememberCauseActions(navigator)) {
            when (it) {
                ToConnections.Back -> navigator.back()
                is ToConnections.Deeper -> navigator.open(Destination.Connections(it.at))
            }
        }
    }

/** One project in its place. */
@Composable
internal fun AtProject(core: Core, navigator: Navigator, open: OpenPages, says: AndroidSays, project: Destination.Project) {
    val its = remember(project) { projectOf(project) }
    AtFeature(core, open, its, core.pages.project) { page, does ->
        ProjectScreen(page?.page, says.means, { does(Input.Project(it)) }, navigator::showFonso) { navigator.back() }
    }
}
