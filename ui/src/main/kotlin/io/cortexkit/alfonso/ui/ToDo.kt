package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * Something that the person does somewhere else and ticks off here, in a [RowsCard]. A tap on the box or on the words ticks it. The link below them
 * only leads there and is a control of its own, for TalkBack and a keyboard, too.
 *
 * @param onChange null when the box can't be changed. **The words around the row have to say why,** because the box alone only looks pale.
 * @param second what helps with it.
 * @param isOnItsWay the tick hasn't been confirmed. A wheel says so, and the box can still be pressed, so that nobody has to wait to take a wrong tick back.
 * @param link where it's done.
 * @param state what TalkBack says of the tick in place of Android's own words for a box.
 * @param isHeld nothing can be ticked for a moment, because the last tick is being written. It looks as before: a list that turns pale with each tick
 *   and comes back would flicker.
 */
@Composable
fun ToDoRow(
    words: Words, isDone: Boolean, onChange: ((Boolean) -> Unit)?, second: Words? = null, isOnItsWay: Boolean = false, link: Pair<Words, () -> Unit>? = null,
    state: Words? = null, isHeld: Boolean = false,
) {
    val look = colors
    val said = listOfNotNull(words, second).joinToString("\n") { it.said }
    val changes by rememberUpdatedState<() -> Unit> { if (onChange != null) onChange(!isDone) }
    val box = Modifier.semantics {
        contentDescription = said
        toggleableState = ToggleableState(isDone)
        if (state != null) stateDescription = state.said
        if (isOnItsWay) progressBarRangeInfo = ProgressBarRangeInfo.Indeterminate
    }
    val touch = if (onChange == null) box.semantics { disabled() } else box.pressed(if (isHeld) Press.Not() else Press.Yes, 13.dp, Role.Checkbox) { changes() }
    Row(Modifier.heightIn(min = 50.dp).padding(end = 16.dp)) {
        // The first line of the words stands beside the middle of the box, however many follow.
        Box(touch.size(width = 50.dp, height = 48.dp).padding(start = 13.dp).alpha(if (onChange == null) 0.45f else 1f), Alignment.CenterStart) {
            Box(Modifier.size(28.dp), Alignment.Center) {
                // Around the box, because anywhere else it would take room from the words, and they would jump with each tap.
                if (isOnItsWay) Wheel(28.dp)
                TickMark(isDone, Tone.Moss)
            }
        }
        Column(Modifier.weight(1f)) {
            Column(
                // The box says these words with its state, and once is enough.
                Modifier.clearAndSetSemantics {}.then(if (onChange == null || isHeld) Modifier else Modifier.pointerInput(Unit) { detectTapGestures { changes() } })
                    .padding(top = 13.dp, bottom = if (link == null) 13.dp else 0.dp),
            ) {
                BasicText(
                    words.shown,
                    style = LocalLook.current.style(TextLook.cardTitle)
                        .merge(color = if (isDone) look.soft else look.ink, textDecoration = if (isDone) TextDecoration.LineThrough else null, textDirection = words.direction),
                )
                if (second != null) Text(second, TextLook.toolDetail, look.soft)
            }
            if (link != null) {
                val (name, opens) = link
                // Its words stand at the top of the room for a finger, close to what they are about.
                Box(
                    Modifier.semantics { contentDescription = "${name.said}, ${words.said}" }.pressed(Press.Yes, 8.dp, onPress = opens).heightIn(min = 48.dp).widthIn(min = 48.dp)
                        .padding(top = 5.dp, bottom = 5.dp),
                ) { Linked(name, isAddress = false) }
            }
        }
    }
}
