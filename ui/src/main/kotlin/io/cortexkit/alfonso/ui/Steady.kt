package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.SpokenWords

// The parts of a question whose words change while the person looks at it: it's asked, it's being done, and it's done. Whoever is about to press
// something, or has just pressed it, finds everything in its place, because no part gets smaller when it has less to say.

/** How high each part of a page has been, so that it stays so. */
@Stable
class Heights internal constructor() {
    private class Seen(val width: Int, val height: Int)

    private val all = HashMap<Any, Seen>()

    /** What was measured at another width says nothing about this one. */
    internal fun of(part: Any, width: Int): Int = all[part]?.takeIf { it.width == width }?.height ?: 0

    internal fun was(part: Any, width: Int, height: Int) {
        all[part] = Seen(width, height)
    }
}

/** @param about for as long as this is the same, no part gets smaller. With something else each part begins with the height that it needs. */
@Composable
fun rememberHeights(about: Any?): Heights {
    val density = LocalDensity.current
    return remember(about, density.density, density.fontScale) { Heights() }
}

/**
 * One part that never gets smaller than it was, and that has the room for its later words from the beginning.
 *
 * @param part by what [heights] knows it again, also after it was scrolled out of sight and made anew.
 * @param later what will stand here, as far as it's known. It's only measured: nobody sees it, and TalkBack doesn't hear of it.
 * @param most the part doesn't get higher than this for its later words. Then it rather grows once they are there.
 * @param content one thing. It gets the whole height, so the back of a card fills it.
 */
@Composable
fun StaysAsHigh(part: String, heights: Heights, later: (@Composable () -> Unit)? = null, most: () -> Int = { Int.MAX_VALUE }, content: @Composable () -> Unit) = Layout({
    content()
    if (later != null) Box(Modifier.clearAndSetSemantics {}) { later() }
}) { parts, constraints ->
    val wanted = if (parts.size < 2) 0 else parts[1].measure(constraints.copy(minHeight = 0)).height
    val least = maxOf(constraints.minHeight, heights.of(part, constraints.maxWidth), if (wanted <= most()) wanted else 0)
    val placed = parts[0].measure(constraints.copy(minHeight = least.coerceAtMost(constraints.maxHeight)))
    heights.was(part, constraints.maxWidth, placed.height)
    layout(placed.width, placed.height) { placed.placeRelative(0, 0) }
}

/** How high a card at the top of this list can be, so that its heading and the first row below it are still seen without scrolling. */
@Composable
fun PageState.roomAboveRows(): () -> Int {
    val below = with(LocalDensity.current) { (96.dp * fontScale).roundToPx() }
    val high by remember(this) { derivedStateOf { list.layoutInfo.viewportSize.height } }
    return remember(this, below) { { high - below } }
}

@Composable
private fun areLettersLarge() = LocalDensity.current.fontScale > 1.3f

/** TalkBack says it by itself when it changes. */
private val Changes = Modifier.semantics { liveRegion = LiveRegionMode.Polite }

/**
 * The card with the question, or with what has become of it.
 *
 * @param strong a sentence that must not be missed, before the others.
 * @param isWarning the card has the color of something that can do harm. The words have to say the same.
 * @param isWorking a wheel turns behind the title, on a page on which nothing else shows that something is under way.
 */
@Composable
fun AskingCard(title: Words, strong: Words?, texts: List<Words>, isWarning: Boolean, isWorking: Boolean = false) {
    val look = colors
    val fill = if (isWarning) look.brick.copy(alpha = 0.12f).compositeOver(look.card) else look.wash
    val line = if (isWarning) look.brick.copy(alpha = 0.45f) else look.washLine
    Column(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 4.dp).fillMaxWidth().box(fill, 18.dp, line).padding(horizontal = 18.dp, vertical = 16.dp),
        Arrangement.spacedBy(7.dp),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(title, TextLook.sheetTitle, look.ink, Modifier.weight(1f).semantics { heading() })
            if (isWorking) Wheel()
        }
        if (strong != null) Text(strong, TextLook.cardTitle, look.ink, Changes)
        for (text in texts) Text(text, TextLook.body, look.ink, Changes)
    }
}

/**
 * A row with a name and, at its right, how it stands. That side is always as wide and has room for two lines, so a row doesn't move when the words
 * change. With large letters the words stand below the name, because beside each other the name would break in the middle of a word.
 *
 * @param says null for one about which there's nothing to say.
 */
@Composable
fun StandingRow(name: Words, says: Words?, tone: Tone = Tone.Soft) {
    val row = Modifier.fillMaxWidth().semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }.padding(horizontal = 16.dp, vertical = 8.dp)
    val words = @Composable { modifier: Modifier, align: TextAlign ->
        if (says != null) Text(says, TextLook.toolDetail, tone.color(colors), modifier, align)
    }
    val room = with(LocalDensity.current) { LocalLook.current.style(TextLook.toolDetail).lineHeight.toDp() * 2 }
    if (areLettersLarge()) Column(row) {
        Text(name, TextLook.cardTitle, colors.ink)
        if (says != null) Box(Modifier.heightIn(min = room)) { words(Modifier, TextAlign.Unspecified) }
    } else Row(row.heightIn(min = maxOf(room, 34.dp)), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Text(name, TextLook.cardTitle, colors.ink, Modifier.weight(1f))
        if (says != null) Box(Modifier.fillMaxWidth(0.48f), Alignment.CenterEnd) { words(Modifier, TextAlign.End) }
    }
}

/**
 * One of the [TwoAtFoot].
 *
 * @property check see [MainButton].
 * @property later the words that it will have after a press, if they are known. It has the room for them from the beginning.
 * @property isCut its words end with dots after one line. Only for words that stand somewhere on the page in whole.
 */
@Immutable
class FootButton(
    val words: Words, val look: ButtonLook, val press: Press = Press.Yes, val check: Means? = null, val later: Words? = null, val isCut: Boolean = false, val onPress: () -> Unit,
)

/**
 * The foot of such a page: two buttons in fixed places, and above them one free line for why the last press has led to nothing.
 *
 * Without a button its place stays empty, so the other one is never where the first one was a moment ago. A longer note takes its room from the page and
 * never from the buttons, and is scrolled when even that isn't enough.
 *
 * @param heights keeps those of the buttons.
 * @param hasRoomForNote the line above the buttons is there also without a [note].
 */
@Composable
fun TwoAtFoot(heights: Heights, note: Words?, main: FootButton?, second: FootButton?, hasRoomForNote: Boolean = true) {
    val line = with(LocalDensity.current) { LocalLook.current.style(TextLook.second).lineHeight.toDp() }
    val above = @Composable {
        Box(Changes.fillMaxWidth().padding(start = 24.dp, end = 24.dp, bottom = 6.dp).heightIn(min = line + 8.dp)) {
            if (note != null) Fact(Sign.Warning, note, Tone.Amber)
        }
    }
    val buttons: @Composable ColumnScope.() -> Unit = {
        Standing("main button", heights, main)
        Standing("second button", heights, second)
    }
    // In a low window the foot is the end of what is scrolled, and nothing can be scrolled inside of that.
    if (LocalSheetRoom.current.isLow) Column {
        if (hasRoomForNote || note != null) above()
        buttons()
    } else Column {
        if (hasRoomForNote || note != null) Box(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())) { above() }
        buttons()
    }
}

@Composable
private fun Standing(part: String, heights: Heights, button: FootButton?) {
    val later = button?.later
    Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth().heightIn(min = 52.dp)) {
        // The later words stand there without the sign of a check now and with it then. It takes the same room in each of its forms.
        if (button != null) StaysAsHigh(part, heights, if (later == null) null else ({ Body(button, later, Sign.Finger) })) {
            val said = if (button.check == null || button.press == Press.UnderWay) button.words else button.words.saidWith(say(SpokenWords.check(button.check)))
            Body(button, said, button.check?.sign)
        }
    }
}

/** Its words change under the finger that is about to press it again, and TalkBack has to say so. */
@Composable
private fun Body(button: FootButton, words: Words, sign: Sign?) = ButtonBody(
    words, button.onPress, button.press, button.look.of(colors), sign, null, 52.dp, 26.dp, 20.dp, TextLook.button, Changes.fillMaxWidth(),
    lines = if (button.isCut) 1 else Int.MAX_VALUE,
)
