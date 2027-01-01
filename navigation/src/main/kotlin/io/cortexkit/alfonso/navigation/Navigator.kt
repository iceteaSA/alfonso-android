package io.cortexkit.alfonso.navigation

import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.SetupRequest
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.alerts.Ticket
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.join.Page as JoinPage
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/**
 * The one object that knows which page is open. There is one in the process, and it outlives the activity, which Android makes anew
 * whenever it likes. Only the main thread may change it. [where], and with it [note], can be read from any thread.
 *
 * @param choose tells the core which Fonso is chosen from now on.
 * @param wasOpened lets the alerts forget a ticket once its page has opened or is no longer wanted.
 */
class Navigator(private val wasOpened: (Ticket) -> Unit = {}, private val choose: (FonsoId) -> Unit) {
    private val whereNow = MutableStateFlow(Where())

    /** Which page is open. */
    val where: StateFlow<Where> get() = whereNow

    private val messageNow = MutableStateFlow<Target.Message?>(null)

    /** The message that the chat has to go to as soon as it knows it. It then says [isAtMessage]. */
    val message: StateFlow<Target.Message?> get() = messageNow

    /** What came from outside and couldn't be opened yet. Only the last one: whoever taps a second alert wants to see that one. */
    private var waiting: Ticketed? = null

    /** The tickets that have opened something, the oldest first. Read by [note] on another thread, so it's replaced as a whole. */
    @Volatile private var used: List<String> = emptyList()
    private var isReady = false
    private var withoutComputer = false
    private var canOpenSetupSettings = false
    private var canOpenSetupRequest = false
    private var setupIsWaiting = false
    private var setupRequest: SetupRequest? = null
    private var setupAccountPage: Destination? = null
    private var shownSetupHandle: Long? = null
    private var setupVisit: Long? = null
    private var newSetupVisit = false

    /** Whether a page was opened since the start. Then the page from before the start comes too late. */
    private var hasMoved = false
    private var desk: Boolean? = null

    /** How many alerts have led to the notices, see [AtNotices.visit]. */
    private var visits = 0

    private class Ticketed(val ticket: String, val target: Target, val alert: Ticket?)

    // ---- Inside of the app ----

    /** One of the three pages of the home page. Everything above it closes. */
    fun show(pane: Pane) = goes(Where(pane))

    /** The desk's home, without forgetting which page of the Fonso the phone showed. */
    fun showAll() {
        messageNow.value = null
        goes(Where(pane = where.value.pane, isAll = true))
    }

    /** Called after restoring the previous place. Resizing changes back, not which page is open. */
    fun laysOut(isDesk: Boolean) {
        val isFirst = desk == null
        desk = isDesk
        if (isFirst && isDesk && !hasMoved) showAll()
    }

    /** Opens the chosen Fonso's chat at the end, not at a message from a previous alert. */
    fun showChat(fonso: FonsoId) {
        messageNow.value = null
        choose(fonso)
        show(Pane.Chat)
    }

    /** Opens this Fonso's own page. */
    fun showFonso(fonso: FonsoId) {
        choose(fonso)
        show(Pane.Board)
    }

    fun showDetails(fonso: FonsoId) {
        choose(fonso)
        show(Pane.Details)
    }

    /**
     * Opens a page on top of what is there. A page that's open further below comes to the top by closing the ones above it, also when it has
     * another tab in front then: no two of the open pages have the same name. When it was opened
     * from the bell, "back" leads there again.
     */
    fun open(page: Destination) {
        val now = where.value
        val place = now.above.indexOfFirst { it.name == page.name }
        val above = (if (place >= 0) now.above.take(place) else now.above) + page
        val isFromBell = now.sheet == Sheet.Bell && place < 0
        goes(now.copy(above = above, sheet = null, program = null, underBell = if (isFromBell) now.above.size else now.underBell?.takeIf { it < above.size }))
    }

    /**
     * The page on top turns into this one, and "back" leads where it has led before: another tab of the same page, or an approval in the place of
     * the one that it has replaced.
     */
    fun turnsInto(page: Destination) {
        val now = where.value
        if (now.above.isEmpty()) return open(page)
        val below = now.above.dropLast(1)
        goes(now.copy(above = below.takeWhile { it.name != page.name } + page, program = null))
    }

    /** A second tap as Settings slides in must not replace the page that is already opening. */
    fun opensSettingsBeforePairing() {
        val now = where.value
        if (canOpenSetupSettings && now.above.isEmpty() && now.sheet == null) open(Destination.Settings(SettingsPage.All))
    }

    /** The setup page itself knows when the camera or pairing-code comparison is in front. */
    fun setupWaits(isWaiting: Boolean) {
        if (setupIsWaiting == isWaiting) return
        setupIsWaiting = isWaiting
        opensNext()
    }

    /** Android's own pages and a window being recreated aren't new visits to setup. */
    fun setupWentBehind(hasLeftApp: Boolean) {
        if (!hasLeftApp || !withoutComputer || newSetupVisit) return
        setupVisit = (setupVisit ?: 0L) + 1
        newSetupVisit = true
        setupRequest = null
    }

    /** Asks for a fresh account list only after a real return. */
    fun returnsToSetup(): Long? {
        if (!newSetupVisit) return null
        newSetupVisit = false
        return setupVisit
    }

    /** A pairing that finishes while the request is open doesn't change the page's layout. */
    val isOverSetup: Boolean get() = setupAccountPage != null

    private fun opensSetupRequest() {
        val request = setupRequest ?: return
        if (!canOpenSetupRequest || !setupIsWaiting || where.value.above.isNotEmpty() || request.handle == shownSetupHandle) return
        shownSetupHandle = request.handle
        val page = Destination.Device(request.card, request.handle)
        setupAccountPage = page
        open(page)
    }

    /** A reply to a tapped alert must not reopen its page after the person has gone back. */
    fun finishesSetupAlert(card: CardId) {
        if (setupAccountPage != Destination.SetupArrival || where.value.above.lastOrNull() != Destination.SetupArrival) return
        val page = Destination.Device(card, overSetup = true)
        setupAccountPage = page
        turnsInto(page)
    }

    /** An in-place refresh of an alert page is only due once the tap is no longer waiting. */
    fun isWaiting(ticket: Ticket) = waiting?.ticket == ticket.text

    /** Opens a sheet. There is never more than one. */
    fun open(sheet: Sheet) = goes(where.value.copy(sheet = sheet, notices = null, program = null))

    /** Opens the sheet about a program over whatever is there now, also over the panel of a creature. */
    fun openProgram(program: ProgramPlace) = goes(where.value.copy(program = program))

    /** Closes the sheet about a program, leaving the form or panel below it as it was. */
    fun closeProgram() {
        if (where.value.program != null) goes(where.value.copy(program = null))
    }

    /** Does nothing when none is open, so a sheet that was dragged away can say it as well. */
    fun closeSheet() {
        if (where.value.sheet != null) goes(where.value.copy(sheet = null))
    }

    /**
     * One step back. The keyboard isn't among the steps, because Android closes it before it asks the app.
     *
     * @return false when there's nothing to go back to. Then Android closes the app, with its own preview.
     */
    fun back(): Boolean {
        val behind = where.value.back(desk == true) ?: return false
        goes(behind)
        opensNext()
        return true
    }

    /** The chat is where [message] has asked for. */
    fun isAtMessage(message: Target.Message) {
        messageNow.compareAndSet(message, null)
    }

    // ---- From outside ----

    /**
     * An alert or a link wants to lead somewhere. It opens as soon as the app can show pages, over the home page and nothing else. So
     * "back" leads home, and ten alerts leave no pile of pages.
     *
     * @param ticket is different for each alert and each link. A ticket opens something once: Android gives an old intent to every
     *   new activity again.
     */
    fun fromOutside(ticket: String, target: Target) {
        fromOutside(ticket, target, alert = null)
    }

    /** A null target needs no page. Returns false if the same tap was already received. */
    fun fromOutside(ticket: Ticket, target: Target?): Boolean = fromOutside(ticket.text, target, ticket)

    private fun fromOutside(ticket: String, target: Target?, alert: Ticket?): Boolean {
        if (ticket in used || waiting?.ticket == ticket) return false
        val replaced = waiting
        waiting = target?.let { Ticketed(ticket, it, alert) }
        // A second tap changes what the person wants to see. The earlier page must not open on a restart.
        if (replaced?.alert != null) {
            uses(replaced.ticket)
            wasOpened(replaced.alert)
        }
        if (target == null && alert != null) {
            uses(ticket)
            wasOpened(alert)
        }
        opensWhatWaits()
        return true
    }

    /**
     * To be said whenever one of the two has changed.
     *
     * @param app null as long as the core has said nothing.
     * @param isAsked Android is showing a page of its own that waits for the person, see `Core.sheets`. A page that opened now would
     *   take away from under it what the person is asked about.
     */
    fun stands(
        app: AppFacts?, isAsked: Boolean, isDeleting: Boolean = false, isSetupCovered: Boolean = false, request: SetupRequest? = null, visit: Long? = null,
    ) {
        withoutComputer = app?.stage == Stage.NoComputer
        canOpenSetupSettings = app != null && withoutComputer && app.joining is JoinPage.NoComputer && app.leaving == null && !isAsked
        canOpenSetupRequest = canOpenSetupSettings && !isDeleting && !isSetupCovered
        // A list delivered while the app was away can still describe the previous visit.
        setupRequest = request.takeIf { visit == setupVisit }
        val leftSetupAccount = app?.stage == Stage.SignedOut || app?.leaving != null || isDeleting
        if (leftSetupAccount) {
            setupAccountPage?.let { page -> whereNow.value = where.value.copy(above = where.value.above.takeWhile { it != page }) }
            setupAccountPage = null
            if ((withoutComputer || app?.stage == Stage.SignedOut) && waiting?.isAccountAlert == true) {
                val old = waiting
                waiting = null
                old?.alert?.let { uses(it.text); wasOpened(it) }
            }
        }
        if (withoutComputer) whereNow.value = where.value.beforePairing()
        isReady = app != null && app.stage == Stage.Ready && app.joining == null && app.leaving == null && app.removal.page == null && app.adding.page == null && !isAsked
        opensNext()
    }

    private val Ticketed.isAccountAlert get() = target == Target.Page(Destination.Arrived)

    private fun opensNext() {
        opensWhatWaits()
        opensSetupRequest()
    }

    private fun opensWhatWaits() {
        val next = waiting ?: return
        val isSetupArrival = setupAccountPage == Destination.SetupArrival
        val setupAlert = canOpenSetupRequest && setupIsWaiting && next.isAccountAlert &&
            (where.value.above.isEmpty() || isSetupArrival)
        val refresh = isSetupArrival && next.isAccountAlert && (setupAlert || isReady)
        if (!setupAlert && !refresh && (!isReady || setupAccountPage != null)) return
        waiting = null
        uses(next.ticket)
        if (setupAlert || refresh) setupAccountPage = Destination.SetupArrival
        when (val target = next.target) {
            is Target.Page -> {
                messageNow.value = null
                goes(Where(above = listOf(if (setupAlert || refresh) Destination.SetupArrival else target.page)))
            }
            is Target.Message -> {
                choose(target.fonso)
                messageNow.value = target.takeIf { it.message != null }
                goes(Where(Pane.Chat))
            }
            Target.Bell -> {
                messageNow.value = null
                goes(Where(sheet = Sheet.Bell))
            }
            is Target.Notices -> {
                messageNow.value = null
                goes(Where(sheet = Sheet.Bell, notices = AtNotices(target.notice, ++visits)))
            }
        }
        next.alert?.let(wasOpened)
    }

    private fun uses(ticket: String) {
        used = (used + ticket).takeLast(TICKETS)
    }

    private fun goes(where: Where) {
        hasMoved = true
        if (setupAccountPage !in where.above) setupAccountPage = null
        whereNow.value = if (withoutComputer) where.beforePairing() else if (where.hasBell) where else where.copy(notices = null)
    }

    /** A restored stack can have pages of a computer whose last pairing has ended. */
    private fun Where.beforePairing() = Where(
        above = above.filter { it == setupAccountPage || it is Destination.Settings && it.page != SettingsPage.Personalization }, isAll = isAll,
    )

    // ---- Across the end of the process ----

    /**
     * What `ScreenNote.page` has to hold, for the next process. It can be called from any thread.
     *
     * @param now the phone's time of day.
     */
    fun note(now: Long): String = Written(now, where.value, used).write()

    /**
     * Goes on where the last process was. Not when that is more than an hour ago, because then nobody remembers the page, and not
     * when something was opened meanwhile.
     *
     * @param page `ScreenNote.page`. Null and what can't be read lead to the home page.
     * @param now the phone's time of day.
     * @param endedItself whether the app has ended itself after a hang. Then it goes on at the same page at any time, because the
     *   person has never left it.
     * @param stage the stage already known at restore time, even if the screen hasn't called [stands] yet.
     */
    fun goesOn(page: String?, now: Long, endedItself: Boolean, stage: Stage? = null) {
        val before = page?.let(Written::read) ?: return
        if (stage != null) withoutComputer = stage == Stage.NoComputer
        // What has opened something once must not do it again, however long ago it was.
        used = (before.used + used).distinct().takeLast(TICKETS)
        waiting?.let { if (it.ticket in used) waiting = null }
        if (!hasMoved && (endedItself || now - before.at in 0 until HOUR)) goes(before.where)
    }

    /** The phone has left its account. Nothing that was open or waits belongs to the next one. */
    fun startsOver() {
        waiting = null
        messageNow.value = null
        isReady = false
        canOpenSetupSettings = false
        canOpenSetupRequest = false
        setupIsWaiting = false
        setupRequest = null
        setupAccountPage = null
        shownSetupHandle = null
        setupVisit = null
        newSetupVisit = false
        whereNow.value = Where(isAll = desk == true)
    }

    private companion object {
        /** An intent that comes again is one of the last ones, never one of last week. */
        const val TICKETS = 20
        const val HOUR = 60 * 60 * 1_000L
    }
}
