package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.layout.AlignmentLine
import androidx.compose.ui.layout.FirstBaseline
import androidx.compose.ui.layout.HorizontalAlignmentLine
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measured
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * Two things beside each other with half of the width each. If one of them needs more than that, the first one gets as much as it needs and the second
 * one the rest. If something in them would have to break even then, they stand below each other.
 */
@Composable
internal fun BesideOrBelow(modifier: Modifier, first: @Composable () -> Unit, second: @Composable () -> Unit) {
    Layout({ Box(propagateMinConstraints = true) { first() }; Box(propagateMinConstraints = true) { second() } }, modifier) { measurables, constraints ->
        val gap = 10.dp.roundToPx()
        val room = constraints.maxWidth - gap
        val wanted = measurables.map { it.maxIntrinsicWidth(constraints.maxHeight) }
        val widths = when {
            wanted.max() <= room / 2 -> listOf(room / 2, room - room / 2)
            wanted.sum() <= room -> if (wanted[0] > room / 2) listOf(room - wanted[1], wanted[1]) else listOf(wanted[0], room - wanted[0])
            else -> null
        }
        val both = measurables.mapIndexed { at, one ->
            val width = widths?.get(at) ?: constraints.maxWidth
            one.measure(constraints.copy(minWidth = width, maxWidth = width, minHeight = 0))
        }
        layout(constraints.maxWidth, if (widths != null) both.maxOf { it.height } else both.sumOf { it.height } + gap) {
            both[0].placeRelative(0, 0)
            if (widths != null) both[1].placeRelative(widths[0] + gap, 0) else both[1].placeRelative(0, both[0].height + gap)
        }
    }
}

/** Several things with the same width each, and a line between them, as long as no word has to be torn apart for it. Otherwise one below the other. */
@Composable
internal fun EqualOrBelow(content: @Composable () -> Unit) {
    val line = colors.hairline
    // Where the lines stand. It's found while measuring and read while drawing, which always comes later.
    val between = remember { ArrayList<Float>() }
    val lines = Modifier.fillMaxWidth().drawBehind { for (x in between) drawLine(line, Offset(x, 0f), Offset(x, size.height), 0.75.dp.toPx()) }
    Layout(content, lines) { measurables, constraints ->
        val share = constraints.maxWidth / maxOf(1, measurables.size)
        val fits = measurables.all { it.minIntrinsicWidth(constraints.maxHeight) <= share }
        val width = if (fits) share else constraints.maxWidth
        val all = measurables.map { it.measure(constraints.copy(minWidth = width, maxWidth = width, minHeight = 0)) }
        between.clear()
        if (fits) for (at in 1 until all.size) between += (at * share).toFloat()
        layout(constraints.maxWidth, (if (fits) all.maxOfOrNull { it.height } else all.sumOf { it.height }) ?: 0) {
            var y = 0
            all.forEachIndexed { at, one ->
                one.placeRelative(if (fits) at * share else 0, y)
                if (!fits) y += one.height
            }
        }
    }
}

/**
 * The middle of a button that can have words below it. Whoever puts such a button into one line with something else goes by this and not by the
 * middle of all of it, or the two would no longer stand at one height as soon as the words are there.
 */
internal val MiddleOfButton = HorizontalAlignmentLine { one, other -> minOf(one, other) }

/**
 * Twice as far down as the line that this one shares with what stands beside it: [MiddleOfButton], and the middle of anything else. The half of it is
 * only taken at the end, or something with an odd height would be off by a pixel.
 */
internal val Measured.twiceInLine: Int get() = this[MiddleOfButton].let { if (it == AlignmentLine.Unspecified) measuredHeight else 2 * it }

/** One below the other, and the first one is a button, see [MiddleOfButton]. Unlike a Column, it hands on how wide they have to be at least. */
@Composable
internal fun Below(isAtEnd: Boolean = false, content: @Composable () -> Unit) = Layout(content) { measurables, constraints ->
    val all = measurables.map { it.measure(constraints.copy(minHeight = 0)) }
    val width = maxOf(constraints.minWidth, all.maxOfOrNull { it.width } ?: 0)
    layout(width, all.sumOf { it.height }, mapOf(MiddleOfButton to (all.firstOrNull()?.height ?: 0) / 2)) {
        var y = 0
        for (one in all) {
            one.placeRelative(if (isAtEnd) width - one.width else 0, y)
            y += one.height
        }
    }
}

/**
 * The words at the left and what belongs to them at the right. The right one goes below the words when both don't fit beside each other: with
 * large letters, or when a value is long.
 *
 * @param isAtTop the right one stands beside the first line of the words, and not in the middle of all of them.
 */
@Composable
internal fun WordsAndEnd(words: @Composable () -> Unit, end: @Composable () -> Unit, modifier: Modifier = Modifier, gap: Int = 12, isAtTop: Boolean = false) {
    Layout({ Box { words() }; Box { end() } }, modifier) { measurables, constraints ->
        val space = gap.dp.roundToPx()
        val (left, right) = measurables
        val whole = constraints.maxWidth
        val wanted = right.maxIntrinsicWidth(constraints.maxHeight)
        // Many lines need more room than one, so there the right one goes below a little earlier.
        // The words may break into lines, but not inside of a word, and a title that gets less than half of the row looks torn.
        val least = maxOf(minOf(left.maxIntrinsicWidth(constraints.maxHeight), if (isAtTop) whole * 6 / 10 else whole / 2), left.minIntrinsicWidth(constraints.maxHeight))
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        if (wanted == 0 || least + space + wanted <= whole) {
            val last = right.measure(loose)
            val room = whole - if (last.width == 0) 0 else last.width + space
            val first = left.measure(loose.copy(maxWidth = room))
            val height = maxOf(first.height, last.height, constraints.minHeight)
            layout(whole, height) {
                first.placeRelative(0, (height - first.height) / 2)
                last.placeRelative(whole - last.width, if (isAtTop) 0 else (height - last.height) / 2)
            }
        } else {
            val first = left.measure(loose)
            val last = right.measure(loose)
            layout(whole, maxOf(first.height + last.height, constraints.minHeight)) {
                first.placeRelative(0, 0)
                last.placeRelative(0, first.height)
            }
        }
    }
}

/**
 * Words in a [Card] with something to press at their end, such as a permission with "Revoke". For TalkBack that's two things: what stands
 * there, and what can be done with it. The button goes below the words when both don't fit beside each other.
 *
 * @param isAtTop the button stands beside the first line, for the first of several things on one card.
 */
@Composable
fun Beside(end: @Composable () -> Unit, isAtTop: Boolean = false, words: @Composable ColumnScope.() -> Unit) =
    WordsAndEnd(words = { Column(Modifier.semantics(mergeDescendants = true) {}, content = words) }, end = end, isAtTop = isAtTop)

/**
 * A quiet name at the left and its value at the right edge. Unlike in [WordsAndEnd] the value may break into lines beside the name, as long as at
 * least half of the row is left for it. Otherwise it goes below the name, and stays at the right.
 *
 * @param isOneWord the value has no spaces, such as an address. It would break in the middle of a word, so it goes below the name as a whole.
 */
@Composable
internal fun NameAndValue(name: @Composable () -> Unit, isOneWord: Boolean, value: @Composable () -> Unit) = Layout({ Box { name() }; Box { value() } }) { measurables, constraints ->
    val (left, right) = measurables
    val whole = constraints.maxWidth
    val gap = 12.dp.roundToPx()
    val room = whole - left.maxIntrinsicWidth(constraints.maxHeight) - gap
    val isBeside = right.maxIntrinsicWidth(constraints.maxHeight) <= room || !isOneWord && room >= whole / 2 && right.minIntrinsicWidth(constraints.maxHeight) <= room
    val loose = constraints.copy(minWidth = 0, minHeight = 0)
    val first = left.measure(loose)
    val last = right.measure(if (isBeside) loose.copy(maxWidth = room) else loose)
    // The letters of the two aren't equally large, so it's their first lines that stand at one height.
    val lines = listOf(first, last).map { it[FirstBaseline].takeIf { line -> line != AlignmentLine.Unspecified } ?: 0 }
    val (above, beside) = if (isBeside) lines.map { lines.max() - it } else listOf(0, first.height)
    layout(whole, maxOf(above + first.height, beside + last.height)) {
        first.placeRelative(0, above)
        last.placeRelative(whole - last.width, beside)
    }
}

@Composable
internal fun Linked(words: Words, isAddress: Boolean, look: TextLook = TextLook.second, tone: Tone = Tone.Link, isCentered: Boolean = false) = BasicText(
    words.shown, Modifier.says(words),
    style = LocalLook.current.style(look).merge(
        TextStyle(
            color = tone.color(colors), fontWeight = strong, textDirection = words.direction, textDecoration = if (isAddress) TextDecoration.Underline else null,
            textAlign = if (isCentered) TextAlign.Center else TextAlign.Unspecified,
        ),
    ),
)
