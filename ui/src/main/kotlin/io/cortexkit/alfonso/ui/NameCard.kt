package io.cortexkit.alfonso.ui

import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * Who somebody new will be, in one card: the face, the field for the name, and the words that draw another face.
 *
 * @param whose whom the face shows, see [Face].
 * @param change what TalkBack calls the face, which is a button with a small pencil at its edge.
 * @param text what the core knows of the name, as in a [Field] that it can change by itself.
 * @param another the words that change the face. They go below the field when they would leave it too little room.
 * @param wrong what is wrong with the name, and what to do.
 */
@Composable
fun NameCard(
    face: FaceOf, whose: String, change: Words, onChange: () -> Unit, label: Words, text: FromCore, onType: (text: String, number: Long) -> Unit,
    another: Words, onAnother: () -> Unit, wrong: Words? = null, press: Press = Press.Yes,
) {
    val state = rememberTextFieldState(text.text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    FollowsCore(state, text, onType)
    val look = LocalLook.current
    val line = if (wrong != null) look.colors.brick else if (isWriting) look.colors.ink else look.colors.hairline
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().cardBack(look, line = line).padding(horizontal = 14.dp, vertical = 10.dp)) {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
            FaceToChange(face, whose, change, onChange, press)
            NameAndLink({
                Writes(state, touches, Typed.Name, isLong = false, press, wrong, null, Modifier.semantics { contentDescription = label.said }) { inner ->
                    Column(Modifier.heightIn(min = 48.dp), Arrangement.Center) {
                        Text(label, TextLook.toolDetail, look.colors.soft, Modifier.clearAndSetSemantics {})
                        inner()
                    }
                }
            }) { TextLink(another, onAnother, press) }
        }
        if (wrong != null) Text(wrong, TextLook.toolDetail, look.colors.brick, Modifier.padding(top = 4.dp))
    }
}

@Composable
private fun FaceToChange(face: FaceOf, whose: String, change: Words, onChange: () -> Unit, press: Press) {
    val look = colors
    Box(Modifier.semantics { contentDescription = change.said }.roomForFinger().pressed(press, 14.dp, onPress = onChange), Alignment.Center) {
        Box {
            Face(face, FaceSize.Panel, whose)
            Box(
                Modifier.align(Alignment.BottomEnd).offset(x = 5.dp, y = 4.dp).size(21.dp).drawBehind { drawCircle(look.card) }
                    .alpha(if (press.isPale) 0.35f else 1f).padding(1.5.dp).drawBehind { drawCircle(look.button) },
                Alignment.Center,
            ) { Drawn(Sign.Pen, 11.dp, look.onButton) }
        }
    }
}

@Composable
private fun NameAndLink(field: @Composable () -> Unit, link: @Composable () -> Unit) = Layout({ Box { field() }; Box { link() } }) { (name, change), constraints ->
    val whole = constraints.maxWidth
    val gap = 10.dp.roundToPx()
    val second = change.measure(Constraints(maxWidth = whole))
    val rest = whole - second.width - gap
    // A name of ten letters has to be seen while it's written.
    val isBeside = rest >= (96 * fontScale).dp.roundToPx()
    val width = if (isBeside) rest else whole
    val first = name.measure(Constraints(minWidth = width, maxWidth = width))
    if (isBeside) {
        val height = maxOf(first.height, second.height)
        layout(whole, height) {
            first.placeRelative(0, (height - first.height) / 2)
            second.placeRelative(whole - second.width, (height - second.height) / 2)
        }
    } else layout(whole, first.height + second.height) {
        first.placeRelative(0, 0)
        second.placeRelative(0, first.height)
    }
}
