package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator

/**
 * A page on top of the home page. **Each area has its lines here, and nothing else of it:** one composable for each of its pages, in a file of its own
 * in this folder. The core has the page open already, see [OpenPages].
 *
 * @param isTop nothing lies over it. A page below the top one is made as well, while a finger looks at where "back" leads.
 */
@Composable
internal fun Above(
    page: Destination, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?, home: HomePage?, says: AndroidSays, putOff: PutOff,
    permissions: PermissionsPages,
) = when (page) {
    Destination.Catalog -> AtCatalog(core, navigator, open, home, says, null, isTop)
    is Destination.CatalogPackage -> AtCatalog(core, navigator, open, home, says, page.id, isTop)
    is Destination.Connections -> AtConnections(core, navigator, open, says, page.at, isTop)
    is Destination.Project -> AtProject(core, navigator, open, says, page)
    Destination.AddComputer -> AddsComputer(core, navigator, facts, says, putOff, isTop)
    is Destination.Behind -> BehindChatOf(page, isTop, core, navigator, open)
    is Destination.MadeOf -> MadeOf(page, core, navigator, open, says)
    is Destination.Mail -> MailPlace(page, isTop, core, navigator, open, says)
    is Destination.Persona -> PersonaOf(page, core, navigator, open)
    is Destination.Hiring -> HiringPlace(page, isTop, core, navigator, open, says)
    Destination.Budgets -> AtBudgets(core, navigator, open)
    Destination.Quotas -> AtQuotas(core, navigator, open)
    is Destination.SignIns -> KeysPlace(page, core, navigator, open, says, facts, isTop)
    is Destination.Recovery -> RecoveryPlace(page, isTop, core, navigator, open, says)
    is Destination.Question -> OpenQuestion(core, navigator, page, facts)
    Destination.Rooms, Destination.NewRoom -> OpenRooms(core, navigator, open, makes = page == Destination.NewRoom && isTop)
    is Destination.Room -> OpenRoom(core, navigator, open, page, isTop, facts, home)
    is Destination.Thread -> OpenThreadPage(core, navigator, open, page, facts, home)
    is Destination.History -> OpenHistoryPage(core, navigator, open, page, isTop, says)
    Destination.ScanCode -> AddsComputer(core, navigator, facts, says, putOff, isTop, knowsHow = true)
    Destination.Computers -> AllComputers(core, navigator, open, facts, isTop)
    is Destination.Parts -> PartsOf(page, isTop, core, navigator, open, facts)
    Destination.Updates -> UpdatesOfAll(isTop, core, navigator, open, facts)
    is Destination.Computer -> OneComputer(page, isTop, core, navigator, open, facts, home)
    is Destination.Folders -> FoldersOf(page, isTop, core, navigator, open)
    is Destination.Reach -> ReachOf(page, isTop, core, navigator, open)
    is Destination.Settings -> SettingsOf(page, isTop, core, navigator, open, facts)
    is Destination.Flows -> AtFlows(core, navigator, open, facts, page, isTop)
    is Destination.Run -> AtRun(core, navigator, open, page)
    // They aren't pages of their own but lie over the one below, see AppScreens.
    is Destination.Removal, is Destination.Step -> Unit
    is Destination.Permissions -> AtPermissions(core, navigator, permissions, page, isTop, home, says)
    is Destination.Approval -> ApprovalPlace(core, navigator, page, home, says)
    is Destination.Device -> DevicePlace(core, navigator, page, facts?.accountAddress, says, isGone = open.isGone(page))
    Destination.Arrived, Destination.SetupArrival -> ArrivedPlace(core, navigator, facts?.accountAddress, page)
    is Destination.SearchInChat -> AtSearch(page, core, navigator)
    is Destination.FoundInChat -> AtFound(page, core, navigator, open)
    is Destination.WorkTranscript -> AtWorkTranscript(page, core, navigator)
    is Destination.Document, is Destination.Notes -> AtDocument(page, core, navigator, facts, home, isGone = open.isGone(page))
}
