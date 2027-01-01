package io.cortexkit.alfonso.ui

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.layout.FirstBaseline
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * A card that stands above a [Bar] and over the page: what fits to the letters in the field, a command, the ways to add something. What it
 * has scrolls when there's no room for all of it.
 *
 * @param says what TalkBack says when it comes. The same words as its heading, if it has one.
 * @param isList it's made of [Offer]s, which bring their own room above and below.
 */
@Composable
fun OverCard(says: Words, isList: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    Column(
        Modifier.padding(horizontal = 14.dp).widthIn(max = WIDEST).fillMaxWidth().semantics { paneTitle = says.said }
            .cardBack(LocalLook.current, 22.dp, Shadow.Floating)
            // Away from the round corners, so that nothing has to be cut off for them while it scrolls.
            .padding(vertical = 6.dp).verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = if (isList) 0.dp else 8.dp),
        content = content,
    )
}

/**
 * One line of a list above the field.
 *
 * @param beside small words right behind the title: who offers it.
 * @param sign in the place of a [face], for what has none.
 * @param isAt the arrows of a keyboard stand at it.
 * @param isLast no line is drawn below it.
 */
@Composable
fun Offer(title: Words, onChoose: () -> Unit, beside: Words? = null, second: Words? = null, face: FaceOf? = null, sign: Sign? = null, isAt: Boolean = false, isLast: Boolean = false, said: Words? = null) {
    val look = colors
    Row(
        Modifier.fillMaxWidth()
            .semantics {
                if (isAt) selected = true
                if (said != null) contentDescription = said.said
            }
            .pressed(Press.Yes, 12.dp, onPress = onChoose)
            .drawBehind {
                if (isAt) drawRoundRect(look.chosen, cornerRadius = CornerRadius(12.dp.toPx()))
                if (!isLast) drawRect(look.hairline, Offset(0f, size.height - 0.75.dp.toPx()), Size(size.width, 0.75.dp.toPx()))
            }
            .heightIn(min = 50.dp).padding(horizontal = if (isAt) 8.dp else 0.dp, vertical = 10.dp),
        Arrangement.spacedBy(11.dp), Alignment.CenterVertically,
    ) {
        if (face != null) Face(face, FaceSize.Small) else if (sign != null) Box(Modifier.size(32.dp), Alignment.Center) { Drawn(sign, 20.dp, look.soft) }
        Column {
            Titled(title, beside)
            if (second != null) Text(second, TextLook.toolDetail, look.soft)
        }
    }
}

/** The heading of an [OverCard], with small words right behind it. */
@Composable
fun OverHeading(title: Words, beside: Words? = null) = Box(Modifier.padding(bottom = 9.dp).semantics(mergeDescendants = true) { heading() }) { Titled(title, beside) }

/** The small words stand behind the title when both fit into one line. Otherwise they have a line of their own, and none of them is left alone in a second one. */
@Composable
private fun Titled(title: Words, beside: Words?) {
    val look = colors
    if (beside == null) return Text(title, TextLook.cardTitle, look.ink)
    Layout({ Text(title, TextLook.cardTitle, look.ink); Text(beside, TextLook.toolDetail, look.faint) }) { (first, second), constraints ->
        val gap = 8.dp.roundToPx()
        val isBeside = first.maxIntrinsicWidth(Constraints.Infinity) + gap + second.maxIntrinsicWidth(Constraints.Infinity) <= constraints.maxWidth
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        val name = first.measure(loose)
        val small = second.measure(loose)
        if (isBeside) {
            val line = maxOf(name[FirstBaseline], small[FirstBaseline])
            val tops = listOf(name, small).map { line - it[FirstBaseline] }
            layout(name.width + gap + small.width, maxOf(tops[0] + name.height, tops[1] + small.height)) {
                name.placeRelative(0, tops[0])
                small.placeRelative(name.width + gap, tops[1])
            }
        } else layout(maxOf(name.width, small.width), name.height + small.height) {
            name.placeRelative(0, 0)
            small.placeRelative(0, name.height)
        }
    }
}

/** A value in a card: its name, and at its end what changes it. [below] says what is wrong with it. */
@Composable
fun ValueRow(name: Words, below: Words? = null, isWide: Boolean = false, field: @Composable () -> Unit) {
    Column(Modifier.fillMaxWidth().padding(bottom = 6.dp)) {
        val words = @Composable { Text(name, TextLook.lineName, colors.ink, Modifier.clearAndSetSemantics {}) }
        if (isWide) {
            words()
            field()
        } else WordsAndEnd({ words() }, field)
        if (below != null) Text(below, TextLook.toolDetail, colors.brick)
    }
}

/** A field for a number at the end of a [ValueRow]. */
@Composable
fun NumberAtEnd(field: @Composable () -> Unit) = Box(Modifier.size(width = 86.dp, height = 48.dp)) { field() }

/** A switch at the end of a [ValueRow]. */
@Composable
fun SwitchAtEnd(on: Boolean, name: Words, onChange: (Boolean) -> Unit, press: Press = Press.Yes) = Switch(on, name, onChange, press)

/** A fact with its value below its name. */
@Immutable
data class FactOf(val name: Words, val value: Words, val tone: Tone = Tone.Ink)

/** Facts in two columns, and in one when the letters are too large for that. */
@Composable
fun FactGrid(facts: List<FactOf>) {
    val look = colors
    Layout(
        {
            for (fact in facts) Column(Modifier.semantics(mergeDescendants = true) {}) {
                Text(fact.name, TextLook.toolDetail, look.soft)
                Text(fact.value, TextLook.option, fact.tone.color(look))
            }
        },
        Modifier.fillMaxWidth().padding(bottom = 4.dp),
    ) { measurables, constraints ->
        val gap = 14.dp.roundToPx()
        val half = (constraints.maxWidth - gap) / 2
        val columns = if (measurables.all { it.minIntrinsicWidth(constraints.maxHeight) <= half }) 2 else 1
        val width = if (columns == 2) half else constraints.maxWidth
        val rows = measurables.map { it.measure(constraints.copy(minWidth = width, maxWidth = width, minHeight = 0)) }.chunked(columns)
        val between = 10.dp.roundToPx()
        layout(constraints.maxWidth, rows.sumOf { row -> row.maxOf { it.height } } + between * (rows.size - 1).coerceAtLeast(0)) {
            var y = 0
            for (row in rows) {
                row.forEachIndexed { at, one -> one.placeRelative(at * (half + gap), y) }
                y += row.maxOf { it.height } + between
            }
        }
    }
}

/**
 * How something stands that takes a while, in a tinted box.
 *
 * @param sign null while it's under way. Then there's a wheel.
 * @param count behind the title: "340 of 1199".
 * @param part how much of it is done, from 0 to 1, if somebody knows it.
 */
@Composable
fun Progress(title: Words, text: Words? = null, sign: Sign? = null, tone: Tone = Tone.Ink, count: Words? = null, part: Float? = null) {
    val look = colors
    val color = tone.color(look)
    Column(
        Modifier.fillMaxWidth().padding(bottom = 12.dp).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }
            .box(color.copy(alpha = 0.09f).compositeOver(look.card), 13.dp).padding(horizontal = 12.dp, vertical = 11.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(18.dp), Alignment.Center) { if (sign == null) Wheel() else Drawn(sign, 18.dp, color) }
            Spacer(Modifier.size(8.dp))
            Box(Modifier.weight(1f)) {
                WordsAndEnd({ Text(title, TextLook.option, look.ink) }, { if (count != null) Text(count, TextLook.toolDetail, look.soft) }, gap = 8)
            }
        }
        if (part != null) Box(Modifier.padding(top = 8.dp)) { Meter(part, tone) }
        if (text != null) Text(text, TextLook.toolDetail, look.soft, Modifier.padding(top = 7.dp))
    }
}

/** One of the ways to add something, for [WaysToAdd]. */
@Immutable
class WayToAdd(internal val sign: Sign, internal val words: Words, internal val onPress: () -> Unit)

/** Several of them beside each other, each with its sign above its words. When a word is too long for that, two stand in each row. */
@Composable
fun WaysToAdd(ways: List<WayToAdd>) {
    val look = colors
    Layout(
        {
            for (way in ways) Column(
                Modifier.box(look.chosen, 16.dp).pressed(Press.Yes, 16.dp, onPress = way.onPress).padding(horizontal = 4.dp, vertical = 8.dp),
                Arrangement.spacedBy(4.dp, Alignment.CenterVertically), Alignment.CenterHorizontally,
            ) {
                Drawn(way.sign, 20.dp, look.ink)
                Text(way.words, TextLook.toolDetail, look.soft, align = TextAlign.Center)
            }
        },
        Modifier.fillMaxWidth(),
    ) { tiles, constraints ->
        val gap = 9.dp.roundToPx()
        fun widthOf(count: Int) = (constraints.maxWidth - gap * (count - 1)) / count
        val columns = if (tiles.all { it.minIntrinsicWidth(Constraints.Infinity) <= widthOf(tiles.size) }) tiles.size else minOf(2, tiles.size)
        val width = widthOf(columns)
        val height = maxOf(58.dp.roundToPx(), tiles.maxOf { it.minIntrinsicHeight(width) })
        val placed = tiles.map { it.measure(Constraints.fixed(width, height)) }
        val rows = (placed.size + columns - 1) / columns
        layout(constraints.maxWidth, rows * height + (rows - 1) * gap) {
            placed.forEachIndexed { at, one -> one.placeRelative((at % columns) * (width + gap), (at / columns) * (height + gap)) }
        }
    }
}

/** The files beside the words, each a [PhotoTile] or a [FileTile], in one row that scrolls to the side. A new one comes into sight. */
@Composable
fun Tray(count: Int, content: @Composable () -> Unit) {
    val scroll = rememberScrollState()
    val before = remember { intArrayOf(count) }
    LaunchedEffect(count) {
        if (count > before[0]) scroll.animateScrollTo(scroll.maxValue)
        before[0] = count
    }
    Row(
        // The field is round there. The row ends before its corners, so that nothing has to be cut off for them while it scrolls.
        Modifier.fillMaxWidth().padding(horizontal = 6.dp).horizontalScroll(scroll).padding(start = 2.dp, end = 6.dp, top = 8.dp, bottom = 4.dp),
        Arrangement.spacedBy(8.dp), Alignment.CenterVertically,
    ) { content() }
}

/** Another file beside the words, with its name and how large it is. */
@Composable
fun FileTile(name: Words, detail: Words?, isComing: Boolean, remove: Words, onRemove: () -> Unit) {
    val look = colors
    Row(Modifier.box(look.chosen, 12.dp).heightIn(min = 48.dp).padding(start = 12.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        Box(Modifier.size(20.dp), Alignment.Center) { if (isComing) Wheel() else Drawn(Sign.File, 20.dp, look.soft) }
        Column(Modifier.widthIn(max = 210.dp).padding(vertical = 4.dp).semantics(mergeDescendants = true) {}) {
            Text(name, TextLook.label, look.ink)
            if (detail != null) Text(detail, TextLook.meta, look.soft)
        }
        Box(Modifier.semantics { contentDescription = remove.said }.size(48.dp).pressed(Press.Yes, 24.dp, inside = 8.dp, onPress = onRemove), Alignment.Center) {
            Drawn(Sign.Close, 16.dp, look.soft)
        }
    }
}
