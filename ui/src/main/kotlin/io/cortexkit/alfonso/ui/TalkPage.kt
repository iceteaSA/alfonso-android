package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListItemInfo
import androidx.compose.foundation.lazy.LazyListLayoutInfo
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.currentStateAsState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlin.math.abs

/** A row, and how far its lower edge lies below the lower edge of what can be seen, in pixels. */
internal class ReadAt(val key: String, val below: Int)

/**
 * What of a talk can be seen just now.
 *
 * @property first the key of the uppermost row of which something is in sight, and [last] of the lowest one.
 * @property top how far the upper edge of [first] lies below that of the talk, in pixels. Less than nothing when it's scrolled out of sight.
 */
class SeenRows(val first: String, val top: Int, val last: String)

/**
 * Where somebody reads in a talk. **It never moves by itself.** Rows that come in above or below it, and rows that go, change nothing at the
 * place that the person sees. There are two exceptions: whoever is at the newest row stays there, and [toNewest] and [goTo] lead elsewhere because
 * the person wants it.
 *
 * All places of rows count from the oldest one, as in the list that the page was given.
 *
 * @param isCalm for a talk in which rows grow while somebody reads them, see [rememberTalk].
 */
@Stable
class TalkState internal constructor(private var left: ReadAt?, private val isCalm: Boolean = false) {
    internal val list = LazyListState()
    internal var scope: CoroutineScope? = null

    /** So many pixels the newest row may be away and is still in sight. */
    internal var near = 0

    /** How much of a row has to stand below the bar at the top so that somebody can read of it: a line, the edge of its bubble and the distance to the next row. */
    internal var aLine = 0

    /** A finger is on the talk, whether it moves or not. */
    internal var isTouched by mutableStateOf(false)
    private var rows: List<Any> = emptyList()
    private var keyOf: (Int) -> String = { "" }
    private var heightOf: (Int) -> Int = { -1 }

    /** The place that the page goes to with its next rows, or as soon as it has any. */
    private var goal: Pair<String, Int>? = null

    /** The row whose upper edge stays where it is with the next change, wherever the page stands. */
    private var kept: String? = null

    /** False while the page is on its way to the place where it opens. Nobody has to see how it gets there. */
    internal var isPlaced by mutableStateOf(true)
        private set

    /** The person has moved the page since it was opened or was sent somewhere, so nothing else may do it any more. */
    var isMoved = false
        internal set

    /**
     * Another number each time that the person has begun to move the page: with a finger, or in another way that Android has for it, such as TalkBack's.
     * What the page does by itself, and [toNewest] and [goTo], don't count.
     */
    var moves by mutableIntStateOf(0)
        internal set

    /** So many movements of the page itself are under way. */
    private var ownMoves by mutableIntStateOf(0)
    internal val isMovedByPerson: Boolean get() = list.isScrollInProgress && ownMoves == 0

    /** Another number for each other list. */
    internal var number by mutableIntStateOf(0)
        private set

    /** The page is on its way to a row that has just come in below. */
    private var isFollowing by mutableStateOf(false)

    /** The last row is the newest one that there is. */
    private var isWhole = true

    /** One more has come in while the page was on its way. */
    private var followsAgain = false

    /** The way to the rows that have just come in below. */
    private var following: Job? = null

    /** The end of the newest row is in sight. */
    val isAtNewest: Boolean get() = list.firstVisibleItemIndex == 0 && list.firstVisibleItemScrollOffset <= near

    /** The end of the newest row is out of sight, so the page has to offer the way there. */
    val isAway: Boolean by derivedStateOf { !isAtNewest && !isFollowing && list.layoutInfo.totalItemsCount > 0 }

    /** The places of the rows of which something is in sight. Empty until they were measured. */
    val inSight: IntRange by derivedStateOf {
        val now = list.layoutInfo
        val seen = now.visibleItemsInfo
        if (seen.isEmpty()) IntRange.EMPTY else now.totalItemsCount - 1 - seen.last().index..now.totalItemsCount - 1 - seen.first().index
    }

    /** The places of the rows whose end is in sight, while nothing moves and nothing touches the page. A row that goes on below isn't read yet. */
    internal fun rests(isCovered: Boolean): Pair<Int, IntRange>? {
        if (isTouched || list.isScrollInProgress || isCovered) return null
        val now = list.layoutInfo
        val ended = now.visibleItemsInfo.filter { it.offset >= -near }
        if (ended.isEmpty()) return null
        return number to (now.totalItemsCount - 1 - ended.last().index..now.totalItemsCount - 1 - ended.first().index)
    }

    /**
     * What can be seen. Null until the rows were measured. It's no state: who wants to hear of each change asks for [inSight] beside it.
     *
     * @param counts whether this row can be [SeenRows.first]. A line between two rows, such as the one of a day, comes and goes with them, so no place can be named by it.
     */
    fun seen(counts: (key: String) -> Boolean = { true }): SeenRows? {
        val now = list.layoutInfo
        val first = now.visibleItemsInfo.let { all -> all.lastOrNull { counts(it.key as String) } ?: all.lastOrNull() } ?: return null
        return SeenRows(first.key as String, heightIn(now) - first.offset - first.size, now.visibleItemsInfo.first().key as String)
    }

    /** From the lower edge of what isn't covered up to the upper one. */
    private fun heightIn(now: LazyListLayoutInfo) = now.viewportEndOffset - now.afterContentPadding

    /** Anything that is scrolled by a finger or runs on after it. */
    val isMoving: Boolean get() = list.isScrollInProgress

    /** The row with this key stays where it is when the next rows come, because the person has just touched it and it unfolds. */
    fun keeps(key: String) {
        kept = key
    }

    /** To the newest row. */
    fun toNewest() {
        isFollowing = true
        launch {
            // The row that is wanted can be one that has just come and isn't measured yet.
            withFrameNanos {}
            itself { list.animateScrollToItem(0) }
        }
    }

    /** To the row with this key, whose upper edge then stands at the top. Nothing happens when there's no such row. */
    fun goTo(key: String) = goTo(key, 2 * near)

    /**
     * The same with its upper edge at another height.
     *
     * @param top how far it lies below the upper edge of the talk then, in pixels, as [SeenRows.top] says it.
     */
    fun goTo(key: String, top: Int) {
        val at = rows.indices.lastOrNull { keyOf(it) == key } ?: return
        // The row can have come in just now, and whoever was at the newest one would be led on to that one a frame later.
        following?.cancel()
        launch {
            val index = rows.lastIndex - at
            itself { list.scrollToItem(index) }
            // Only now is it known how high the row is. Nothing of this is drawn in between.
            val now = list.layoutInfo
            val row = now.visibleItemsInfo.find { it.index == index } ?: return@launch
            itself { list.scrollToItem(index, row.size - (heightIn(now) - top)) }
        }
    }

    /**
     * To be said together with the next rows, before the page has them: it goes to this one as soon as it's there. When these are the first rows, the
     * page opens at that place.
     */
    fun goesTo(key: String, top: Int) {
        goal = key to top
        kept = null
        isMoved = false
    }

    /** The same for the newest row. */
    fun goesToNewest() {
        goal = "" to 0
        kept = null
        isMoved = false
    }

    @IgnorableReturnValue
    private fun launch(does: suspend () -> Unit): Job? {
        val scope = scope ?: return null
        return scope.launch {
            try {
                does()
            } finally {
                isFollowing = false
            }
        }
    }

    private suspend inline fun itself(does: () -> Unit) {
        ownMoves++
        try {
            does()
        } finally {
            ownMoves--
        }
    }

    /**
     * To be said before the list is measured with other rows.
     *
     * Compose looks for the row that it held in the neighborhood of its old place, and otherwise shows whatever is at that place now. So it's
     * helped where many rows have come below, or where the row itself has gone.
     */
    internal fun comes(new: List<Any>, key: (Int) -> String, opensAt: ReadAt?, isWhole: Boolean, height: (Int) -> Int = { -1 }) {
        val wasWhole = this.isWhole
        this.isWhole = isWhole
        if (new === rows) return
        val old = rows
        // A new width has no measured rows for a moment. Keep the last reading position until those rows arrive.
        if (isCalm && new.isEmpty() && old.isNotEmpty()) left = place()
        val heightBefore = heightOf
        val before = rows.size
        val newest = if (before == 0) null else keyOf(before - 1)
        rows = new
        keyOf = key
        heightOf = height
        number++
        if (new.isEmpty()) return
        val goal = goal
        if (goal != null && (goal.first.isEmpty() || new.indices.any { key(it) == goal.first })) {
            this.goal = null
            left = null
            return leaves(goal, isFirst = newest == null)
        }
        if (newest == null) {
            val place = left ?: opensAt ?: return
            left = null
            val at = new.indices.lastOrNull { key(it) == place.key } ?: return
            list.requestScrollToItem(new.lastIndex - at, place.below)
            return
        }
        if (isCalm) return calmly(old, heightBefore, newest!!)
        // Whoever was at the end of what had been read so far goes on reading there, and doesn't want to be led past it.
        val wasAtNewest = wasWhole && (isAtNewest || isFollowing)
        val first = list.firstVisibleItemIndex
        // The lowest row that is still there. The others keep their distance to it.
        val held = list.layoutInfo.visibleItemsInfo.firstNotNullOfOrNull { row -> if (row.index < first) null else indexOf(row.key, row.index)?.let { it to row } } ?: return
        val (index, row) = held
        if (row.index != first || abs(index - row.index) > COMPOSE_FINDS) list.requestScrollToItem(index, -row.offset)
        if (wasAtNewest && index > 0 && key(new.lastIndex) != newest) follows(index)
    }

    private fun leaves(goal: Pair<String, Int>, isFirst: Boolean) {
        if (goal.first.isEmpty()) return list.requestScrollToItem(0)
        if (!isFirst) return goTo(goal.first, goal.second)
        // The row isn't measured yet, so it isn't known where its upper edge will be.
        list.requestScrollToItem(rows.lastIndex - rows.indices.last { keyOf(it) == goal.first })
        isPlaced = false
        val scope = scope ?: return
        scope.launch {
            try {
                goTo(goal.first, goal.second)
                withFrameNanos {}
            } finally {
                isPlaced = true
            }
        }
    }

    /**
     * The next rows for a page that never glides. Whoever is at the newest row stays there, also while a finger lies on the page. For everybody else the
     * uppermost rows in sight stay where they are: that's where they read, and what grows or opens below goes on downward.
     */
    private fun calmly(old: List<Any>, heightBefore: (Int) -> Int, newest: String) {
        val kept = kept
        this.kept = null
        val seen = list.layoutInfo.visibleItemsInfo
        if (kept == null && isAtNewest) {
            // When the newest row is still the same one, Compose stays at its lower end by itself.
            if (keyOf(rows.lastIndex) != newest) list.requestScrollToItem(0)
            return
        }
        fun isSame(index: Int, now: Int) = old.getOrNull(old.lastIndex - index) === rows[rows.lastIndex - now]
        fun held(isFine: (LazyListItemInfo, Int) -> Boolean) = seen.asReversed().firstNotNullOfOrNull { row -> indexOf(row.key, row.index)?.takeIf { isFine(row, it) }?.let { it to row } }
        // Nobody reads a row of which nothing but its lower edge comes out from behind the bar, so that isn't the one that has to stay.
        val height = heightIn(list.layoutInfo) - aLine
        val (index, row) = kept?.let { key -> held { row, _ -> row.key == key } }
            ?: held { row, now -> row.offset < height && isSame(row.index, now) }
            ?: held { row, now -> isSame(row.index, now) } ?: held { _, _ -> true } ?: return
        val lowest = seen.first()
        val lowestNow = indexOf(lowest.key, lowest.index)
        val isAlone = lowestNow != null && index - lowestNow == row.index - lowest.index && abs(lowestNow - lowest.index) <= COMPOSE_FINDS &&
            (lowest.index..row.index).all { isSame(it, it - lowest.index + lowestNow) }
        // Compose keeps the lowest row by itself, and nothing between that one and this one has changed.
        if (isAlone) return
        // A page that runs on after a finger would stand still at once. A line more or less isn't seen while it runs, but another place would be.
        val runs = list.isScrollInProgress && !isTouched
        if (runs && kept == null && lowestNow != null && abs(lowestNow - lowest.index) <= COMPOSE_FINDS) return
        val was = heightBefore(old.lastIndex - row.index)
        val now = heightOf(rows.lastIndex - index)
        val grown = if (was < 0 || now < 0 || isSame(row.index, index)) 0 else now - was
        list.requestScrollToItem(index, grown - row.offset)
    }

    /** The person was at the newest row, and so many have come below it. A few of them glide in, so that nobody loses the line. */
    private fun follows(count: Int) {
        followsAgain = true
        if (isFollowing) return
        isFollowing = true
        following = launch {
            while (followsAgain) {
                followsAgain = false
                // The new rows are measured with this frame.
                withFrameNanos {}
                val from = list.firstVisibleItemIndex to list.firstVisibleItemScrollOffset
                if (isTouched || list.isScrollInProgress) {
                    snapshotFlow { isTouched || list.isScrollInProgress }.first { !it }
                    // The person has gone up meanwhile to read something.
                    if (list.firstVisibleItemIndex > from.first || list.firstVisibleItemIndex == from.first && list.firstVisibleItemScrollOffset > from.second + near) return@launch
                }
                itself { if (count <= GLIDES) list.animateScrollToItem(0) else list.scrollToItem(0) }
            }
        }
    }

    /** The place of a row counted from the newest one, looked for around [near] first, because rows seldom move far. */
    private fun indexOf(key: Any, near: Int): Int? {
        val last = rows.lastIndex
        for (away in 0..maxOf(near, last - near, 0)) {
            if (near + away <= last && keyOf(last - near - away) == key) return near + away
            if (away > 0 && near - away in 0..last && keyOf(last - near + away) == key) return near - away
        }
        return null
    }

    /** Null at the newest row: there the page begins again when it's made anew. */
    internal fun place(): ReadAt? {
        if (isAtNewest) return left
        val row = list.layoutInfo.visibleItemsInfo.find { it.index == list.firstVisibleItemIndex } ?: return left
        return ReadAt(row.key as String, -row.offset)
    }

    internal companion object {
        /** Compose finds a row by its key as long as it has moved by less than a hundred places. */
        const val COMPOSE_FINDS = 60
        const val GLIDES = 3
        fun saver(isCalm: Boolean) = listSaver<TalkState, Any>({ talk -> talk.place()?.let { listOf(it.key, it.below) } ?: emptyList() }) {
            TalkState(if (it.isEmpty()) null else ReadAt(it[0] as String, it[1] as Int), isCalm)
        }
    }
}

/** A reading position can outlive the composition without retaining its rows or the activity. */
@Stable
class TalkPlace {
    internal var at: ReadAt? = null
}

/**
 * @param about which talk it is. Another one begins anew.
 * @param isCalm for a talk whose rows grow and open while somebody reads them, such as a chat. Then nothing glides, and what changes in the middle of the
 *   page moves only what stands below it. In a room only whole posts come in at the end, and there they glide in.
 */
@Composable
fun rememberTalk(about: Any?, isCalm: Boolean = false, retainedPlace: TalkPlace? = null): TalkState {
    val state = rememberSaveable(about, saver = remember(isCalm) { TalkState.saver(isCalm) }) { TalkState(retainedPlace?.at, isCalm) }
    if (retainedPlace != null) LaunchedEffect(state, retainedPlace) {
        snapshotFlow { state.inSight to state.place() }.collect { (seen, at) ->
            if (!seen.isEmpty()) retainedPlace.at = at
        }
    }
    return state
}

/**
 * A page of any length that is read from its newest row upward: a room, a chat. Few rows stand at the top, as on every page.
 *
 * With a [WithBar], the talk goes on behind the bar, and its last line keeps above it, also while the keyboard comes up.
 *
 * @param rows from the oldest to the newest.
 * @param key what a row is known by, while its content changes. Android has to be able to save it, so it's a text.
 * @param sort rows of one sort are built alike. What has gone from sight is then used again for the next one of its sort.
 * @param covered null when nothing is drawn at the foot of the page; then the talk keeps clear of Android's navigation bar itself.
 * @param second a small line below the title.
 * @param opensAt the key of the row at whose lower edge the page opens. Null for the newest one.
 * @param showsBelow so much of what follows is seen below that row.
 * @param isWhole false while there are newer rows than the last one. Then nobody is led to the ones that come in below: they stay where they read.
 * @param under stands still below the bar: why nothing new comes.
 * @param empty stands there while there are no rows.
 * @param centerEmpty centers the empty content above the message bar instead of starting it below the title.
 * @param hasCome false while the core has said nothing about the page. Then there's the bar, and after a moment the wheel.
 * @param over floats over the lower end at the side, such as the way to the newest row.
 * @param bar stands in the place of the usual bar with [title] and [onBack].
 * @param heightOf how high a row is, in pixels, if somebody knows it before it's made, and -1 otherwise. Only a calm page asks for it, see [rememberTalk].
 * @param slide lets a finger pull the rows aside, see [TalkSlide].
 * @param isLow few rows stand at the lower end, as in a chat, and not at the top.
 * @param onRest hears which rows can be read to their end, once the page has stood still for a second with nothing over it and the app in front.
 */
@Composable
fun <T : Any> TalkPage(
    title: Words?, onBack: () -> Unit, back: Words, rows: List<T>, key: (T) -> String, sort: (T) -> Any, covered: Covered?, state: TalkState,
    opensAt: String? = null, actions: (@Composable () -> Unit)? = null, under: (@Composable () -> Unit)? = null, empty: (@Composable () -> Unit)? = null,
    hasCome: Boolean = true, over: (@Composable () -> Unit)? = null, second: Words? = null, showsBelow: Dp = 0.dp, isWhole: Boolean = true,
    onRest: (List<T>) -> Unit = {}, bar: (@Composable () -> Unit)? = null, heightOf: (T) -> Int = { -1 }, slide: TalkSlide? = null, isLow: Boolean = false,
    widest: Dp = WIDEST, centerEmpty: Boolean = false,
    row: @Composable (at: Int, row: T) -> Unit,
) {
    val density = LocalDensity.current
    state.scope = rememberCoroutineScope()
    state.near = with(density) { 8.dp.roundToPx() }
    state.aLine = with(density) { 40.dp.roundToPx() }
    val below = with(density) { showsBelow.roundToPx() }
    SideEffect { state.comes(rows, { key(rows[it]) }, opensAt?.let { ReadAt(it, -below) }, isWhole) { heightOf(rows[it]) } }
    Rests(state, rows, onRest)
    LaunchedEffect(state) { snapshotFlow { state.isMovedByPerson }.collect { if (it) state.moves++ } }
    val paper = colors.paper
    val beside = Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))
    val foot = if (covered == null) Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom)) else Modifier
    val cover = covered ?: remember { Covered() }
    Column(Modifier.fillMaxSize().then(foot)) {
        // Drawn after the talk, because the shadow of its buttons lies on it.
        Column(
            Modifier.zIndex(1f).semantics {
                isTraversalGroup = true
                traversalIndex = -1f
            }.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top)).then(beside),
        ) {
            if (bar != null) bar() else Bar(title, null, onBack, back, isOver = false, actions, second)
            if (under != null) Box(Modifier.fillMaxWidth().wrapContentWidth().widthIn(max = widest).fillMaxWidth()) { under() }
        }
        Box(Modifier.semantics { isTraversalGroup = true }.weight(1f).then(beside)) {
            when {
                !hasCome -> ComesLate()
                rows.isEmpty() && centerEmpty -> Box(Modifier.fillMaxSize().padding(bottom = with(density) { cover.pixels.toDp() }), Alignment.Center) {
                    Box(Modifier.widthIn(max = widest).verticalScroll(rememberScrollState())) { empty?.invoke() }
                }
                rows.isEmpty() -> Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).endsAbove(cover), Alignment.TopCenter) {
                    Box(Modifier.widthIn(max = widest).padding(top = 60.dp)) { empty?.invoke() }
                }
                else -> {
                    val room = remember(cover, density, widest) { AboveBar(cover, density, widest) }
                    LazyColumn(
                        Modifier.fillMaxSize().drawWithContent {
                            if (!state.isPlaced) return@drawWithContent
                            drawContent()
                            // Above the oldest row there's nothing that could fade.
                            if (state.list.canScrollForward) drawRect(Brush.verticalGradient(listOf(paper, paper.copy(alpha = 0f)), 0f, FADE.toPx()), size = Size(size.width, FADE.toPx()))
                        }.then(room.measures).tells(state).then(slide?.touches ?: Modifier),
                        state.list, room, reverseLayout = true, verticalArrangement = if (isLow) Arrangement.Bottom else Arrangement.Top,
                    ) {
                        items(rows.size, { key(rows[rows.lastIndex - it]) }, { sort(rows[rows.lastIndex - it]) }) { index ->
                            // The list is made from its lower end, and TalkBack reads it from above.
                            Box(
                                Modifier.semantics {
                                    isTraversalGroup = true
                                    traversalIndex = -index.toFloat()
                                },
                            ) { row(rows.lastIndex - index, rows[rows.lastIndex - index]) }
                        }
                    }
                }
            }
            if (over != null) {
                Box(
                    Modifier.semantics {
                        isTraversalGroup = true
                        traversalIndex = 1f
                    }.align(Alignment.BottomEnd).offset { IntOffset(0, -cover.pixels) }.padding(end = 12.dp),
                ) { over() }
            }
        }
    }
}

@Composable
private fun <T : Any> Rests(state: TalkState, rows: List<T>, onRest: (List<T>) -> Unit) {
    val overlays = LocalOverlays.current
    val life by LocalLifecycleOwner.current.lifecycle.currentStateAsState()
    val now by rememberUpdatedState(rows)
    val hears by rememberUpdatedState(onRest)
    if (life.isAtLeast(Lifecycle.State.RESUMED)) LaunchedEffect(state, overlays) {
        snapshotFlow { state.rests(overlays.isCovered) }.collectLatest {
            val places = it?.second ?: return@collectLatest
            delay(1_000)
            if (places.last <= now.lastIndex) hears(now.subList(places.first.coerceAtLeast(0), places.last + 1))
        }
    }
}

private fun Modifier.tells(state: TalkState) = pointerInput(state) {
    awaitEachGesture {
        awaitFirstDown(requireUnconsumed = false, PointerEventPass.Initial)
        state.isTouched = true
        var isMoved = false
        try {
            do {
                val event = awaitPointerEvent(PointerEventPass.Final)
                if (!isMoved && state.list.isScrollInProgress) {
                    isMoved = true
                    state.isMoved = true
                }
            } while (event.changes.any { it.pressed })
        } finally {
            state.isTouched = false
        }
    }
}

private fun Modifier.endsAbove(covered: Covered) = layout { content, constraints ->
    val inside = content.measure(constraints)
    layout(inside.width, inside.height + covered.pixels) { inside.place(0, 0) }
}

/**
 * The room around the rows. Below it's what the bar covers, and that's read while the list is measured: so the rows go up with the bar in the same
 * frame when the keyboard comes. At the sides it's what the page has more than [WIDEST], see `InTheMiddle`.
 */
private class AboveBar(private val covered: Covered, private val density: Density, private val widest: Dp) : PaddingValues {
    private var side = 0.dp

    val measures = Modifier.layout { list, constraints ->
        side = ((constraints.maxWidth.toDp() - widest) / 2).coerceAtLeast(0.dp)
        val placed = list.measure(constraints)
        layout(placed.width, placed.height) { placed.place(0, 0) }
    }

    override fun calculateLeftPadding(layoutDirection: LayoutDirection): Dp = side
    override fun calculateRightPadding(layoutDirection: LayoutDirection): Dp = side
    override fun calculateTopPadding() = 4.dp
    override fun calculateBottomPadding() = with(density) { covered.pixels.toDp() } + 6.dp
}
