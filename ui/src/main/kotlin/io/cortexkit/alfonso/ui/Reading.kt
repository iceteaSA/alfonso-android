package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsPropertyKey
import androidx.compose.ui.semantics.SemanticsPropertyReceiver
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

// The parts of a page on which something is read or looked at: a document, a PDF, the source of a web page.

/**
 * What is shown on a [ReadingPage], in its bar.
 *
 * @property name a very long one loses its middle, so that its ending can still be read. TalkBack says all of it.
 * @property second where it comes from and how large it is.
 */
@Immutable
data class Showing(val sign: Sign, val name: Words, val second: Words?)

/**
 * A page whose content is something that somebody else has made. It says at the beginning of its bar what that is, and is closed with a cross at the end.
 * What's shown begins below a line and not in a fade, because it can have a background of its own.
 *
 * @param isBack it lies over the page that it came from, like a page of the app: the way back is an arrow at the beginning of the bar, without the sign.
 * @param strip what stands below the bar and doesn't scroll: a choice between two forms, earlier versions.
 * @param floats lies over the end of the content, above Android's bar.
 * @param isWide the content uses the whole width of the page, also on a tablet. Text doesn't, because lines that long can't be read.
 * @param content gets the room that it has to leave free around what it scrolls. **It's only right while something is measured,** so hand it on as it is.
 */
@Composable
fun ReadingPage(
    shows: Showing?, onClose: () -> Unit, close: Words, actions: (@Composable () -> Unit)? = null, strip: (@Composable () -> Unit)? = null,
    foot: (@Composable ColumnScope.() -> Unit)? = null, floats: (@Composable () -> Unit)? = null, isWide: Boolean = false, isBack: Boolean = false, content: @Composable (room: PaddingValues) -> Unit,
) {
    val room = remember { BelowFloating() }
    Frame(
        bar = {
            val line = colors.hairline
            Column(Modifier.fillMaxWidth().drawBehind { drawRect(line, Offset(0f, size.height - 0.75.dp.toPx()), Size(size.width, 0.75.dp.toPx())) }) {
                ShowingBar(shows, onClose, close, isBack, actions)
                strip?.invoke()
            }
        },
        foot = foot, last = null, fades = { Fades(0f, 0f) }, onDrawn = null,
    ) { bottom ->
        room.least = bottom
        room.density = LocalDensity.current
        if (floats == null) room.height = 0
        Box(Modifier.fillMaxSize(), Alignment.TopCenter) {
            Box(if (isWide) Modifier.fillMaxSize() else Modifier.widthIn(max = WIDEST).fillMaxSize()) { content(room) }
            if (floats != null) {
                Box(
                    Modifier.align(Alignment.BottomCenter).widthIn(max = WIDEST).onSizeChanged { room.height = it.height }
                        .windowInsetsPadding(WindowInsets.navigationBars).padding(start = 14.dp, end = 14.dp, top = 12.dp, bottom = 10.dp),
                ) { floats() }
            }
        }
    }
}

/** The room below the content, as high as what floats there. It's read while the content is measured, so a higher bar composes nothing. */
@Stable
private class BelowFloating : PaddingValues {
    var height by mutableIntStateOf(0)
    var least = 0.dp
    var density = Density(1f)

    override fun calculateBottomPadding(): Dp = maxOf(least, with(density) { height.toDp() })
    override fun calculateTopPadding() = 0.dp
    override fun calculateLeftPadding(layoutDirection: LayoutDirection) = 0.dp
    override fun calculateRightPadding(layoutDirection: LayoutDirection) = 0.dp
}

@Composable
private fun ShowingBar(shows: Showing?, onClose: () -> Unit, close: Words, isBack: Boolean, actions: (@Composable () -> Unit)?) {
    CompositionLocalProvider(LocalDensity provides barDensity()) {
        Row(Modifier.fillMaxWidth().heightIn(min = 60.dp).padding(start = if (isBack) 12.dp else 18.dp, end = 12.dp, top = 6.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            if (isBack) Box(Modifier.padding(end = 6.dp)) { RoundButton(Sign.Back, close, onClose) }
            Row(Modifier.weight(1f), Arrangement.spacedBy(11.dp), Alignment.CenterVertically) {
                if (shows == null) return@Row
                if (!isBack) Drawn(shows.sign, 21.dp, colors.soft)
                Column(Modifier.semantics(mergeDescendants = true) { heading() }) {
                    val name = remember(shows.name) { shows.name.withoutMiddle() }
                    Text(name, TextLook.pageTitle, colors.ink)
                    if (shows.second != null) Text(shows.second, TextLook.toolDetail, colors.soft)
                }
            }
            Row(Modifier.padding(start = 6.dp), Arrangement.spacedBy(2.dp)) {
                actions?.invoke()
                if (!isBack) RoundButton(Sign.Close, close, onClose)
            }
        }
    }
}

/** The name of a file on at most about three lines. Its ending says what it is, so what goes is in the middle. */
private fun Words.withoutMiddle(): Words {
    if (said.length <= LONGEST_NAME) return exact(said)
    var from = LONGEST_NAME / 2
    var to = said.length - LONGEST_NAME / 2
    // An emoji is two units of UTF-16, and half of one can't be drawn.
    if (said[from - 1].isHighSurrogate()) from--
    if (said[to].isLowSurrogate()) to++
    return Words(exact(said.substring(0, from)).shown + "…" + exact(said.substring(to)).shown, said)
}

private const val LONGEST_NAME = 48

/**
 * One of the versions in a [Strip].
 *
 * @property isKept false for one of which only the notes are left. Its edge is dashed.
 */
@Immutable
data class InStrip(val words: Words, val isOn: Boolean, val isKept: Boolean = true)

/** The versions of something in one line that scrolls, the newest first. The one that is shown can't be pressed. */
@Composable
fun Strip(versions: List<InStrip>, onPress: (Int) -> Unit) {
    val look = colors
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp), Arrangement.spacedBy(8.dp)) {
        versions.forEachIndexed { at, one ->
            val back = when {
                one.isOn -> Modifier.box(look.amber, 15.dp)
                one.isKept -> Modifier.box(look.card, 15.dp, look.hairline)
                else -> Modifier.drawBehind {
                    val width = 1.dp.toPx()
                    val dashes = PathEffect.dashPathEffect(floatArrayOf(3.dp.toPx(), 3.dp.toPx()))
                    drawRoundRect(
                        look.faint, Offset(width / 2, width / 2), Size(size.width - width, size.height - width), CornerRadius(size.height / 2), Stroke(width, pathEffect = dashes),
                    )
                }
            }
            val touch = if (one.isOn) Modifier.semantics { selected = true } else Modifier.pressed(Press.Yes, 15.dp) { onPress(at) }
            Box(Modifier.roomForFinger()) {
                Box(back.then(touch).heightIn(min = 30.dp).padding(horizontal = 13.dp, vertical = 5.dp), Alignment.Center) {
                    Text(one.words, if (one.isOn) TextLook.badgeWords else TextLook.state, if (one.isOn) look.onBadge else if (one.isKept) look.ink else look.soft)
                }
            }
        }
    }
}

/**
 * A bar that floats over the end of a page: how something stands, and the button for all of it.
 *
 * @param onPress what a tap on the words leads to. TalkBack says that as [name], before the words.
 * @param second one more line that explains the first: why something hasn't gone.
 * @param end usually a [SmallButton]. With large letters it goes below the words.
 */
@Composable
fun FloatingBar(sign: Sign, words: Words, onPress: () -> Unit, name: Words, second: Words? = null, tone: Tone = Tone.Ink, end: (@Composable () -> Unit)? = null) {
    // What is pressed beside its words doesn't reach the page below it.
    Box(Modifier.semantics { floats = true }.fillMaxWidth().pointerInput(Unit) { detectTapGestures {} }.cardBack(LocalLook.current, 26.dp, Shadow.Floating).padding(end = if (end == null) 0.dp else 10.dp)) {
        WordsAndEnd(
            words = {
                Row(
                    Modifier.semantics(mergeDescendants = true) { contentDescription = name.said }.pressed(Press.Yes, 26.dp, onPress = onPress)
                        .heightIn(min = 52.dp).padding(start = 17.dp, end = 12.dp, top = 9.dp, bottom = 9.dp),
                    Arrangement.spacedBy(9.dp), Alignment.CenterVertically,
                ) {
                    Drawn(sign, 19.dp, colors.ink)
                    Column(Modifier.weight(1f, fill = false)) {
                        Text(words, TextLook.option, tone.color(colors))
                        if (second != null) Text(second, TextLook.toolDetail, colors.soft)
                    }
                }
            },
            end = { if (end != null) Box(Modifier.padding(start = 10.dp, bottom = 4.dp, top = 4.dp)) { end() } },
            gap = 0,
        )
    }
}

/** Something that lies over the page on purpose, so that the page goes on below it. The tests look for places to touch that lie over each other by mistake. */
val Floats = SemanticsPropertyKey<Boolean>("Floats")
private var SemanticsPropertyReceiver.floats by Floats

/** For the checks of the screens: a line that says only the beginning of something longer, as it's meant to be. */
val Beginning = SemanticsPropertyKey<Boolean>("Beginning")
internal var SemanticsPropertyReceiver.beginning by Beginning

/** For the checks of the screens: one of many small rows close below each other. Compose gives a touch between two of them to the nearer one. */
val StandsClose = SemanticsPropertyKey<Boolean>("StandsClose")
internal var SemanticsPropertyReceiver.standsClose by StandsClose

/** The hairline below the bar and below the strip, from edge to edge. */
@Composable
fun Hairline() {
    val line = colors.hairline
    Spacer(Modifier.fillMaxWidth().height(0.75.dp).drawBehind { drawRect(line) })
}
