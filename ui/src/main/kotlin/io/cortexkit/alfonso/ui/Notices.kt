package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * Who has sent a notice, and when: the line above it.
 *
 * @property face null for the computer itself and for a program, which have a small star in its place.
 * @property age "2 hr ago".
 * @property urgent what TalkBack says for the mark behind the name. Null when it isn't urgent.
 * @property unread the same for the dot before the age. Null when it was read.
 */
@Immutable
data class SentBy(val face: FaceOf?, val name: Words, val age: Words?, val urgent: Words? = null, val unread: Words? = null)

/**
 * A short notice in a list. The card is one touch and one sentence, and what it brings along can be pressed by itself.
 *
 * @param title null for something that a Fonso has said: then [text] is all there is, and stands there like a title.
 * @param text its beginning. Two lines of it are shown, or three without a title.
 * @param end how its matter has ended.
 * @param along [Along]s.
 */
@Composable
fun NoticeCard(by: SentBy, title: Words?, text: Words?, onTap: () -> Unit, end: Words? = null, along: (@Composable () -> Unit)? = null) {
    var isCut by remember(text) { mutableStateOf(false) }
    // The tap shows the rest of it, and TalkBack should know that there is more.
    val unfolds = if (!isCut) Modifier else Modifier.semantics {
        expand {
            onTap()
            true
        }
    }
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth().cardBack(LocalLook.current)) {
        // What it brings along is pressed by itself, so it stands below this touch and not inside of it.
        Column(
            Modifier.fillMaxWidth().then(unfolds).pressed(Press.Yes, 18.dp, onPress = onTap).padding(start = 15.dp, end = 15.dp, top = 12.dp, bottom = if (along == null) 13.dp else 0.dp),
        ) {
            By(by)
            if (title != null) Text(title, TextLook.cardTitle, colors.ink, Modifier.padding(top = 8.dp).across(title))
            if (text != null) {
                val look = if (title == null) TextLook.cardTitle else TextLook.second
                BasicText(
                    remember(text) { text.annotated() }, Modifier.padding(top = if (title == null) 8.dp else 3.dp).across(text).says(text),
                    LocalLook.current.style(look).merge(color = if (title == null) colors.ink else colors.soft, textDirection = text.direction),
                    onTextLayout = { isCut = it.hasVisualOverflow }, maxLines = if (title == null) 3 else 2, overflow = TextOverflow.Ellipsis,
                )
            }
            if (end != null) Text(end, TextLook.toolDetail, colors.soft, Modifier.padding(top = 5.dp))
        }
        if (along != null) Box(Modifier.padding(start = 15.dp, end = 15.dp, bottom = 5.dp)) { Alongs(along) }
    }
}

/**
 * The same notice as a whole.
 *
 * @param times when it was made and when it has changed last.
 * @param does the buttons, below a line.
 */
@Composable
fun WholeNotice(by: SentBy, title: Words?, text: Words?, end: Words?, times: Words?, along: (@Composable () -> Unit)? = null, does: @Composable ColumnScope.() -> Unit) = Column(
    Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().cardBack(LocalLook.current).padding(top = 14.dp, bottom = 6.dp),
) {
    val line = colors.hairline
    Column(Modifier.padding(horizontal = 16.dp)) {
        Box(Modifier.semantics(mergeDescendants = true) {}) { By(by) }
        if (title != null) Text(title, TextLook.sheetTitle, colors.ink, Modifier.padding(top = 14.dp))
        if (text != null) Text(text, TextLook.body, colors.ink, Modifier.padding(top = if (title == null) 14.dp else 8.dp).across(text))
        if (end != null) Text(end, TextLook.toolDetail, colors.soft, Modifier.padding(top = 8.dp))
        if (along != null) Alongs(along)
        if (times != null) Text(times, TextLook.toolDetail, colors.soft, Modifier.padding(top = 8.dp))
        Spacer(Modifier.padding(top = 12.dp).fillMaxWidth().height(0.75.dp).drawBehind { drawRect(line) })
    }
    Column(Modifier.padding(top = 12.dp), content = does)
}

@Composable
private fun By(by: SentBy) = Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(9.dp), Alignment.CenterVertically) {
    if (by.face != null) Face(by.face, FaceSize.Small)
    else Box(Modifier.size(FaceSize.Small.size).box(colors.chosen, 16.dp), Alignment.Center) { Drawn(Sign.Spark, 17.dp, colors.soft) }
    // With large letters the age goes below the name, and both stay beside the picture.
    Box(Modifier.weight(1f)) {
        WordsAndEnd(
            {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(by.name, TextLook.smallButton, colors.ink, Modifier.weight(1f, fill = false))
                    if (by.urgent != null) Urgent(by.urgent)
                }
            },
            {
                Row(horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (by.unread != null) {
                        val blue = colors.link
                        Spacer(Modifier.size(7.dp).semantics { contentDescription = by.unread.said }.drawBehind { drawCircle(blue) })
                    }
                    if (by.age != null) Text(by.age, TextLook.meta, colors.soft)
                }
            },
        )
    }
}

@Composable
private fun Urgent(words: Words) = Box(
    Modifier.size(16.dp).semantics { contentDescription = words.said }.box(colors.amber, 8.dp), Alignment.Center,
) { Drawn(Sign.Exclaims, 14.dp, colors.onBadge) }

@Composable
private fun Alongs(content: @Composable () -> Unit) = FlowRow(Modifier.padding(top = 4.dp), Arrangement.spacedBy(7.dp)) { content() }

/**
 * Something that a notice brings along, such as a file or a page of the web.
 *
 * @param onTap null when this app can't open it.
 */
@Composable
fun Along(words: Words, sign: Sign, onTap: (() -> Unit)?) {
    val color = if (onTap == null) colors.soft else colors.link
    val touch = if (onTap == null) Modifier else Modifier.pressed(Press.Yes, 14.dp, inside = 9.dp, onPress = onTap)
    Box(touch.heightIn(min = 48.dp), Alignment.Center) {
        Row(
            Modifier.padding(vertical = 9.dp).box(color.copy(alpha = 0.06f), 15.dp, line = color.copy(alpha = 0.2f)).padding(horizontal = 11.dp, vertical = 6.dp),
            Arrangement.spacedBy(6.dp), Alignment.CenterVertically,
        ) {
            Drawn(sign, 14.dp, color)
            Text(words, TextLook.toolDetail, color)
        }
    }
}

/** Quiet words below a list that lead to another one, such as "Muted (1)". */
@Composable
fun OtherList(words: Words, onTap: () -> Unit) = Box(
    Modifier.padding(start = 12.dp).pressed(Press.Yes, 12.dp, inside = 4.dp, onPress = onTap).heightIn(min = 48.dp).padding(horizontal = 8.dp), Alignment.CenterStart,
) { Text(words, TextLook.label, colors.ink) }

/** The way back to a list, above something that stands in its place in the same sheet. */
@Composable
fun BackLine(words: Words, onBack: () -> Unit) = Row(
    Modifier.padding(start = 10.dp, end = 16.dp, bottom = 2.dp).pressed(Press.Yes, 12.dp, inside = 4.dp, onPress = onBack).heightIn(min = 48.dp).padding(start = 6.dp, end = 12.dp),
    Arrangement.spacedBy(8.dp), Alignment.CenterVertically,
) {
    Drawn(Sign.Back, 17.dp, colors.ink)
    Text(words, TextLook.label, colors.ink)
}
