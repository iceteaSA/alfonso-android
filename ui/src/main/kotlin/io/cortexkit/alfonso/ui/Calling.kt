package io.cortexkit.alfonso.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.design.TextLook
import kotlin.math.PI
import kotlin.math.ceil
import kotlin.math.sin

// The parts of a call with a Fonso: its page, and the bar that leads back to it from every other page.

/**
 * The page of a call, in the color of the Fonso. The creature takes the room that the words leave. How much that is doesn't depend on what is being
 * said just now, or the creature would jump with every new line. Longer words show their end, because they are being spoken.
 *
 * @param time below the name: what it is, and for how long.
 * @param meanwhile a smaller picture of the same creature, which stands in its place until the one in [face] was read. Other pages have it already.
 * @param whose the Fonso, so that nobody stands there for a moment with the face of another one.
 * @param start the button that leaves the page.
 * @param foot what can be done, in the reach of a thumb.
 * @param isSpeaking the voice speaks, and the creature moves with it. With "Remove animations" it stands still.
 * @param isOver the words say why there's no call any more. They stand above the buttons that answer them, and get all the room that they need.
 * @param picture what the camera sees, below the words.
 * @param said what was said last. It comes before the [words].
 */
@Composable
fun PageOfCall(
    name: Words, time: Words?, face: FaceOf, whose: String, start: @Composable () -> Unit, foot: @Composable () -> Unit, isSpeaking: Boolean = false, isOver: Boolean = false,
    picture: (@Composable () -> Unit)? = null, meanwhile: FaceOf? = null, said: SaidOnCall? = null, words: @Composable ColumnScope.() -> Unit,
) {
    val look = LocalLook.current
    val paper = look.colors.paper
    val tint = remember(look, face.color) { tintOf(face.color, look) }
    val hasPicture = picture != null
    Layout(
        {
            Box(Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)).padding(horizontal = 12.dp).heightIn(min = 56.dp), Alignment.CenterStart) { start() }
            Column(Modifier.fillMaxWidth().semantics(mergeDescendants = true) { heading() }.padding(horizontal = 24.dp), Arrangement.spacedBy(2.dp), Alignment.CenterHorizontally) {
                Text(name, TextLook.callName, colors.ink, align = TextAlign.Center)
                if (time != null) Text(time, TextLook.sheetWords, colors.soft, align = TextAlign.Center)
            }
            FaceIn(face, Modifier.speaks(isSpeaking), whose, meanwhile)
            LastWords(said, words)
            Box(Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal)), Alignment.BottomCenter) { foot() }
            Box(propagateMinConstraints = true) { picture?.invoke() }
        },
        Modifier.fillMaxSize().drawWithCache {
            val brush = Brush.verticalGradient(0f to tint, 0.78f to paper, startY = 0f, endY = size.height)
            onDrawBehind { drawRect(brush) }
        },
    ) { (bar, head, creature, last, keys, camera), constraints ->
        val wide = constraints.maxWidth
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        val inTheMiddle = loose.copy(maxWidth = minOf(wide, WIDEST.roundToPx()))
        val above = bar.measure(loose)
        // On a phone on its side each line counts, and there's room for the name beside the button.
        val isBeside = wide > constraints.maxHeight
        val title = head.measure(if (isBeside) inTheMiddle.copy(maxWidth = minOf(inTheMiddle.maxWidth, wide - 2 * above.width).coerceAtLeast(0)) else inTheMiddle)
        val row = if (isBeside) minOf(above.height, 56.dp.roundToPx()) else 0
        val below = keys.measure(inTheMiddle.copy(maxHeight = (constraints.maxHeight - above.height - title.height).coerceAtLeast(0) * 7 / 10))
        val nameAt = above.height - row + (row - title.height).coerceAtLeast(0) / 2
        val top = maxOf(above.height, nameAt + title.height)
        val room = (constraints.maxHeight - top - below.height).coerceAtLeast(0)

        val gap = 10.dp.roundToPx()
        val pictureHeight = if (hasPicture) minOf(160.dp.roundToPx(), room * 3 / 10) else 0
        val taken = if (hasPicture) pictureHeight + 2 * gap else gap
        // With large letters or on a small phone the same words take more lines, and they come before the creature.
        val lines = ceil((if (hasPicture) 110 else MOST_LETTERS) * 8.5.sp.toPx() / (inTheMiddle.maxWidth - 68.dp.toPx()) + 0.5f).toInt()
        val least = if (isOver) last.maxIntrinsicHeight(inTheMiddle.maxWidth) + 2 * gap else (26.sp * lines).roundToPx() + 38.sp.roundToPx() + 2 * gap
        val whole = (if (hasPicture) 160.dp else 270.dp).roundToPx()
        val free = room - taken - least
        // Beside the camera's picture, a creature that is smaller than on a card says nothing any more, and the words need its room.
        val smallest = 72.dp.roundToPx()
        val high = if (free >= smallest) minOf(free, whole) else if (hasPicture || room < 2 * smallest) 0 else smallest
        val side = high * 25 / 27
        val drawn = creature.measure(Constraints.fixed(side, side))
        val spoken = last.measure(inTheMiddle.copy(maxHeight = (room - taken - high).coerceAtLeast(0).let { if (hasPicture) minOf(it, least) else it }))
        val seen = camera.measure(Constraints.fixed(pictureHeight * 4 / 3, pictureHeight))
        layout(wide, constraints.maxHeight) {
            above.placeRelative(0, 0)
            title.place((wide - title.width) / 2, nameAt)
            drawn.place((wide - side) / 2, top + gap + (high - side) / 2)
            val from = if (isOver) constraints.maxHeight - below.height - spoken.height - 2 * gap else top + gap + high
            spoken.place((wide - spoken.width) / 2, maxOf(from, top))
            if (hasPicture) seen.place((wide - seen.width) / 2, minOf(top + gap + high + least + gap, constraints.maxHeight - below.height - pictureHeight - gap))
            below.place((wide - below.width) / 2, constraints.maxHeight - below.height)
        }
    }
}

private operator fun <T> List<T>.component6() = this[5]

/** What was said last comes to the page cut to so many letters: `SHOWN_LETTERS` in rust/phone-call. */
private const val MOST_LETTERS = 160

/** It breathes, with its feet on the ground, as on the iPhone. Only a layer of the graphics chip moves: nothing is composed, measured or drawn anew. */
@Composable
private fun Modifier.speaks(isSpeaking: Boolean): Modifier {
    val moving = rememberMoving(isSpeaking, pause = 0)
    return then(moving.seen).graphicsLayer {
        val time = moving.time
        if (!isSpeaking || time == 0L) return@graphicsLayer
        val size = 1.0075f + 0.0275f * sin(time % BREATH * 2 * PI.toFloat() / BREATH)
        scaleX = size
        scaleY = size
        transformOrigin = TransformOrigin(0.5f, 1f)
    }
}

/** So many milliseconds from one breath to the next. */
private const val BREATH = 700L

/** What was said last on a call, and by whom. */
@Immutable
class SaidOnCall(internal val who: Words, internal val said: Words)

/**
 * The words of the page. When there are more of them than fit, the last ones are seen. The name of whoever has said them stands above them and never
 * scrolls, so no fade touches it. When the words don't all fit below it, they get its room: what is said counts more than the name, which is the title
 * of the page anyway.
 */
@Composable
private fun LastWords(said: SaidOnCall?, words: @Composable ColumnScope.() -> Unit) = Layout(
    {
        Box(Modifier.padding(start = 34.dp, end = 34.dp, top = 4.dp, bottom = 1.dp)) {
            // TalkBack hears it with the words, as one thing.
            if (said != null) Text(said.who, TextLook.toolDetail, colors.soft, Modifier.clearAndSetSemantics {}, TextAlign.Center)
        }
        Scrolling {
            if (said != null) {
                Text(said.said, TextLook.callSaid, colors.ink, Modifier.semantics { contentDescription = "${said.who.said}, ${said.said.said}" }.padding(bottom = 8.dp), TextAlign.Center)
            }
            words()
        }
    },
) { (name, rest), constraints ->
    val loose = constraints.copy(minWidth = 0, minHeight = 0)
    val above = if (said == null) null else name.measure(loose).takeIf { !constraints.hasBoundedHeight || it.height + rest.maxIntrinsicHeight(constraints.maxWidth) - BELOW_WORDS.roundToPx() <= constraints.maxHeight }
    val from = above?.height ?: 0
    val below = rest.measure(if (constraints.hasBoundedHeight) loose.copy(maxHeight = constraints.maxHeight - from) else loose)
    layout(constraints.maxWidth, from + below.height) {
        above?.place((constraints.maxWidth - above.width) / 2, 0)
        below.place((constraints.maxWidth - below.width) / 2, from)
    }
}

/** So much below the last words is empty, whichever they are. Nobody misses it when it's all that doesn't fit. */
private val BELOW_WORDS = 10.dp

/** What there is more of fades at the edge behind which it lies. */
@Composable
private fun Scrolling(words: @Composable ColumnScope.() -> Unit) {
    val scroll = rememberScrollState()
    val empty = with(LocalDensity.current) { BELOW_WORDS.roundToPx() }
    LaunchedEffect(scroll.maxValue, empty) { if (scroll.maxValue != Int.MAX_VALUE) scroll.scrollTo(if (scroll.maxValue <= empty) 0 else scroll.maxValue) }
    Column(
        // The ground below the words has another color at each height, so they can't fade into one: they lose their own strength.
        Modifier.fillMaxWidth().graphicsLayer { compositingStrategy = if (scroll.canScrollBackward || scroll.canScrollForward) CompositingStrategy.Offscreen else CompositingStrategy.Auto }
            .drawWithContent {
                drawContent()
                // The last line stays whole, also where there's hardly room for more than that one.
                val most = (size.height - 26.sp.toPx() - 12.dp.toPx()).coerceIn(0f, 20.dp.toPx())
                // Never higher than what is hidden. Otherwise a few pixels too much would fade a line that can be read.
                val top = minOf(most, scroll.value.toFloat())
                val bottom = minOf(most, (scroll.maxValue - scroll.value).toFloat())
                val edge = listOf(Color.Transparent, Color.Black)
                if (top > 0f) drawRect(Brush.verticalGradient(edge, 0f, top), size = Size(size.width, top), blendMode = BlendMode.DstIn)
                if (bottom > 0f) {
                    drawRect(Brush.verticalGradient(edge.reversed(), size.height - bottom, size.height), Offset(0f, size.height - bottom), Size(size.width, bottom), blendMode = BlendMode.DstIn)
                }
            }
            .verticalScroll(scroll).padding(horizontal = 34.dp, vertical = 4.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        content = words,
    )
}

/**
 * How a call stands, in one short line: "Connecting…", "Looking it up". TalkBack says it by itself when it changes.
 *
 * @param color the Fonso's. It's made as dark or as light as words need it. Without one the line has the color of the ink.
 * @param sign before the words.
 */
@Composable
fun CallStands(words: Words, color: Int? = null, sign: Sign? = null) {
    val look = colors
    val its = remember(look, color) { color?.let { look.forWords(Color(it)) } ?: look.ink }
    Row(
        Modifier.semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }.padding(bottom = 6.dp), Arrangement.spacedBy(6.dp), Alignment.CenterVertically,
    ) {
        if (sign != null) Drawn(sign, 17.dp, its)
        Text(words, TextLook.halfButton, its, Modifier.weight(1f, fill = false), TextAlign.Center)
    }
}

/** Why a call is over, or couldn't begin. */
@Composable
fun CallIsOver(why: Words) = Text(why, TextLook.callEnd, colors.ink, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, TextAlign.Center)

/** A small line above the [CallKeys], for something that one of them couldn't do. */
@Composable
fun CallKeyNote(words: Words) = Text(words, TextLook.toolDetail, colors.soft, Modifier.fillMaxWidth().padding(horizontal = 34.dp), TextAlign.Center)

/**
 * The round buttons of a call beside each other, each with its name below it. The first and the last one always stand where they stand when there
 * are four: the camera's comes only when the call has begun, and "End call" must not move away from a finger that is on its way there.
 */
@Composable
fun CallKeys(keys: @Composable () -> Unit) = CompositionLocalProvider(LocalDensity provides barDensity()) {
    Layout(keys, Modifier.padding(start = 10.dp, end = 10.dp, top = 12.dp, bottom = 24.dp)) { all, constraints ->
        if (all.isEmpty()) return@Layout layout(0, 0) {}
        val wanted = all.maxOf { it.maxIntrinsicWidth(Constraints.Infinity) } + 6.dp.roundToPx()
        val places = maxOf(4, all.size)
        val place = maxOf(79.dp.roundToPx(), wanted).coerceAtMost(constraints.maxWidth / places)
        val placed = all.map { it.measure(Constraints.fixedWidth(place)) }
        layout(place * places, placed.maxOf { it.height }) {
            placed.forEachIndexed { at, one -> one.placeRelative(if (all.size == 1) (place * (places - 1)) else at * place * (places - 1) / (all.size - 1), 0) }
        }
    }
}

/**
 * One of the [CallKeys].
 *
 * @param name stands below it, and is what TalkBack says.
 * @param isOn it has the Fonso's color.
 * @param isSwitch it's switched on and off, and TalkBack says which. Otherwise [says] tells how it stands.
 * @param isStarting it was pressed and has begun nothing yet. It can be pressed all the same: whoever has switched on the camera by mistake
 *   doesn't wait for it.
 * @param at where a [Menu] opens that this one opens.
 */
@Composable
fun CallKey(
    sign: Sign, name: Words, onPress: () -> Unit, isOn: Boolean = false, color: Int? = null, isSwitch: Boolean = false, says: Words? = null, isStarting: Boolean = false,
    at: MenuPlace? = null,
) {
    val look = LocalLook.current
    val fill = if (!isOn) look.colors.card else color?.let { Color(it).copy(alpha = 0.5f).compositeOver(look.colors.card) } ?: look.colors.chosen
    val stands = Modifier.semantics {
        if (isSwitch) toggleableState = ToggleableState(isOn)
        if (says != null) stateDescription = says.said
        if (isStarting) progressBarRangeInfo = ProgressBarRangeInfo.Indeterminate
    }
    Key(name, fill, if (isOn) fill else look.colors.hairline, stands.then(if (at == null) Modifier else Modifier.isPlace(at)), if (isSwitch) Role.Switch else Role.Button, onPress) {
        if (isStarting) Wheel(22.dp) else Drawn(sign, 25.dp, look.colors.ink)
    }
}

/** The one that ends the call. It has no way to be switched off: hanging up always works. */
@Composable
fun EndCallKey(name: Words, onPress: () -> Unit) {
    val look = LocalLook.current
    Key(name, look.colors.brick, look.colors.brick, Modifier, Role.Button, onPress) { Drawn(Sign.HangUp, 27.dp, look.colors.onBadge) }
}

@Composable
private fun Key(name: Words, fill: Color, line: Color, modifier: Modifier, role: Role, onPress: () -> Unit, sign: @Composable () -> Unit) =
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        Box(
            modifier.semantics { contentDescription = name.said }.size(62.dp).cardBack(LocalLook.current, 31.dp, fill = fill, line = line).pressed(Press.Yes, 31.dp, role, onPress = onPress),
            Alignment.Center,
        ) { sign() }
        Text(name, TextLook.toolDetail, colors.soft, Modifier.clearAndSetSemantics {}.padding(top = 6.dp), TextAlign.Center)
    }

/**
 * The picture that goes out of the phone's camera, with the button that turns to the other one. [PageOfCall] gives it its size.
 *
 * @param isComing the camera doesn't give a picture yet.
 * @param turn what TalkBack says of the button: to which camera it leads.
 * @param camera what Android draws there.
 */
@Composable
fun OwnPicture(isComing: Boolean, turn: Words, onTurn: () -> Unit, camera: @Composable () -> Unit) {
    val look = LocalLook.current
    Box(Modifier.fillMaxSize().cardBack(look, 20.dp).padding(2.dp).clip(RoundedCornerShape(18.dp)).background(GROUND)) {
        Box(Modifier.fillMaxSize(), propagateMinConstraints = true) { camera() }
        if (isComing) Box(Modifier.align(Alignment.Center)) { Wheel(24.dp) }
        else Box(
            Modifier.align(Alignment.BottomEnd).semantics { contentDescription = turn.said }.roomForFinger().pressed(Press.Yes, 24.dp, onPress = onTurn), Alignment.Center,
        ) { Box(Modifier.size(32.dp).box(look.colors.card.copy(alpha = 0.87f), 16.dp), Alignment.Center) { Drawn(Sign.Again, 17.dp, look.colors.ink) } }
    }
}

/**
 * The small form of a call above every other page, for [AlfonsoLook]. A tap on it leads back to the call, and its button ends it at once.
 *
 * @param words with whom, and for how long.
 * @param second how it stands, when that isn't as it always is.
 * @param isHeard the microphone is on. Whoever is on a call sees that on every page.
 * @param isOver there's no call any more, and the button takes the bar away.
 * @param end what TalkBack says of the button.
 */
@Composable
fun BarOfCall(face: FaceOf, whose: String, words: Words, second: Words?, isHeard: Boolean, isOver: Boolean, onTap: () -> Unit, end: Words, onEnd: () -> Unit) {
    val look = LocalLook.current
    val tint = remember(look, face.color) { tintOf(face.color, look) }
    CompositionLocalProvider(LocalDensity provides barDensity()) {
        Row(
            Modifier.fillMaxWidth().background(tint).windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)).padding(end = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier.weight(1f).pressed(Press.Yes, 13.dp, inside = 4.dp, onPress = onTap).heightIn(min = 52.dp).padding(start = 16.dp, end = 8.dp, top = 5.dp, bottom = 5.dp),
                Arrangement.spacedBy(10.dp), Alignment.CenterVertically,
            ) {
                Face(face, FaceSize.Small, whose)
                Column(Modifier.weight(1f)) {
                    Text(words, TextLook.halfButton, look.colors.ink)
                    if (second != null) Text(second, TextLook.toolDetail, look.colors.soft)
                }
                if (!isOver) Drawn(if (isHeard) Sign.Microphone else Sign.MicrophoneOff, 20.dp, look.colors.ink)
            }
            Box(Modifier.semantics { contentDescription = end.said }.roomForFinger().pressed(Press.Yes, 24.dp, onPress = onEnd), Alignment.Center) {
                Box(Modifier.size(38.dp).box(if (isOver) look.colors.card else look.colors.brick, 19.dp), Alignment.Center) {
                    if (isOver) Drawn(Sign.Close, 18.dp, look.colors.ink) else Drawn(Sign.HangUp, 20.dp, look.colors.onBadge)
                }
            }
        }
    }
}
