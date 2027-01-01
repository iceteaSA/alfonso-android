package io.cortexkit.alfonso.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** Something isn't as it should be: a filled circle with a sign that exclaims. */
@Composable
private fun Exclaims(size: Dp) {
    val look = colors
    Box(Modifier.size(size).box(look.amber, size / 2), Alignment.Center) { Drawn(Sign.Exclaims, size, look.onBadge) }
}

/**
 * The mark beside a message that hasn't gone out. A tap opens a [ProblemCard] at [at].
 *
 * @param name what TalkBack says of it: why it hasn't.
 */
@Composable
fun ProblemMark(name: Words, at: MenuPlace, onPress: () -> Unit) = Box(
    Modifier.isPlace(at).roomForFinger().semantics { contentDescription = name.said }.pressed(Press.Yes, 24.dp, onPress = onPress), Alignment.Center,
) { Box(Modifier.size(32.dp, 28.dp), Alignment.Center) { Exclaims(19.dp) } }

/** Something that can be done about it. */
@Immutable
class ProblemButton(val words: Words, val look: ButtonLook, val staysOpen: Boolean, val onPress: () -> Unit) {
    constructor(words: Words, look: ButtonLook = ButtonLook.Plain, onPress: () -> Unit) : this(words, look, false, onPress)
}

fun interface ProblemContent {
    @Composable fun Draw()
}

/**
 * Why a message hasn't gone out, and what can be done. It floats over the page, above the message if there's room.
 *
 * @param note one more sentence about what one of the [buttons] would do.
 * @param diagnostics what the computer said, folded behind the [details] label.
 */
@Composable
fun ProblemCard(
    title: Words, words: Words?, buttons: List<ProblemButton>, at: MenuPlace, onClose: () -> Unit, note: Words? = null,
    details: Words? = null, onSight: ((Boolean) -> Unit)? = null, progress: Float? = null,
    explanation: ProblemContent? = null, help: Pair<Words, () -> Unit>? = null, diagnostics: ProblemContent? = null,
) {
    BackHandler(onBack = onClose)
    val overlays = LocalOverlays.current
    LiesOver(Over.Kind.Card, onClose) { over ->
        if (onSight != null) {
            val tells by rememberUpdatedState(onSight)
            LaunchedEffect(over) { snapshotFlow { overlays.isSeen(over) && !over.isLeaving }.collect { tells(it) } }
            DisposableEffect(over) { onDispose { tells(false) } }
        }
        Layout(
            { Inside(title, words, buttons, onClose, note, details, progress, explanation, help, diagnostics) }, Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing),
        ) { (card), constraints ->
            val side = TALK_SIDE.roundToPx()
            val placed = card.measure(constraints.copy(minWidth = 0, minHeight = 0, maxWidth = minOf(300.dp.roundToPx() * fontScale.coerceAtMost(1.4f), (constraints.maxWidth - 2 * side).toFloat()).toInt()))
            layout(constraints.maxWidth, constraints.maxHeight) {
                val origin = coordinates?.localToRoot(Offset.Zero) ?: Offset.Zero
                val mark = at.bounds.translate(-origin)
                val gap = 2.dp.roundToPx()
                val isAbove = mark.top - gap - placed.height >= 0
                val y = if (isAbove) mark.top.toInt() - gap - placed.height else (mark.bottom.toInt() + gap).coerceAtMost(maxOf(0, constraints.maxHeight - placed.height))
                over.fromX = (mark.center.x + origin.x) / (constraints.maxWidth + 2 * origin.x)
                over.fromY = ((if (isAbove) y + placed.height else y) + origin.y) / (constraints.maxHeight + 2 * origin.y)
                placed.placeRelative(constraints.maxWidth - side - placed.width, y)
            }
        }
    }
}

@Composable
private fun Inside(title: Words, words: Words?, buttons: List<ProblemButton>, onClose: () -> Unit, note: Words?, details: Words?, progress: Float?, explanation: ProblemContent?, help: Pair<Words, () -> Unit>?, diagnostics: ProblemContent?) {
    var isOpen by remember { mutableStateOf(false) }
    val look = colors
    Column(
        Modifier.semantics { paneTitle = title.said }.pointerInput(Unit) { detectTapGestures {} }.cardBack(LocalLook.current, 18.dp, Shadow.Floating).verticalScroll(rememberScrollState())
            .padding(start = 16.dp, end = 16.dp, top = 14.dp, bottom = 7.dp),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Exclaims(17.dp)
            Text(title, TextLook.cardTitle, look.ink, Modifier.weight(1f, fill = false))
        }
        if (words != null) Text(words, TextLook.second, look.ink, Modifier.padding(top = 6.dp))
        help?.let { (label, open) -> TextLink(label, { onClose(); open() }) }
        if (progress != null) Box(Modifier.padding(top = 6.dp)) { Meter(progress, Tone.Ink) }
        if (note != null) Text(note, TextLook.toolDetail, look.soft, Modifier.padding(top = 8.dp))
        if (explanation != null) Box(Modifier.padding(top = 6.dp)) { explanation.Draw() }
        Box(Modifier.padding(top = 3.dp)) {
            InLine {
                for (button in buttons) SmallButton(button.words, {
                    if (!button.staysOpen) onClose()
                    button.onPress()
                }, look = button.look)
            }
        }
        if (diagnostics != null && details != null) {
            Box(Modifier.fillMaxWidth().folds(isOpen) { isOpen = !isOpen }.pressed(Press.Yes, 8.dp) { isOpen = !isOpen }.roomForFinger(), Alignment.CenterStart) { Text(details, TextLook.meta, look.soft, Modifier.fillMaxWidth()) }
            if (isOpen) diagnostics.Draw()
        }
    }
}
