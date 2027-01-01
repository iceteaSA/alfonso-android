package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnArtifacts
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.features.OnJourney
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.features.OnPrograms
import io.cortexkit.alfonso.bridge.features.OnRun
import io.cortexkit.alfonso.bridge.features.OnSetup
import io.cortexkit.alfonso.bridge.features.OnShells
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.bridge.features.OpenNotices
import io.cortexkit.alfonso.bridge.features.Page
import io.cortexkit.alfonso.bridge.members.Open as OpenMembers
import io.cortexkit.alfonso.bridge.members.Page as MembersNow
import io.cortexkit.alfonso.bridge.notices.Opened as OpenedNotice

// The page of a feature is often somewhere else than where it was opened: the person has gone on from the list to an account, or has
// filled in a form. A new core knows nothing of that, and opens the page only as well as `Open` says it. So `Open` is kept up to date here.
// A feature that isn't named is opened again as it was opened first.

/** With what this page is opened again, now that it looks like [page]. */
internal fun Open.asShown(page: Page): Open = when (this) {
    is Open.Automations -> page.of<Page.Automations>()?.let { Open.Automations(it.automationsPage.view) }
    is Open.Catalog -> page.of<Page.Catalog>()?.catalogPage?.let { copy(openCatalog.copy(`package` = it.`package`?.id, sheet = it.sheet?.asked)) }
    is Open.Connections -> page.of<Page.Connections>()?.let { Open.Connections(it.connectionsPage.at) }
    // The form of a hire holds what the person has typed since, and no core keeps it for the next one.
    is Open.Hiring -> (page.of<Page.Hiring>()?.hiringPage?.at as? HiringAt.Form)?.let { Open.Hiring(OpenHiring.Again(it.saved)) }
    // The draft holds what the person has changed and not saved.
    is Open.Makeup -> page.of<Page.Makeup>()?.let { copy(openMakeup.copy(draft = it.makeupPage.draft)) }
    is Open.MakeupPreview -> page.of<Page.MakeupPreview>()?.let { copy(openMakeupPreview.copy(tab = it.makeupPreviewPage.tab)) }
    is Open.Members -> (page.of<Page.Members>()?.membersPage?.its as? MembersNow.NewRoom)?.let { Open.Members(OpenMembers.NewRoom(it.newRoomPage.draft)) }
    is Open.Notices -> page.of<Page.Notices>()?.noticesPage?.its?.open.let { open ->
        when (open) {
            null -> Open.Notices(OpenNotices.List)
            is OpenedNotice.Here -> Open.Notices(OpenNotices.One(open.full.row.key))
            // The page doesn't say which notice it still looks for. If it was opened with that one, `Open` has it already.
            OpenedNotice.Looking, is OpenedNotice.CantBeRead -> null
        }
    }
    is Open.Profile -> page.of<Page.Profile>()?.let { copy(openProfile.copy(showsKnown = it.profilePage.known != null)) }
    is Open.Programs -> page.of<Page.Programs>()?.let { copy(openPrograms.copy(sheet = it.programsPage.sheet?.run { computer to program })) }
    is Open.Quotas -> page.of<Page.Quotas>()?.let { copy(openQuotas.copy(account = it.quotasPage.open?.key)) }
    is Open.Reach -> page.of<Page.Reach>()?.let { copy(openReach.copy(at = it.reachPage.at)) }
    is Open.Setup -> page.of<Page.Setup>()?.let { copy(openSetup.copy(place = it.setupPage.place)) }
    is Open.SignIns -> page.of<Page.SignIns>()?.let { Open.SignIns(it.signInsPage.at) }
    else -> null
} ?: this

private inline fun <reified P : Page> Page.of(): P? = this as? P

/** With what this page is opened again after this input. **Only for what no page says:** the core may refuse an input. */
internal fun Open.after(input: Input): Open = when {
    this is Open.Artifacts && input is Input.Artifacts -> (input.onArtifacts as? OnArtifacts.InFront)?.let { copy(openArtifacts.copy(isInFront = it.on)) }
    this is Open.Catalog && input is Input.Catalog -> (input.onCatalog as? OnCatalog.Looks)?.let { copy(openCatalog.copy(view = it.view)) }
    this is Open.Makeup && input is Input.Makeup -> when (val what = input.onMakeup) {
        is OnMakeup.Opens -> copy(openMakeup.copy(tab = what.tab))
        is OnMakeup.Shows -> copy(openMakeup.copy(tab = what.tab))
        OnMakeup.Leaves -> copy(openMakeup.copy(tab = null))
        else -> null
    }
    this is Open.Programs && input is Input.Programs -> when (val what = input.onPrograms) {
        is OnPrograms.Refused -> copy(openPrograms.copy(refused = openPrograms.refused.filterNot { it.card == what.refusedMessage.card } + what.refusedMessage))
        is OnPrograms.CardGone -> copy(openPrograms.copy(refused = openPrograms.refused.filterNot { it.card == what.card }))
        is OnPrograms.InSight -> copy(openPrograms.copy(inSight = what.list))
        else -> null
    }
    this is Open.Run && input is Input.Run -> (input.onRun as? OnRun.TextSize)?.let { copy(openRun.copy(text = it.percent)) }
    this is Open.Setup && input is Input.Setup -> (input.onSetup as? OnSetup.Zone)?.let { copy(openSetup.copy(zone = it.zone)) }
    else -> null
} ?: this

/**
 * Whether this input has to be said once more after the page was opened again. Such a page counts as in front when it opens, and its [Open]
 * has no word for the opposite. Null for every other input.
 */
internal val Input.coversItsPage: Boolean?
    get() = when (this) {
        is Input.Journey -> (onJourney as? OnJourney.InFront)?.let { !it.on }
        is Input.Shells -> (onShells as? OnShells.InFront)?.let { !it.on }
        else -> null
    }
