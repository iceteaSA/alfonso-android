package io.cortexkit.alfonso

import android.app.ActivityManager
import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.artifacts.Opens
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnArtifacts
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.flows.allFlows
import io.cortexkit.alfonso.fonso.DiscardMakeup
import io.cortexkit.alfonso.home.AllFonsos
import io.cortexkit.alfonso.home.Around
import io.cortexkit.alfonso.home.Artifacts
import io.cortexkit.alfonso.home.Beside
import io.cortexkit.alfonso.home.DeskRail
import io.cortexkit.alfonso.home.FilterSheet
import io.cortexkit.alfonso.home.HomeScreen
import io.cortexkit.alfonso.home.InFrame
import io.cortexkit.alfonso.home.OnHome
import io.cortexkit.alfonso.home.ToHome
import io.cortexkit.alfonso.home.Way
import io.cortexkit.alfonso.home.rememberAllFonsosPlace
import io.cortexkit.alfonso.home.shown
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.SettingsPage
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.pairing.NotConfirmedScreen
import io.cortexkit.alfonso.ui.LocalWindowLayout
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.words.MakeupWords
import kotlinx.coroutines.delay

/** For so long the first frame says nothing. Then something is slow, and the person wants to know that the app is at it. */
private const val QUIET_AT_FIRST = 1_000L

/** The entries of the menu. */
private val ways = Way.entries.toSet()

/** Stands for whoever is chosen until the core has said it. */
private val nobody = FonsoId("")

/** What stands there until the core has opened its files: the places of the home page if that comes next, and otherwise paper. */
@Composable
internal fun BeforeCore(stage: Stage, offersRestart: Boolean, lastTime: LastTime, says: @Composable () -> Unit) {
    var isSlow by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        delay(QUIET_AT_FIRST)
        isSlow = true
    }
    if (isSlow || offersRestart || stage != Stage.Starting) says()
    else if (lastTime.wasHome) HomeScreen(null, null, Around(ways), {}, {})
}

/** The home page with what the core says of it, and where its buttons and rows lead. */
@Composable
internal fun AtHome(core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?, home: HomePage?, pane: Pane) {
    LogsForScripts(core)
    val only = facts?.computers?.singleOrNull()
    val proof = only?.proof
    if (proof is Proof.NotAccepted && home?.rows?.isNotEmpty() != true) return NotConfirmedScreen(proof, only.name) { core.command(Kind.Leave(OnLeaving.Ask)) }
    val fonso by core.pages.fonso.collectAsStateWithLifecycle()
    /** Only a debug build opens something here. */
    var opened by rememberSaveable { mutableStateOf<String?>(null) }
    opened?.let {
        BackHandler { opened = null }
        return ForNow(it, core, navigator, facts, home) { opened = null }
    }
    val context = LocalContext.current
    val application = context.applicationContext as AlfonsoApplication
    val isSpare = remember(context) { context.getSystemService(ActivityManager::class.java).isLowRamDevice }
    val details: @Composable (InFrame) -> Unit = remember(core, navigator, open) { { DetailsOf(it, core, navigator, open) } }
    val where by navigator.where.collectAsStateWithLifecycle()
    val allFonsosPlace = rememberAllFonsosPlace()
    val desk = LocalWindowLayout.current as? WindowLayout.Desk
    val homePane = if (desk != null && where.above.isNotEmpty() && pane == Pane.Details) Pane.Chat else pane
    val shownHome = shownHome(home, if (desk == null) null else open.requestedFonso)
    val chosen = shownHome?.facts?.chosen ?: nobody
    val liveBoard = remember(fonso) { fonso?.shown() }
    val board = remember(liveBoard, chosen, desk != null) { if (desk == null) liveBoard else application.screens.boardFor(chosen, liveBoard) }
    AtFeature(core, open, artifactsOf(chosen), core.pages.artifacts) { artifacts, tells ->
        var isInFront by remember { mutableStateOf(false) }
        val isSeen = isInFront && where.sheet == null && where.above.isEmpty()
        // With another number the page was opened anew, and the core takes the tab for hidden until it hears otherwise.
        LaunchedEffect(artifacts?.number, isSeen) { tells(Input.Artifacts(OnArtifacts.InFront(isSeen))) }
        val last by rememberUpdatedState(tells)
        // This page is taken away while another one lies over it.
        DisposableEffect(Unit) { onDispose { last(Input.Artifacts(OnArtifacts.InFront(false))) } }
        HomeScreen(
            shownHome, board, Around(ways, facts?.hasVaultHold == true),
            does = {
                when (it) {
                    is OnHome.Passes -> open.passes(it.fonso)
                    is OnHome.Chooses -> open.chooses(it.fonso)
                    is OnHome.NearsChat -> application.screens.nearsChat.value = it.isNear
                    is OnHome.Touches -> core.command(Kind.Dock(DockCommand.Touched(it.isOn)))
                    is OnHome.WithArtifacts -> tells(Input.Artifacts(it.what))
                    OnHome.ClearsFilter -> core.command(Kind.Dock(DockCommand.ClearFilter))
                }
            },
            goes = {
                when (it) {
                    is ToHome.Menu -> it.way.page()?.let(navigator::open) ?: navigator.showAll()
                    ToHome.Filter -> navigator.open(Sheet.Filter)
                    is ToHome.Question -> navigator.open(Destination.Question(it.question, null))
                    is ToHome.Approval -> navigator.open(Destination.Approval(it.approval.computer, it.approval.id))
                    is ToHome.Linked -> when (val target = it.target) {
                        is Target.Web -> application.linksInTexts.open(target)
                        is Target.Question -> navigator.open(Destination.Question(QuestionId(target.id), null))
                        is Target.File, is Target.Artifact -> navigator.open(Destination.Document(OpenDocument.OnBoard(it.fonso, target)))
                        Target.Nothing -> Unit
                    }
                    is ToHome.Artifact -> when (val opens = it.opens) {
                        is Opens.Review -> navigator.open(Destination.Document(OpenDocument.Noted(opens.document), OpenNotes.Review(opens.review, opens.computer)))
                        is Opens.Artifact -> navigator.open(Destination.Document(OpenDocument.Named(opens.opening)))
                        // The document's own page has the button that shows it as a page of the web.
                        is Opens.WebPage -> navigator.open(Destination.Document(OpenDocument.Named(opens.opening)))
                        is Opens.Web -> application.linksInTexts.open(Target.Web(opens.address, opens.misled))
                        Opens.Nothing -> Unit
                    }
                    // The feature says itself which of its pages it wants, see Core.leads.
                    is ToHome.Waiting -> core.command(Kind.Feature(OnFeature.Waits(it.waits)))
                    is ToHome.Beside -> navigator.show(it.pane)
                }
            },
            only?.name, remember(isSpare, details) { Beside(isSpare, details) { fonso, menu -> AtChat(fonso, core, navigator, open, menu) } }, homePane, onHold = if (hasListOfPages) ({ opened = LIST_OF_PAGES }) else null,
            artifacts = remember(artifacts, chosen) { artifacts?.page?.let { Artifacts(chosen, it) } }, opensArtifacts = { isInFront = it },
            showsAll = where.isAll,
            allFonsos = {
                if (desk != null && shownHome != null) {
                    val bell by core.pages.bell.collectAsStateWithLifecycle()
                    AllFonsos(desk, shownHome, bell?.rows.orEmpty(), allFonsosPlace, application.screens::picksAtDesk, { navigator.open(Sheet.Filter) }) { row ->
                        when (val key = row.key) {
                            is NeedsKey.Approval -> navigator.open(Destination.Approval(key.approval.computer, key.approval.id))
                            is NeedsKey.Question -> navigator.open(Destination.Question(key.question, null))
                            is NeedsKey.Feature -> core.command(Kind.Feature(OnFeature.Waits(key.waits)))
                        }
                    }
                }
            },
            // A computer in the phone's own network answers without the proxy, and then the page is as new as ever.
            trouble = facts?.accountTrouble?.takeIf { facts.computers.all { one -> one.reach is Reach.Silent || one.reach is Reach.Connecting } },
        )
    }
}

@Composable
internal fun AtDeskRail(core: Core, navigator: Navigator, open: OpenPages, home: HomePage?, where: Where, hasVaultHold: Boolean) {
    val application = LocalContext.current.applicationContext as AlfonsoApplication
    val screens = application.screens
    val bell by core.pages.bell.collectAsStateWithLifecycle()
    val badge = bell?.facts?.let { it.approvals + it.questions + it.account + it.features + it.notices } ?: 0L
    DeskRail(
        shownHome(home, open.requestedFonso), Around(ways, hasVaultHold), where.isAll, badge, screens::picksAtDesk,
        screens::showsAllAtDesk, { navigator.open(Sheet.Bell) }, { way -> way.page()?.let(screens::opensAtDesk) ?: screens.showsAllAtDesk() },
    )
}

@Composable
internal fun DeskMakeupExit(core: Core, screens: Screens, opening: Long) {
    val made by core.pages.makeup.collectAsStateWithLifecycle()
    val page = made?.takeIf { it.opening == opening }?.page ?: return
    val bar = page.bar ?: return
    DiscardMakeup(bar, MakeupWords(page.fonso.name, page.computer?.name), screens::staysAtDesk, screens::discardsAtDesk)
}

@Composable
private fun shownHome(home: HomePage?, requested: FonsoId?) = remember(home, requested) {
    home?.shown()?.let { shown ->
        if (requested != null && shown.rows.any { it.fonso == requested }) shown.copy(facts = shown.facts.copy(chosen = requested)) else shown
    }
}

/** The page to which this way leads. Null for the Fonsos, which lie below all pages. */
private fun Way.page(): Destination? = when (this) {
    Way.Fonsos -> null
    Way.Catalog -> Destination.Catalog
    Way.Hiring -> Destination.Hiring()
    Way.Computers -> Destination.Computers
    Way.SignIns -> Destination.SignIns()
    Way.Flows -> Destination.Flows(allFlows)
    Way.Settings -> Destination.Settings(SettingsPage.All)
    Way.Budgets -> Destination.Budgets
    Way.Quotas -> Destination.Quotas
    Way.Permissions -> Destination.Permissions()
    Way.Rooms -> Destination.Rooms
}

/** The sheet with which somebody chooses who stands in the dock. */
@Composable
internal fun OpenFilter(core: Core, navigator: Navigator, home: HomePage?) {
    val page by core.pages.filter.collectAsStateWithLifecycle()
    FilterSheet(remember(page) { page?.shown() }, home?.rows.orEmpty(), { core.command(Kind.Dock(it)) }) { navigator.closeSheet() }
}

internal const val LIST_OF_PAGES = "all pages"

/** For a Fonso that words name: they can name some that the person's own computers don't have. */
internal fun Navigator.showIfThere(core: Core, fonso: FonsoId) {
    if (core.pages.home.value?.rows?.any { it.fonso == fonso } == true) showFonso(fonso)
}
