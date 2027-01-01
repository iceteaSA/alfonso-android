package io.cortexkit.alfonso.home

import android.view.ViewConfiguration
import androidx.compose.animation.core.animate
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.Velocity
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Floats
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListOfFonso
import io.cortexkit.alfonso.ui.Number
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RoomInFrame
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.fonsoName
import java.text.Collator
import kotlin.math.abs
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.launch

/**
 * All Fonsos of the dock below each other, on the phone. The dock turns into it when it's pulled up: each creature flies to its row while the page
 * goes, and back again. This is how far that is. Everything asks for it while it's drawn, so a frame of the flight composes nothing.
 *
 * @param over whose page lies below it, as text.
 */
@Stable
internal class FonsoList(isOpen: Boolean = false, over: String? = null) : DockFlight {
    /** Where it's going, or where it is. Fingers, TalkBack and the way back follow this at once, also while the creatures still fly. */
    var isOpen by mutableStateOf(isOpen)
        private set

    override var part by mutableFloatStateOf(if (isOpen) 1f else 0f)
        private set

    /** With "Remove animations" nothing flies and nothing springs. The page and the list only fade into each other. */
    private var onlyFades by mutableStateOf(false)

    var over: String? = over
        private set

    /** The list alone is on the screen. */
    val isWhole by derivedStateOf { this.isOpen && part >= 1f }

    /** Something of the list is on the screen, or is about to be. */
    val isThere by derivedStateOf { this.isOpen || part > 0f }

    /** The dock draws the creatures on their way. */
    val flies get() = part > 0f && !onlyFades

    fun opens(over: FonsoId?) {
        this.over = over?.text
        isOpen = true
    }

    fun closes() {
        isOpen = false
    }

    /** Without a way there, because something else has taken the whole screen. */
    fun isGone() {
        isOpen = false
        part = 0f
    }

    /** Goes to where it has to be, from wherever it is now. When that changes on the way, this is called anew. */
    suspend fun moves() {
        val from = part
        val to = if (isOpen) 1f else 0f
        if (from == to) return
        val scale = currentCoroutineContext().scaleOfMotion()
        onlyFades = scale == 0f
        val lasts = if (scale == 0f) FADES else FLIES * scale * abs(to - from)
        val began = withFrameNanos { it }
        var left = 1f
        while (left > 0f) withFrameNanos {
            left = 1 - ((it - began) / 1_000_000f / lasts).coerceIn(0f, 1f)
            part = to + (from - to) * if (onlyFades) left else left * left * left
        }
    }

    // How much of each thing is seen.
    val pageStrength get() = if (onlyFades) 1 - part else (1 - part / PAGE_GOES).coerceIn(0f, 1f)
    val paperStrength get() = if (onlyFades) part else (part / PAGE_GOES).coerceIn(0f, 1f)
    val rowStrength get() = if (onlyFades) part else ((part - ROWS_COME) / (1 - ROWS_COME)).coerceIn(0f, 1f)
    val dockStrength get() = if (onlyFades) 1 - part else 1f

    /** So much of its way up the page has gone. */
    val pageRises get() = if (onlyFades) 0f else (part / PAGE_GOES).coerceIn(0f, 1f)

    // ---- Where the rows are ----

    /** Where the dock is. Null while nobody draws it. */
    var dockAt: LayoutCoordinates? = null

    /** The Fonsos in the order of the list. */
    var order: List<HomeRow> = emptyList()
    private val faces = HashMap<FonsoId, LayoutCoordinates>()

    fun faceIsAt(fonso: FonsoId, place: LayoutCoordinates) {
        faces[fonso] = place
    }

    fun forgets(fonso: FonsoId) {
        faces -= fonso
    }

    private fun faceOf(fonso: FonsoId) = faces[fonso]?.takeIf { it.isAttached }

    override var x = 0f
        private set
    override var y = 0f
        private set

    /** Only the rows in sight are made. For another one it counts how many rows lie between, so that its creature leaves the screen on the right side. */
    override fun finds(id: Any): Boolean {
        val dock = dockAt?.takeIf { it.isAttached } ?: return false
        faceOf(id as FonsoId)?.let { return isAt(dock, it, 0f) }
        val at = order.indexOfFirst { it.fonso == id }
        if (at < 0) return false
        var nearest = -1
        for (other in order.indices) {
            if (faceOf(order[other].fonso) != null && (nearest < 0 || abs(other - at) < abs(nearest - at))) nearest = other
        }
        if (nearest < 0) return false
        val face = faceOf(order[nearest].fonso) ?: return false
        return isAt(dock, face, (at - nearest) * face.size.height * ROW / Dock.IN_LIST)
    }

    private fun isAt(dock: LayoutCoordinates, face: LayoutCoordinates, below: Float): Boolean {
        val at = dock.localPositionOf(face, Offset(face.size.width / 2f, face.size.height / 2f))
        x = at.x
        y = at.y + below
        return true
    }

    companion object {
        /** In milliseconds. */
        private const val FLIES = 460f
        private const val FADES = 180f

        /** By this part of the way the page has gone, and from this one on the words of the rows come. */
        private const val PAGE_GOES = 0.35f
        private const val ROWS_COME = 0.4f

        /** The least height of a row, in dp. */
        const val ROW = 56f
        val Saver = listSaver<FonsoList, Any?>({ listOf(it.isOpen, it.over) }, { FonsoList(it[0] as Boolean, it[1] as String?) })
    }
}

/** It stays open while another page lies over the home page, and when the phone is turned. */
@Composable
internal fun rememberFonsoList(): FonsoList = rememberSaveable(saver = FonsoList.Saver) { FonsoList() }

/**
 * Who has the most questions comes first, and then it goes by name. **It's sorted only when the list opens and when other Fonsos are in it:** a row
 * whose number changes would otherwise move away below the finger.
 */
internal class ListOrder {
    private var ids: List<FonsoId> = emptyList()

    /**
     * @param nameless how a Fonso without a name is called.
     * @return the rows as they are now, in the order that they had.
     */
    fun of(rows: List<HomeRow>, nameless: String, letters: Collator): List<HomeRow> {
        val now = rows.associateBy { it.fonso }
        if (ids.size != now.size || ids.any { it !in now }) {
            val keys = now.mapValues { (_, row) -> letters.getCollationKey(row.name ?: nameless) }
            ids = now.values.sortedWith(compareByDescending<HomeRow> { it.badge.waiting }.thenBy { keys.getValue(it.fonso) }.thenBy { it.fonso.text }).map { it.fonso }
        }
        return ids.map(now::getValue)
    }
}

/** The page and the list in the same place. Only what is seen is placed, so that what isn't draws nothing and TalkBack doesn't find it. */
@Composable
internal fun TurnsIntoList(list: FonsoList, page: @Composable () -> Unit, rows: @Composable () -> Unit) {
    val paper = colors.paper
    val name = text(say(R.string.menu_fonsos))
    Layout(
        {
            Box(
                Modifier.fillMaxSize().then(if (list.isOpen) Modifier.clearAndSetSemantics {} else Modifier).graphicsLayer {
                    alpha = list.pageStrength
                    translationY = -48.dp.toPx() * list.pageRises
                },
            ) { page() }
            if (list.isThere) Box(
                // TalkBack says a name when the page becomes another one without a new window.
                Modifier.fillMaxSize().then(if (list.isOpen) Modifier.semantics { paneTitle = name } else Modifier.clearAndSetSemantics {})
                    .drawBehind { drawRect(paper, alpha = list.paperStrength) }.graphicsLayer { alpha = list.rowStrength },
            ) { rows() }
        },
        Modifier.fillMaxSize(),
    ) { parts, constraints ->
        val placed = parts.map { it.measure(constraints) }
        layout(constraints.maxWidth, constraints.maxHeight) {
            // The upper one gets the fingers, and that's the one that will stay.
            if (!list.isWhole) placed[0].place(0, 0, if (list.isOpen) 0f else 1f)
            placed.getOrNull(1)?.place(0, 0, if (list.isOpen) 1f else 0f)
        }
    }
}

/**
 * The list.
 *
 * @param nobody what stands there when the filter leaves nobody.
 * @param picks somebody was chosen, by the id of the row as it's now.
 */
@Composable
internal fun FonsosInList(state: DockState, rows: List<HomeRow>, room: RoomInFrame, nobody: @Composable () -> Unit, picks: (FonsoId) -> Unit) {
    val list = state.list
    val nameless = text(say(fonsoName(null)))
    val locale = LocalConfiguration.current.locales[0]
    val order = remember { ListOrder() }
    val page = rememberPage()
    val sorted = remember(rows, nameless, locale) { order.of(rows, nameless, Collator.getInstance(locale)) }
    val before = remember { arrayOf(sorted) }
    if (before[0] !== sorted) {
        // The list keeps the row at its top there. Whoever hasn't scrolled wants to see the first one, also when it's another one now.
        if (page.isAtStart && before[0].map { it.fonso } != sorted.map { it.fonso }) page.beginsAnew()
        before[0] = sorted
    }
    list.order = sorted
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()
    val pull = remember(density, scope, list) { with(density) { PullDown(scope, Dock.LETS_GO.dp.toPx(), Dock.LEAST_FLICK.dp.toPx(), list::closes) } }
    val context = LocalContext.current
    pull.leastThrow = remember(context) { ViewConfiguration.get(context).scaledMinimumFlingVelocity.toFloat() }
    // It was about to go, and stays now.
    LaunchedEffect(list.isOpen) { if (list.isOpen) pull.settles() }
    Box(Modifier.fillMaxSize().nestedScroll(pull).graphicsLayer { translationY = pull.way / 2 }) {
        ListOfFonso(room, page) {
            if (sorted.isEmpty()) item("nobody") { nobody() }
            else items(sorted.size, { sorted[it].fonso.text }, "fonso") { at -> FonsoInList(state, sorted[at], picks) }
        }
    }
}

@Composable
private fun FonsoInList(state: DockState, row: HomeRow, picks: (FonsoId) -> Unit) {
    val list = state.list
    val fonso = row.fonso
    val waits = HomeWords.badge(row.badge)?.let { text(say(it)) }
    val paused = (row.standing as? Standing.Paused)?.words
    val isAsleep = row.quiet == Quiet.Asleep || row.quiet == Quiet.AsleepForRestart
    DisposableEffect(list, fonso) { onDispose { list.forgets(fonso) } }
    Row(
        Modifier.fillMaxWidth().semantics { if (waits != null) stateDescription = waits }.clickable(role = Role.Button) { picks(fonso) }
            .heightIn(min = FonsoList.ROW.dp).padding(horizontal = 20.dp, vertical = 8.dp),
        Arrangement.spacedBy(14.dp), Alignment.CenterVertically,
    ) {
        Box(
            Modifier.onPlaced { list.faceIsAt(fonso, it) }.graphicsLayer {
                // On its way it's drawn by the dock, and nobody is there twice.
                alpha = if (!list.isWhole && list.flies && state.dock.shows(fonso)) 0f else if (isAsleep) 0.5f else 1f
            },
        ) { Face(row.face.shown(), FaceSize.Row, fonso.text) }
        Column(Modifier.weight(1f)) {
            Paragraph(say(fonsoName(row.name)), Letters.Title)
            if (paused != null) Paragraph(say(HomeWords.pauseLine(paused)).saidAs(say(HomeWords.pauseSentence(paused))))
        }
        if (row.badge.waiting > 0L) Box(Modifier.clearAndSetSemantics {}) { Number(row.badge.waiting, if (row.badge.stopping > 0L) Tone.Brick else Tone.Amber) }
    }
}

/** In the place of the dock: the button that closes the list. */
@Composable
internal fun ClosesList(list: FonsoList) {
    if (!list.isThere) return
    Box(
        Modifier.fillMaxWidth().height(Dock.HEIGHT.dp).then(if (list.isOpen) Modifier.semantics { this[Floats] = true } else Modifier.clearAndSetSemantics {})
            .graphicsLayer { alpha = list.rowStrength },
        Alignment.Center,
    ) { RoundButton(Sign.Down, say(R.string.fonso_list_close), list::closes) }
}

/**
 * Pulling the list down past its top closes it, by the same ways as pulling the dock up opens it. Until then the list follows the finger, half as far.
 *
 * @param letsGo so far the finger has to go, in pixels, and [leastFlick] with a throw.
 */
@Stable
private class PullDown(private val scope: CoroutineScope, private val letsGo: Float, private val leastFlick: Float, private val closes: () -> Unit) : NestedScrollConnection {
    /** How far the finger has gone since the list was at its top, in pixels. */
    var way by mutableFloatStateOf(0f)
        private set

    /** In pixels for each second. */
    var leastThrow = 0f
    private var settling: Job? = null

    /** The same finger has scrolled the list before. It may have been thrown to its beginning only, and that closes nothing. */
    private var hasScrolled = false
    private var isDone = false

    override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
        if (source != NestedScrollSource.UserInput) return Offset.Zero
        // The finger that has closed the list moves nothing any more.
        if (isDone) return Offset(0f, available.y)
        if (way <= 0f || available.y >= 0f) return Offset.Zero
        val used = maxOf(available.y, -way)
        goes(used)
        return Offset(0f, used)
    }

    override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource): Offset {
        if (source != NestedScrollSource.UserInput) return Offset.Zero
        if (consumed.y != 0f) hasScrolled = true
        if (available.y <= 0f) return Offset.Zero
        goes(available.y)
        if (way >= letsGo) {
            isDone = true
            closes()
        }
        return Offset(0f, available.y)
    }

    override suspend fun onPreFling(available: Velocity): Velocity {
        val isThrown = !isDone && !hasScrolled && way >= leastFlick && available.y > 0f && available.y >= leastThrow
        val isTaken = isDone || way > 0f
        hasScrolled = false
        if (isThrown) closes() else if (!isDone) settles()
        isDone = false
        return if (isTaken) available else Velocity.Zero
    }

    private fun goes(by: Float) {
        settling?.cancel()
        way += by
    }

    /** The list goes back to its place. */
    fun settles() {
        settling?.cancel()
        if (way > 0f) settling = scope.launch { animate(way, 0f) { now, _ -> way = now } }
    }
}
