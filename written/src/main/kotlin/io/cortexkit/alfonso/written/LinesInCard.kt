package io.cortexkit.alfonso.written

import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.scrollable
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import androidx.core.graphics.withClip
import io.cortexkit.alfonso.ui.CardPiece
import io.cortexkit.alfonso.ui.Ground
import io.cortexkit.alfonso.ui.StandsClose
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.ReadingWords
import kotlin.math.ceil
import kotlin.math.roundToInt

// Lines of a text in a card among other things of a page: what a command prints, the changed lines of a file. As in a FileList they never break and move
// sideways together, each is equally high, and only those near the ones that are seen are held and measured. The page puts them into its own list.

/**
 * One text in a card, and how far its lines are moved to the side.
 *
 * @property lines the lines of the text that are here already.
 */
@Stable
class LinesInCard internal constructor(val lines: SourceLines, sideways: Float) {
    internal var sideways by mutableFloatStateOf(sideways)
    internal var width by mutableIntStateOf(0)
    internal var whole: () -> Int = { 0 }
    internal val moves = ScrollableState { by ->
        val before = this.sideways
        this.sideways = (before - by).coerceIn(0f, maxOf(0, whole() - width).toFloat())
        before - this.sideways
    }

    /** The lines that the list has made. Those in sight are among them, and one or two beside them. */
    private val made = java.util.TreeSet<Long>()
    internal var seen: LongRange by mutableStateOf(LongRange.EMPTY)
        private set

    internal fun comes(number: Long) {
        made += number
        seen = made.first()..made.last()
    }

    internal fun goes(number: Long) {
        made -= number
        if (made.isNotEmpty()) seen = made.first()..made.last()
    }
}

/** @param about which text it is. Another one begins at its left side again. */
@Composable
fun rememberLinesInCard(about: Any?, lines: SourceLines): LinesInCard {
    val its = rememberSaveable(about, saver = Saver<LinesInCard, Float>({ it.sideways }, { LinesInCard(lines, it) })) { LinesInCard(lines, 0f) }
    // After Android has made the page anew it has the lines of before.
    return if (its.lines === lines) its else remember(lines) { LinesInCard(lines, its.sideways) }
}

/**
 * Asks for lines of the text that will be seen soon, and measures them away from the main thread. Once for each text that is on the page, beside the list.
 *
 * @param section the lines that the text has.
 * @param from near which line the page begins: its first one, or its last one for a page that begins at the end.
 */
@Composable
fun BringsLines(its: LinesInCard, section: LongRange, from: Long = section.first, onNeeds: (Long) -> Unit) {
    val letters = rememberLetters()
    val room = remember(letters) { LineRoom(letters, null) }
    val lines = its.lines
    val now by rememberUpdatedState(section)
    val needs by rememberUpdatedState(onNeeds)
    // The page waits a moment for the first ones, so that it doesn't begin empty.
    remember(lines, room) { lines.also { it.begins(maxOf(section.first, from - ON_FIRST)..minOf(section.last, from + ON_FIRST), room) } }
    LaunchedEffect(its, room) {
        val asked = ArrayList<LongRange>()
        snapshotFlow { Triple(its.seen, now, lines.came) }.collect { (seen, all, _) ->
            if (all.isEmpty() || seen.isEmpty()) return@collect
            asked.removeAll { lines.has(it.first) }
            val near = maxOf(all.first, seen.first - NEAR)..minOf(all.last, seen.last + NEAR)
            val missing = near.firstOrNull { number -> !lines.has(number) && asked.none { number in it } }
            if (missing != null) {
                asked += missing until missing + COMES
                needs(missing)
            }
            lines.measures(near, room)
        }
    }
}

/** Measures these lines away from the main thread, for a page that shows them only when they are ready. Otherwise the end of a running output would blink. */
suspend fun SourceLines.areReady(range: LongRange, letters: Letters) = measures(range, LineRoom(letters, null))

/** What stands before a line in a card. */
@Immutable
sealed interface BeforeLine {
    data object Nothing : BeforeLine

    /** Its number. @property last the highest one in the text, so that all of them end at one place. */
    data class Number(val number: Long?, val last: Long) : BeforeLine

    /** For a line of a change: its number in the old file and in the new one. */
    data class OldAndNew(val old: Long?, val new: Long?, val last: Long) : BeforeLine
}

/**
 * One line of the text, as a piece of a card.
 *
 * @param on what is marked in the text, from [rememberWordsOnPage]. One for each text.
 * @param onTap what a tap on the line opens. A long press still marks its words.
 * @param stand the ground that the card has, and [isInside] whether it lies inside of another card.
 */
@Composable
fun LineInCard(
    its: LinesInCard, number: Long, on: WordsOnPage, isFirst: Boolean, isLast: Boolean, before: BeforeLine = BeforeLine.Nothing, ground: LineGround = LineGround.None, stand: Ground = Ground.Card,
    isInside: Boolean = false, onTap: (() -> Unit)? = null,
) {
    DisposableEffect(its, number) {
        its.comes(number)
        onDispose { its.goes(number) }
    }
    val letters = rememberLetters()
    val sizes = remember(letters, before.columns, before.last) { InCard(letters, before) }
    val lines = its.lines
    SideEffect {
        its.whole = { sizes.text + lines.widest + sizes.end }
        // Without its text the marking finds no word below a long press.
        on.marking.follows(lines)
    }
    val look = colors
    val above = if (isFirst) sizes.edge else 0
    val below = if (isLast) sizes.edge else 0
    val height = with(LocalDensity.current) { (sizes.line + above + below).toDp() }
    var isPressed by remember { mutableStateOf(false) }
    val opens by rememberUpdatedState(onTap)
    CardPiece(isFirst, isLast, stand, isInside) {
        Spacer(
            Modifier.fillMaxWidth().height(height).onSizeChanged { its.width = it.width }
                .touchedLines(on, onTap) { at -> lines.shown(number)?.drawn?.letterAt(at.x - sizes.text + its.sideways, at.y - above, number, Around.Nothing)?.let { number to it } }
                .then(if (onTap == null) Modifier else Modifier.pointerInput(Unit) { showsPress { isPressed = it } })
                .scrollable(its.moves, Orientation.Horizontal)
                .then(Modifier.marked(on, lines, number, above) { sizes.text - its.sideways })
                .drawBehind {
                    on.seesMarks()
                    if (isPressed) cornered(isFirst, isLast, sizes.corner.toFloat()) { drawRect(look.chosen) }
                    if (ground != LineGround.None) cornered(isFirst, isLast, sizes.corner.toFloat()) {
                        clip(above.toFloat(), size.height - below) { ground(ground, look) }
                    }
                    line(number, lines.shown(number), sizes, above, its.sideways, before, on, letters)
                }.says(lines, number, before, ground, on, letters, if (onTap == null) null else ({ opens?.invoke() })),
        )
    }
}

private fun DrawScope.clip(top: Float, bottom: Float, does: DrawScope.() -> Unit) {
    val canvas = drawContext.canvas
    canvas.save()
    canvas.clipRect(0f, top, size.width, bottom)
    does()
    canvas.restore()
}

/** Says while a finger is on it, once it's clear that the finger isn't moving the page. */
private suspend fun PointerInputScope.showsPress(says: (Boolean) -> Unit) = awaitEachGesture {
    awaitFirstDown(requireUnconsumed = false)
    try {
        val isOver = withTimeoutOrNull(SHOWS_PRESS) {
            waitForUpOrCancellation()
            true
        }
        if (isOver == null) {
            says(true)
            waitForUpOrCancellation()
        }
    } finally {
        says(false)
    }
}

/** As long as Android waits before it shows a press in a list. */
private const val SHOWS_PRESS = 100L

/** Keeps a color inside of the round corners of the first and the last line. */
private fun DrawScope.cornered(isFirst: Boolean, isLast: Boolean, corner: Float, does: DrawScope.() -> Unit) {
    if (!isFirst && !isLast) return does()
    val above = if (isFirst) CornerRadius(corner) else CornerRadius.Zero
    val below = if (isLast) CornerRadius(corner) else CornerRadius.Zero
    clipPath(Path().apply { addRoundRect(RoundRect(Rect(0f, 0f, size.width, size.height), above, above, below, below)) }) { does() }
}

private fun DrawScope.line(number: Long, line: MeasuredLine?, sizes: InCard, above: Int, sideways: Float, before: BeforeLine, on: WordsOnPage, letters: Letters) = drawIntoCanvas {
    val canvas = it.nativeCanvas
    val pen = sizes.numbers.paint
    val y = (above + sizes.numbers.baseline).toFloat()
    fun number(number: Long?, column: Int) {
        val said = number?.toString() ?: return
        canvas.drawText(said, sizes.edgeOfNumbers + (column + 1) * sizes.column + column * sizes.gap - pen.measureText(said), y, pen)
    }
    when (before) {
        BeforeLine.Nothing -> Unit
        is BeforeLine.Number -> number(before.number, 0)
        is BeforeLine.OldAndNew -> {
            number(before.old, 0)
            number(before.new, 1)
        }
    }
    if (line == null) return@drawIntoCanvas
    // What moves sideways goes on up to the edge of the card, and below the numbers it's cut off.
    canvas.withClip(sizes.clip.toFloat(), 0f, size.width - letters.hair, size.height) {
        translate(sizes.text - sideways, above.toFloat())
        line.drawn.draw(this, number, around = on)
        ReadingWords.cut(line.of.missing)?.let { said -> drawText("… ${letters.texts.write(said)}", line.width.toFloat(), sizes.numbers.baseline.toFloat(), pen) }
    }
}

/** What TalkBack says of a line. */
private fun Modifier.says(
    lines: SourceLines, number: Long, before: BeforeLine, ground: LineGround, on: WordsOnPage, letters: Letters, onTap: (() -> Unit)?,
): Modifier {
    // Read here as well, so that TalkBack hears of a line that comes later.
    val its = lines.shown(number)?.of ?: lines.line(number)
    val words = its?.text?.trim()?.ifEmpty { null }
    val beside = when (before) {
        BeforeLine.Nothing -> null
        is BeforeLine.Number -> before.number?.let(ReadingWords::line)
        is BeforeLine.OldAndNew -> when (ground) {
            LineGround.New -> ReadingWords.lineIsNew(before.new)
            LineGround.Gone -> ReadingWords.lineIsGone(before.old)
            LineGround.None, LineGround.Noted -> (before.new ?: before.old)?.let(ReadingWords::line)
        }
    }
    val said = listOfNotNull(beside?.let(letters.texts::write), words, its?.let { ReadingWords.cut(it.missing) }?.let(letters.texts::write)).joinToString(", ")
    if (said.isEmpty()) return clearAndSetSemantics {}
    return semantics {
        text = AnnotatedString(said)
        if (onTap != null) {
            onClick(letters.string(R.string.written_open)) {
                onTap()
                true
            }
            this[StandsClose] = true
        }
        if (words != null) customActions = listOf(
            CustomAccessibilityAction(letters.string(R.string.written_mark)) {
                val isMarked = on.hands?.begin(Spot(number, 0, 0)) == true
                if (isMarked) on.hands?.lifts()
                isMarked
            },
        )
    }
}

private val BeforeLine.columns get() = when (this) {
    BeforeLine.Nothing -> 0
    is BeforeLine.Number -> 1
    is BeforeLine.OldAndNew -> 2
}

private val BeforeLine.last get() = when (this) {
    BeforeLine.Nothing -> 0
    is BeforeLine.Number -> last
    is BeforeLine.OldAndNew -> last
}

/** How a line is laid out in a card. All in pixels. */
private class InCard(letters: Letters, before: BeforeLine) {
    val numbers = numbersOf(letters)
    val line = letters.types(MeasuredLine.KIND).code.line
    val corner = letters.dp(18f)

    /** The room above the first line and below the last one. */
    val edge = letters.dp(11f)
    val end = letters.dp(14f)
    val edgeOfNumbers = letters.dp(12f)
    val gap = letters.dp(9f)
    val column = maxOf(letters.dp(14f), ceil(numbers.paint.measureText("0") * before.last.toString().length).roundToInt())

    /** Where the text begins. */
    val text = if (before.columns == 0) letters.dp(14f) else edgeOfNumbers + before.columns * column + (before.columns - 1) * gap + letters.dp(11f)
    val clip = if (before.columns == 0) letters.hair else text - letters.dp(5f)
}
