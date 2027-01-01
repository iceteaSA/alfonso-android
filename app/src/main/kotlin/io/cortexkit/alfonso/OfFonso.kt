package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnDetails
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.features.ContextView
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnJourney
import io.cortexkit.alfonso.bridge.features.OnSetup
import io.cortexkit.alfonso.bridge.features.OnShells
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenContext
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.bridge.features.OpenJourney
import io.cortexkit.alfonso.bridge.features.OpenMakeup
import io.cortexkit.alfonso.bridge.features.OpenMakeupPreview
import io.cortexkit.alfonso.bridge.features.OpenSetup
import io.cortexkit.alfonso.bridge.features.OpenShells
import io.cortexkit.alfonso.bridge.details.WorkKind
import io.cortexkit.alfonso.bridge.features.OpenWorker
import io.cortexkit.alfonso.bridge.features.Whole
import io.cortexkit.alfonso.bridge.makeup.PreviewTab
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.setup.Zone
import io.cortexkit.alfonso.bridge.setup.ZoneChange
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.fonso.BehindChatScreen
import io.cortexkit.alfonso.fonso.DetailsScreen
import io.cortexkit.alfonso.fonso.MakeupScreen
import io.cortexkit.alfonso.fonso.PersonaScreen
import io.cortexkit.alfonso.fonso.ToBehind
import io.cortexkit.alfonso.fonso.ToDetails
import io.cortexkit.alfonso.fonso.ToMakeup
import io.cortexkit.alfonso.fonso.shown
import io.cortexkit.alfonso.home.InFrame
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import java.time.Instant
import java.time.ZoneId
import java.time.temporal.ChronoUnit

// What stands behind a Fonso: its details beside the board, the page behind its chat, and what it's made of.

// ---- The page behind the chat ----

private fun setupOf(page: Destination.Behind) = Needs.OfFeature("setup of ${page.fonso.text}", Open.Setup(OpenSetup(page.fonso, page.place, zoneNow())))
private fun journeyOf(fonso: FonsoId) = Needs.OfFeature("move of ${fonso.text}", Open.Journey(OpenJourney(fonso)))
private fun contextOf(fonso: FonsoId) = Needs.OfFeature("context of ${fonso.text}", Open.Context(OpenContext(fonso, ContextView.Tab)))

/** Only the numbers in the row that leads to what the Fonso is made of. */
private fun numbersOf(fonso: FonsoId) = Needs.OfFeature("numbers of ${fonso.text}", Open.Makeup(OpenMakeup(fonso, null, null)))

/** All of it for each tab, so that nothing is read anew when one turns into another. Only the feature of the tab in front is on top. */
internal fun behindChatOf(page: Destination.Behind): List<Needs> {
    val (setup, context) = setupOf(page) to contextOf(page.fonso)
    return listOf(numbersOf(page.fonso), mailRowOf(page.fonso), journeyOf(page.fonso)) + if (page.place == Place.Context) listOf(setup, context) else listOf(context, setup)
}

@Composable
internal fun BehindChatOf(
    page: Destination.Behind, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages,
) = AtFeature(core, open, setupOf(page), core.pages.setup) { setup, tells ->
    AtFeature(core, open, numbersOf(page.fonso), core.pages.makeup) { madeOf, _ ->
        AtFeature(core, open, contextOf(page.fonso), core.pages.context) { context, tellsContext ->
            AtFeature(core, open, journeyOf(page.fonso), core.pages.journey) { journey, tellsJourney ->
                SaysInFront(isTop && page.place == Place.Setup, journey?.number) { tellsJourney(Input.Journey(OnJourney.InFront(it))) }
                val home by core.pages.home.collectAsStateWithLifecycle()
                val computer = home?.rows?.find { it.fonso == page.fonso }?.on
                val mail by core.pages.mail.collectAsStateWithLifecycle()
                val seenRow = remember(setup?.opening) { open.keptWith(setupOf(page), ::MailRowSeen) as? MailRowSeen }
                val newRow = mail?.takeIf { it.opening == open.openingOf(mailRowOf(page.fonso)) }?.page
                SideEffect { if (newRow != null) seenRow?.row = newRow }
                val clock = clock()
                val zone = remember(clock) { zoneNow() }
                // Told again when the person has come to another time zone. Also when the core has begun anew, which shows in the page's number: it was
                // opened with the zone of the first time then.
                LaunchedEffect(zone, setup?.number) { tells(Input.Setup(OnSetup.Zone(zone))) }
                BehindChatScreen(
                    // The tab turns at once, and the core's page follows.
                    remember(setup, page.place) { setup?.page?.copy(place = page.place) }, madeOf?.page?.summary, context?.page, journey?.page,
                    does = {
                        if (it is OnSetup.Turn) navigator.turnsInto(page.copy(place = it.place))
                        tells(Input.Setup(it))
                    },
                    doesContext = { tellsContext(Input.Context(it)) },
                    doesJourney = { tellsJourney(Input.Journey(it)) },
                    goes = {
                        when (it) {
                            ToBehind.Back -> navigator.back()
                            is ToBehind.Fonso -> navigator.open(Destination.Behind(it.fonso, Place.Team))
                            is ToBehind.Project -> navigator.open(Destination.Project(it.computer, it.project))
                            ToBehind.MadeOf -> navigator.open(Destination.MadeOf(page.fonso, Tab.Tools))
                            ToBehind.Mail -> navigator.open(Destination.Mail(page.fonso))
                            ToBehind.Hire -> navigator.open(Destination.Hiring(OpenHiring.New(page.fonso)))
                            ToBehind.AddComputer -> navigator.open(Destination.AddComputer)
                        }
                    },
                    computer = computer,
                    troubleActions = rememberCauseActions(navigator),
                    opensProgram = { key, program -> navigator.openProgram(ProgramPlace(key, program)) },
                    mail = newRow ?: seenRow?.row,
                )
            }
        }
    }
}

/**
 * Tells a feature that shares its page with others whether its tab is seen. Also when another page has come over it, because Compose forgets
 * this one then.
 *
 * @param number that of the feature's page. A new core begins with a new one, and takes the tab for the one in front.
 */
@Composable
private fun SaysInFront(isInFront: Boolean, number: Any?, says: (Boolean) -> Unit) {
    val newest by rememberUpdatedState(says)
    LaunchedEffect(number, isInFront) { newest(isInFront) }
    DisposableEffect(Unit) { onDispose { newest(false) } }
}

/** The phone's time zone, with its changes in the next two days. */
internal fun zoneNow(): Zone {
    val now = Instant.now()
    val rules = ZoneId.systemDefault().rules
    val end = now.plus(2, ChronoUnit.DAYS)
    val changes = generateSequence(rules.nextTransition(now)) { rules.nextTransition(it.instant) }.takeWhile { it.instant <= end }
    return Zone(rules.getOffset(now).totalSeconds * 1_000L, changes.map { ZoneChange(it.instant.toEpochMilli(), it.offsetAfter.totalSeconds * 1_000L) }.toList())
}

// ---- What it's made of ----

/** One opening of what a Fonso is made of. Each [visit] has a page of its own, see [Destination.MadeOf]. */
internal data class MakeupVisit(val fonso: FonsoId, val visit: Int)

/** @param draft what the person had changed and not saved when Android ended the app, see [forms]. */
internal fun madeOf(page: Destination.MadeOf, draft: Bytes? = null) =
    Needs.OfFeature(MakeupVisit(page.fonso, page.visit), Open.Makeup(OpenMakeup(page.fonso, page.tab, draft)))

@Composable
internal fun MadeOf(page: Destination.MadeOf, core: Core, navigator: Navigator, open: OpenPages, says: AndroidSays) =
    AtFeature(core, open, madeOf(page), core.pages.makeup) { made, tells ->
        // Without a finger there's nothing to sign with, and the core says so on the sheet.
        val means = says.means
        MakeupScreen(made?.page, means, { tells(Input.Makeup(it)) }) {
            when (it) {
                ToMakeup.Back -> navigator.back()
                is ToMakeup.OpenThere -> navigator.turnsInto(page.copy(visit = page.visit + 1))
                // One flow is a sheet over the list of them, and only that page opens it. So this leads to all flows of this Fonso.
                is ToMakeup.Flow -> navigator.open(Destination.Flows(View.All("", Filter(listOf(page.fonso), emptyList()))))
            }
        }
    }

internal fun personaOf(page: Destination.Persona) = Needs.OfFeature(page, Open.MakeupPreview(OpenMakeupPreview(page.computer, page.persona, PreviewTab.Tools)))

@Composable
internal fun PersonaOf(page: Destination.Persona, core: Core, navigator: Navigator, open: OpenPages) =
    AtFeature(core, open, personaOf(page), core.pages.makeupPreview) { made, tells -> PersonaScreen(made?.page, { tells(Input.MakeupPreview(it)) }) { navigator.back() } }

// ---- The details beside the board ----

internal fun shellsOf(fonso: FonsoId) = Needs.OfFeature("shells of ${fonso.text}", Open.Shells(OpenShells(fonso)))
internal fun workerOf(about: OpenWorker) = Needs.OfFeature(about, Open.Worker(about), isPart = true)

@Composable
internal fun DetailsOf(frame: InFrame, core: Core, navigator: Navigator, open: OpenPages) {
    val fonso = frame.fonso
    val home by core.pages.home.collectAsStateWithLifecycle()
    val newest by core.pages.details.collectAsStateWithLifecycle()
    val row = remember(home, fonso) { home?.rows?.find { it.fonso == fonso } }
    val details = remember(newest, fonso) { newest?.shown()?.takeIf { it.of == fonso } }
    val work = details?.facts?.card?.row?.key?.takeIf { it.kind == WorkKind.Mason }
    val workerNeed = remember(fonso, work) { work?.let { workerOf(OpenWorker(fonso, it)) } }
    val newestWorker by core.pages.worker.collectAsStateWithLifecycle()
    val worker = newestWorker?.takeIf { workerNeed != null && it.opening == open.openingOf(workerNeed) }
    val activity = LocalActivity.current
    DisposableEffect(open, workerNeed) {
        workerNeed?.let { open.holdsWorker(fonso, it, true) }
        onDispose { workerNeed?.let { open.holdsWorker(fonso, it, false, isTurning = activity?.isChangingConfigurations == true) } }
    }
    Seen(newest) { seen ->
        val its = shellsOf(fonso)
        AtFeature(core, open, its, core.pages.shells) { shells, tells ->
            var isInFront by remember { mutableStateOf(false) }
            // The core takes the tab with the commands for the one in front until it hears otherwise, and reads them all the time then.
            LaunchedEffect(shells?.number, isInFront) { tells(Input.Shells(OnShells.InFront(isInFront))) }
            val chats = (LocalContext.current.applicationContext as AlfonsoApplication).screens.chats
            val command = chats.wantsCommand?.takeIf { it.first == fonso }?.second
            LaunchedEffect(shells?.number, command) {
                if (command != null && shells != null) {
                    tells(Input.Shells(OnShells.Open(command)))
                    chats.hasShownCommand()
                }
            }
            Copies(open, its, shells?.opening, shells?.page?.taken?.nth, (shells?.page?.taken?.what as? Whole.Copied)?.copied)
            DetailsScreen(
                fonso, row?.name, details, shells?.page, frame.room, { frame.Head(details?.facts?.row) },
                does = { core.command(Kind.OnDetails(fonso, it), seen = seen()) },
                doesShells = { tells(Input.Shells(it)) },
                goes = {
                    when (it) {
                        is ToDetails.Question -> navigator.open(Destination.Question(it.question, null))
                        is ToDetails.Approval -> navigator.open(Destination.Approval(it.approval.computer, it.approval.id))
                        is ToDetails.Waiting -> core.command(Kind.Feature(OnFeature.Waits(it.waits)))
                        // What was said during a work opens over the details, which stay below it.
                        is ToDetails.Read -> row?.on?.let { computer ->
                            val title = details?.facts?.card?.sessions?.firstOrNull { s -> s.transcript == it.transcript }?.name?.text
                                ?: details?.work?.firstOrNull { w -> w.row.transcript == it.transcript }?.row?.title?.text
                                ?: details?.facts?.card?.row?.title?.text
                                ?: row.name.orEmpty()
                            openWorkTranscript(navigator, computer, it.transcript, title, fonso)
                        }
                        is ToDetails.Run -> row?.on?.let { computer -> navigator.open(Destination.Run(computer, it.run, fonso)) }
                    }
                },
                opensShells = { isInFront = it }, canShowRun = row?.on != null, computer = row?.on, wantsShells = command != null,
                worker = worker?.page, workReady = workerNeed == null || worker != null,
                doesWorker = { action -> worker?.takeUnless { it.isOver }?.let { core.command(Kind.Feature(OnFeature.Input(it.number, Input.Worker(action)))) } },
                causeActions = rememberCauseActions(navigator),
            )
        }
    }
}

/** Puts a command's output into the clipboard, once for each tap on "Copy". An output that is too large isn't put there, and the page says so. */
@Composable
private fun Copies(open: OpenPages, its: Needs.OfFeature, opening: Long?, nth: Long?, copied: Copied?) {
    val activity = LocalActivity.current
    var isSaid by remember { mutableStateOf(false) }
    LaunchedEffect(its, opening, nth, activity) {
        if (opening == null || open.openingOf(its) != opening) return@LaunchedEffect
        val output = open.keptWith(its, ::CopiedOutput) as? CopiedOutput ?: return@LaunchedEffect
        // The count starts again when another command opens.
        if (nth == null) output.nth = null
        if (activity == null || nth == null || copied !is Copied.Text || output.nth == nth) return@LaunchedEffect
        isSaid = activity.copies(copied.text)
        output.nth = nth
    }
    if (isSaid) Said(say(R.string.copied)) { isSaid = false }
}

/** The last tap on "Copy" that was done. The core still has it when Android makes the screen anew, and the clipboard can hold something else by then. */
private class CopiedOutput {
    var nth: Long? = null
}
