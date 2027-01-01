package io.cortexkit.alfonso.written

import android.graphics.PointF
import android.graphics.RectF
import android.text.TextPaint
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.scrollable
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.PointerEventTimeoutCancellationException
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.core.graphics.withClip
import androidx.core.graphics.withTranslation
import io.cortexkit.alfonso.ui.Colors as Look
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.ReadingWords
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** What a line stands on, over the whole width of the page. */
enum class LineGround {
    None,

    /** The passage of a note reaches over it. */
    Noted,

    /** It's new in this version. */
    New,

    /** It's gone in this version, and struck through. */
    Gone,
}

/** Where a person is in a [FileList]. Android can make the page anew, and it stays there. */
@Stable
class FilePlace internal constructor(internal val list: LazyListState, sideways: Float) {
    internal var sideways by mutableFloatStateOf(sideways)
    internal var width by mutableIntStateOf(0)

    /** How wide the text is with everything beside it. */
    internal var whole: () -> Int = { 0 }
    internal val moves = ScrollableState { by ->
        val before = this.sideways
        this.sideways = (before - by).coerceIn(0f, maxOf(0, whole() - width).toFloat())
        before - this.sideways
    }

    /** Nothing of the list lies above what is in sight. */
    val isAtBeginning: Boolean get() = !list.canScrollBackward

    /** Brings something into sight that has just come above everything else. Not while a finger moves the page. */
    suspend fun glidesToBeginning() {
        if (!list.isScrollInProgress) list.animateScrollToItem(0)
    }

    internal companion object {
        val Saver = listSaver<FilePlace, Any>(
            { listOf(it.list.firstVisibleItemIndex, it.list.firstVisibleItemScrollOffset, it.sideways) },
            { FilePlace(LazyListState(it[0] as Int, it[1] as Int), it[2] as Float) },
        )
    }
}

/**
 * @param about what the page is about. With another one it begins at [row].
 * @param row the row of the list to begin at: that of the line that a link has named, less a few so that something is seen above it.
 */
@Composable
fun rememberFilePlace(about: Any?, row: Int = 0): FilePlace = rememberSaveable(about, saver = FilePlace.Saver) { FilePlace(LazyListState(maxOf(0, row)), 0f) }

/** How many lines of a [FileList] stand in this height, those that are only half there not counted. */
@Composable
fun linesIn(height: Dp): Int {
    val letters = rememberLetters()
    val line = remember(letters) { LineSizes(letters, 1, false).line }
    return with(LocalDensity.current) { (height.toPx() / line).toInt() }
}

/**
 * A file, line by line: numbers at the left that stay where they are, and lines that never break and move sideways together. Every line is equally high, so
 * the end of a file of 5 MB is as near as that of one of five lines, and nothing jumps when lines come.
 *
 * @param section the lines that can be shown. Others lie before and behind them, see [above] and [below].
 * @param named the line that a link has named. It stands on amber for a moment.
 * @param staysNamed it's marked for as long as the page is open, because the page is about that line.
 * @param isChange the lines are those of a change, with + and − before them.
 * @param onNeeds asks for lines that will be seen soon and that [lines] doesn't have yet. It gets the number of the first of them.
 * @param on what is marked and tinted, from [rememberWordsOnPage]. The number of a line is that of its block.
 * @param beside what stands before the number of a line in which a [Tint] begins, such as the number of a note. It gets the key of the first of them.
 * @param room what has to stay free around the list.
 * @param above and [below] what stands before the first and behind the last line, as pieces of the list. [headCount] is how many [above] has.
 */
@Composable
fun FileList(
    lines: SourceLines, section: LongRange, place: FilePlace, room: PaddingValues, onNeeds: (Long) -> Unit, named: Long? = null, isChange: Boolean = false,
    on: WordsOnPage = rememberWordsOnPage(), beside: @Composable (key: Any) -> Unit = {}, headCount: Int = 0, staysNamed: Boolean = false, above: LazyListScope.() -> Unit = {}, below: LazyListScope.() -> Unit = {},
) {
    val letters = rememberLetters()
    val lineRoom = remember(letters) { LineRoom(letters, null) }
    val begins = remember(on.tints) { on.tints.groupBy { it.key }.values.map { it.first() }.asReversed().associateBy { it.from.block } }
    val sizes = remember(letters, section.last, begins.isEmpty()) { LineSizes(letters, section.last, begins.isNotEmpty()) }
    val fades = remember(named) { Animatable(if (named == null) 0f else 1f) }
    if (named != null && !staysNamed) LaunchedEffect(named) {
        delay(NAMED_FOR)
        fades.animateTo(0f, tween(600))
    }
    if (section.isEmpty()) return
    fun numberAt(row: Int) = section.first + row - headCount
    val needs by rememberUpdatedState(onNeeds)
    SideEffect { place.whole = { sizes.text + lines.widest + sizes.end } }
    val hasCome by remember(lines) { derivedStateOf { lines.came > 0 } }
    remember(lines, lineRoom, hasCome) {
        val first = numberAt(place.list.firstVisibleItemIndex).coerceAtLeast(section.first)
        // The end of a short file can lie below the place at which it's to begin. Then the lines above are seen, too.
        lines.also { it.begins(maxOf(section.first, first - ON_FIRST)..minOf(section.last, first + ON_FIRST), lineRoom) }
    }
    LaunchedEffect(lines, lineRoom, section, headCount) {
        val asked = ArrayList<LongRange>()
        var came = -1L
        snapshotFlow {
            val seen = place.list.layoutInfo.visibleItemsInfo
            val first = seen.firstOrNull()?.index ?: 0
            Triple(numberAt(first).coerceIn(section), numberAt(seen.lastOrNull()?.index ?: first).coerceIn(section), lines.came)
        }.collect { (first, last, now) ->
            if (now != came) {
                came = now
                asked.clear()
            }
            val near = maxOf(section.first, first - NEAR)..minOf(section.last, last + NEAR)
            val missing = near.firstOrNull { number -> !lines.has(number) && asked.none { number in it } }
            if (missing != null) {
                asked += missing until missing + COMES
                needs(missing)
            }
            lines.measures(near, lineRoom)
        }
    }
    LaunchedEffect(lines, on) { snapshotFlow { lines.came }.collect { on.marking.follows(lines) } }
    LaunchedEffect(place, on) { snapshotFlow { place.sideways }.collect { on.hands?.moved() } }
    val look = colors
    val density = LocalDensity.current
    val height = with(density) { sizes.line.toDp() }
    LazyColumn(
        Modifier.fillMaxSize().clipToBounds().onSizeChanged { place.width = it.width }
            .touchedLines(on) { at -> lineAt(at, place, lines, sizes) { numberAt(it) } }.scrollable(place.moves, Orientation.Horizontal),
        place.list, room,
    ) {
        above()
        items((section.last - section.first + 1).toInt(), { section.first + it }, { LINE }) { row ->
            val number = section.first + row
            Box(Modifier.fillMaxWidth().height(height), Alignment.CenterStart) {
                Spacer(
                    Modifier.fillMaxSize().then(Modifier.marked(on, lines, number) { sizes.text - place.sideways }).drawBehind {
                        on.seesMarks()
                        val line = lines.shown(number)
                        val change = if (isChange) changeOf(lines.line(number)?.text) else LineGround.None
                        if (number == named && fades.value > 0f) drawRect(if (staysNamed) look.chosen else look.wash, alpha = fades.value)
                        ground(change, look)
                        line(number, line, sizes, place.sideways, on, letters)
                    }.semantics {
                        val its = lines.line(number)
                        text = AnnotatedString(listOfNotNull(letters.texts.write(ReadingWords.line(number)), its?.text?.trim()?.ifEmpty { null }).joinToString(", "))
                        val actions = ArrayList<CustomAccessibilityAction>()
                        for (tint in on.tints) if (tint.from.block == number && tint.says != null) actions += CustomAccessibilityAction(letters.texts.write(tint.says)) {
                            on.onTint(tint.key)
                            true
                        }
                        if (!its?.text.isNullOrBlank()) actions += CustomAccessibilityAction(letters.string(R.string.written_mark)) {
                            val isMarked = on.hands?.begin(Spot(number, 0, 0)) == true
                            if (isMarked) on.hands?.lifts()
                            isMarked
                        }
                        if (actions.isNotEmpty()) customActions = actions
                    },
                )
                begins[number]?.let { Box(Modifier.padding(start = 6.dp)) { beside(it.key) } }
            }
        }
        below()
    }
}

internal fun DrawScope.ground(ground: LineGround, look: Look) {
    val color = when (ground) {
        LineGround.None -> return
        LineGround.Noted -> look.wash
        LineGround.New -> look.moss.copy(alpha = 0.17f)
        LineGround.Gone -> look.brick.copy(alpha = 0.12f)
    }
    drawRect(color)
}

/** What a line of a change is, by its first sign. The names of the two files stand behind three of them and are none. */
private fun changeOf(text: String?): LineGround = when {
    text == null || text.startsWith("+++ ") || text.startsWith("--- ") -> LineGround.None
    text.startsWith('+') -> LineGround.New
    text.startsWith('-') -> LineGround.Gone
    else -> LineGround.None
}

private fun DrawScope.line(number: Long, line: MeasuredLine?, sizes: LineSizes, sideways: Float, on: WordsOnPage, letters: Letters) = drawIntoCanvas {
    val canvas = it.nativeCanvas
    val said = number.toString()
    canvas.drawText(said, sizes.numbersEnd - sizes.numbers.paint.measureText(said), (sizes.numbers.baseline + (size.height - sizes.numbers.line) / 2), sizes.numbers.paint)
    if (line == null) return@drawIntoCanvas
    // What moves sideways goes on below the numbers and is cut off before it reaches them.
    canvas.withClip((sizes.numbersEnd + letters.dp(6f)).toFloat(), 0f, size.width, size.height) {
        translate(sizes.text - sideways, 0f)
        line.drawn.draw(this, number, around = on)
        if (line.of.missing > 0) drawText("…", line.width.toFloat(), sizes.numbers.baseline.toFloat(), sizes.numbers.paint)
    }
}

/** The nearest letter to a place of the list. Null beside the lines. */
private fun lineAt(at: Offset, place: FilePlace, lines: SourceLines, sizes: LineSizes, numberAt: (Int) -> Long): Pair<Long, Found.Words>? {
    val row = place.list.layoutInfo.visibleItemsInfo.firstOrNull { it.contentType == LINE && at.y >= it.offset && at.y < it.offset + it.size } ?: return null
    val number = numberAt(row.index)
    if (at.x < sizes.numbersEnd) return null
    return lines.shown(number)?.drawn?.letterAt(at.x - sizes.text + place.sideways, at.y - row.offset, number, Around.Nothing)?.let { number to it }
}

/**
 * A long press marks a word, and a tap on a tint is heard. As in [touched], for a list in which the lines are no blocks of a [Laid].
 *
 * @param onTap what any other tap does. Null for nothing.
 */
@Composable
internal fun Modifier.touchedLines(on: WordsOnPage, onTap: (() -> Unit)? = null, at: (Offset) -> Pair<Long, Found.Words>?): Modifier {
    val finds by rememberUpdatedState(at)
    val taps by rememberUpdatedState(onTap)
    val coordinates = remember { arrayOfNulls<LayoutCoordinates>(1) }
    return onGloballyPositioned { coordinates[0] = it }.pointerInput(on) {
        fun inRoot(at: Offset) = coordinates[0]?.takeIf { it.isAttached }?.localToRoot(at) ?: at
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false)
            val marked = MarkingOnScreen.now
            val up = try {
                withTimeout(viewConfiguration.longPressTimeoutMillis) { waitForUpOrCancellation() }
            } catch (_: PointerEventTimeoutCancellationException) {
                val hands = on.hands ?: return@awaitEachGesture
                val finger = inRoot(down.position)
                if (finds(down.position) == null || !hands.begin(finger.x, finger.y)) return@awaitEachGesture
                untilLifted { now -> if ((now - down.position).getDistance() > viewConfiguration.touchSlop) inRoot(now).let { hands.reaches(it.x, it.y) } }
                hands.lifts()
                return@awaitEachGesture
            } ?: return@awaitEachGesture
            if (up.isConsumed) return@awaitEachGesture
            if (marked != null) {
                up.consume()
                return@awaitEachGesture marked.marking.clear()
            }
            val tint = finds(down.position)?.let { (number, found) -> on.tintAt(number, found) }?.takeIf { it.says != null || taps == null }
            if (tint == null && taps == null) return@awaitEachGesture
            up.consume()
            if (tint != null) on.onTint(tint.key) else taps?.invoke()
        }
    }
}

/** Tells the handles where this line is. @param left where its text begins in the row, and [above] how far below its upper edge. */
@Composable
internal fun Modifier.marked(on: WordsOnPage, lines: SourceLines, number: Long, above: Int = 0, left: () -> Float): Modifier {
    val brings = remember { BringIntoViewRequester() }
    val scope = rememberCoroutineScope()
    val part = remember(on, lines, number, above) { LinePart(lines, number, above, left, brings, scope) }
    DisposableEffect(part) {
        on.hands?.shows(part, part)
        onDispose { on.hands?.hides(part) }
    }
    return bringIntoViewRequester(brings).onGloballyPositioned {
        part.coordinates = it
        on.hands?.moved()
    }
}

private class LinePart(
    private val lines: SourceLines, override val number: Long, private val above: Int, private val left: () -> Float, private val brings: BringIntoViewRequester, private val scope: CoroutineScope,
) : PartOnScreen {
    var coordinates: LayoutCoordinates? = null
    private val its get() = coordinates?.takeIf { it.isAttached }

    override val drawn get() = lines.drawn(number)
    override val from get() = 0
    override val to get() = drawn?.height ?: 0
    override fun corner() = its?.positionInRoot()?.let { PointF(it.x + left(), it.y + above) }
    override fun seen() = its?.boundsInRoot()?.let { RectF(it.left, it.top, it.right, it.bottom) }
    override fun bring(height: Float) {
        scope.launch { brings.bringIntoView(Rect(0f, height, 1f, height + 1f)) }
    }
}

/**
 * One line of an earlier version, for a list. It breaks at the edge, because here somebody reads what has become of their words.
 *
 * @param key by which [lines] has it. It's no number of a line: a line that is gone and one that is new can have the same number.
 * @param number what stands beside it.
 * @param last the highest number in the list, so that all of them end at one place.
 * @param beside what stands at the left edge in place of the sign: the number of a note.
 */
@Composable
fun BrokenLine(lines: SourceLines, key: Long, number: Long, last: Long, ground: LineGround, beside: (@Composable () -> Unit)? = null) {
    val letters = rememberLetters()
    val sizes = remember(letters, last) { VersionSizes(letters, last) }
    val look = colors
    Box(
        Modifier.fillMaxWidth().layout { inside, constraints ->
            val line = lines.now(key, LineRoom(letters, maxOf(1, constraints.maxWidth - sizes.text - sizes.end)))
            val high = (line?.height ?: sizes.line) + 2 * sizes.above
            val placed = inside.measure(constraints.copy(minHeight = high, maxHeight = high))
            layout(placed.width, high) { placed.place(0, 0) }
        }.drawBehind {
            ground(ground, look)
            drawIntoCanvas {
                val canvas = it.nativeCanvas
                val line = lines.shown(key)
                val said = number.toString()
                val y = (sizes.above + sizes.numbers.baseline).toFloat()
                canvas.drawText(said, sizes.numbersEnd - sizes.numbers.paint.measureText(said), y, sizes.numbers.paint)
                val sign = if (ground == LineGround.New) "+" else if (ground == LineGround.Gone) "−" else null
                if (sign != null) {
                    val pen = sizes.pen.apply { color = (if (ground == LineGround.New) look.moss else look.brick).toArgb() }
                    canvas.drawText(sign, (sizes.sign - pen.measureText(sign)) / 2, y, pen)
                }
                if (line == null) return@drawIntoCanvas
                canvas.withTranslation(sizes.text.toFloat(), sizes.above.toFloat()) {
                    // What is gone is paler than what is there.
                    val pale = if (ground == LineGround.Gone) saveLayerAlpha(0f, 0f, line.width.toFloat(), line.height.toFloat(), 178) else null
                    line.drawn.draw(this, key)
                    if (pale != null) restoreToCount(pale)
                    if (ground == LineGround.Gone) line.areas(0, line.of.text.length) { area ->
                        Pens.fill.color = look.soft.toArgb()
                        val middle = area.top + (area.bottom - area.top) * 0.55f
                        drawRect(area.left, middle, area.right, middle + letters.dp(1f), Pens.fill)
                    }
                }
            }
        }.semantics {
            val its = lines.line(key)?.text?.trim()?.ifEmpty { null }
            val what = when (ground) {
                LineGround.New -> ReadingWords.lineIsNew(number)
                LineGround.Gone -> ReadingWords.lineIsGone(number)
                LineGround.None, LineGround.Noted -> ReadingWords.line(number)
            }
            text = AnnotatedString(listOfNotNull(letters.texts.write(what), its).joinToString(", "))
        },
    ) { if (beside != null) Box(Modifier.padding(start = 3.dp, top = 2.dp)) { beside() } }
}

/** As in [LineSizes], for lines that break. */
private class VersionSizes(letters: Letters, last: Long) {
    val numbers = numbersOf(letters)
    val line = letters.types(MeasuredLine.KIND).code.line
    val sign = letters.dp(20f)
    val numbersEnd = sign + maxOf(letters.dp(28f), letters.dp(4f) + (numbers.paint.measureText("0") * last.toString().length).roundToIntUp())
    val text = numbersEnd + letters.dp(11f)
    val end = letters.dp(14f)
    val above = letters.dp(2f)

    /** For the signs of what is new and what is gone. */
    val pen = TextPaint(letters.types(MeasuredLine.KIND).code.paint).apply { isFakeBoldText = true }

    private fun Float.roundToIntUp() = kotlin.math.ceil(this).toInt()
}

private const val LINE = "line"

/** How long the line that a link has named stays marked. */
private const val NAMED_FOR = 3_000L

/** So many lines beyond those that are seen are asked for and measured. */
internal const val NEAR = 100L

/** So many lines the core gives at a time at most. */
internal const val COMES = 200L

/** So many lines a screen has at most, with the smallest letters on a large tablet. */
internal const val ON_FIRST = 80
