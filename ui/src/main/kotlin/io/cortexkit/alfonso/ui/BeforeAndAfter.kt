package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.SpokenWords

/**
 * What a change is about: a value as it was and as it becomes. Two boxes beside each other, with an arrow from the old one to the new one, which has
 * the color of something to decide. What only explains a change is no matter for these boxes, or the page would have several of the most important thing.
 *
 * They stand below each other where a value needs more than two lines or a word of it would have to be torn apart, and always with letters of
 * double size. TalkBack says all of it as one thing: "Before: Off. After: On."
 *
 * @param before the small label above the old value, and [after] the one above the new value.
 */
@Composable
fun BeforeAndAfter(before: Words, from: Words, after: Words, to: Words, modifier: Modifier = Modifier) {
    val said = say(SpokenWords.change(before.said, from.said, after.said, to.said)).said
    val density = LocalDensity.current
    val line = with(density) { LocalLook.current.style(TextLook.cardTitle).lineHeight.toPx() }
    val isLarge = density.fontScale >= 2f
    val look = colors
    Layout(
        {
            Column(Modifier.box(look.chosen, 12.dp).padding(horizontal = 12.dp, vertical = 8.dp)) {
                Text(before, TextLook.meta, look.soft)
                Text(from, TextLook.lineName, look.soft)
            }
            Column(Modifier.box(look.wash, 12.dp, look.washLine, 1.dp).padding(horizontal = 12.dp, vertical = 8.dp)) {
                Text(after, TextLook.meta, look.amber)
                Text(to, TextLook.cardTitle, look.ink)
            }
            Box { Drawn(Sign.Go, 20.dp, look.soft) }
            Box { Drawn(Sign.GoDown, 20.dp, look.soft) }
        },
        modifier.fillMaxWidth().clearAndSetSemantics { contentDescription = said },
    ) { (old, new, aside, down), constraints ->
        val whole = constraints.maxWidth
        val loose = Constraints()
        val gap = 8.dp.roundToPx()
        val half = (whole - 2 * gap - 20.dp.roundToPx()) / 2
        // The label takes one line in both cases, so whatever is higher than with a single line belongs to the value.
        fun fits(one: Measurable) = one.minIntrinsicWidth(Constraints.Infinity) <= half &&
            one.minIntrinsicHeight(half) - one.minIntrinsicHeight(Constraints.Infinity) < 1.5f * line
        if (!isLarge && fits(old) && fits(new)) {
            // Boxes of the same height, however much longer one of the values is.
            val height = maxOf(old.minIntrinsicHeight(half), new.minIntrinsicHeight(half))
            val both = listOf(old, new).map { it.measure(Constraints.fixed(half, height)) }
            val arrow = aside.measure(loose)
            layout(whole, height) {
                both[0].placeRelative(0, 0)
                arrow.placeRelative(half + gap, (height - arrow.height) / 2)
                both[1].placeRelative(whole - half, 0)
            }
        } else {
            val both = listOf(old, new).map { it.measure(Constraints(minWidth = whole, maxWidth = whole)) }
            val arrow = down.measure(loose)
            val between = 4.dp.roundToPx()
            val second = both[0].height + arrow.height + 2 * between
            layout(whole, second + both[1].height) {
                both[0].placeRelative(0, 0)
                arrow.placeRelative(Alignment.CenterHorizontally.align(arrow.width, whole, layoutDirection), both[0].height + between)
                both[1].placeRelative(0, second)
            }
        }
    }
}
