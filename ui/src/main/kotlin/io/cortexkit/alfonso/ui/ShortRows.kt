package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** What stands at the beginning of a [ShortRow]. Both take the same room, so that the names of a list stand below each other. */
@Immutable
sealed interface Picture {
    data class OfFonso(val face: FaceOf) : Picture

    /** @property name of an icon that a service has named. An unknown one is a plain dot. */
    data class OfThing(val name: String?) : Picture
}

/**
 * A row of a list that is read quickly: what it's about, one short line below, and a number or a time at the end. **Everything that is cut here
 * has to stand whole on the page that the row leads to.**
 *
 * The [end] is never cut. When the letters are so large that it has no room beside the name, it goes below.
 *
 * @param below the short line. It ends with "…" when it's longer than its line.
 * @param why something that has to be read whole, below that line.
 * @param more further lines that have to be read whole.
 * @param needs puts a red dot at the picture. TalkBack says these words for it, because the color alone says nothing.
 */
@Composable
fun ShortRow(
    title: Words, picture: Picture, onTap: () -> Unit, below: Words? = null, why: Marked? = null, more: List<Marked> = emptyList(), end: Words? = null, needs: Words? = null,
) {
    val says = if (needs == null) Modifier else Modifier.semantics { stateDescription = needs.said }
    Row(says.pressed(Press.Yes, 13.dp, inside = 4.dp, onPress = onTap).heightIn(min = 52.dp).padding(horizontal = 16.dp, vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(32.dp), Alignment.Center) {
            when (picture) {
                is Picture.OfFonso -> Face(picture.face, FaceSize.Small)
                is Picture.OfThing -> Icon(picture.name)
            }
            if (needs != null) Dot(Stands.Wrong, 11, Modifier.align(Alignment.BottomEnd).offset(2.dp, 2.dp), ring = colors.card)
        }
        Spacer(Modifier.width(12.dp))
        Box(Modifier.weight(1f)) {
            val words = @Composable {
                Column {
                    Text(title, TextLook.cardTitle, colors.ink)
                    if (below != null) Text(below, TextLook.toolDetail, colors.soft, Modifier.semantics { beginning = true }, lines = 1)
                    if (why != null) Text(why.words, TextLook.toolDetail, why.tone.color(colors))
                    for (line in more) Text(line.words, TextLook.toolDetail, line.tone.color(colors))
                }
            }
            if (end == null) words() else WordsAndEnd(words, { Text(end, TextLook.value, colors.soft) })
        }
        Spacer(Modifier.width(8.dp))
        Drawn(Sign.Arrow, 17.dp, colors.faint)
    }
}

/** A fact whose value can be somebody: then their [face] stands before their name. */
@Composable
fun ValueLine(name: Words, face: FaceOf?, value: Words, tone: Tone = Tone.Ink) = Row(
    Modifier.semantics(mergeDescendants = true) {}.heightIn(min = 50.dp).padding(horizontal = 16.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically,
) {
    Box(Modifier.weight(1f)) {
        NameAndValue({ Text(name, TextLook.second, colors.soft) }, isOneWord = value.said.none(Char::isWhitespace)) {
            Row(horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically) {
                if (face != null) Face(face, FaceSize.Choice)
                Text(value, TextLook.cardTitle, tone.color(colors), align = TextAlign.End)
            }
        }
    }
}

/**
 * Words that can be long and are only an introduction: [lines] of them, and below them [more]. A tap anywhere on them shows the rest, because a
 * single short word is a small thing to hit. TalkBack reads all of them in any case.
 *
 * @param about what the words belong to. For something else they are cut again.
 */
@Composable
fun CutParagraph(words: Words, more: Words, about: String?, lines: Int = 2) {
    var isWhole by rememberSaveable(about) { mutableStateOf(false) }
    var isCut by remember(words) { mutableStateOf(false) }
    val canGrow = isCut && !isWhole
    Column(if (canGrow) Modifier.pressed(Press.Yes, 8.dp) { isWhole = true } else Modifier) {
        BasicText(
            words.shown, Modifier.semantics { beginning = !isWhole }.says(words), LocalLook.current.style(TextLook.second).merge(color = colors.soft, textDirection = words.direction),
            onTextLayout = { if (!isWhole) isCut = it.hasVisualOverflow }, overflow = TextOverflow.Ellipsis, maxLines = if (isWhole) Int.MAX_VALUE else lines,
        )
        if (canGrow) Linked(more, isAddress = false)
    }
}
