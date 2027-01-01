package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.FeaturePage
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Layout
import io.cortexkit.alfonso.bridge.OnDetails
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.OpenTranscript
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.navigation.AtNotices
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.ui.Seen
import kotlinx.coroutines.flow.StateFlow

/** What the core has to do for a page. */
internal sealed interface Needs {
    /**
     * The page of a feature. **It stays open with the core for as long as a page that needs it is anywhere among the open ones,** so whoever comes back
     * finds it as it was. The core has at most one of each feature: when two pages want the same feature with another [about], the upper one gets it.
     *
     * @property about two needs with the same one are one page of the core, such as a list and a group of it.
     * @property isPart it's only a part of a page of the core itself, such as a tab on the page of a Fonso. The person looks at that page then, and
     *   this one never lies on top.
     */
    data class OfFeature(val about: Any, val open: Open, val isPart: Boolean = false) : Needs

    /**
     * A page of the core itself. It has only one of these at a time, so it's told each time when this one comes to the top: [Kind.Open] or [Kind.Show].
     *
     * @property over what the core hears right after it, each time: the notes on a document, which are the one page that lies over another one in the
     *   core, the tapped alert for the page that waits for where it leads, or a command that opens something inside of the page.
     * @property again how it's shown when only pages that cover it were over it. Then it's still open and as it was. Null for one that is opened anew
     *   each time.
     */
    data class OfCore(val command: Kind, val over: Kind? = null, val again: Kind? = null) : Needs {
        private val page get() = (command as? Kind.Open)?.page

        /** It only covers a step of the work below it. Every other page ends the step. */
        val coversStep get() = page is OpenPage.Document || page is OpenPage.Notes

        /** The same for a chat, with the search and all. What does, is said in `chatting/covering.rs`. */
        val coversChat get() = coversStep || page is OpenPage.Step
    }

    /**
     * The chat with this Fonso. It's opened once, and when only a page that covers it was over it, it's shown again as it was.
     *
     * @property message it was found by the search below, and the chat stands there.
     */
    data class OfChat(val fonso: FonsoId, val message: String? = null) : Needs

    /** The search in the chat whose page has this number, over that chat. */
    data class OfSearch(val chat: Long) : Needs

    /** The read-only transcript of a work: a page of the core on `View.Chat`, reopened after a page that only covers it. */
    data class OfTranscript(val open: OpenTranscript) : Needs
}

/** `Core.command`, as far as [OpenPages] needs it. It gives the number of the command. */
internal fun interface Sends {
    @IgnorableReturnValue
    fun send(kind: Kind): Long
}

/** What the core needs to know about simultaneous panes, not about window dimensions. */
internal data class DeskLayout(val atChat: Boolean)

private fun layoutOf(desk: DeskLayout?) = Kind.Layout(if (desk == null) Layout.One else Layout.Desk(desk.atChat))

/**
 * Tells the core which pages are open, and which one lies on top. **It's the only one that opens, closes and shows pages of the core,** except for
 * what lies over everything and opens by itself, such as "Verify it's you".
 *
 * It also tells the core who was wanted on the home page, because that decides whose page is shown.
 *
 * It follows the navigator and not the screens. So nothing is closed when the phone is turned and Android makes the screen anew, and a page that is
 * only seen behind a finger's "back" opens nothing. Only the main thread may use it.
 *
 * @param chat says how a chat is opened: at which place.
 * @param atHome what the home page needs, with this pane in front, this Fonso chosen, and this sheet over it. As for a page above it, the last feature is the one
 *   on top.
 * @param inBell what the bell needs beside its own page. It stays open while a page lies over the bell that was opened from it.
 */
internal class OpenPages(
    private val core: Sends, private val chat: (Needs.OfChat) -> Kind, private val atHome: (Pane, FonsoId?, Sheet?) -> List<Needs>,
    private val above: (Destination) -> List<Needs>,
    private val inBell: (AtNotices?) -> List<Needs> = { emptyList() },
    private val prepares: (Needs.OfFeature) -> Open = { it.open },
) {
    private var desk: DeskLayout? = null
    private var hasToldLayout = false

    /** Layout precedes the pages whose visibility depends on it. */
    fun followsWindow(where: Where, fonso: FonsoId?, layout: DeskLayout?) {
        val before = desk
        reportsLayout(layout)
        if (before != null && desk == null && (shown as? Needs.OfCore)?.coversDeskChat == true) chatEnds()
        if (before != layout && last == (where to fonso)) brings(where, asked ?: fonso) else follows(where, fonso)
    }

    /** The next Fonso must not inherit the previous chat's presence while its page opens. */
    fun preparesDeskPick() {
        if (desk?.atChat == true) reportsLayout(DeskLayout(false))
    }

    private fun reportsLayout(layout: DeskLayout?) {
        if (hasToldLayout && desk == layout) return
        hasToldLayout = true
        desk = layout
        core.send(layoutOf(layout))
    }

    /** @property isAgain it was opened with a form of [goesOnWith]. */
    private class One(val about: Any, val opening: Long, val isAgain: Boolean, val form: Open) {
        /** What [keptWith] keeps. */
        var kept: Any? = null
    }

    /** The features that are open. Compose reads it, too. */
    private val open = mutableStateMapOf<Class<out Open>, One>()

    var programsOver: Needs.OfFeature? by mutableStateOf(null)
        private set

    /** The opening of the feature that lies on top, as the core knows it. */
    private var onTop: Long? = null

    /** What the core shows. It begins with the home page by itself. */
    private var shown: Needs = Needs.OfCore(Kind.Show(View.Home))

    /** The chat that is open with the core, seen or covered, and the search that is open in it. */
    private var openChat: FonsoId? = null
    private var openSearch: Needs.OfSearch? = null
    private var workToOpen: Pair<FonsoId, String>? = null
    private var wakeSetup: Pair<FonsoId, Needs.OfFeature>? = null
    private var workerControls: Pair<FonsoId, Needs.OfFeature>? = null

    fun showsWork(fonso: FonsoId, id: String) {
        workToOpen = fonso to id
    }

    /** Keep Setup behind the chat only while the person can ask to wake its sleeping Fonso. */
    fun offersWake(fonso: FonsoId, setup: Needs.OfFeature?) {
        if (setup == null && wakeSetup?.first != fonso) return
        val now = setup?.let { fonso to it }
        if (now == wakeSetup) return
        wakeSetup = now
        last?.let { (where, chosen) -> brings(where, asked ?: chosen) }
    }

    /**
     * The worker's page belongs to its work card, not to the details list under the card.
     *
     * @param isTurning Android only makes the screen anew. The card comes again at once and has to find its question about stopping.
     */
    fun holdsWorker(fonso: FonsoId, needs: Needs.OfFeature, isOpen: Boolean, isTurning: Boolean = false) {
        if (!isOpen && isTurning) return
        val here = fonso to needs
        if (isOpen) {
            if (workerControls == here) return
            workerControls = here
        } else {
            if (workerControls != here) return
            workerControls = null
        }
        last?.let { (where, chosen) -> brings(where, asked ?: chosen) }
    }

    /** The page that is still open with the core, seen or below another one that only covers it. See [Needs.OfCore.again]. */
    private var covered: Needs.OfCore? = null

    /** What the core shows is a page that it couldn't open. Compose reads it. */
    private var gone: Kind? by mutableStateOf(null)

    /** With what a feature is opened the next time, by what it's [Needs.OfFeature.about]. */
    private val again = HashMap<Any, Open>()
    private var last: Pair<Where, FonsoId?>? by mutableStateOf(null)

    /**
     * Whom the phone has asked for last, as long as the core hasn't chosen them yet. **Showing somebody's page also chooses them,** so a page that is
     * shown for whom the core has named last would take back what the person has just wanted.
     */
    private var asked: FonsoId? by mutableStateOf(null)

    val requestedFonso get() = asked

    /** All whom the phone has asked for since then. When the core names one of them who isn't [asked], that's an old word. */
    private val askedBefore = HashSet<FonsoId>()

    /** The person has gone to another page since. */
    private var hasGoneOn = false

    /** Another window of the app shows its page, see [lends]. */
    private var isLent by mutableStateOf(false)

    /**
     * The sheet over another app shows a page of the core. The core has only one at a time, so the app's own window goes without it for so long, and
     * nobody looks at the feature on top either.
     */
    fun lends(page: Kind.Show) {
        if (!isLent && onTop != null) core.send(Kind.Feature(OnFeature.OnTop(null)))
        isLent = true
        chatEnds()
        covered = null
        core.send(page)
    }

    /** That sheet is gone, and the core shows again what the app's own window has open by now. */
    fun takesBack() {
        if (!isLent) return
        isLent = false
        if (onTop != null) core.send(Kind.Feature(OnFeature.OnTop(onTop)))
        shows()
    }

    private fun shows() {
        val now = shown
        gone = null
        if (now !is Needs.OfCore) covered = null
        when (now) {
            is Needs.OfCore -> {
                if (!now.coversChat && !(desk != null && now.coversDeskChat)) chatEnds()
                core.send(now.again?.takeIf { now == covered } ?: now.command)
                now.over?.let(core::send)
                val details = (now.command as? Kind.Show)?.view as? View.Details
                if (details != null) {
                    val wanted = workToOpen
                    workToOpen = null
                    if (wanted != null && wanted.first == details.fonso) core.send(Kind.OnDetails(details.fonso, OnDetails.Work(wanted.second)))
                }
                covered = if (now.again != null) now else covered?.takeIf { now.coversStep }
            }
            is Needs.OfChat -> {
                // From the chat itself nobody comes back to a search.
                if (now.message == null) openSearch = null
                if (openChat == now.fonso) core.send(Kind.Show(View.Chat)) else {
                    openSearch = null
                    openChat = now.fonso
                    core.send(chat(now))
                }
            }
            is Needs.OfSearch -> if (openSearch == now) core.send(Kind.Show(View.Search)) else {
                openSearch = now
                core.send(Kind.Open(OpenPage.Search(now.chat)))
            }
            is Needs.OfTranscript -> {
                // A transcript takes the chat's place. Forgetting which Fonso's chat was open means "back" opens it anew instead of only showing View.Chat.
                openChat = null
                openSearch = null
                core.send(Kind.Open(OpenPage.Transcript(now.open)))
            }
            is Needs.OfFeature -> error("a feature has a page of its own")
        }
    }

    private fun chatEnds() {
        openChat = null
        openSearch = null
    }

    private val Needs.OfCore.coversDeskChat: Boolean
        get() = when (val view = (command as? Kind.Show)?.view) {
            View.Bell, View.Filter -> true
            is View.Details -> view.fonso == openChat
            else -> false
        }

    /**
     * What the person had filled in when Android ended the app, see [Form]: the feature is opened with this in the place of what [needs] says, once.
     *
     * The page may be open by now, because the core can be ready before Android has given back what it kept. Then it's opened anew.
     */
    fun goesOnWith(about: Any, form: Open) {
        again[about] = form
        val (feature, one) = open.entries.find { it.value.about == about } ?: return
        open -= feature
        core.send(Kind.Feature(OnFeature.Close(one.opening)))
        last?.let { (where, fonso) -> brings(where, asked ?: fonso) }
    }

    /**
     * Whether what [goesOnWith] was told still has no page: the feature isn't open yet, or its first page hasn't come.
     *
     * @param newest the opening of the newest page of this feature.
     */
    fun isOnItsWay(about: Any, newest: Long?) = about in again || open.values.any { it.about == about && it.isAgain && it.opening != newest }

    /** Whether the core has heard that this page lies on top. What is said about something on the page before that would be lost, because it isn't shown yet. */
    fun isTold(page: Destination) = !isLent && last?.first?.above?.lastOrNull() == page

    fun aboutOf(opening: Long): Any? = open.values.find { it.opening == opening }?.about

    /**
     * The core couldn't do this. For the page on top that means that it won't come any more: what it should show stood on another page that has changed,
     * or on a computer that this phone was paired with until a moment ago.
     */
    fun refused(kind: Kind) {
        if (kind is Kind.Open && (shown as? Needs.OfCore)?.command == kind) gone = kind
    }

    /** Whether nothing will come of this page, so nobody has to wait for it. */
    fun isGone(page: Destination) = gone.let { gone -> gone != null && above(page).any { it is Needs.OfCore && it.command == gone } }

    /** The phone has left its account. */
    fun forget() {
        again.clear()
        workToOpen = null
        wakeSetup = null
        settles()
    }

    /** This one has come into the middle of the dock, above which the board is seen. The core shows its page, and chooses it when it stays there. */
    fun passes(fonso: FonsoId) {
        // The dock also turns by itself to whoever was asked for, for example when an alert has opened their chat. The core knows that already. Told once
        // more, it would show the board, and the rows that the chat waits for would never come.
        if (isChosen(fonso) || fonso == asked) return
        asks(fonso)
        core.send(Kind.Dock(DockCommand.Passes(fonso)))
        shown = Needs.OfCore(Kind.Show(View.Fonso(fonso)))
    }

    /** The person wants this one: with a tap on the dock, or because an alert or another page leads there. */
    fun chooses(fonso: FonsoId) {
        if (isChosen(fonso)) return
        asks(fonso)
        core.send(Kind.Dock(DockCommand.Chosen(fonso)))
        last?.let { (where, _) -> brings(where, fonso) }
    }

    private fun isChosen(fonso: FonsoId) = asked == null && last?.second == fonso

    private fun asks(fonso: FonsoId) {
        asked = fonso
        askedBefore += fonso
        hasGoneOn = false
    }

    private fun settles() {
        asked = null
        askedBefore.clear()
    }

    /** @param fonso the one that is chosen, see `HomeFacts.chosen`. */
    fun follows(where: Where, fonso: FonsoId?) {
        val before = last
        last = where to fonso
        val wanted = asked
        if (wanted != null) when {
            // It has heard of it. Or it has somebody else by itself, for example because one has left the dock.
            fonso == wanted || fonso != before?.second && fonso !in askedBefore -> settles()
            where == before?.first -> return
            // It has had the time of a whole page to choose them, so it doesn't know anybody by this id.
            hasGoneOn -> settles()
            else -> hasGoneOn = true
        }
        brings(where, asked ?: fonso)
    }

    private fun brings(where: Where, fonso: FonsoId?) {
        // The home page lies below all others.
        val isDesk = desk != null
        val isAll = isDesk && where.isAll
        val pane = if (isDesk && where.pane == Pane.Board) Pane.Chat else where.pane
        val wake = wakeSetup?.takeIf { !isAll && it.first == fonso && pane == Pane.Chat && where.sheet == null && where.above.isEmpty() }?.second
        val home = atHome(pane, fonso.takeUnless { isAll }, where.sheet)
        val board = if (isDesk && !isAll && fonso != null) atHome(Pane.Board, fonso, null).filterIsInstance<Needs.OfFeature>() else emptyList()
        val worker = workerControls?.takeIf { !isAll && it.first == fonso && pane == Pane.Details }?.second
        val pages = listOf(home + board + listOfNotNull(wake, worker)) + where.above.map(above)
        val wanted = LinkedHashMap<Class<out Open>, Needs.OfFeature>()
        val ofBell = if (where.hasBell) inBell(where.notices) else emptyList()
        for (page in pages + listOf(ofBell)) for (one in page) if (one is Needs.OfFeature) wanted[one.open.javaClass] = one
        // A chat or sign-ins sheet uses the page already open for its rows, so covering the row doesn't forget what the computer just said.
        val programNeed = where.program?.let { program ->
            val retained = wanted[Open.Programs::class.java]?.takeIf { it.isPart }
            val form = retained?.open as? Open.Programs
            if (retained == null || form == null) programSheetNeed(program)
            else retained.copy(open = Open.Programs(form.openPrograms.copy(sheet = program.computer to program.program)))
        }
        if (programNeed != null) wanted[programNeed.open.javaClass] = programNeed
        for ((feature, one) in open.toMap()) if (wanted[feature]?.about != one.about) {
            open -= feature
            core.send(Kind.Feature(OnFeature.Close(one.opening)))
        }
        for ((feature, its) in wanted) if (feature !in open) {
            val form = again.remove(its.about)
            val opens = form ?: prepares(its)
            open[feature] = One(its.about, core.send(Kind.Feature(OnFeature.Open(opens))), form != null, opens)
        }
        programsOver = programNeed

        val sheet = when (where.sheet) {
            Sheet.Bell -> View.Bell
            Sheet.Filter -> View.Filter
            Sheet.Menu, Sheet.Creature, null -> null
        }
        // The computers hear what the person looks at, so a wrong word here would send their alerts to the wrong place.
        val topFeature = programNeed ?: pages.last().lastOrNull { it is Needs.OfFeature && !it.isPart }
        val top = topFeature?.let(::openingOf).takeIf { sheet == null }
        if (top != onTop) {
            onTop = top
            if (!isLent) core.send(Kind.Feature(OnFeature.OnTop(top)))
        }
        // The core keeps its own page below one that needs only a feature, or nothing.
        val now = if (sheet != null) Needs.OfCore(Kind.Show(sheet)) else pages.asReversed().firstNotNullOfOrNull { page -> page.firstOrNull { it !is Needs.OfFeature } }
        val needsChatBelow = isDesk && !isAll && fonso != null && openChat != fonso && where.above.isEmpty() &&
            (sheet != null || pane == Pane.Details)
        if (needsChatBelow && !isLent) {
            // A sheet may already be open when the window becomes wide. Set up the chat before showing the sheet again.
            shown = Needs.OfChat(fonso)
            shows()
        }
        if (now != null && now != shown) {
            shown = now
            if (!isLent) shows()
        }
    }

    /**
     * Something that an area keeps for as long as this feature is open, whichever of its pages is seen: Compose forgets everything of a page that
     * lies below another one. Null when it isn't open.
     */
    fun keptWith(its: Needs.OfFeature, new: () -> Any): Any? =
        open[its.open.javaClass]?.takeIf { it.about == its.about }?.let { one -> one.kept ?: new().also { one.kept = it } }

    /** The number with which this feature was opened, or null when another page has it or none. */
    fun openingOf(its: Needs): Long? = (its as? Needs.OfFeature)?.let { open[it.open.javaClass]?.takeIf { one -> one.about == it.about }?.opening }

    fun formOf(its: Needs.OfFeature): Open? = open[its.open.javaClass]?.takeIf { it.about == its.about }?.form
}

/**
 * The page of a feature in its place.
 *
 * @param its with what [OpenPages] has opened it.
 * @param pages where the core's pages of this feature come, such as `core.pages.quotas`.
 * @param content gets the newest page, null until the first one is there, and a function for what the person does. That goes back with the number of
 *   the page that the person saw, so nothing can be pressed on a page that has changed under the finger.
 */
@Composable
internal fun <P : Any> AtFeature(
    core: Core, open: OpenPages, its: Needs.OfFeature, pages: StateFlow<FeaturePage<P>?>, content: @Composable (FeaturePage<P>?, (Input) -> Unit) -> Unit,
) {
    val newest by pages.collectAsStateWithLifecycle()
    // The page from an earlier visit is still there until the core has made this one. And one that was closed is still seen while it moves away.
    var last by remember(its.about) { mutableStateOf<FeaturePage<P>?>(null) }
    newest?.takeIf { it.opening == open.openingOf(its) }?.let { last = it }
    Seen(last) { seen ->
        content(last, remember(core, seen) { { input -> seen()?.takeUnless { it.isOver }?.let { core.command(Kind.Feature(OnFeature.Input(it.number, input))) } } })
    }
}
