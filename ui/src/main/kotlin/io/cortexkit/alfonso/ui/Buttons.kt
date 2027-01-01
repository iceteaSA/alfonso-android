package io.cortexkit.alfonso.ui

import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SpokenWords
import kotlin.math.roundToInt
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** What a button is for, and so how it looks. */
enum class ButtonLook {
    /** The one thing that the page is for. At most one on a page. */
    Dark,

    /** Everything else that can be done. */
    Plain,

    /** The one thing, when it ends something for good. */
    Danger,

    /** The same beside another button that is the better choice. */
    DangerPlain,

    /** In the place of the one thing as long as something has to be read first. It can be pressed, and leads on to what is to be read. */
    Quiet,

    /** Sends what has been gathered on a page, from a bar that floats over it. */
    Amber,

    /** Something far-reaching that was pressed once, and that the next press does. Its words or those below it have to say so. */
    Armed,
}

internal class ButtonColors(val fill: Color, val words: Color, val line: Color, val ring: Color, val below: Color)

internal fun ButtonLook.of(colors: Colors) = when (this) {
    ButtonLook.Dark -> ButtonColors(colors.button, colors.onButton, Color.Unspecified, colors.onButton.copy(alpha = 0.25f), colors.onButton.copy(alpha = 0.75f))
    ButtonLook.Plain -> ButtonColors(colors.card, colors.ink, colors.hairline, colors.hairline, colors.soft)
    ButtonLook.Danger -> ButtonColors(colors.brick, colors.onBadge, Color.Unspecified, colors.onBadge.copy(alpha = 0.25f), colors.onBadge)
    ButtonLook.DangerPlain -> ButtonColors(colors.card, colors.brick, colors.brick.copy(alpha = 0.45f), colors.hairline, colors.soft)
    ButtonLook.Quiet -> ButtonColors(colors.chosen, colors.soft, Color.Unspecified, colors.hairline, colors.soft)
    ButtonLook.Amber -> ButtonColors(colors.amber, colors.onBadge, Color.Unspecified, colors.onBadge.copy(alpha = 0.35f), colors.onBadge)
    ButtonLook.Armed -> ButtonColors(colors.wash, colors.ink, colors.amber, colors.washLine, colors.soft)
}

/**
 * The large button at the end of a page or a sheet.
 *
 * While it's under way, the wheel stands at its end, and the words stay exactly where they were.
 *
 * @param onPress what happens. The page that comes after it says through [press] how it stands.
 * @param check how this phone checks the person after the press. Its sign stands on the button, so the words never speak of it. Null when there's no
 *   check, and as long as Android hasn't said which one it is.
 * @param below small lines on the button itself, for what belongs to the press: exactly what is allowed, and where.
 */
@Composable
fun MainButton(
    words: Words, onPress: () -> Unit, press: Press = Press.Yes, look: ButtonLook = ButtonLook.Dark, sign: Sign? = null, logo: Logo? = null,
    below: List<Words> = emptyList(), check: Means? = null,
) {
    // While something is under way, the words tell that, and nothing is left to be checked.
    val said = if (check == null || press == Press.UnderWay) words else words.saidWith(say(SpokenWords.check(check)))
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp)) {
        ButtonBody(said, onPress, press, look.of(colors), check?.sign ?: sign, logo, 52.dp, 26.dp, 20.dp, TextLook.button, Modifier.fillMaxWidth(), below)
        Reason(press, Modifier.padding(start = 8.dp, end = 8.dp, bottom = 4.dp))
    }
}

/** The one place that knows which sign a check has. */
internal val Means.sign get() = when (this) {
    Means.Fingerprint -> Sign.Finger
    Means.Face -> Sign.Face
    Means.ScreenLock -> Sign.Lock
}

/** Two buttons beside each other at the foot of a form, with half of the width each if their words allow it. When they don't fit at all, one stands below the other. */
@Composable
fun TwoButtons(first: @Composable () -> Unit, second: @Composable () -> Unit) =
    BesideOrBelow(Modifier.fillMaxWidth().padding(horizontal = 16.dp).padding(bottom = 8.dp), first, second)

/** [TwoButtons] in a [Card], which has its own room at the sides. */
@Composable
fun TwoButtonsInCard(first: @Composable () -> Unit, second: @Composable () -> Unit) = BesideOrBelow(Modifier.fillMaxWidth().padding(vertical = 8.dp), first, second)

/**
 * The foot of a page on which something was changed and isn't saved yet: how much, "Cancel" and "Save".
 *
 * All of it stands in one line. When the words are too long for that, they go above the buttons, and "Save" gets the rest of the line.
 *
 * @param words "2 changes". When it can't be saved now, the reason of [press] stands in their place and not below the button.
 */
@Composable
fun SaveButtons(words: Words, cancel: Words, onCancel: () -> Unit, save: Words, onSave: () -> Unit, press: Press = Press.Yes, cancelPress: Press = Press.Yes) {
    val look = colors
    Layout(
        {
            Box { Text(press.reason ?: words, TextLook.lineName, look.ink) }
            Box(Modifier.roomForFinger(), propagateMinConstraints = true) {
                ButtonBody(cancel, onCancel, cancelPress, ButtonLook.Plain.of(look), null, null, 44.dp, 22.dp, 18.dp, TextLook.halfButton, Modifier)
            }
            Box(Modifier.roomForFinger(), propagateMinConstraints = true) {
                ButtonBody(save, onSave, press, ButtonLook.Dark.of(look), null, null, 44.dp, 22.dp, 18.dp, TextLook.halfButton, Modifier)
            }
        },
        Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 6.dp),
    ) { (says, first, second), constraints ->
        val whole = constraints.maxWidth
        val gap = 9.dp.roundToPx()
        val inside = 6.dp.roundToPx()
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        fun wide(one: Measurable) = one.maxIntrinsicWidth(constraints.maxHeight) + 1
        val buttons = wide(first) + gap + wide(second)
        if (inside + wide(says) + gap + buttons <= whole) {
            val right = second.measure(loose)
            val left = first.measure(loose)
            val text = says.measure(loose)
            val height = maxOf(right.height, left.height, text.height)
            layout(whole, height) {
                text.placeRelative(inside, (height - text.height) / 2)
                left.placeRelative(whole - right.width - gap - left.width, (height - left.height) / 2)
                right.placeRelative(whole - right.width, (height - right.height) / 2)
            }
        } else {
            val text = says.measure(loose.copy(maxWidth = whole - 2 * inside))
            val isOneLine = buttons <= whole
            val left = first.measure(if (isOneLine) loose else loose.copy(minWidth = whole))
            val rest = if (isOneLine) whole - left.width - gap else whole
            val right = second.measure(loose.copy(minWidth = rest, maxWidth = rest))
            val top = text.height + 4.dp.roundToPx()
            layout(whole, top + if (isOneLine) maxOf(left.height, right.height) else left.height + right.height) {
                text.placeRelative(inside, 0)
                // One below the other, the one that people come for is the first.
                left.placeRelative(0, if (isOneLine) top else top + right.height)
                right.placeRelative(if (isOneLine) left.width + gap else 0, top)
            }
        }
    }
}

/**
 * A button of 44, for [TwoButtons] and for the end of a [FullSheet]'s bar.
 *
 * @param isAtEnd it stands in a bar, so it stays at its edge when the words below it, about why it can't be pressed, are wider.
 */
@Composable
fun Button44(words: Words, onPress: () -> Unit, press: Press = Press.Yes, look: ButtonLook = ButtonLook.Plain, sign: Sign? = null, isAtEnd: Boolean = false) {
    Below(isAtEnd) {
        Box(Modifier.roomForFinger(), propagateMinConstraints = true) {
            ButtonBody(words, onPress, press, look.of(colors), sign, null, 44.dp, 22.dp, 18.dp, TextLook.halfButton, Modifier)
        }
        Reason(press, Modifier.padding(horizontal = 6.dp))
    }
}

/**
 * A button in a card: "Revoke", "Try again".
 *
 * @param about what it's done to, for somebody who can't see the row that it stands in: "Revoke, Juniper and its workers".
 */
@Composable
fun SmallButton(words: Words, onPress: () -> Unit, press: Press = Press.Yes, look: ButtonLook = ButtonLook.Plain, sign: Sign? = null, about: Words? = null) {
    Column {
        val name = if (about == null) Modifier else Modifier.semantics { contentDescription = "${words.said}, ${about.said}" }
        Box(Modifier.roomForFinger()) { SmallBody(words, onPress, press, look, name, sign) }
        Reason(press)
    }
}

/** The small button alone, for a part that says by itself why it can't be pressed. */
@Composable
internal fun SmallBody(words: Words, onPress: () -> Unit, press: Press, look: ButtonLook, modifier: Modifier = Modifier, sign: Sign? = null) =
    ButtonBody(words, onPress, press, look.of(colors), sign, null, 34.dp, 17.dp, 13.dp, TextLook.smallButton, modifier)

/**
 * For something that can't be taken back and has no page of its own that asks once more: the finger has to stay on it for a second and a half,
 * and until then it fills. A tap does nothing. Its words say so: "Hold to stop".
 *
 * Who can't hold a finger on it, with TalkBack or with the keys of a keyboard, presses it twice. After the first time it says so below.
 *
 * @param onHeld what happens. The page that comes after it says through [press] how it stands.
 */
@Composable
fun HoldButton(words: Words, onHeld: () -> Unit, press: Press = Press.Yes, look: ButtonLook = ButtonLook.DangerPlain, sign: Sign? = null) {
    val held = remember { Held() }
    held.does = rememberUpdatedState(onHeld).value
    held.canBeHeld = press == Press.Yes
    val corner = 26.dp
    val its = look.of(colors)
    val filling = its.words.copy(alpha = 0.16f)
    val fills = Modifier.drawBehind {
        if (held.part <= 0f) return@drawBehind
        val width = size.width * held.part
        val from = if (layoutDirection == LayoutDirection.Rtl) size.width - width else 0f
        // The round ends are those of the button, however little of it is filled.
        clipRect(from, 0f, from + width, size.height) { drawRoundRect(filling, cornerRadius = CornerRadius(corner.toPx())) }
    }
    if (held.isAskingAgain) LaunchedEffect(Unit) {
        delay(ASKS_FOR)
        held.isAskingAgain = false
    }
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp)) {
        ButtonBody(words, {}, press, its, sign, null, 52.dp, corner, 20.dp, TextLook.button, Modifier.fillMaxWidth(), touch = fills.held(held, press))
        val below = Modifier.padding(start = 8.dp, end = 8.dp, bottom = 4.dp)
        if (held.isAskingAgain && press == Press.Yes) {
            Text(say(R.string.hold_again), TextLook.toolDetail, colors.soft, below.padding(top = 6.dp).semantics { liveRegion = LiveRegionMode.Polite })
        } else Reason(press, below)
    }
}

/** How far a [HoldButton] is. */
@Stable
private class Held {
    var part by mutableFloatStateOf(0f)
    var isAskingAgain by mutableStateOf(false)
    var canBeHeld = false
    var does: () -> Unit = {}

    /**
     * Goes by the clock of the frames and not by an animation: where animations are switched off, those are at their end at once, and a tap
     * would be enough.
     */
    suspend fun fills() {
        val from = withFrameMillis { it }
        while (part < 1f) part = withFrameMillis { (it - from) / HOLDS_FOR }
        if (canBeHeld) does()
    }

    fun pressedWithoutHolding() {
        if (!canBeHeld) return
        if (isAskingAgain) does()
        isAskingAgain = !isAskingAgain
    }
}

@Composable
private fun Modifier.held(held: Held, press: Press): Modifier {
    val scope = rememberCoroutineScope()
    return semantics(mergeDescendants = true) {
        role = Role.Button
        if (press == Press.Yes) onClick {
            held.pressedWithoutHolding()
            true
        } else disabled()
        if (press == Press.UnderWay) progressBarRangeInfo = ProgressBarRangeInfo.Indeterminate
    }.onKeyEvent {
        val isPress = it.key == Key.Enter || it.key == Key.NumPadEnter || it.key == Key.Spacebar || it.key == Key.DirectionCenter
        // Android says a key again and again while it's held down, and only one that is let go was pressed once.
        if (isPress && it.type == KeyEventType.KeyUp) held.pressedWithoutHolding()
        isPress
    }.focusable(press == Press.Yes).pointerInput(held) {
        awaitEachGesture {
            awaitFirstDown()
            if (!held.canBeHeld) return@awaitEachGesture
            val filling = scope.launch { held.fills() }
            // Null when the finger has left the button, or when the page is scrolled with it.
            waitForUpOrCancellation()
            filling.cancel()
            held.part = 0f
        }
    }
}

private const val HOLDS_FOR = 1_500f

/** So long the second press can come after the first. TalkBack needs a moment to say what it's for. */
private const val ASKS_FOR = 10_000L

/**
 * What the sorts of button have in common. Its height is the least one: with larger letters it grows, and never cuts its words.
 *
 * @param lines so many lines of its words are seen at most. TalkBack says all of them.
 */
@Composable
internal fun ButtonBody(
    words: Words, onPress: () -> Unit, press: Press, look: ButtonColors, sign: Sign?, logo: Logo?,
    height: Dp, corner: Dp, sides: Dp, letters: TextLook, modifier: Modifier, below: List<Words> = emptyList(),
    touch: Modifier = Modifier.pressed(press, corner, onPress = onPress), lines: Int = Int.MAX_VALUE,
) {
    // A button over the whole width has room for the wheel at its end. In a small one it takes the place of the sign.
    val isWide = height >= 52.dp
    val inside = @Composable {
        Row(horizontalArrangement = Arrangement.spacedBy(9.dp), verticalAlignment = Alignment.CenterVertically) {
            val size = if (isWide) 19.dp else 17.dp
            when {
                press == Press.UnderWay && !isWide -> Box(Modifier.size(size), Alignment.Center) { Wheel(16.dp, look.ring, look.words) }
                logo != null -> Drawn(logo, 18.dp, look.words)
                sign != null -> Drawn(sign, size, look.words)
            }
            // Lines of the same length: otherwise a last word can stand alone below a full line.
            if (below.isEmpty()) Text(words, letters, look.words, Modifier.weight(1f, fill = false).then(if (lines == Int.MAX_VALUE) Modifier else Modifier.semantics { beginning = true }), TextAlign.Center, lines, breaks = LineBreak.Heading)
            else Column(Modifier.weight(1f, fill = false).padding(vertical = 5.dp), Arrangement.spacedBy(2.dp), Alignment.CenterHorizontally) {
                Text(words, letters, look.words, align = TextAlign.Center)
                for (line in below) Text(line, TextLook.toolDetail, look.below, align = TextAlign.Center)
            }
        }
    }
    // As much room above and below two lines as a single one has in a button of the least height. Small lines below the words fill it by themselves.
    val above = if (below.isNotEmpty()) 6.dp else if (isWide) 15.dp else if (height >= 44.dp) 12.dp else 8.dp
    val outside = modifier.alpha(if (press.isPale) 0.35f else 1f)
        .box(look.fill, corner, look.line)
        .then(touch)
        .heightIn(min = height).padding(horizontal = sides, vertical = above)
    if (isWide) WithWheelAtEnd(press == Press.UnderWay, look, outside, inMiddle = below.isNotEmpty(), inside) else Box(outside, Alignment.Center) { inside() }
}

/**
 * The words in the middle, and the wheel at the end while something is under way. Nothing moves when it comes or goes: words that are too
 * long to stand in the middle beside it keep away from its place also while it isn't there.
 *
 * @param inMiddle the same room stays free at the beginning. Words above each other would look askew if the longest of them moved all of them.
 */
@Composable
private fun WithWheelAtEnd(turns: Boolean, look: ButtonColors, modifier: Modifier, inMiddle: Boolean, inside: @Composable () -> Unit) = Layout(
    {
        inside()
        if (turns) Wheel(16.dp, look.ring, look.words)
    },
    modifier,
) { parts, constraints ->
    val loose = constraints.copy(minWidth = 0, minHeight = 0)
    val atEnd = (16.dp + 9.dp).roundToPx()
    val most = constraints.maxWidth - atEnd
    // Words that take several lines anyway stand in the middle, too.
    val wraps = parts[0].maxIntrinsicWidth(Constraints.Infinity) > most
    val middle = parts[0].measure(loose.copy(maxWidth = (if (inMiddle || wraps) most - atEnd else most).coerceAtLeast(0)))
    val wheel = parts.getOrNull(1)?.measure(loose)
    val height = maxOf(constraints.minHeight, middle.height)
    layout(constraints.maxWidth, height) {
        fun half(room: Int) = (room / 2f).roundToInt()
        middle.placeRelative(minOf(half(constraints.maxWidth - middle.width), most - middle.width), half(height - middle.height))
        wheel?.placeRelative(constraints.maxWidth - wheel.width, half(height - wheel.height))
    }
}

/**
 * A round button with a sign, as in the bar of a page.
 *
 * @param name what TalkBack says. Nobody else can know what the sign means, so it can't be left out.
 * @param count a number at its corner, as on the bell. None when it's 0.
 * @param at where a [Menu] opens that this button opens.
 * @param dot at its corner, for something that is new behind it.
 * @param onHold what a long press does. Nobody finds that by themselves, so it's only for those who build the app.
 */
@Composable
fun RoundButton(
    sign: Sign, name: Words, onPress: () -> Unit, press: Press = Press.Yes, count: Long = 0, tone: Tone = Tone.Amber, at: MenuPlace? = null,
    dot: Dotted? = null, isSelected: Boolean? = null, isHeading: Boolean = false, onHold: (() -> Unit)? = null,
) {
    Box(Modifier.roomForFinger().then(if (at == null) Modifier else Modifier.isPlace(at)), Alignment.Center) {
        val says = Modifier.semantics {
            contentDescription = name.said
            if (isHeading) heading()
            if (isSelected != null) selected = isSelected
            if (count > 0) stateDescription = count.toString() else if (dot != null) stateDescription = dot.means.said
        }
        val ground = if (isSelected == true) Modifier.box(colors.ink, 22.dp) else Modifier.cardBack(LocalLook.current, 22.dp)
        Box(
            says.size(44.dp).then(ground).pressed(press, 22.dp, onHold = onHold, onPress = onPress).alpha(if (press.isPale) 0.35f else 1f),
            Alignment.Center,
        ) {
            if (press == Press.UnderWay) Wheel() else Drawn(sign, 22.dp, if (isSelected == true) colors.paper else colors.ink)
        }
        if (count > 0) Box(Modifier.align(Alignment.TopEnd).offset(x = 2.dp, y = (-1).dp).clearAndSetSemantics {}) { Number(count, tone) }
        else if (dot != null) Dot(dot.stands, 11, Modifier.align(Alignment.TopEnd).offset(x = (-3).dp, y = 3.dp), ring = colors.card)
    }
}

/** A quiet way below the [MainButton] at the foot of a page, for what only a few people want there. As wide as the button, so that nobody misses it. */
@Composable
fun FootLink(words: Words, onPress: () -> Unit) = Box(
    Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth().pressed(Press.Yes, 26.dp, onPress = onPress).heightIn(min = 48.dp).padding(horizontal = 20.dp),
    Alignment.Center,
) { Text(words, TextLook.option, colors.soft, align = TextAlign.Center) }

/**
 * Words that lead somewhere, inside of a card or behind a paragraph. A web address is underlined as well.
 *
 * @param about as at a [SmallButton]: what it's done to, for somebody who can't see where it stands.
 * @param isCentered for one below centered words. It only matters when it needs several lines.
 */
@Composable
fun TextLink(
    words: Words, onPress: () -> Unit, press: Press = Press.Yes, isAddress: Boolean = false, about: Words? = null, tone: Tone = Tone.Link, isCentered: Boolean = false,
) {
    val name = if (about == null) Modifier else Modifier.semantics { contentDescription = "${words.said}, ${about.said}" }
    Box(name.roomForFinger().pressed(press, 8.dp, onPress = onPress).alpha(if (press.isPale) 0.35f else 1f), Alignment.Center) {
        Linked(words, isAddress, tone = tone, isCentered = isCentered)
    }
}

/** Links at the foot of a page, side by side. With large letters each has a line of its own. */
@Composable
fun Links(links: List<Pair<Words, () -> Unit>>) =
    FlowRow(Modifier.padding(horizontal = 24.dp), Arrangement.spacedBy(28.dp)) { for ((words, goes) in links) TextLink(words, goes) }

/** Several small things in one line: badges behind a title, or "Try again" and "Start over". They go on in the next line when they don't fit. */
@Composable
fun InLine(content: @Composable () -> Unit) =
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) { content() }
