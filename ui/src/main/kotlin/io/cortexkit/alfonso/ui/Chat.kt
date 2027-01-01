package io.cortexkit.alfonso.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import kotlinx.coroutines.delay

// The parts of a chat between the person and one Fonso. Its rows are cut into pieces, so that a long reply is never built in one frame, and each piece draws
// its part of the ground.

/**
 * The bar over a chat: the menu, the name with the phone beside it, and a [BarGroup]. On a narrow phone its things move closer together.
 *
 * @param name null while nobody knows whose chat it is.
 * @param onCall calls the Fonso. Null while nobody can call it, and then no phone stands there.
 * @param call what TalkBack says of that: "Call Juniper".
 */
@Composable
fun ChatBar(start: @Composable () -> Unit, name: Words?, onCall: (() -> Unit)?, call: Words, end: @Composable () -> Unit) =
    CompositionLocalProvider(LocalDensity provides barDensity()) {
        Layout(
            {
                Box { start() }
                Box { if (name != null) CalledName(name, onCall, call) }
                Box { end() }
            },
            Modifier.fillMaxWidth(),
        ) { (left, middle, right), constraints ->
            val loose = constraints.copy(minWidth = 0, minHeight = 0)
            val first = left.measure(loose)
            val last = right.measure(loose)
            val wanted = middle.maxIntrinsicWidth(constraints.maxHeight)
            // 14 beside the round buttons, of which 2 are room for a finger.
            val far = 12.dp.roundToPx()
            val close = 4.dp.roundToPx()
            val side = if (first.width + last.width + wanted + 2 * far + 2 * close <= constraints.maxWidth) far else close
            val room = (constraints.maxWidth - first.width - last.width - 2 * side - 2 * close).coerceAtLeast(0)
            val its = middle.measure(loose.copy(maxWidth = room))
            val height = maxOf(56.dp.roundToPx(), its.height)
            layout(constraints.maxWidth, height) {
                first.placeRelative(side, (height - first.height) / 2)
                last.placeRelative(constraints.maxWidth - side - last.width, (height - last.height) / 2)
                val least = side + first.width + close
                // In the middle of what the buttons leave, because one side of the bar is much longer than the other.
                its.placeRelative(least + (room - its.width) / 2, (height - its.height) / 2)
            }
        }
    }

@Composable
private fun CalledName(name: Words, onCall: (() -> Unit)?, call: Words) {
    val look = LocalLook.current
    val touch = if (onCall == null) Modifier.semantics(mergeDescendants = true) { heading() } else Modifier.pressed(Press.Yes, 22.dp, onPress = onCall)
        .semantics { contentDescription = "${name.said}, ${call.said}" }
    Box(Modifier.roomForFinger(), Alignment.Center) {
        Row(
            Modifier.cardBack(look, 22.dp).then(touch).heightIn(min = 44.dp).padding(start = 14.dp, end = if (onCall == null) 14.dp else 12.dp, top = 5.dp, bottom = 5.dp),
            Arrangement.spacedBy(10.dp), Alignment.CenterVertically,
        ) {
            Text(name, TextLook.name, look.colors.ink, Modifier.weight(1f, fill = false), TextAlign.Center, lines = 2)
            if (onCall != null) Drawn(Sign.Call, 18.dp, look.colors.soft)
        }
    }
}

/** Details and calls are separate targets; opening one mustn't perform the other. */
@Composable
fun DeskChatBar(name: Words?, details: () -> Unit, onCall: (() -> Unit)?, call: Words, end: @Composable () -> Unit) {
    CompositionLocalProvider(LocalDensity provides barDensity()) {
        val look = LocalLook.current
        Row(
            Modifier.fillMaxWidth().heightIn(min = 60.dp).padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically,
        ) {
            if (name != null) Row(
                Modifier.weight(1f, fill = false).padding(end = 8.dp).cardBack(look, 22.dp), verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    Modifier.weight(1f, fill = false).heightIn(min = 48.dp).pressed(Press.Yes, 22.dp, onPress = details)
                        .semantics(mergeDescendants = true) { heading() }.padding(horizontal = 14.dp),
                    Alignment.CenterStart,
                ) { Text(name, TextLook.name, look.colors.ink, lines = 2) }
                if (onCall != null) GroupButton(Sign.Call, call, onCall)
            } else Spacer(Modifier.weight(1f))
            end()
        }
    }
}

/** Several [GroupButton]s on one ground. */
@Composable
fun BarGroup(content: @Composable () -> Unit) = Box(contentAlignment = Alignment.Center) {
    val look = LocalLook.current
    Row(Modifier.padding(vertical = 2.dp).cardBack(look, 22.dp), verticalAlignment = Alignment.CenterVertically) { content() }
}

/**
 * A sign in a [BarGroup].
 *
 * @param count as on a [RoundButton].
 * @param at the place at which a menu opens.
 */
@Composable
fun GroupButton(sign: Sign, name: Words, onPress: () -> Unit, count: Long = 0, tone: Tone = Tone.Amber, at: MenuPlace? = null, dot: Dotted? = null) = Box(
    if (at == null) Modifier else Modifier.isPlace(at), Alignment.Center,
) {
    Box(
        Modifier.roomForFinger().semantics {
            contentDescription = name.said
            if (count > 0) stateDescription = count.toString() else if (dot != null) stateDescription = dot.means.said
        }.pressed(Press.Yes, 22.dp, inside = 2.dp, onPress = onPress).size(48.dp, 44.dp),
        Alignment.Center,
    ) { Drawn(sign, 21.dp, colors.ink) }
    if (count > 0) Box(Modifier.align(Alignment.TopCenter).padding(start = 20.dp, top = 5.dp).clearAndSetSemantics {}) { Number(count, tone) }
    else if (dot != null) Dot(dot.stands, 11, Modifier.align(Alignment.TopEnd).padding(top = 3.dp, end = 3.dp), ring = colors.card)
}

/** On what the words of a chat stand. */
enum class TalkGround(internal val corner: Dp, internal val side: Dp, internal val ends: Dp) {
    /** The person's own words, at the end of the line. */
    Own(18.dp, 14.dp, 10.dp),

    /** What a Fonso has sent as a message, at the beginning of the line. */
    Reply(18.dp, 14.dp, 12.dp),

    /** A stretch of a Fonso's work, over the whole width. */
    Work(12.dp, 12.dp, 6.dp),

    /** The page itself, over the whole width. */
    Paper(0.dp, 0.dp, 0.dp),
}

/** How far the rows of a chat are from the edges of the page. */
val TALK_SIDE = 16.dp

/** The room on each side of the words on this ground. */
val TalkGround.beside: Dp get() = side

/** The room above the first and below the last words on it. */
val TalkGround.aboveAndBelow: Dp get() = ends

/** How much of the page a bubble may take. With large letters it gets all of it. */
fun TalkGround.widest(fontScale: Float): Float = when {
    this == TalkGround.Own -> 0.84f
    this == TalkGround.Reply && fontScale <= 1.3f -> 0.94f
    else -> 1f
}

/**
 * One piece of a bubble or of a box. Several of them below each other look like one.
 *
 * @param width of the ground in pixels, for [TalkGround.Own] and [TalkGround.Reply]: whoever measures the words knows it for all of its pieces.
 * @param above the room above the first piece.
 * @param held what a long press offers. Without any a long press selects words of the text, as Android does it everywhere.
 * @param whose the same for all pieces of one message: they come to the front together when it's held.
 * @param isLit the message that somebody was looking for. Its color goes by itself.
 * @param start stands before the last piece of the person's own words, at the lower end: that they haven't gone out.
 */
@Composable
fun TalkPiece(
    ground: TalkGround, isFirst: Boolean, isLast: Boolean, width: Int = 0, above: Dp = 0.dp, held: List<MenuItem> = emptyList(), whose: String? = null, isLit: Boolean = false,
    start: (@Composable () -> Unit)? = null, content: @Composable () -> Unit,
) {
    val look = colors
    val room = if (isFirst) above else 0.dp
    val fill = when (ground) {
        TalkGround.Own -> look.chosen
        TalkGround.Reply, TalkGround.Work -> look.reply
        TalkGround.Paper -> null
    }
    val back = if (fill == null) Modifier else Modifier.drawWithCache {
        val round = CornerRadius(minOf(ground.corner.toPx(), size.width / 2))
        // The edges between two pieces are straight, so nothing is seen of them.
        val upper = if (isFirst) round else CornerRadius.Zero
        val lower = if (isLast) round else CornerRadius.Zero
        val area = Path().apply { addRoundRect(RoundRect(0f, 0f, size.width, size.height, upper, upper, lower, lower)) }
        onDrawBehind { drawPath(area, fill) }
    }
    val inside = Modifier.padding(start = ground.side, end = ground.side, top = if (isFirst) ground.ends else 0.dp, bottom = if (isLast) ground.ends else 0.dp)
    val lit = if (isLit) Modifier.litFor() else Modifier
    Box(lit.fillMaxWidth().padding(top = room).padding(horizontal = TALK_SIDE), if (ground == TalkGround.Own) Alignment.CenterEnd else Alignment.CenterStart) {
        val wide = if (width == 0) Modifier.fillMaxWidth() else with(LocalDensity.current) { Modifier.width(width.toDp()) }
        if (start == null) Held(held, whose) { touch, lifts -> Box(wide.then(lifts).then(back).then(touch).then(inside)) { content() } }
        else Row(horizontalArrangement = Arrangement.spacedBy(0.dp), verticalAlignment = Alignment.CenterVertically) {
            start()
            Held(held, whose) { touch, lifts -> Box(wide.then(lifts).then(back).then(touch).then(inside)) { content() } }
        }
    }
}

/** The color of something that was found, over the whole width. It goes by itself, so that nobody takes it for something that is marked. */
@Composable
private fun Modifier.litFor(): Modifier {
    val strength = remember { Animatable(1f) }
    LaunchedEffect(Unit) {
        delay(1_600)
        strength.animateTo(0f, tween(800))
    }
    val color = colors.wash
    return drawBehind {
        val over = 3.dp.toPx()
        drawRect(color, Offset(0f, -over), Size(size.width, size.height + 2 * over), alpha = strength.value)
    }
}

/**
 * A long press opens a menu with these. TalkBack has them as actions of everything inside.
 *
 * @param whose comes to the front meanwhile, with everything else on the page that has the same, and the menu stands at it. Without it, or outside of
 *   [LocalLifts], the menu stands at the finger.
 * @param content gets where a finger is felt, and what draws a picture of it for the front.
 */
@Composable
internal fun Held(items: List<MenuItem>, whose: String? = null, content: @Composable (touch: Modifier, lifts: Modifier) -> Unit) {
    if (items.isEmpty()) return content(Modifier, Modifier)
    val hold = remember { Hold() }
    hold.actions = remember(items) { items.filter { it.press == Press.Yes }.map { item -> CustomAccessibilityAction(item.words.said) { item.onPress(); true } } }
    val place = rememberMenuPlace()
    var isOpen by remember { mutableStateOf(false) }
    val lifts = LocalLifts.current.takeIf { whose != null }
    val lifted = if (lifts == null || whose == null) Modifier else Modifier.canLift(lifts, whose)
    CompositionLocalProvider(LocalHold provides hold) {
        content(Modifier.heldAt(hold, place) {
            place.brings(whose?.let { lifts?.of(it) })
            isOpen = true
        }, lifted)
    }
    if (isOpen) {
        if (lifts != null) DisposableEffect(lifts) {
            lifts.held = whose
            onDispose { lifts.held = null }
        }
        Menu(items, place, { isOpen = false })
    }
}

/** A small line below somebody's own words, at the end of the line: how they stand. */
@Composable
fun TalkStands(words: Words, isUnderWay: Boolean = false, tone: Tone = Tone.Soft) = Row(
    Modifier.semantics(mergeDescendants = true) {}.fillMaxWidth().padding(start = 46.dp, end = TALK_SIDE + 4.dp, top = 4.dp), Arrangement.spacedBy(6.dp, Alignment.End), Alignment.CenterVertically,
) {
    if (isUnderWay) Wheel(12.dp)
    Text(words, TextLook.meta, tone.color(colors), Modifier.weight(1f, fill = false), TextAlign.End)
}

/** Changing the reason must not move nearby messages. A tap opens the full text and its actions. */
@Composable
fun TalkWait(words: Words, place: MenuPlace, onPress: () -> Unit) = Box(
    Modifier.fillMaxWidth().padding(start = 46.dp, end = TALK_SIDE + 4.dp, top = 4.dp)
        .isPlace(place).folds(false, onPress).pressed(Press.Yes, 8.dp, onPress = onPress),
    contentAlignment = Alignment.CenterEnd,
) {
    Text(words, TextLook.meta, colors.soft, align = TextAlign.End, lines = 3, minLines = 3)
}

/** The link already has room for a finger. The field below supplies the gap to the keyboard bar. */
@Composable
fun ChatFieldCard(reason: Words, help: Words?, link: Words?, onPress: () -> Unit) {
    Column(
        Modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))
            .wrapContentWidth().widthIn(max = 600.dp).fillMaxWidth().padding(horizontal = TALK_SIDE)
            .cardBack(LocalLook.current, line = colors.hairline)
            .padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = if (link == null) 12.dp else 2.dp),
    ) {
        Paragraph(reason, Letters.RowName)
        if (help != null) {
            Spacer(Modifier.size(5.dp))
            Paragraph(help)
        }
        if (link != null) TextLink(link, onPress)
    }
}

/** A notice above the field. Its space stays the same when the action is refused. */
@Composable
fun ChatFieldNote(words: Words, action: Words, press: Press, onPress: () -> Unit) {
    val width = Modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))
        .wrapContentWidth().widthIn(max = 600.dp).fillMaxWidth().background(colors.paper).padding(horizontal = TALK_SIDE)
    if (areLettersLarge) Column(width, horizontalAlignment = Alignment.End) {
        Text(words, TextLook.meta, colors.soft, Modifier.fillMaxWidth(), lines = 3, minLines = 3)
        SmallButton(action, onPress, press)
    } else Row(width, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        Text(words, TextLook.meta, colors.soft, Modifier.weight(1f), lines = 3, minLines = 3)
        SmallButton(action, onPress, press)
    }
}

/** For so many milliseconds a light crosses the words of a [NowLine], and so long is it from one to the next. */
private const val CROSSES = 1_100L
private const val EACH = 3_000L

/** What the Fonso does just now, at the end of a chat. A soft light crosses it every three seconds. With "Remove animations" it rests. */
@Composable
fun NowLine(words: Words) = Row(
    Modifier.semantics(mergeDescendants = true) {}.fillMaxWidth().padding(start = TALK_SIDE + 2.dp, end = TALK_SIDE + 2.dp, top = 14.dp, bottom = 4.dp),
    Arrangement.spacedBy(9.dp), Alignment.CenterVertically,
) {
    Wheel()
    val moving = rememberMoving()
    // Between two lights it's always the same, so that nothing is drawn for this line then.
    val crossed = remember(moving) { derivedStateOf { if (moving.time == 0L) CROSSES else (moving.time % EACH).coerceAtMost(CROSSES) } }
    val look = colors
    // The light is drawn only where the letters are, and only read while drawing.
    Text(
        words, TextLook.state, look.soft,
        moving.seen.graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen }.drawWithCache {
            val wide = 60.dp.toPx()
            val light = Brush.horizontalGradient(listOf(look.paper.copy(alpha = 0f), look.paper.copy(alpha = 0.6f), look.paper.copy(alpha = 0f)), 0f, wide)
            onDrawWithContent {
                drawContent()
                val time = crossed.value
                if (time == CROSSES) return@onDrawWithContent
                val at = (size.width + wide) * time / CROSSES - wide
                drawContext.transform.translate(at, 0f)
                drawRect(light, Offset.Zero, Size(wide, size.height), blendMode = BlendMode.SrcAtop)
                drawContext.transform.translate(-at, 0f)
            }
        },
    )
}
