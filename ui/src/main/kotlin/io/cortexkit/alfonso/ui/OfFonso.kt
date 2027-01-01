package io.cortexkit.alfonso.ui

import android.graphics.Color.HSVToColor
import android.graphics.Color.colorToHSV
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.tappableElement
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.IntState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.coerceAtLeast
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

// The parts of the pages on which a Fonso is the page itself, and not a row among others.

/**
 * What the pages in a [FrameOfFonso] get of it: how much of the screen it takes above and below them, and the color behind them. [ListOfFonso] keeps
 * to all of it by itself.
 */
@Stable
class RoomInFrame internal constructor(private val bar: IntState, internal val tint: Color, internal val paper: Color, internal val below: Dp, internal val fades: Dp) {
    /** How high the bar is, with Android's own above it, in pixels. It's measured before the pages are, so whoever measures finds it here. */
    internal val above get() = bar.intValue
}

/**
 * What stands around the pages of one Fonso and stays where it is while they change: its color, its name in the middle of the bar, and what floats
 * over the lower end. The pages lie between, and run on below what floats.
 *
 * @param name null while nobody knows whose page it is.
 * @param color the Fonso's color as 0xffrrggbb. Without one the page is paper.
 * @param start the button at the left of the bar, and [end] the one at the right.
 * @param foot what floats. It gets the whole width and keeps its own distance to the sides.
 * @param footHeight how high that is. The end of each page can be scrolled above it.
 * @param isAway how much of the frame has left the screen, from 0 to 1, when a page comes that has a frame of its own. Asked for each frame, so it
 *   mustn't be read before.
 * @param content the pages. They have the whole screen.
 */
@Composable
fun FrameOfFonso(
    name: Words?, color: Int?, start: @Composable () -> Unit, end: @Composable () -> Unit, foot: (@Composable () -> Unit)?, footHeight: Dp,
    isAway: () -> Float = STAYS, hasBar: Boolean = true, content: @Composable (RoomInFrame) -> Unit,
) {
    val look = LocalLook.current
    val paper = look.colors.paper
    val tint = remember(look, color) { tintOf(color, look) }
    // Android's three buttons take a place of their own. The line for gestures doesn't: it lies on the page, below everything that is touched.
    val buttons = WindowInsets.tappableElement.asPaddingValues().calculateBottomPadding()
    val below = (buttons + 8.dp).coerceAtLeast(16.dp)
    val beside = Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))
    val bar = remember { mutableIntStateOf(0) }
    val hasFoot = foot != null
    val room = remember(tint, paper, below, footHeight, hasFoot) {
        RoomInFrame(bar, tint, paper, if (hasFoot) below + footHeight + 12.dp else below + 8.dp, if (hasFoot) below + footHeight + 32.dp else 0.dp)
    }
    val away by rememberUpdatedState(isAway)
    val isGone by remember { derivedStateOf { away() >= 1f } }
    // It goes to where a page before it goes: to the left, or to the right where people write from there.
    val side = if (LocalLayoutDirection.current == LayoutDirection.Rtl) 1 else -1
    val leaves = Modifier.graphicsLayer { translationX = side * away().coerceIn(0f, 1f) * size.width }
    Layout(
        {
            Spacer(
                leaves.drawWithCache {
                    val high = TINT.toPx()
                    val brush = Brush.verticalGradient(listOf(tint, paper), 0f, high)
                    onDrawBehind { drawRect(brush, size = Size(size.width, high)) }
                },
            )
            Box(
                Modifier.semantics {
                    isTraversalGroup = true
                    traversalIndex = -1f
                }.then(leaves).windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top)).then(beside),
            ) { if (hasBar) CompositionLocalProvider(LocalDensity provides barDensity()) { InBar(start, { if (name != null) Pill(name) }, end) } }
            Box(Modifier.semantics { isTraversalGroup = true }) { content(room) }
            Box(
                Modifier.semantics {
                    isTraversalGroup = true
                    traversalIndex = 1f
                }.then(leaves).then(beside).padding(bottom = below),
                Alignment.BottomCenter,
            ) { foot?.invoke() }
        },
        Modifier.fillMaxSize(),
    ) { (ground, top, pages, floats), constraints ->
        val loose = constraints.copy(minHeight = 0)
        val back = ground.measure(constraints)
        val upper = top.measure(loose)
        bar.intValue = upper.height
        val middle = pages.measure(constraints)
        val lower = floats.measure(loose)
        layout(constraints.maxWidth, constraints.maxHeight) {
            // What has left the screen isn't there for TalkBack either.
            if (!isGone) back.place(0, 0)
            middle.place(0, 0)
            if (!isGone) {
                upper.place(0, 0)
                lower.place(0, constraints.maxHeight - lower.height)
            }
        }
    }
}

private val STAYS = { 0f }

/**
 * What is scrolled in a [FrameOfFonso]. It begins below the bar and fades there, runs on below what floats at the lower end and fades into the
 * paper, and its end can be scrolled above that. The frame's color stands still, so the fade below the bar has the color of that place.
 */
@Composable
fun ListOfFonso(room: RoomInFrame, state: PageState = rememberPage(), content: PageScope.() -> Unit) {
    val texts = LocalLook.current.texts
    val inside = remember(room.below) { InTheMiddle(top = 4.dp, room.below) }
    val belowBar = Modifier.layout { page, constraints ->
        val height = (constraints.maxHeight - room.above).coerceAtLeast(0)
        val placed = page.measure(constraints.copy(minHeight = height, maxHeight = height))
        layout(constraints.maxWidth, constraints.maxHeight) { placed.place(0, constraints.maxHeight - height) }
    }
    Box(Modifier.fillMaxSize().then(belowBar).fades(room, state.list)) {
        LazyColumn(
            Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal)).then(inside.measures), state.list, inside,
        ) { OnPage(this, texts).content() }
    }
}

/** Two gradients over the list. They are drawn anew only when the list begins or ends to be at an edge. */
private fun Modifier.fades(room: RoomInFrame, list: LazyListState) = drawWithCache {
    val high = FADE.toPx()
    val whole = TINT.toPx()
    val here = lerp(room.tint, room.paper, (room.above / whole).coerceAtMost(1f))
    val there = lerp(room.tint, room.paper, ((room.above + high) / whole).coerceAtMost(1f))
    val upper = Brush.verticalGradient(listOf(here, there.copy(alpha = 0f)), 0f, high)
    val low = room.fades.toPx()
    val end = Brush.verticalGradient(0f to room.paper.copy(alpha = 0f), 0.62f to room.paper, startY = size.height - low, endY = size.height)
    onDrawWithContent {
        drawContent()
        val strength = if (list.firstVisibleItemIndex > 0) 1f else minOf(1f, list.firstVisibleItemScrollOffset / high)
        if (strength > 0f) drawRect(upper, size = Size(size.width, high), alpha = strength)
        if (low > 0f) drawRect(end, Offset(0f, size.height - low), Size(size.width, low))
    }
}

private val TINT = 420.dp

/** By day a little of the color on the paper. In the dark the same hue, quiet and nearly black, because a light color would shine there. */
internal fun tintOf(color: Int?, look: Look): Color {
    if (color == null) return look.colors.paper
    if (!look.isDark) return Color(color).copy(alpha = 0.24f).compositeOver(look.colors.paper)
    val hue = FloatArray(3)
    colorToHSV(color, hue)
    return Color(HSVToColor(floatArrayOf(hue[0], if (hue[1] == 0f) 0f else 0.38f, 0.15f)))
}

/** The name in the bar. It floats, because the page runs on below it. */
@Composable
private fun Pill(name: Words) = Box(
    Modifier.semantics { heading() }.cardBack(LocalLook.current, 22.dp).heightIn(min = 44.dp).padding(horizontal = 16.dp, vertical = 5.dp), Alignment.Center,
) { Text(name, TextLook.name, colors.ink, Modifier, TextAlign.Center, lines = 2) }

/**
 * How a Fonso stands, below its words.
 *
 * @property tone the color of the words in [Says] and [StandsRow]. They are quiet there, and only what somebody should notice at once isn't. The rows of
 *   a list have a color for each of [stands].
 */
@Immutable
data class Standing(val stands: Stands, val words: Words, val tone: Tone = Tone.Soft, val showsDot: Boolean = true)

/**
 * The head of a Fonso's page: its creature, what it says, and how it stands.
 *
 * Long words are cut after five lines, and a tap shows them all. With large letters on a small phone the words stand below the creature.
 *
 * @param whose the Fonso, so that nobody stands there for a moment with the face of the one before.
 * @param isPale it sleeps.
 * @param isOurs the app says something here, because the Fonso has said nothing.
 * @param isWhole all of its words are shown.
 * @param onTap where the words lead, when they are about something that can be opened. Otherwise a tap unfolds long words.
 * @param onLink a tap on a link in the words, by its place among their links.
 */
@Composable
fun Says(
    face: FaceOf, whose: String, words: Told, isWhole: Boolean, onWhole: (Boolean) -> Unit, standing: Standing?, isPale: Boolean = false, isOurs: Boolean = false,
    onTap: (() -> Unit)? = null, onLink: (Int) -> Unit = {}, below: @Composable () -> Unit = {},
) = Layout(
    {
        Box(if (isPale) Modifier.alpha(0.5f) else Modifier) { Face(face, FaceSize.Page, whose) }
        Column(Modifier.padding(top = 4.dp)) {
            Bubble(words, isWhole, onWhole, isOurs, onTap, onLink)
            if (standing != null) {
                Row(Modifier.semantics(mergeDescendants = true) {}.padding(start = 3.dp, top = 9.dp), Arrangement.spacedBy(7.dp), Alignment.CenterVertically) {
                    if (standing.showsDot) Dot(standing.stands)
                    Text(standing.words, TextLook.state, standing.tone.color(colors))
                }
            }
            below()
        }
    },
    Modifier.fillMaxWidth().padding(start = 10.dp, end = 16.dp, top = 4.dp, bottom = 4.dp),
) { (face, words), constraints ->
    val loose = constraints.copy(minWidth = 0, minHeight = 0)
    val creature = face.measure(loose)
    val gap = 10.dp.roundToPx()
    val room = constraints.maxWidth - creature.width - gap
    // No word may be torn apart, and the longest one says how much room it takes.
    val fits = words.minIntrinsicWidth(constraints.maxHeight) <= room
    val said = words.measure(loose.copy(minWidth = if (fits) room else constraints.maxWidth, maxWidth = if (fits) room else constraints.maxWidth))
    layout(constraints.maxWidth, if (fits) maxOf(creature.height, said.height) else creature.height + said.height) {
        creature.placeRelative(0, 0)
        if (fits) said.placeRelative(creature.width + gap, 0) else said.placeRelative(0, creature.height)
    }
}

/**
 * The same in one low row, for a page that is a list about the Fonso and not its own words.
 *
 * @param where what it works in, and on which computer.
 */
@Composable
fun StandsRow(face: FaceOf, whose: String, standing: Standing?, where: Words?, isPale: Boolean = false) = Row(
    Modifier.semantics(mergeDescendants = true) {}.fillMaxWidth().padding(start = 20.dp, end = 20.dp, bottom = 14.dp), Arrangement.spacedBy(13.dp), Alignment.CenterVertically,
) {
    Box(if (isPale) Modifier.alpha(0.5f) else Modifier) { Face(face, FaceSize.Large, whose) }
    Column(Modifier.weight(1f), Arrangement.spacedBy(3.dp)) {
        if (standing != null) {
            Row(horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically) {
                if (standing.showsDot) Dot(standing.stands)
                Text(standing.words, TextLook.state, standing.tone.color(colors))
            }
        }
        if (where != null) Text(where, TextLook.meta, colors.faint)
    }
}

@Composable
private fun Bubble(words: Told, isWhole: Boolean, onWhole: (Boolean) -> Unit, isOurs: Boolean, onTap: (() -> Unit)?, onLink: (Int) -> Unit) {
    var isLong by remember(words) { mutableStateOf(false) }
    val touch = when {
        onTap != null -> Modifier.pressed(Press.Yes, 18.dp, onPress = onTap)
        isLong -> Modifier.folds(isWhole) { onWhole(!isWhole) }.pressed(Press.Yes, 18.dp) { onWhole(!isWhole) }
        else -> Modifier
    }
    Box(Modifier.fillMaxWidth().cardBack(LocalLook.current).offers(words to onLink).then(touch).padding(horizontal = 16.dp, vertical = 13.dp)) {
        Text(
            words, onLink, LocalLook.current.style(TextLook.voice).merge(color = if (isOurs) colors.soft else colors.ink),
            lines = if (isWhole || onTap != null) Int.MAX_VALUE else LINES,
            onLaid = { if (it.hasVisualOverflow || isWhole && it.lineCount > LINES) isLong = true },
        )
    }
}

private const val LINES = 5

/** For TalkBack: that something can be unfolded, or is. */
internal fun Modifier.folds(isOpen: Boolean, onTurn: () -> Unit) = semantics {
    val turns = {
        onTurn()
        true
    }
    if (isOpen) collapse(action = turns) else expand(action = turns)
}

/**
 * One thing that stands for all that is drawn in it, for TalkBack.
 *
 * @param state how it stands, said behind the name.
 */
fun Modifier.saidAs(name: Words, state: Words?): Modifier = semantics {
    contentDescription = name.said
    if (state != null) stateDescription = state.said
}

/** Some small words with a sign before them, about the whole page: what runs, or what couldn't be read. It has no card. */
@Composable
fun SignedNote(sign: Sign, words: Words) = Row(
    Modifier.semantics(mergeDescendants = true) {}.padding(start = 24.dp, end = 24.dp, bottom = 14.dp), Arrangement.spacedBy(8.dp),
) {
    Drawn(sign, 16.dp, colors.soft, Modifier.padding(top = 1.dp))
    Text(words, TextLook.toolDetail, colors.soft)
}

/** A smaller line below how a Fonso stands, for what isn't as it always is: it sleeps, or a message to it waits. */
@Composable
fun SaysNote(words: Words, sign: Sign? = null, tone: Tone = Tone.Soft) = Row(
    Modifier.semantics(mergeDescendants = true) {}.padding(start = 3.dp, top = 5.dp), Arrangement.spacedBy(6.dp),
) {
    if (sign != null) Drawn(sign, 14.dp, tone.color(colors), Modifier.padding(top = 1.dp))
    Text(words, TextLook.meta, tone.color(colors))
}
