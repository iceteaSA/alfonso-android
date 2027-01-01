package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest

/**
 * What stands in a field whose text the page changes as well, without saying when: a comma behind an address makes a chip of it, and the field is empty.
 *
 * Android's keyboard puts a word together while somebody types it, and garbles it when its text is replaced meanwhile. So the field keeps its own letters.
 * What the page says is mostly an echo of something that was typed here a moment ago, and only a text that isn't one is written into the field.
 *
 * Android saves nothing of it: it's for texts that mustn't get to the storage. Whoever needs them later has them from the page.
 */
@Stable
class LiveText internal constructor(text: String, beside: Any?) {
    internal val state = TextFieldState(text)
    internal var tells: (String) -> Unit = {}
    internal var ends: () -> Unit = {}

    /** What the page has heard last, or has written here itself. */
    private var told = text

    /** What the page was told and hasn't said back yet, the oldest first. */
    private val onItsWay = ArrayDeque<String>()
    private var known = text to beside

    /** Nothing was typed that could still become something. */
    val isBlank by derivedStateOf { state.text.isBlank() }

    /** The newest letters, also when the page would only hear of them in the next frame. */
    internal fun tellsNow() {
        val now = state.text.toString()
        if (now == told) return
        told = now
        onItsWay += now
        tells(now)
    }

    /** The person is done with what stands here. To be called before something is done that needs it. */
    fun finishes() {
        tellsNow()
        if (!isBlank) ends()
    }

    /** @param beside what else the page has made of the letters. The same text beside something else can be news. */
    internal fun hears(text: String, beside: Any?) {
        val now = text to beside
        // The page has come anew for another reason, and can be from before the last letters.
        if (now == known) return
        known = now
        val at = onItsWay.indexOf(text)
        if (at >= 0) repeat(at + 1) { onItsWay.removeFirst() } else takes(text)
    }

    internal fun takes(text: String) {
        onItsWay.clear()
        told = text
        if (state.text.toString() != text) state.setTextAndPlaceCursorAtEnd(text)
    }
}

/**
 * @param text what the page has for this field.
 * @param beside see [LiveText.hears].
 * @param tells gets each new text.
 * @param ends the person has gone on from it, and something stands there.
 */
@Composable
fun rememberLiveText(text: String, beside: Any?, tells: (String) -> Unit, ends: () -> Unit = {}): LiveText {
    val live = remember { LiveText(text, beside) }
    SideEffect {
        live.tells = tells
        live.ends = ends
    }
    LaunchedEffect(live) { snapshotFlow { live.state.text.toString() }.collect { live.tellsNow() } }
    LaunchedEffect(text, beside) { live.hears(text, beside) }
    // A few changes look like an echo, such as a comma behind an address that is there already. When nobody types any more, the page is right.
    LaunchedEffect(text) {
        snapshotFlow { live.state.text.toString() }.collectLatest {
            if (it == text) return@collectLatest
            delay(ANSWERS_WITHIN)
            live.takes(text)
        }
    }
    return live
}

/** Milliseconds after which the page has surely said what it makes of the last letters. */
private const val ANSWERS_WITHIN = 3_000L

/** One finished thing in a [ChipsInCard]. @property remove what TalkBack says of the button that takes it away. */
@Immutable
class Chip(internal val words: Words, internal val remove: Words, internal val onRemove: () -> Unit)

/**
 * A part of a card in which several short things are written, such as addresses: the finished ones as chips, and behind them the field for the next one.
 *
 * @param label what it's for. A button at the end of its line takes the whole part away, and [remove] is what TalkBack says of it.
 * @param hint stands in the empty field.
 * @param wrong what is wrong with what was typed. TalkBack says it when it comes.
 */
@Composable
fun ChipsInCard(label: Words, chips: List<Chip>, typed: LiveText, hint: Words, remove: Words, onRemove: () -> Unit, wrong: Words? = null, press: Press = Press.Yes) {
    val focus = remember { FocusRequester() }
    PartOfRule(label, remove, onRemove, wrong, press, focus) {
        val leaves = LocalFocusManager.current
        InLines({ for (chip in chips) key(chip.words.said) { Chipped(chip, press) } }) {
            LiveField(
                typed, label, hint, wrong, Typed.Email, press, Modifier.focusRequester(focus),
                // The keyboard stays for the next one. With nothing typed, its key closes it as always.
                onDone = { if (typed.isBlank) leaves.clearFocus() else typed.finishes() },
            )
        }
    }
}

/** The same for a single text. It stands close below its label, because a finger anywhere on this part of the card finds it. */
@Composable
fun TextInCard(label: Words, typed: LiveText, remove: Words, onRemove: () -> Unit, wrong: Words? = null, press: Press = Press.Yes) {
    val focus = remember { FocusRequester() }
    PartOfRule(label, remove, onRemove, wrong, press, focus) {
        LiveField(typed, label, null, wrong, Typed.Words, press, Modifier.focusRequester(focus), onDone = null, strong, high = 36.dp)
    }
}

@Composable
private fun PartOfRule(label: Words, remove: Words, onRemove: () -> Unit, wrong: Words?, press: Press, focus: FocusRequester, content: @Composable () -> Unit) {
    val look = colors
    Column(
        // Whoever taps beside the words wants to write, too. TalkBack finds the field itself.
        Modifier.fillMaxWidth().pointerInput(focus, press) { detectTapGestures { if (press == Press.Yes) focus.requestFocus() } }.padding(bottom = 4.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(label, TextLook.toolDetail, look.soft, Modifier.weight(1f).padding(start = 16.dp, top = 8.dp).clearAndSetSemantics {})
            // Lower than a finger's height, because above it nothing can be pressed, and below it the chips begin with some room of their own.
            Box(Modifier.semantics { contentDescription = remove.said }.size(48.dp, 40.dp).pressed(press, 12.dp, onPress = onRemove).padding(top = 8.dp), Alignment.Center) {
                Drawn(Sign.Close, 15.dp, look.faint)
            }
        }
        Column(Modifier.padding(start = 16.dp, end = 16.dp)) {
            content()
            Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
                if (wrong != null) Text(wrong, TextLook.toolDetail, look.brick, Modifier.padding(bottom = 8.dp))
            }
        }
    }
}

/** The [chips] in as many lines as they need, and the [field] behind the last one, as wide as what is left there. When that's too little, it gets a line of its own. */
@Composable
private fun InLines(chips: @Composable () -> Unit, field: @Composable () -> Unit) = Layout({ chips(); Box { field() } }, Modifier.fillMaxWidth()) { parts, constraints ->
    val whole = constraints.maxWidth
    val gap = 8.dp.roundToPx()
    val placed = ArrayList<Triple<Placeable, Int, Int>>()
    var (x, y, high) = Triple(0, 0, 0)
    fun puts(one: Placeable) {
        if (x > 0 && x + one.width > whole) {
            x = 0
            y += high
            high = 0
        }
        placed += Triple(one, x, y)
        x += one.width + gap
        high = maxOf(high, one.height)
    }
    for (chip in parts.dropLast(1)) puts(chip.measure(constraints.copy(minWidth = 0, minHeight = 0)))
    val rest = whole - x
    val width = if (rest >= (110 * fontScale.coerceAtMost(1.5f)).dp.roundToPx()) rest else whole
    puts(parts.last().measure(Constraints.fixedWidth(width)))
    layout(whole, y + high) { for ((one, left, top) in placed) one.placeRelative(left, top) }
}

@Composable
private fun Chipped(chip: Chip, press: Press) {
    val look = colors
    Row(Modifier.box(look.chosen, 17.dp, inside = 7.dp).padding(start = 12.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(chip.words, TextLook.smallButton, look.ink, Modifier.weight(1f, fill = false).padding(vertical = 14.dp))
        Box(Modifier.semantics { contentDescription = chip.remove.said }.size(width = 34.dp, height = 48.dp).pressed(press, 17.dp, inside = 7.dp, onPress = chip.onRemove), Alignment.Center) {
            Drawn(Sign.Close, 13.dp, look.ink)
        }
    }
}

@Composable
private fun LiveField(
    typed: LiveText, name: Words, hint: Words?, wrong: Words?, sort: Typed, press: Press, modifier: Modifier, onDone: (() -> Unit)?, weight: FontWeight = FontWeight.Normal,
    high: Dp = 48.dp,
) {
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    LaunchedEffect(typed, isWriting) {
        if (isWriting) try {
            awaitCancellation()
        } finally {
            typed.finishes()
        }
    }
    Writes(typed.state, touches, sort, isLong = false, press, wrong, onDone, modifier.semantics { contentDescription = name.said }, weight = weight) { inner ->
        Box(Modifier.heightIn(min = high).padding(vertical = 6.dp), Alignment.CenterStart) {
            if (hint != null && typed.state.text.isEmpty()) Text(hint, TextLook.body, colors.faint, Modifier.clearAndSetSemantics {})
            inner()
        }
    }
}
