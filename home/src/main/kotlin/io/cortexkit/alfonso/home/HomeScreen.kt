package io.cortexkit.alfonso.home

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DockFilter
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.Dotted
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.FrameOfFonso
import io.cortexkit.alfonso.ui.ListOfFonso
import io.cortexkit.alfonso.ui.LocalWindowLayout
import io.cortexkit.alfonso.ui.Menu
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.RoomInFrame
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.rememberMenuPlace
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.rememberOffersWhile
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop

/** For so many milliseconds the dock has to rest before the pages beside the board are made in advance, so that they are there when somebody drags towards them. */
private const val RESTS_BEFORE_BESIDE = 600L

/** So much of a page beside the board is in sight when somebody means to go there, as a part of the screen's width. */
private const val IN_SIGHT = 0.02f

/**
 * The home page: the Fonso in the middle of the dock with its board, the dock, the menu, and at its sides the details and the chat.
 *
 * While the dock moves, all that the page shows comes from [home], which is there for everybody. [board] follows a moment later, and what it adds
 * takes its place then.
 *
 * @param home null before the core has said anything. Then only the empty places are there, so that nothing jumps when it does.
 * @param board that of whoever was in the middle last. It's shown only below the name that it belongs to.
 * @param computer the only paired computer, for the words of a page without a Fonso.
 * @param trouble why the phone has no connection to its account, only while no computer answers either. One in the phone's own network does without.
 * @param beside null as long as the app has no such pages. Then nothing can be dragged to the side.
 * @param pane which of the three is seen.
 * @param ticks whether the phone ticks for each Fonso that passes. The phone's own setting counts as well.
 * @param artifacts what stands behind the second tab, for whoever was in the middle last. As with [board], it's shown only below its own name.
 * @param opensArtifacts hears whether that tab is in front, because the list is only read then.
 * @param onHold a long press on the menu's button, only for those who build the app.
 */
@Composable
fun HomeScreen(
    home: Home?, board: Board?, around: Around, does: (OnHome) -> Unit, goes: (ToHome) -> Unit, computer: ComputerName? = null, beside: Beside? = null,
    pane: Pane = Pane.Board, ticks: Boolean = true, onHold: (() -> Unit)? = null, artifacts: Artifacts? = null, opensArtifacts: (Boolean) -> Unit = {},
    trouble: AccountTrouble? = null, showsAll: Boolean = false, allFonsos: @Composable () -> Unit = {},
) {
    val desk = (LocalWindowLayout.current as? WindowLayout.Desk).takeIf { beside != null }
    val list = rememberFonsoList()
    val dock = remember(desk != null) { DockState(list) }
    // Only the phone's board and details have it. Beside the chat and on a tablet all Fonsos stand elsewhere.
    if (list.isThere && (desk != null || pane == Pane.Chat)) SideEffect { list.isGone() }
    val tick = rememberTicks(ticks)
    SideEffect {
        // Only the board follows each that passes. The details are made for one that stays, and with the word about one that passes the core would
        // turn from them to the board.
        dock.onPass = { if (pane != Pane.Details) does(OnHome.Passes(it)) }
        dock.onRest = { if (pane == Pane.Details) does(OnHome.Chooses(it)) }
        dock.onChoose = { does(OnHome.Chooses(it)) }
        dock.onTouch = { does(OnHome.Touches(it)) }
        dock.onLed = list::closes
        dock.tick = tick
    }
    val rows = home?.rows.orEmpty()
    val at = dock.middle.takeIf { desk == null } ?: home?.facts?.chosen
    val row = rows.find { it.fonso == at } ?: rows.firstOrNull()
    val page = rememberPage()
    val hand = rememberHand()
    SideEffect { hand.knows(rows) }
    // The page of somebody else begins at its top. It's the same list, because making a new one for each creature that passes would cost a frame.
    val before = remember { arrayOf(row?.fonso) }
    if (before[0] != row?.fonso) {
        before[0] = row?.fonso
        page.beginsAnew()
    }
    // It's the same tab for all Fonsos: whoever looks through what one has made wants to see what the next one has.
    var wantsArtifacts by rememberSaveable { mutableStateOf(false) }
    val its = artifacts?.takeIf { it.of == row?.fonso }?.page
    // Most people have one computer, or several that are alike. So until the core has spoken of this Fonso, the tab is there as with the one before.
    val offers = remember { booleanArrayOf(true) }
    if (its != null) offers[0] = its.isThere
    val hasTabs = its?.isThere ?: offers[0]
    val showsArtifacts = hasTabs && wantsArtifacts
    val showsBoard = if (desk != null) !showsAll else pane == Pane.Board && !list.isOpen
    LaunchedEffect(showsArtifacts, showsBoard) { opensArtifacts(showsArtifacts && showsBoard) }
    val tabs = if (hasTabs) TabBeside(its, showsArtifacts) { wantsArtifacts = it } else null
    val middle = @Composable { room: RoomInFrame ->
        ListOfFonso(room, page) {
            when {
                home == null -> Unit
                row == null -> item("nobody") { Nobody(home, computer, trouble, does) }
                else -> {
                    val matching = board?.takeIf { it.of == row.fonso }
                    fonso(matching?.row ?: row, matching, tabs, HomeWords.offline(home.facts, trouble), hand, does, goes)
                }
            }
        }
    }
    if (desk != null && beside != null) {
        if (row != null && showsAll) allFonsos() else DeskBoard(desk, row, pane, beside, goes, middle)
        return
    }
    val nobody = @Composable { if (home != null) Nobody(home, computer, trouble, does) }
    val picks: (FonsoId) -> Unit = {
        if (dock.chooses(it)) {
            list.closes()
            if (pane != Pane.Board) goes(ToHome.Beside(Pane.Board))
        }
    }
    if (beside == null) return Framed(home, row, around, dock, goes, onHold, { 0f }, nobody, picks, middle)
    BackHandler(pane != Pane.Board) { goes(ToHome.Beside(Pane.Board)) }
    val pager = rememberPagerState(pane.ordinal) { Pane.entries.size }
    val leads by rememberUpdatedState(goes)
    LaunchedEffect(pager, pane) { if (pager.settledPage != pane.ordinal) pager.animateScrollToPage(pane.ordinal) }
    LaunchedEffect(pager) { snapshotFlow { pager.settledPage }.drop(1).collect { leads(ToHome.Beside(Pane.entries[it])) } }
    val tells by rememberUpdatedState(does)
    LaunchedEffect(pager) {
        snapshotFlow { pager.currentPage + pager.currentPageOffsetFraction > Pane.Board.ordinal + IN_SIGHT }.distinctUntilChanged().collect { tells(OnHome.NearsChat(it)) }
    }
    DisposableEffect(Unit) { onDispose { tells(OnHome.NearsChat(false)) } }
    var isAhead by remember { mutableStateOf(false) }
    // Whose pages may be made: whoever was in the middle when the dock rested last. One that only passes gets no more than its head.
    var rested by remember { mutableStateOf<FonsoId?>(null) }
    val whose = row?.fonso
    val isResting = dock.isResting
    if (isResting && rested != whose) rested = whose
    LaunchedEffect(whose, isResting, beside.isSpare) {
        isAhead = false
        if (!isResting || beside.isSpare) return@LaunchedEffect
        delay(RESTS_BEFORE_BESIDE)
        isAhead = true
    }
    // What stands on them is made while nobody sees it, perhaps before a computer has said what it offers.
    val ofDetails = rememberOffersWhile(isSeen = pane == Pane.Details)
    val ofChat = rememberOffersWhile(isSeen = pane == Pane.Chat)
    // The chat comes with a bar of its own, and the frame leaves as far as it has come.
    val isAway = remember(pager) { { pager.currentPage + pager.currentPageOffsetFraction - Pane.Board.ordinal } }
    Framed(home, row, around, dock, goes, onHold, isAway, nobody, picks) { room ->
        HorizontalPager(pager, Modifier.fillMaxSize(), beyondViewportPageCount = if (isAhead) 1 else 0, key = { it }) { at ->
            when (Pane.entries[at]) {
                Pane.Board -> middle(room)
                Pane.Details -> when {
                    row == null -> Unit
                    row.fonso == rested -> CompositionLocalProvider(LocalOffers provides ofDetails) { beside.details(InFrame(row.fonso, room) { LowHead(it ?: row) }) }
                    else -> ListOfFonso(room) { item("head") { LowHead(row) } }
                }
                Pane.Chat -> Box(Modifier.fillMaxSize()) {
                    val menu = menu(home, around, goes, onHold)
                    rested?.let { CompositionLocalProvider(LocalOffers provides ofChat) { beside.chat(it, menu) } }
                }
            }
        }
    }
}

/**
 * What stays where it is while the board and the details change places: the bar, the Fonso's color and the dock. When the dock is pulled up, all
 * Fonsos stand in the place of the page, and only the bar stays.
 *
 * @param nobody what stands in that list when nobody does.
 * @param picks somebody was chosen there.
 */
@Composable
private fun Framed(
    home: Home?, row: HomeRow?, around: Around, dock: DockState, goes: (ToHome) -> Unit, onHold: (() -> Unit)?, isAway: () -> Float,
    nobody: @Composable () -> Unit, picks: (FonsoId) -> Unit, pages: @Composable (RoomInFrame) -> Unit,
) {
    val list = dock.list
    LaunchedEffect(list, list.isOpen) { list.moves() }
    BackHandler(list.isOpen) { list.closes() }
    val rooms = remember { Rooms() }
    val named = row?.named()
    val isFiltered = home != null && home.facts.filter != DockFilter.Off
    // Where nobody is, the dock is only there as long as somebody may still come.
    val hasDock = home == null || home.rows.isNotEmpty() || !home.facts.namesRead
    FrameOfFonso(
        name = if (list.isOpen) say(R.string.menu_fonsos) else named?.let { say(it.name) },
        // Below the list is paper. It changes when nobody sees it, because the list has a paper of its own that fades in.
        color = if (list.isWhole) null else named?.face?.color,
        start = menu(home, around, goes, onHold),
        end = { RoundButton(Sign.Filter, say(R.string.home_filter), { goes(ToHome.Filter) }, dot = if (isFiltered) Dotted(say(R.string.filter_is_on)) else null) },
        foot = if (hasDock || list.isThere) ({
            Box(contentAlignment = Alignment.Center) {
                ClosesList(list)
                if (hasDock) DockBar(dock, home?.rows.orEmpty(), home?.facts?.chosen)
            }
        }) else null,
        footHeight = Dock.HEIGHT.dp,
        isAway = isAway,
    ) { room ->
        rooms.takes(room, list)
        val (ofPage, ofList) = rooms.ofPage to rooms.ofList
        TurnsIntoList(list, { pages(ofPage) }) { if (home != null) FonsosInList(dock, home.rows, ofList, nobody, picks) }
    }
}

/**
 * The page has the Fonso's color and the list has none. Each keeps its own while it fades out, and the page isn't made anew for a color that nobody
 * sees.
 */
private class Rooms {
    lateinit var ofPage: RoomInFrame
        private set
    lateinit var ofList: RoomInFrame
        private set

    fun takes(room: RoomInFrame, list: FonsoList) {
        if (!list.isWhole || !::ofPage.isInitialized) ofPage = room
        if (list.isWhole || !list.isThere || !::ofList.isInitialized) ofList = room
    }
}

/** The menu. It gives back its button for a bar. The menu itself isn't made inside of the bar, whose letters grow less than those of the page. */
@Composable
internal fun menu(home: Home?, around: Around, goes: (ToHome) -> Unit, onHold: (() -> Unit)?, showsAll: Boolean? = null): @Composable () -> Unit {
    var isMenuOpen by rememberSaveable { mutableStateOf(false) }
    val place = rememberMenuPlace()
    val offers = LocalOffers.current
    val news = home?.facts?.let(HomeWords::rooms)?.takeIf { Way.Rooms in around.shown(offers) }?.let { Dotted(say(it)) }
    if (isMenuOpen) {
        val items = around.shown(rememberOffers()).map { way ->
            MenuItem(say(way.words), way.sign, isOn = way == Way.Fonsos && showsAll != false, isApart = way == Way.Settings, dot = news.takeIf { way == Way.Rooms }) {
                if (way != Way.Fonsos || showsAll != null) goes(ToHome.Menu(way))
            }
        }
        Menu(items, place, { isMenuOpen = false })
    }
    return { RoundButton(Sign.Menu, say(R.string.menu), { isMenuOpen = true }, at = place, dot = news, onHold = onHold) }
}

/** What stands there while no Fonso does. */
@Composable
private fun Nobody(home: Home, computer: ComputerName?, trouble: AccountTrouble?, does: (OnHome) -> Unit) {
    val heading = HomeWords.empty(home.facts, computer)
    if (home.facts.filter == DockFilter.FitsNobody) return Empty(say(heading.title), Sign.Filter) { SmallButton(say(R.string.filter_clear_all), { does(OnHome.ClearsFilter) }) }
    if (home.facts.namesRead || home.facts.offline) Empty(say(heading.title), Sign.People.takeIf { home.facts.namesRead } ?: Sign.Away, heading.text?.let { say(it) })
    else Waiting(say(heading.title), HomeWords.offline(home.facts, trouble)?.let { say(it) })
}
