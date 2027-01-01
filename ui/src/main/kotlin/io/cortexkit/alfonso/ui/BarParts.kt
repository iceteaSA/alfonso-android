package io.cortexkit.alfonso.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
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
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/** So long is something held that can't be taken back, in milliseconds. `HOLD` of `rust/phone-commands` is the same. */
const val HELD_FOR = 1_500

/** The white field of a [Bar]: words that are being written, or what stands in their place. */
@Composable
fun BarBox(content: @Composable ColumnScope.() -> Unit) =
    Column(Modifier.fillMaxWidth().heightIn(min = 44.dp).cardBack(LocalLook.current, 22.dp), Arrangement.Center, content = content)

/**
 * Hears each finger on a button, for whoever decides what holding it means. Places are in pixels from the button's upper left corner, and
 * times are those of Android's touches (`SystemClock.uptimeMillis`).
 */
@Stable
interface Touches {
    fun down(width: Int, height: Int, at: Long)
    fun move(x: Float, y: Float, at: Long)
    fun up(x: Float, y: Float, at: Long)

    /** Android has taken the finger away, or the button has gone from under it. */
    fun takenAway(at: Long)
}

/** Something else that can be done with a button, for somebody who can't hold it. TalkBack offers it in its menu. */
@Stable
class ByName(internal val name: Words, internal val does: () -> Unit)

/**
 * The round button before the field, with a Fonso in it.
 *
 * @param onTap also what TalkBack and a keyboard do with it. A finger is only heard by [touches], if there are any: they decide what a tap is.
 * @param isThinking a small cloud stands above it.
 * @param shakes with each other number it shakes once: what the person wants isn't possible, and the words for it stand elsewhere.
 */
@Composable
fun FaceButton(
    face: FaceOf, name: Words, onTap: () -> Unit, touches: Touches? = null, more: ByName? = null, isThinking: Boolean = false, shakes: Int = 0,
) {
    val look = LocalLook.current
    val says = Modifier.semantics {
        contentDescription = name.said
        if (more != null) customActions = listOf(CustomAccessibilityAction(more.name.said) { more.does(); true })
    }
    Box(Modifier.roomForFinger().shaken(shakes), Alignment.Center) {
        Box(
            says.size(44.dp).cardBack(look, 22.dp).pressed(Press.Yes, 22.dp, onPress = onTap)
                // Inside of the ordinary touch, so it has each finger first and leaves it nothing.
                .then(if (touches == null) Modifier else Modifier.pointerInput(touches) { gives(touches) }),
            Alignment.Center,
        ) { Face(face, FaceSize.Bar) }
        if (isThinking) Cloud()
    }
}

/** With each other number it shakes once. */
@Composable
private fun Modifier.shaken(shakes: Int): Modifier {
    val aside = remember { Animatable(0f) }
    val before = remember { intArrayOf(shakes) }
    LaunchedEffect(shakes) {
        if (before[0] == shakes) return@LaunchedEffect
        before[0] = shakes
        for (to in listOf(1f, -1f, 0.6f, -0.6f, 0f)) aside.animateTo(to, tween(60))
    }
    return graphicsLayer { translationX = aside.value * 5.dp.toPx() }
}

private suspend fun PointerInputScope.gives(touches: Touches) = awaitEachGesture {
    val down = awaitFirstDown()
    down.consume()
    touches.down(size.width, size.height, down.uptimeMillis)
    var last = down.uptimeMillis
    var isDown = true
    try {
        while (isDown) {
            val change = awaitPointerEvent().changes.firstOrNull { it.id == down.id } ?: continue
            last = change.uptimeMillis
            // Compose says that Android has taken a touch away by lifting the finger in an event that is used up already.
            if (!change.pressed && change.isConsumed) break
            change.consume()
            isDown = change.pressed
            if (isDown) touches.move(change.position.x, change.position.y, last) else touches.up(change.position.x, change.position.y, last)
        }
    } finally {
        if (isDown) touches.takenAway(last)
    }
}

/**
 * A cloud with three dots that come one after the other, and two smaller ones that lead down to the creature.
 *
 * All of it stays above the button. The field beside it grows upwards with each line and each file, and would lie over what stands to the side.
 */
@Composable
private fun Cloud() {
    val look = colors
    val moving = rememberMoving()
    Spacer(
        moving.seen.size(44.dp).drawBehind {
            val time = moving.time
            val one = 1.dp.toPx()
            fun x(at: Float, width: Float) = if (layoutDirection == LayoutDirection.Rtl) size.width - (at + width) * one else at * one
            fun piece(left: Float, top: Float, width: Float, height: Float) {
                val corner = CornerRadius(height / 2 * one)
                drawRoundRect(look.card, Offset(x(left, width), top * one), Size(width * one, height * one), corner)
                drawRoundRect(look.hairline, Offset(x(left, width), top * one), Size(width * one, height * one), corner, Stroke(0.75.dp.toPx()))
            }
            piece(30f, -4f, 6f, 6f)
            piece(27f, -14f, 9f, 9f)
            piece(-1f, -42f, 46f, 26f)
            for (dot in 0..2) {
                // Each is at its darkest a third of the time behind the one before it.
                val phase = ((time / 1_200f - dot / 3f) % 1f + 1f) % 1f
                val strength = if (time == 0L) 1f else 0.35f + 0.65f * (1f - minOf(phase, 1f - phase) * 2f)
                drawCircle(look.soft, 2.5f * one, Offset(x(13f + dot * 9f, 0f), -29f * one), strength)
            }
        },
    )
}

/** The round button at the end of the field that sends what stands there. While something of it isn't ready yet it's [Press.UnderWay], and pale when it can't be sent as it is. */
@Composable
fun SendButton(name: Words, onPress: () -> Unit, press: Press = Press.Yes) {
    val look = colors
    Box(Modifier.semantics { contentDescription = name.said }.size(42.dp, 44.dp).pressed(press, 21.dp, inside = 1.dp, onPress = onPress), Alignment.Center) {
        Box(Modifier.size(30.dp).alpha(if (press.isPale) 0.35f else 1f).box(look.button, 15.dp), Alignment.Center) {
            if (press == Press.UnderWay) Wheel(16.dp, look.onButton.copy(alpha = 0.25f), look.onButton) else Drawn(Sign.Send, 20.dp, look.onButton)
        }
    }
}

/**
 * The round button at the end of the field that stops something. It has to be held for [HELD_FOR], and a ring around it shows how long still.
 * TalkBack does it with its double tap, because that one never happens by accident.
 */
@Composable
fun StopButton(name: Words, onHeld: () -> Unit, press: Press = Press.Yes) {
    val look = colors
    val holding = rememberHolding(onHeld, {})
    Box(Modifier.heldButton(name, holding, press, onHeld).size(42.dp, 44.dp), Alignment.Center) {
        Spacer(
            Modifier.size(40.dp).drawBehind {
                val part = holding.part.value
                if (part == 0f) return@drawBehind
                val width = 2.5.dp.toPx()
                val box = Size(size.width - width, size.height - width)
                val at = Offset(width / 2, width / 2)
                drawArc(look.hairline, 0f, 360f, useCenter = false, at, box, style = Stroke(width))
                drawArc(look.ink, -90f, 360f * part, useCenter = false, at, box, style = Stroke(width, cap = StrokeCap.Round))
            },
        )
        Box(Modifier.size(30.dp).box(look.button, 15.dp), Alignment.Center) {
            if (press == Press.UnderWay) Wheel(16.dp, look.onButton.copy(alpha = 0.25f), look.onButton) else Spacer(Modifier.size(12.dp).box(look.onButton, 3.dp))
        }
    }
}

/**
 * The button that runs a command, in the place of "send".
 *
 * @param said what TalkBack says, where that's more than what stands there.
 * @param isHeld it has to be held for [HELD_FOR]. It fills from its beginning meanwhile.
 * @param onPress with whether it was held for the whole time. A short tap on one that has to be held comes, too, so that the page can say it.
 */
@Composable
fun RunButton(words: Words, isHeld: Boolean, onPress: (wasHeld: Boolean) -> Unit, isOn: Boolean = true, said: Words = words) {
    val look = colors
    val fill = if (isOn) look.button else look.chosen
    val ink = if (isOn) look.onButton else look.soft
    val body = @Composable { holding: Holding? ->
        Box(
            Modifier.box(fill, 18.dp).drawWithCache {
                val corner = CornerRadius(18.dp.toPx())
                onDrawBehind {
                    val part = holding?.part?.value ?: 0f
                    if (part == 0f) return@onDrawBehind
                    val until = size.width * part
                    val isTurned = layoutDirection == LayoutDirection.Rtl
                    clipRect(if (isTurned) size.width - until else 0f, 0f, if (isTurned) size.width else until, size.height) { drawRoundRect(look.moss, cornerRadius = corner) }
                }
            }.heightIn(min = 36.dp).padding(horizontal = 14.dp, vertical = 7.dp),
            Alignment.Center,
        ) {
            val says = if (said == words) Modifier else Modifier.clearAndSetSemantics { contentDescription = said.said }
            Text(words, TextLook.smallButton, ink, says, align = TextAlign.Center)
        }
    }
    val press = if (isOn) Press.Yes else Press.UnderWay
    if (!isHeld) {
        val quiet = if (isOn) Modifier.pressed(Press.Yes, 18.dp) { onPress(false) } else Modifier.semantics(mergeDescendants = true) { role = Role.Button; disabled() }
        return Box(Modifier.roomForFinger().then(quiet), Alignment.Center) { body(null) }
    }
    val holding = rememberHolding({ onPress(true) }, { onPress(false) })
    Box(Modifier.heldButton(said, holding, press) { onPress(true) }.roomForFinger(), Alignment.Center) {
        Box(Modifier.clearAndSetSemantics {}) { body(holding) }
    }
}

/** How far a button is held, from 0 to 1. */
private class Holding(val scope: CoroutineScope, val onHeld: () -> Unit, val onShort: () -> Unit) {
    val part = Animatable(0f)

    suspend fun PointerInputScope.watches() = awaitEachGesture {
        val down = awaitFirstDown()
        down.consume()
        val fills = scope.launch {
            part.snapTo(0f)
            part.animateTo(1f, tween(HELD_FOR, easing = LinearEasing))
        }
        val freedom = 40.dp.toPx()
        var isLifted = false
        try {
            val isOver = withTimeoutOrNull(HELD_FOR.toLong()) {
                while (true) {
                    val change = awaitPointerEvent().changes.firstOrNull { it.id == down.id } ?: continue
                    isLifted = !change.pressed && !change.isConsumed
                    if (!change.pressed) break
                    val (x, y) = change.position
                    if (x < -freedom || y < -freedom || x > size.width + freedom || y > size.height + freedom) break
                    change.consume()
                }
                true
            }
            if (isOver == null) onHeld() else if (isLifted) onShort()
        } finally {
            fills.cancel()
            scope.launch { part.snapTo(0f) }
        }
    }
}

@Composable
private fun rememberHolding(onHeld: () -> Unit, onShort: () -> Unit): Holding {
    val held by rememberUpdatedState(onHeld)
    val short by rememberUpdatedState(onShort)
    val scope = rememberCoroutineScope()
    return remember(scope) { Holding(scope, { held() }, { short() }) }
}

private fun Modifier.heldButton(name: Words, holding: Holding, press: Press, onHeld: () -> Unit): Modifier = semantics(mergeDescendants = true) {
    role = Role.Button
    contentDescription = name.said
    if (press == Press.Yes) onClick { onHeld(); true } else disabled()
}.then(if (press == Press.Yes) Modifier.pointerInput(holding) { with(holding) { watches() } } else Modifier)

/** A command in the field, in place of the words, with the button that runs it. A name that is too long for the rest of the line is cut off at its end. */
@Composable
fun CommandInBar(title: Words, remove: Words?, onRemove: () -> Unit, run: (@Composable () -> Unit)? = null) {
    val look = colors
    val chip = @Composable {
        Text(title, TextLook.smallButton, look.ink, Modifier.clearAndSetSemantics {}, lines = 1)
    }
    Layout(
        {
            Text(own("/"), TextLook.smallButton, look.faint, Modifier.semantics { contentDescription = title.said })
            chip()
            if (remove != null) {
                Box(Modifier.semantics { contentDescription = remove.said }.roomForFinger().pressed(Press.Yes, 15.dp, inside = 8.dp, onPress = onRemove), Alignment.Center) {
                    Drawn(Sign.Close, 15.dp, look.soft)
                }
            } else Spacer(Modifier.size(12.dp, 48.dp))
            Box { run?.invoke() }
            Spacer(Modifier.box(look.chosen, 16.dp))
        },
        Modifier.fillMaxWidth().padding(start = 6.dp, end = 5.dp),
    ) { (slash, name, close, end, back), constraints ->
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        val gap = 8.dp.roundToPx()
        val inside = 12.dp.roundToPx()
        val between = 4.dp.roundToPx()
        val mark = slash.measure(loose)
        val cross = close.measure(loose)
        // Beside the cross there's room for a finger already.
        val bare = inside + mark.width + cross.width
        val run = end.measure(loose.copy(maxWidth = (constraints.maxWidth - bare - between - gap).coerceAtLeast(0)))
        val atEnd = if (run.width == 0) 0 else gap + run.width
        val words = name.measure(loose.copy(maxWidth = (constraints.maxWidth - bare - between - atEnd).coerceAtLeast(0)))
        val chipWidth = bare + words.width + between
        val chipHeight = maxOf(32.dp.roundToPx(), mark.height + 8.dp.roundToPx())
        val behind = back.measure(Constraints.fixed(chipWidth, chipHeight))
        val height = maxOf(44.dp.roundToPx(), run.height - 4.dp.roundToPx(), chipHeight)
        layout(constraints.maxWidth, height) {
            behind.placeRelative(0, (height - chipHeight) / 2)
            mark.placeRelative(inside, (height - mark.height) / 2)
            words.placeRelative(inside + mark.width + between, (height - words.height) / 2)
            cross.placeRelative(chipWidth - cross.width, (height - cross.height) / 2)
            run.placeRelative(constraints.maxWidth - run.width, (height - run.height) / 2)
        }
    }
}

/** How loud somebody is while they speak: the last values, the newest at the end. */
@Stable
class Levels {
    private val values = FloatArray(MOST)
    private var count = 0

    /** Read while drawing, so a new value draws the line anew and nothing else. */
    private var changes by mutableIntStateOf(0)

    /** From 0 to 1. */
    fun add(level: Float) {
        values[count % MOST] = level.coerceIn(0f, 1f)
        count++
        changes++
    }

    fun clear() {
        count = 0
        changes++
    }

    /** The value so many places before the newest. Null when there's none so old. */
    internal fun before(place: Int): Float? = if (changes < 0 || place >= minOf(count, MOST)) null else values[(count - 1 - place) % MOST]

    private companion object {
        /** More than fit into the widest bar. */
        const val MOST = 160
    }
}

/** What the strip in a [BarBox] says beside its words. */
enum class BarSign {
    /** The microphone is on. */
    Records,

    /** Letting go now throws it away. */
    Throws,
    Works,
}

/**
 * What stands in the place of the field, with its buttons at the end. When [fits] says that there's too little room beside them, they go below it,
 * and there they go on in the next line, so that nothing is cut off.
 *
 * @param fits whether the first part can be used in a width of so many pixels.
 */
@Composable
private fun InPlaceOfField(buttons: (@Composable () -> Unit)?, fits: MeasureScope.(first: IntrinsicMeasurable, width: Int) -> Boolean, content: @Composable () -> Unit) = Layout(
    {
        Box { content() }
        FlowRow(horizontalArrangement = Arrangement.End, itemVerticalAlignment = Alignment.CenterVertically) { buttons?.invoke() }
    },
    Modifier.fillMaxWidth().padding(start = 16.dp, end = if (buttons == null) 14.dp else 6.dp),
) { (first, last), constraints ->
    val loose = constraints.copy(minWidth = 0, minHeight = 0)
    val gap = if (buttons == null) 0 else 6.dp.roundToPx()
    val rest = constraints.maxWidth - last.maxIntrinsicWidth(constraints.maxHeight) - gap
    val isBeside = rest > 0 && fits(first, rest)
    val width = if (isBeside) rest else constraints.maxWidth - if (buttons == null) 0 else 10.dp.roundToPx()
    val end = last.measure(loose)
    val words = first.measure(loose.copy(minWidth = width, maxWidth = width))
    val least = 44.dp.roundToPx()
    if (isBeside) {
        val height = maxOf(least, words.height + 4.dp.roundToPx(), end.height - 4.dp.roundToPx())
        layout(constraints.maxWidth, height) {
            words.placeRelative(0, (height - words.height) / 2)
            end.placeRelative(constraints.maxWidth - end.width, (height - end.height) / 2)
        }
    } else {
        val above = 11.dp.roundToPx()
        layout(constraints.maxWidth, above + words.height + maxOf(above, end.height)) {
            words.placeRelative(0, above)
            end.placeRelative(constraints.maxWidth - end.width, above + words.height)
        }
    }
}

/** Somebody is speaking: a point, a line that moves with the voice, and the time. */
@Composable
fun SpeakingStrip(levels: Levels, time: Words, said: Words, buttons: (@Composable () -> Unit)? = null) {
    val look = colors
    InPlaceOfField(buttons, { _, width -> width >= (70 + 40 * fontScale).dp.roundToPx() }) {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(9.dp), Alignment.CenterVertically) {
            Spacer(Modifier.size(9.dp).drawBehind { drawCircle(look.brick) })
            Spacer(
                Modifier.weight(1f).height(22.dp).semantics { contentDescription = said.said }.drawBehind {
                    val width = 3.dp.toPx()
                    val step = 5.dp.toPx()
                    var place = 0
                    var x = size.width - width
                    while (x >= 0f) {
                        val level = levels.before(place) ?: break
                        val height = maxOf(width, level * size.height)
                        val at = if (layoutDirection == LayoutDirection.Rtl) size.width - x - width else x
                        drawRoundRect(look.soft, Offset(at, (size.height - height) / 2), Size(width, height), CornerRadius(width / 2))
                        place++
                        x -= step
                    }
                },
            )
            Text(time, TextLook.state, look.ink, Modifier.clearAndSetSemantics {})
        }
    }
}

/**
 * Words in place of the field, with what can be done at their end. They have two lines beside the buttons.
 *
 * @param said what TalkBack says, where that's more than what stands there.
 */
@Composable
fun BarWords(words: Words, said: Words = words, sign: BarSign? = null, end: (@Composable () -> Unit)? = null) {
    val look = colors
    val isWarning = sign == BarSign.Throws
    BarContent(end) {
        Row(Modifier.semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }, Arrangement.spacedBy(9.dp), Alignment.CenterVertically) {
            when (sign) {
                BarSign.Works -> Wheel()
                BarSign.Throws -> Drawn(Sign.Bin, 17.dp, look.brick)
                BarSign.Records -> Spacer(Modifier.size(9.dp).drawBehind { drawCircle(look.brick) })
                null -> Unit
            }
            Text(
                words, if (isWarning) TextLook.option else TextLook.second, if (isWarning) look.brick else if (sign == null) look.soft else look.ink,
                if (said == words) Modifier else Modifier.clearAndSetSemantics { contentDescription = said.said },
            )
        }
    }
}

/** Use the field's width to decide whether its actions go beside the text or below it. */
@Composable
fun BarContent(end: (@Composable () -> Unit)?, content: @Composable () -> Unit) {
    InPlaceOfField(end, { first, width -> width >= first.minIntrinsicWidth(Constraints.Infinity) && first.minIntrinsicHeight(width) <= 42.dp.toPx() * fontScale }, content)
}

/** The quiet way out beside the button that somebody most likely wants: "Cancel", "Discard". */
@Composable
fun QuietButton(words: Words, onPress: () -> Unit) {
    Box(Modifier.roomForFinger().pressed(Press.Yes, 8.dp, inside = 6.dp, onPress = onPress).padding(horizontal = 10.dp), Alignment.Center) {
        Text(words, TextLook.second, colors.soft)
    }
}

/**
 * A line above the field that belongs to it: which post is answered, or what became of a file. The cross takes it away.
 *
 * @param close what the cross does. Null for a line that goes by itself.
 * @param title whose words these are. Then only their beginning stands there, and a tap shows the rest.
 * @param said what TalkBack says for [title].
 */
@Composable
fun AboveField(words: Words, close: Words? = null, onClose: () -> Unit = {}, title: Words? = null, said: Words? = title, sign: Sign? = null, tone: Tone = Tone.Soft) {
    val look = colors
    var isOpen by remember(words) { mutableStateOf(title == null) }
    val opens = if (title == null) Modifier else Modifier.semantics(mergeDescendants = true) {
        if (isOpen) collapse { isOpen = false; true } else expand { isOpen = true; true }
    }.pressed(Press.Yes, 8.dp) { isOpen = !isOpen }.heightIn(min = 48.dp)
    Row(Modifier.fillMaxWidth().padding(start = 18.dp, end = 6.dp, bottom = 2.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        if (sign != null) Drawn(sign, 18.dp, tone.color(look))
        Column(Modifier.weight(1f).then(opens).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }, Arrangement.Center) {
            if (title != null) Text(title, TextLook.label, look.ink, if (said == null || said == title) Modifier else Modifier.semantics { contentDescription = said.said })
            Text(words, TextLook.toolDetail, tone.color(look), lines = if (isOpen) Int.MAX_VALUE else 1)
        }
        if (close != null) Box(Modifier.semantics { contentDescription = close.said }.size(48.dp).pressed(Press.Yes, 22.dp, inside = 4.dp, onPress = onClose), Alignment.Center) {
            Drawn(Sign.Close, 18.dp, look.soft)
        }
    }
}

/** What is wrong with the words in the field, below them, for a [Bar]. It goes by itself when it's put right. */
@Composable
fun BelowField(words: Words) = Text(
    words, TextLook.toolDetail, colors.brick, Modifier.fillMaxWidth().padding(start = 18.dp, end = 18.dp, top = 4.dp, bottom = 4.dp).semantics { liveRegion = LiveRegionMode.Polite },
)

/** A switch above the field that says how the words go out. While it's on, all of it has the color of what needs attention. */
@Composable
fun SwitchAboveField(sign: Sign, name: Words, words: Words, on: Boolean, onChange: (Boolean) -> Unit) {
    val look = colors
    Row(
        Modifier.padding(start = 10.dp, end = 10.dp, bottom = 8.dp).fillMaxWidth().box(if (on) look.wash else look.card, 18.dp, if (on) look.washLine else look.hairline)
            .padding(start = 14.dp, end = 12.dp, top = 8.dp, bottom = 8.dp),
        Arrangement.spacedBy(12.dp), Alignment.CenterVertically,
    ) {
        Drawn(sign, 21.dp, if (on) look.amber else look.soft)
        Column(Modifier.weight(1f)) {
            // The switch has the same name.
            Text(name, TextLook.option, look.ink, Modifier.clearAndSetSemantics {})
            Text(words, TextLook.toolDetail, look.soft, Modifier.semantics { liveRegion = LiveRegionMode.Polite })
        }
        Switch(on, name, onChange, tone = Tone.Amber)
    }
}

/** A small microphone in the field of somebody who has no creature's button. It's held like that one. */
@Composable
fun MicrophoneButton(name: Words, onTap: () -> Unit, touches: Touches, shakes: Int = 0) {
    Box(
        Modifier.semantics { contentDescription = name.said }.size(42.dp, 44.dp).shaken(shakes)
            .pressed(Press.Yes, 21.dp, onPress = onTap).pointerInput(touches) { gives(touches) },
        Alignment.Center,
    ) { Drawn(Sign.Microphone, 20.dp, colors.soft) }
}

/** The same with a ground of its own, for a field on a page. It looks like a [RoundButton] and is held like the creature's button. */
@Composable
fun RoundMicrophone(name: Words, onTap: () -> Unit, touches: Touches, shakes: Int = 0) = Box(Modifier.roomForFinger().shaken(shakes), Alignment.Center) {
    Box(
        Modifier.semantics { contentDescription = name.said }.size(44.dp).cardBack(LocalLook.current, 22.dp)
            .pressed(Press.Yes, 22.dp, onPress = onTap).pointerInput(touches) { gives(touches) },
        Alignment.Center,
    ) { Drawn(Sign.Microphone, 22.dp, colors.ink) }
}
