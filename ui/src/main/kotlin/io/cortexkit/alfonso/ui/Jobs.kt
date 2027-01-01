package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** What sort of thing a row is about, as a quiet round sign. */
@Composable
internal fun Circled(sign: Sign) = Box(Modifier.size(34.dp).box(colors.chosen, 17.dp), Alignment.Center) { Drawn(sign, 17.dp, colors.soft) }

/**
 * Something that is being done or was done: the work of a worker, or a command on a computer.
 *
 * @param of what sort of thing it is.
 * @param stands how it stands. Its words get the color of the dot when somebody has to do something about it, or when it went wrong.
 * @param code the command itself, on one line. What doesn't fit is left out, because the whole one stands on its own page. TalkBack says all of it.
 * @param aside who does it and where, behind how it stands.
 * @param badge one word behind that, such as the model.
 * @param value a short one at the end, such as how well it was done.
 * @param over whose work it is, when that isn't the row above.
 * @param isOver it's over, and stands back behind what still goes on.
 * @param below how far it's moved in below the one that started it: 0, 1 or 2.
 * @param standingLines a list can show a short preview when the status explanation is on the work's card.
 * @param supporting text below the status, spoken with the title and status as one row.
 */
@Composable
fun JobRow(
    of: Sign, title: Words, stands: Standing?, onTap: (() -> Unit)?, code: Words? = null, aside: Words? = null, badge: Words? = null, over: Words? = null, value: Words? = null,
    isOver: Boolean = false, below: Int = 0, standingLines: Int = Int.MAX_VALUE, supporting: List<Words> = emptyList(),
) {
    val look = colors
    val touch = if (onTap == null) Modifier.semantics(mergeDescendants = true) {} else Modifier.pressed(Press.Yes, 13.dp, inside = 4.dp, onPress = onTap)
    Row(touch.heightIn(min = 50.dp).padding(start = (16 + 20 * below).dp, end = 16.dp, top = 12.dp, bottom = 12.dp), verticalAlignment = Alignment.CenterVertically) {
        Circled(of)
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            if (over != null) Text(over, TextLook.meta, look.soft)
            Text(title, TextLook.cardTitle, if (isOver && code != null) look.soft else look.ink)
            if (code != null) BasicText(
                code.said, Modifier.clearAndSetSemantics { text = AnnotatedString(code.said) }, LocalLook.current.style(TextLook.code).merge(color = look.soft),
                maxLines = 1, overflow = TextOverflow.Ellipsis,
            )
            if (stands != null || aside != null || badge != null) FlowRow(
                Modifier.padding(top = 2.dp), Arrangement.spacedBy(7.dp), Arrangement.spacedBy(2.dp), itemVerticalAlignment = Alignment.CenterVertically,
            ) {
                if (stands != null) Row(horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically) {
                    Dot(stands.stands)
                    val tone = when (stands.stands) {
                        Stands.Waits -> look.amber
                        Stands.Wrong -> look.brick
                        Stands.Well, Stands.Idle, Stands.Off -> look.soft
                    }
                    val preview = if (standingLines < Int.MAX_VALUE && onTap != null) Modifier.semantics { beginning = true } else Modifier
                    Text(stands.words, TextLook.meta, tone, preview, lines = standingLines)
                }
                if (badge != null) Badge(badge)
                if (aside != null) Text(aside, TextLook.meta, look.soft)
            }
            for (line in supporting) Text(line, TextLook.meta, look.soft)
        }
        if (value != null) {
            Spacer(Modifier.width(8.dp))
            Badge(value)
        }
        if (onTap != null) {
            Spacer(Modifier.width(8.dp))
            Drawn(Sign.Arrow, 17.dp, look.faint)
        }
    }
}
