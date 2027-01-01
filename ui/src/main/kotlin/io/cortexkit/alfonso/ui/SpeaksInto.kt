package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * The words of a field, for whoever puts spoken ones between them. It belongs to one field on the screen and to the main thread.
 */
@Stable
class SpokenField internal constructor(private val state: TextFieldState) {
    /** Both are set by the part that brings the words of the field to the core and back. */
    internal var tells: () -> Unit = {}
    internal var reads: () -> Long = { 0 }

    /** Which of the core's texts stands in the field, as in [FromCore.number]. */
    val number: Long get() = reads()

    /** The place of the cursor, or the end of what is marked, in UTF-16 units. The core counts in the same. */
    val cursor: Long get() = state.selection.end.toLong()

    /** The core hears of the last letters now. Otherwise it would hear of them with the next picture, and [cursor] could lie behind its text. */
    fun tellsNow() = tells()
}

/**
 * The way to speak into one field. The parts with a field have the places for it, and whoever has the recorder draws what stands in them.
 */
@Stable
interface SpeaksInto {
    /** Something stands in the place of the words: a voice message that isn't text yet. */
    val stands: Boolean

    /** There's a button. A field without one needs no room for it. */
    val hasButton: Boolean

    /**
     * Whether somebody can write in the field now. Not while something [stands] there, and not in the moment in which the core has put spoken
     * words into the field that aren't on the screen yet: whatever is typed then would be lost.
     *
     * @param number which of the core's texts stands in the field.
     */
    fun takesLetters(number: Long): Boolean

    /** What stands in the place of the words. Only while something [stands] there. */
    @Composable
    fun Instead()

    /**
     * The microphone. It's always there for the field, also when it draws nothing.
     *
     * @param isFree false while the words are on their way, and nobody can change them.
     */
    @Composable
    fun Button(field: SpokenField, isFree: Boolean)

    /** Why nothing was recorded, below the field. Mostly nothing. */
    @Composable
    fun Below()
}

/** The same for all fields of a page. [F] is how the page names them. */
@Stable
interface SpokenFields<in F> {
    @Composable
    fun into(field: F): SpeaksInto?

    /** Something was said for this field that isn't text yet, and what is sent now would go without it. */
    fun waits(field: F): Boolean
}

@Composable
internal fun rememberSpokenField(state: TextFieldState) = remember(state) { SpokenField(state) }

/**
 * The field is there and keeps the cursor, so the keyboard stays, too. It also keeps its height: the button below it or beside it must not move
 * away from the finger that is on it.
 */
internal fun Modifier.isCovered(isCovered: Boolean) = if (!isCovered) this else clearAndSetSemantics {}.layout { field, constraints ->
    val placed = field.measure(constraints)
    layout(placed.width, placed.height) { placed.placeWithLayer(0, 0) { alpha = 0f } }
}

/** The place of the words, with what covers them. */
@Composable
internal fun PlaceOfWords(speaks: SpeaksInto?, modifier: Modifier = Modifier, instead: Modifier = Modifier, words: @Composable BoxScope.() -> Unit) = Box(modifier, Alignment.CenterStart) {
    words()
    if (speaks?.stands == true) Box(instead) { speaks.Instead() }
}

/** The microphone at the end of a field. Without one the field has the whole width. */
@Composable
internal fun SpeaksInto.Beside(field: SpokenField, isFree: Boolean) = Box(if (hasButton && isFree) Modifier.padding(start = 6.dp) else Modifier) { Button(field, isFree) }

/**
 * A [Field] that somebody can speak into. The microphone stands beside the box with the words and not beside the label, so the label is a part of
 * its own here: TalkBack says it with the words all the same, and a tap on it leads into them.
 */
@Composable
internal fun FieldToSpeakInto(
    label: Words, state: TextFieldState, field: SpokenField, speaks: SpeaksInto, touches: MutableInteractionSource, isWriting: Boolean, note: Words?, wrong: Words?, hint: Words?,
    typed: Typed, isLong: Boolean, press: Press, isLabelSeen: Boolean, modifier: Modifier,
) {
    val look = colors
    val focus = remember { FocusRequester() }
    val box = Modifier.fillMaxWidth().box(look.card, 14.dp, lineOf(wrong, isWriting), widthOf(wrong, isWriting)).heightIn(min = 48.dp)
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) {
        if (isLabelSeen) Text(
            label, TextLook.label, look.soft,
            Modifier.padding(start = 6.dp, end = 6.dp, bottom = 5.dp).clearAndSetSemantics {}.pointerInput(focus) { detectTapGestures { focus.requestFocus() } },
        )
        Row(verticalAlignment = Alignment.Bottom) {
            PlaceOfWords(speaks, Modifier.weight(1f), box) {
                Writes(
                    state, touches, typed, isLong, press, wrong, null, modifier.focusRequester(focus).isCovered(speaks.stands).semantics { contentDescription = label.said },
                    takesLetters = { speaks.takesLetters(field.number) },
                ) { inner ->
                    Box(box.padding(horizontal = 14.dp, vertical = 12.dp), Alignment.CenterStart) {
                        if (hint != null && state.text.isEmpty()) Text(hint, TextLook.body, look.faint)
                        inner()
                    }
                }
            }
            speaks.Beside(field, isFree = press == Press.Yes)
        }
        speaks.Below()
        val below = wrong ?: note
        if (below != null) Text(below, TextLook.toolDetail, if (wrong != null) look.brick else look.soft, Modifier.padding(start = 6.dp, end = 6.dp, top = 6.dp))
    }
}
