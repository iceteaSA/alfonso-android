package io.cortexkit.alfonso

import android.os.Bundle
import android.os.SystemClock
import android.util.LruCache
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.GoTo
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Lead
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.OpenStep
import io.cortexkit.alfonso.bridge.ScreenNote
import io.cortexkit.alfonso.bridge.SearchPage
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.StepPage
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.home.Board
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.ui.Moments
import io.cortexkit.alfonso.ui.Typefaces
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.things.facesOf
import io.cortexkit.alfonso.voice.RecordingEnd
import io.cortexkit.alfonso.writing.Writings
import io.cortexkit.alfonso.written.LastLaid
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

/** What the screens need for as long as the process lives. Android makes the activity anew whenever it likes, and this stays. */
internal class Screens(private val application: AlfonsoApplication, private val core: Core) {
    /** One thread for all small readings of the screens. It ends when nobody has needed it for ten seconds. */
    private val worker = ThreadPoolExecutor(1, 1, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { work -> Thread(work, "screens") }
        .apply { allowCoreThreadTimeOut(true) }
    private val main = application.mainExecutor
    private val scope = CoroutineScope(main.asCoroutineDispatcher())

    val moments = Moments(core::timeOfDay, SystemClock::elapsedRealtime)
    val faces = facesOf(application.resources, core::picturesFolder, worker, core::pictureIsGone)
    val navigator: Navigator = Navigator(wasOpened = application.alerts::wasOpened) { open.chooses(it) }
    val says = AndroidSays(application, worker, main) { core.command(Kind.PhoneSpeech(it)) }
    val putOff = PutOff(application, worker, main)
    val settings = AppSettings(application, worker, main)
    val lastTime = LastTime(application, worker, main)
    val documents = Documents(application, core, navigator)
    /** What the open room shows. The alerts look at it on their own thread. */
    @Volatile var seenPosts: SeenPosts? = null

    /** Whose chat stands at its newest message. Its page may be hidden all the same, see [isInFront]. */
    @Volatile private var readsNewest: FonsoId? = null
    @Volatile private var deskPicked: FonsoId? = null
    @Volatile private var atDesk = false

    /** The app's own window is on the screen, and not only the one for sharing or none. */
    @Volatile var isUp = false

    /** Main thread. */
    fun readsNewest(fonso: FonsoId, isThere: Boolean) {
        if (isThere) readsNewest = fonso else if (readsNewest == fonso) readsNewest = null
    }
    val chats: ChatPlaces = ChatPlaces(core, navigator, worker, main)
    private val boards = LruCache<FonsoId, Board>(3)

    /** The last board of this Fonso can be shown while the core switches to it. */
    fun boardFor(fonso: FonsoId, now: Board?): Board? {
        if (now != null) boards.put(now.of, now)
        return boards[fonso]
    }

    /** The chat of the last search that was opened, and the number of the search page that was there before it. */
    private var searchOpening by mutableStateOf<Pair<Long, Long?>?>(null)

    /** The same for the last step. */
    private var stepOpening by mutableStateOf<Pair<OpenStep, String?>?>(null)

    val open: OpenPages = OpenPages(::sendOpening, chats::opens, ::needsAtHome, ::needs, ::needsInBell) { its ->
        val chat = its.about as? ProgramsOfChat
        val form = its.open as? io.cortexkit.alfonso.bridge.features.Open.Programs
        if (chat == null || form == null) its.open else {
            val page = core.pages.chat.value?.takeIf { chats.isOf(it, chat.fonso) }
            form.copy(openPrograms = form.openPrograms.copy(refused = page?.rows.orEmpty().programRefusals().map { it.message }))
        }
    }

    private fun sendOpening(kind: Kind): Long {
        // The core's page can come before the screen for it is made, so what was there before is noted here and not there.
        when (val page = (kind as? Kind.Open)?.page) {
            is OpenPage.Search -> searchOpening = page.chat to core.pages.search.value?.number
            is OpenPage.Step -> stepOpening = page.step to core.pages.step.value?.named()
            else -> Unit
        }
        return core.command(kind) { if (it is End.Refused) refused(kind) }
    }

    fun isSearchOf(place: Destination.SearchInChat, page: SearchPage): Boolean =
        searchOpening?.let { (chat, before) -> chat == place.chat && page.number != before } == true

    /** The arrows of the sheet go to other calls on the same page, so the call that it shows says nothing. */
    fun isStepOf(place: Destination.Step, page: StepPage): Boolean =
        stepOpening?.let { (step, before) -> step.chat == place.chat && step.call == place.call && page.named() != before } == true

    private fun refused(kind: Kind) = open.refused(kind)

    /** A finger moves the board aside, and the chat comes into sight. It's opened then, so that something stands there when the finger lets go. */
    val nearsChat = MutableStateFlow(false)
    private val layout = MutableStateFlow<WindowLayout?>(null)
    private var hasActivity = false

    fun laysOut(window: WindowLayout) {
        atDesk = window is WindowLayout.Desk
        if (!atDesk) staysAtDesk()
        layout.value = window
    }

    fun showsAllAtDesk() = leavesMakeupAtDesk(navigator::showAll)

    fun picksAtDesk(fonso: FonsoId) = leavesMakeupAtDesk { picks(fonso) }

    fun opensAtDesk(page: Destination) =
        if (navigator.where.value.losesMakeupTo(page)) leavesMakeupAtDesk { navigator.open(page) } else navigator.open(page)

    private fun picks(fonso: FonsoId) {
        if (fonso != (open.requestedFonso ?: core.pages.home.value?.facts?.chosen)) {
            focusedChat = null
            touchedChat = null
            attentionEnds?.cancel()
            chatAttention.value = null
            open.preparesDeskPick()
        }
        deskPicked = fonso
        navigator.showChat(fonso)
    }

    /** Where the person wants to go from what a Fonso is made of. It waits until they have said what becomes of their changes. */
    private class DeskLeave(val from: Where, val opening: Long, val goes: () -> Unit)
    private var deskLeave by mutableStateOf<DeskLeave?>(null)
    val leavingMakeupAtDesk get() = deskLeave?.opening

    private fun leavesMakeupAtDesk(goes: () -> Unit) {
        val where = navigator.where.value
        val place = where.above.filterIsInstance<Destination.MadeOf>().lastOrNull()
        val opening = place?.let { open.openingOf(madeOf(it)) }
        val bar = core.pages.makeup.value?.takeIf { it.opening == opening && !it.isOver }?.page?.bar
        if (bar?.canLeave == false) return
        if (opening != null && bar != null && bar.changes > 0) deskLeave = DeskLeave(where, opening, goes) else goes()
    }

    fun staysAtDesk() {
        deskLeave = null
    }

    fun discardsAtDesk() {
        val leave = deskLeave ?: return
        staysAtDesk()
        if (navigator.where.value != leave.from) return
        val made = core.pages.makeup.value?.takeIf { it.opening == leave.opening && !it.isOver } ?: return
        val bar = made.page?.bar
        if (bar?.canLeave == false) return
        if (bar != null && bar.changes > 0) core.command(Kind.Feature(OnFeature.Input(made.number, Input.Makeup(OnMakeup.Discard))))
        leave.goes()
    }

    private val chatAttention = MutableStateFlow<FonsoId?>(null)
    private var focusedChat: FonsoId? = null
    private var touchedChat: FonsoId? = null
    private var attentionEnds: Job? = null

    fun chatFocus(fonso: FonsoId, hasFocus: Boolean) {
        if (hasFocus) focusedChat = fonso else if (focusedChat == fonso) focusedChat = null
        chatAttention.value = focusedChat ?: touchedChat
    }

    fun chatTouch(fonso: FonsoId) {
        touchedChat = fonso
        chatAttention.value = focusedChat ?: touchedChat
        attentionEnds?.cancel()
        attentionEnds = scope.launch {
            delay(120_000L)
            touchedChat = null
            chatAttention.value = focusedChat
        }
    }

    /** The words in all fields for messages. */
    val writings = Writings.of(application, core, application.exchange, worker)

    val callPlace = CallPlace(
        { call, what, then -> core.command(Kind.Call(call, what), then = then) },
        application.calls::hangUp,
        application.calls::startCamera,
        language = { callLanguage(application) },
    ) {
        // Android's page for a finger and the like waits as long as the phone is locked.
        application.androidPages.looksAgain()
    }

    private val recoveryWarnings = RecoveryWarnings(application.androidPages::unfinishedCopiesAreKnown)

    fun sawUnfinishedRecovery(page: Destination.Recovery) {
        val where = navigator.where.value
        if (isUp && !callPlace.isShown && callPlace.consent == null && where.sheet == null && where.program == null && where.above.lastOrNull() == page) {
            recoveryWarnings.saw(page)
        }
    }

    init {
        // The first screen asks for it before it draws anything.
        worker.execute { application.nightMode.read() }
        // Before the first page wants them, so that it doesn't have to wait for the files.
        worker.execute { Typefaces.load(application) }
        // Finishes what was cut off when the icon last got another color.
        worker.execute { application.icon.putRight() }
        listens()
        scope.apply {
            // The first of all: whatever else hears of the demo finds the ways out closed already.
            launch {
                core.closesWaysInDemo { isDemo -> if (!isDemo && isUp) says.look() }
            }
            launch {
                val before = core.before.filterNotNull().first()
                val page = before.screen?.page
                if (page != null) {
                    // Don't ask for a restored computer page until the core has said whether there is a pairing.
                    val app = core.pages.app.filterNotNull().first { it.facts.stage != Stage.Starting && it.facts.stage !is Stage.CantOpen }
                    navigator.goesOn(page, core.timeOfDay(), before.endedItself, stage = app.facts.stage)
                }
                // A background core has no window layout and never reaches the restoration marker.
                var formsAreRestored = false
                val over = snapshotFlow { liesOverPages }
                val attentionAtChat = combine(chatAttention, over) { attention, covered -> attention to covered }
                combine(layout.filterNotNull(), navigator.where, core.pages.home, nearsChat, attentionAtChat) { room, where, home, nears, (attention, covered) ->
                    val fonso = home?.facts?.chosen
                    val desk = if (room is WindowLayout.Desk) deskLayoutFor(where, fonso, attention, covered) else null
                    Triple(if (desk == null && nears && where.pane == Pane.Board) where.copy(pane = Pane.Chat) else where, fonso, desk)
                }.distinctUntilChanged().collect { (where, fonso, desk) ->
                    val beforeLayout = navigator.where.value
                    navigator.laysOut(desk != null)
                    // The initial desk can open All Fonsos before the first page is sent to the core.
                    val here = navigator.where.value.takeIf { it != beforeLayout } ?: where
                    open.followsWindow(here, fonso, desk)
                    if (!formsAreRestored) {
                        formsAreRestored = true
                        core.command(Kind.Feature(OnFeature.Restored))
                    }
                }
            }
            launch {
                navigator.where.drop(1).collect {
                    if (deskLeave?.from != it) staysAtDesk()
                    callPlace.navigationChanged(it)
                    recoveryWarnings.navigationChanged(it.above)
                }
            }
            // Not from the screen, which hears of nothing while the app is in the back.
            launch { combine(core.pages.calls, core.pages.app) { calls, app -> calls?.facts to (app?.facts?.leaving != null) }.collect { (calls, isLeaving) -> callPlace.stands(calls?.call, isLeaving, calls?.asks) } }
            launch { core.leads.collect { leads -> leads.forEach(::follow) } }
            launch {
                core.goTo.filterNotNull().collect {
                    navigator.goesTo(it)
                    core.went(it)
                }
            }
            launch {
                // The number rises when a demo begins and again when it ends, and by then the core may say already that there's none.
                var isInDemo = false
                core.leftAccounts.drop(1).collect {
                    val isOfDemo = isInDemo || core.isDemo.value
                    isInDemo = !isInDemo && core.isDemo.value
                    navigator.startsOver()
                    application.androidPages.unfinishedCopiesAreKnown()
                    deskPicked = null
                    focusedChat = null
                    touchedChat = null
                    chatAttention.value = null
                    attentionEnds?.cancel()
                    open.forget()
                    faces.forget()
                    chats.forget()
                    boards.evictAll()
                    LastLaid.forget()
                    // These two are kept in files of the real app, and a demo changes nothing there.
                    if (!isOfDemo) {
                        putOff.forget()
                        lastTime.forget()
                    }
                    application.reports.forget()
                    // All of these functions were thrown away together with everything else of the account.
                    listens()
                }
            }
        }
    }

    /** For `onSaveInstanceState`. */
    fun keeps(all: Bundle) = forms.forEach { it.keeps(all, core, open) }

    /** For `onCreate`. Only the first activity of a process needs it: after that the core knows better what is filled in. */
    fun goesOn(kept: Bundle?) {
        if (hasActivity) return
        hasActivity = true
        if (kept != null) forms.forEach { it.goesOn(kept, open) }
    }

    /** A feature leads somewhere: after a tap on its page, or because something of it wants to be opened now. */
    private fun follow(lead: Lead) {
        val page = when (lead) {
            is Lead.To -> pageOf(lead.place)
            is Lead.Opens -> pageOf(lead.page)
        }
        when {
            // The card of an approval that has a page of its own. "Back" would only lead to it again.
            page is Destination.Recovery && navigator.where.value.above.lastOrNull() is Destination.Approval -> navigator.turnsInto(page)
            page != null -> navigator.open(page)
            // "Verify it's you" opens itself over everything, and what has no page yet waits for it.
            lead !is Lead.To -> return
            else -> when (val place = lead.place) {
                is GoTo.Fonso -> navigator.showFonso(place.fonso)
                is GoTo.Chat -> navigator.showChat(place.fonso)
                is GoTo.Web -> application.exchange.follow(application, place.address)
                is GoTo.Question, is GoTo.Approval, is GoTo.Connection, is GoTo.Removal, is GoTo.SignIn -> return
            }
        }
        core.followed(lead)
    }

    /** The question about a link and the form for a report lie over the whole window, and the navigator knows nothing of them. */
    private val liesOverPages get() = callPlace.consent != null || application.linksInTexts.asked.value != null || application.reports.open.value != null

    private fun listens() {
        application.alerts.open = { ticket, target -> navigator.goesTo(ticket, target) { kind -> core.command(kind) } }
        // The page of a call lies over all others, too, and the navigator knows nothing of it either.
        application.alerts.isSeen = { alert ->
            val reads = readsNewest.takeIf { isUp && (!atDesk || chatAttention.value == it) }
            isInFront(
                alert, navigator.where.value, seenPosts, reads, atDesk, deskPicked,
                isCovered = callPlace.isShown || liesOverPages,
            )
        }
        // Until the fields have what the last process has left, null, and then the old note counts.
        core.onScreen = { if (writings.hasBegun) ScreenNote(navigator.note(core.timeOfDay()), place = "", words = writings.words()) else null }
    }
}

/** Whether what a Fonso is made of closes when [page] opens, because that lies below it and comes to the top. */
internal fun Where.losesMakeupTo(page: Destination): Boolean = above.dropWhile { it.name != page.name }.any { it is Destination.MadeOf }

/** Whether the chat beside the board counts as read. With [isCovered] something lies over it that isn't in [where]. */
internal fun deskLayoutFor(where: Where, fonso: FonsoId?, attention: FonsoId?, isCovered: Boolean): DeskLayout {
    val seesChat = !isCovered && !where.isAll && where.above.isEmpty() && where.sheet == null && where.pane != Pane.Details
    return DeskLayout(seesChat && fonso != null && attention == fonso)
}

/** Tells the field for which something is recorded how loud it is, and how it has ended. */
internal class HeardByFields(private val writings: Writings) : RecorderForCore.Page {
    override fun onLevel(recording: RecordingId, level: Float) = writings.level(recording, level)
    override fun onEnd(recording: RecordingId, end: RecordingEnd) = writings.ended(recording, end)
}
