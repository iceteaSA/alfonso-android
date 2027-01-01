package io.cortexkit.alfonso.ui

import android.app.Activity
import android.os.Build
import android.view.View
import android.view.Window
import android.view.WindowManager
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicSecureTextField
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldBuffer
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.TextObfuscationMode
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.insert
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameMillis
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isAltPressed
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.editableText
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.R
import java.nio.ByteBuffer
import java.nio.CharBuffer
import java.nio.charset.CodingErrorAction
import java.util.UUID
import java.util.WeakHashMap
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch

/** What is typed into a field, and so which keyboard comes and whether it helps. */
enum class Typed(internal val options: KeyboardOptions) {
    /** Sentences. */
    Words(KeyboardOptions(KeyboardCapitalization.Sentences)),

    /** A name that begins with a capital letter. */
    Name(KeyboardOptions(KeyboardCapitalization.Words, autoCorrectEnabled = false)),

    /** Something that has to be letter for letter: an id, a path, a header. */
    Exact(KeyboardOptions(KeyboardCapitalization.None, autoCorrectEnabled = false, keyboardType = KeyboardType.Ascii)),
    Email(KeyboardOptions(KeyboardCapitalization.None, autoCorrectEnabled = false, keyboardType = KeyboardType.Email)),
    Address(KeyboardOptions(KeyboardCapitalization.None, autoCorrectEnabled = false, keyboardType = KeyboardType.Uri)),
    Amount(KeyboardOptions(keyboardType = KeyboardType.Decimal)),
}

/**
 * A field with its label above it. It shows what the person types, whatever the page says meanwhile, and takes the page's text only when the
 * page has changed it by itself and nobody is writing in it.
 *
 * @param text what the page knows of it.
 * @param onType each new text, with every letter.
 * @param note the small words below it.
 * @param wrong what is wrong with the text, and what to do. It stands in place of the note.
 * @param isLong it grows with its text, up to eight lines.
 * @param isKept the core has every letter of it, so nothing is lost when a sheet around it closes. Otherwise the sheet asks first.
 * @param onDone what the keyboard's key for "done" does. Without it that key closes the keyboard.
 * @param showsLabel false for a field that is the only one of its page and whose [hint] says what it's for. TalkBack says the label all the same.
 * @param isFirst the page or the sheet is there for this field: see [comesFirst].
 * @param input filters edits before they appear in the field.
 */
@Composable
fun Field(
    label: Words, text: String, onType: (String) -> Unit, note: Words? = null, wrong: Words? = null, hint: Words? = null, typed: Typed = Typed.Words,
    isLong: Boolean = false, press: Press = Press.Yes, isKept: Boolean = false, onDone: (() -> Unit)? = null, showsLabel: Boolean = true, isFirst: Boolean = false,
    input: InputTransformation? = null,
) {
    val state = rememberTextFieldState(text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    Follows(state, text, isWriting, onType)
    TellsSheet(state, text, isKept)
    val name = if (showsLabel) Modifier else Modifier.semantics { contentDescription = label.said }
    val place = Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).comesFirst(isFirst)
    Writes(state, touches, typed, isLong, press, wrong, onDone, place.then(name), input = input) { inner ->
        Around(label.takeIf { showsLabel }, note, wrong, hint?.takeIf { state.text.isEmpty() }, isWriting, end = null, inner = inner)
    }
}

/**
 * What the core knows of a field whose text it can change by itself, even while somebody is writing: a question that was sent leaves its field
 * empty, and a step up beside a number writes another one.
 *
 * @property opening which opening of the page the text is from. Each opening counts [number] anew, also the one with which a new core shows
 *   the same page again.
 * @property number goes up only when the core has changed the text. Otherwise [text] is what was typed here a moment ago, and is never written
 *   back.
 */
@Immutable
data class FromCore(val opening: Long, val number: Long, val text: String)

/**
 * The same for a text that the core counts the changes of. The core has every letter as soon as it is typed, so nothing is lost when a sheet
 * around the field closes, and the sheet needn't ask before it does.
 *
 * @param onType each new text, with the number of the text in the field that it was typed into.
 * @param isLabelSeen false where the field is the only one of a sheet that says already what is written. TalkBack says the label all the same.
 * @param isFirst the sheet is there for this field: see [comesFirst].
 * @param speaks the way to speak into it. Null where there's none.
 */
@Composable
fun Field(
    label: Words, text: FromCore, onType: (text: String, number: Long) -> Unit, note: Words? = null, wrong: Words? = null, hint: Words? = null,
    typed: Typed = Typed.Words, isLong: Boolean = false, press: Press = Press.Yes, isLabelSeen: Boolean = true, isFirst: Boolean = false, speaks: SpeaksInto? = null,
) {
    val state = rememberTextFieldState(text.text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    if (speaks != null) {
        val field = rememberSpokenField(state)
        FollowsCore(state, text, onType, field)
        return FieldToSpeakInto(label, state, field, speaks, touches, isWriting, note, wrong, hint, typed, isLong, press, isLabelSeen, Modifier.comesFirst(isFirst))
    }
    FollowsCore(state, text, onType)
    Writes(state, touches, typed, isLong, press, wrong, null, Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).comesFirst(isFirst).then(if (isLabelSeen) Modifier else Modifier.semantics { contentDescription = label.said })) { inner ->
        Around(label.takeIf { isLabelSeen }, note, wrong, hint?.takeIf { state.text.isEmpty() }, isWriting, end = null, inner = inner)
    }
}

/**
 * A card to write in, with the button that sends it: an answer, a question back.
 *
 * @param name what is written here. The heading above the card says it, too, and only TalkBack needs it with the field.
 * @param note small words below the text, about what sending does.
 * @param isLocked it's on its way as it stands, so nobody can type.
 * @param button the words on the button at the end.
 * @param speaks the way to speak into it. Null where there's none.
 * @param start what stands beside the button, such as the way to the photos.
 * @param over what goes along with the text, between it and the button: the photos.
 */
@Composable
fun WritingCard(
    name: Words, text: FromCore, onType: (text: String, number: Long) -> Unit, hint: Words, button: Words, onSend: () -> Unit, press: Press, note: Words? = null,
    isLocked: Boolean = false, speaks: SpeaksInto? = null, start: (@Composable () -> Unit)? = null, over: (@Composable () -> Unit)? = null,
) {
    val state = rememberTextFieldState(text.text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    val field = rememberSpokenField(state)
    FollowsCore(state, text, onType, field.takeIf { speaks != null })
    // What was said would stay behind, and the strip in the place of the words says why.
    val send = if (speaks?.stands == true && press == Press.Yes) Press.Not(say(R.string.voice_finish_last), isSaidElsewhere = true) else press
    val look = LocalLook.current
    val focus = remember { FocusRequester() }
    val sight = remember { BringIntoViewRequester() }
    Column(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).bringIntoViewRequester(sight).fillMaxWidth().cardBack(look, line = if (isWriting) look.colors.ink else look.colors.hairline)
            // Whoever taps beside the words wants to write, too. TalkBack finds the field itself.
            .pointerInput(focus) { detectTapGestures { if (!isLocked) focus.requestFocus() } },
    ) {
        PlaceOfWords(speaks) {
            Writes(
                state, touches, Typed.Words, isLong = true, if (isLocked) Press.UnderWay else Press.Yes, null, null,
                Modifier.focusRequester(focus).isCovered(speaks?.stands == true).semantics { contentDescription = name.said }, sight = sight,
                takesLetters = speaks?.let { { it.takesLetters(field.number) } },
            ) { inner ->
                Box(Modifier.heightIn(min = 48.dp).padding(start = 16.dp, end = 16.dp, top = 13.dp, bottom = 6.dp)) {
                    if (state.text.isEmpty()) Text(hint, TextLook.body, look.colors.faint)
                    inner()
                }
            }
        }
        speaks?.Below()
        Column(Modifier.padding(start = 16.dp, end = 12.dp, bottom = 8.dp)) {
            if (note != null) Text(note, TextLook.toolDetail, look.colors.soft, Modifier.padding(bottom = 4.dp, end = 4.dp))
            over?.invoke()
            WordsAndEnd(
                {
                    Row(Modifier.heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
                        start?.invoke()
                        speaks?.Button(field, isFree = !isLocked)
                    }
                },
                { Box(Modifier.roomForFinger()) { SmallBody(button, onSend, send, ButtonLook.Dark) } },
            )
            // Below both, because beside the button it would push it away from the edge.
            if (send.reason != null) Box(Modifier.fillMaxWidth(), Alignment.CenterEnd) { Reason(send, Modifier.padding(bottom = 6.dp, end = 4.dp)) }
        }
    }
}

/**
 * The cursor stands in the field as soon as its page or its sheet is opened, behind the last letter, and the keyboard is there. Not again when somebody
 * turns the phone or comes back from another app, because they may have put the keyboard away.
 */
@Composable
private fun Modifier.comesFirst(isFirst: Boolean): Modifier {
    val focus = remember { FocusRequester() }
    val isNew = rememberSaveable { booleanArrayOf(true) }
    LaunchedEffect(focus) {
        if (isFirst && isNew[0]) focus.requestFocus()
        isNew[0] = false
    }
    return focusRequester(focus)
}

/**
 * A page or a sheet is scrolled to the field that somebody writes in, again each time that the room changes: when the keyboard comes, the
 * field had the cursor already, and what scrolls keeps only what was in sight as a whole before. While somebody types, the field does it by itself.
 *
 * @param sight what has to be seen as a whole. It can be more than the field, such as the button below it.
 * @param more scrolls further, to the line with the cursor, for a field that can be higher than the room.
 */
@Composable
private fun Modifier.staysInSight(isWriting: Boolean, sight: BringIntoViewRequester? = null, more: suspend () -> Unit = {}): Modifier {
    val room = LocalSheetRoom.current
    val keyboard = WindowInsets.ime
    val density = LocalDensity.current
    val own = remember { BringIntoViewRequester() }
    val goesOn by rememberUpdatedState(more)
    if (isWriting) LaunchedEffect(room) {
        // A page has no room of its own that changes, so the keyboard counts, too.
        snapshotFlow { room.high to keyboard.getBottom(density) }.collectLatest {
            // The sheet has its new height from the next frame on.
            withFrameNanos {}
            // Each on its own, because a finger that scrolls meanwhile ends only that one, and not what waits for the next change of the room.
            coroutineScope {
                launch { (sight ?: own).bringIntoView() }.join()
                launch { goesOn() }
            }
        }
    }
    return bringIntoViewRequester(own)
}

/**
 * The frame around the letters of a [SecretField]. With a keyboard and large letters the whole field, with its label and its note, can be higher
 * than the room, and then what scrolls stops as soon as the line with the cursor is in sight. The eye beside it would hang over the edge of the page,
 * into the button below.
 */
private class FrameInSight {
    private val sight = BringIntoViewRequester()
    private var size = IntSize.Zero
    val modifier = Modifier.bringIntoViewRequester(sight).onSizeChanged { size = it }

    /** @param below the lowest part of a page fades, so the frame keeps away from it. */
    suspend fun show(below: Float) = sight.bringIntoView(Rect(0f, 0f, size.width.toFloat(), size.height + below))
}

/** Tab goes on to what comes next, as in a field with one line. By itself a field with several lines would write it, and a keyboard would never get out. */
@Composable
internal fun Modifier.leftByTab(): Modifier {
    val focus = LocalFocusManager.current
    return onPreviewKeyEvent { event ->
        val isTab = event.key == Key.Tab && !event.isShiftPressed && !event.isCtrlPressed && !event.isAltPressed
        if (isTab && event.type == KeyEventType.KeyDown) focus.moveFocus(FocusDirection.Next)
        isTab
    }
}

/**
 * What all fields with plain words have in common.
 *
 * @param takesLetters is asked with each change that somebody makes. With false the text stays as it was, and so does the cursor. Null for a field
 *   that always takes them.
 * @param wraps one line of text that goes on in the next when it's too long, up to eight. A line break in what is pasted becomes a space.
 */
@Composable
internal fun Writes(
    state: TextFieldState, touches: MutableInteractionSource, typed: Typed, isLong: Boolean, press: Press, wrong: Words?, onDone: (() -> Unit)?, modifier: Modifier,
    isPale: Boolean = press != Press.Yes, sight: BringIntoViewRequester? = null, takesLetters: (() -> Boolean)? = null, input: InputTransformation? = null,
    wraps: Boolean = false, weight: FontWeight = FontWeight.Normal, around: @Composable (inner: @Composable () -> Unit) -> Unit,
) {
    val look = colors
    val isWriting by touches.collectIsFocusedAsState()
    val scroll = rememberScrollState()
    val line = remember { BringIntoViewRequester() }
    val laid = remember { arrayOfNulls<() -> TextLayoutResult?>(1) }
    val options = remember(typed, onDone == null, isLong) { typed.options.copy(imeAction = if (onDone != null) ImeAction.Go else if (isLong) ImeAction.Default else ImeAction.Done) }
    val takes by rememberUpdatedState(takesLetters)
    val guard = remember(takesLetters == null, input, wraps) {
        when {
            wraps -> InputTransformation { hasNoLineBreaks() }
            takesLetters != null -> InputTransformation { if (takes?.invoke() == false) revertAllChanges() }
            else -> input
        }
    }
    BasicTextField(
        state,
        modifier.staysInSight(isWriting, sight) {
            val text = laid[0]?.invoke() ?: return@staysInSight
            line.bringIntoView(text.getCursorRect(state.selection.end.coerceIn(0, text.layoutInput.text.length)).translate(0f, -scroll.value.toFloat()))
        }.then(if (isLong || wraps) Modifier.leftByTab() else Modifier).fillMaxWidth().alpha(if (isPale) 0.42f else 1f).then(if (wrong == null) Modifier else Modifier.semantics { error(wrong.said) }),
        enabled = press == Press.Yes,
        inputTransformation = guard,
        textStyle = LocalLook.current.style(TextLook.lineName).merge(color = look.ink, fontWeight = weight).byFirstLetter(),
        keyboardOptions = options,
        onKeyboardAction = onDone?.let { done -> { done() } },
        lineLimits = if (isLong || wraps) TextFieldLineLimits.MultiLine(maxHeightInLines = 8) else TextFieldLineLimits.SingleLine,
        onTextLayout = { laid[0] = it },
        interactionSource = touches,
        cursorBrush = SolidColor(look.amber),
        decorator = { inner -> around { TypedLetters(state, Modifier.bringIntoViewRequester(line), inner) } },
        scrollState = scroll,
    )
}

/** The key for a new line does nothing, and what was pasted stays one line. */
private fun TextFieldBuffer.hasNoLineBreaks() {
    val now = asCharSequence().toString()
    if ('\n' !in now && '\r' !in now) return
    val one = now.replace("\r\n", "\n").replace('\r', '\n')
    if (one.replace("\n", "") == originalText.toString()) return revertAllChanges()
    replace(0, length, one.replace('\n', ' '))
}

/** Takes only as much of what was typed or pasted just now as there's room for. */
internal fun TextFieldBuffer.keepsTo(longest: Int) {
    val now = asCharSequence()
    val over = if (now.length <= longest) 0 else Character.codePointCount(now, 0, now.length) - longest
    if (over <= 0) return
    // The cursor stands behind what is new, and what is new begins at the first letter that is another one than before.
    val end = selection.end
    val before = originalText
    var from = 0
    while (from < end && from < before.length && before[from] == now[from]) from++
    if (from in 1..<end && now[from].isLowSurrogate() && now[from - 1].isHighSurrogate()) from--
    if (Character.codePointCount(now, from, end) < over) revertAllChanges()
    else replace(Character.offsetByCodePoints(now, end, -over), end, "")
}

/** What the next fields are for, when it takes more than one of them, or a choice above them. It looks like the label of a [Field]. */
@Composable
fun Label(words: Words, press: Press = Press.Yes) =
    Text(words, TextLook.label, colors.soft, Modifier.padding(start = 22.dp, end = 22.dp, bottom = 5.dp).alpha(if (press == Press.Yes) 1f else 0.42f).semantics { heading() })

/** A field whose value is chosen instead of typed. Keep the end of the name in sight so the extension can still be read. */
@Composable
fun FileField(label: Words, name: Words?, choose: Words, change: Words, wrong: Words?, press: Press, onPress: () -> Unit) {
    val look = colors
    val action = if (name == null) choose else change
    Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 8.dp)) {
        Text(label, TextLook.label, look.soft, Modifier.padding(start = 6.dp, end = 6.dp, bottom = 5.dp).clearAndSetSemantics {})
        Row(
            Modifier.fillMaxWidth().heightIn(min = 44.dp).box(look.card, 14.dp, lineOf(wrong, false), widthOf(wrong, false))
                .semantics {
                    contentDescription = listOfNotNull(label.said, name?.said, action.said).joinToString(", ")
                    if (wrong != null) error(wrong.said)
                }.pressed(press, 14.dp, onPress = onPress).padding(horizontal = 14.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(9.dp),
        ) {
            if (press == Press.UnderWay) Wheel(18.dp) else SignOf(if (name == null) Sign.File else Sign.Good, 18.dp, if (name == null) Tone.Ink else Tone.Moss)
            if (name == null) Text(choose, TextLook.lineName, look.ink, Modifier.clearAndSetSemantics {})
            else {
                BasicText(
                    name.shown, Modifier.weight(1f).clearAndSetSemantics {}, LocalLook.current.style(TextLook.lineName).merge(color = look.ink),
                    maxLines = 1, softWrap = false, overflow = TextOverflow.MiddleEllipsis,
                )
                Text(change, TextLook.toolDetail, look.ink, Modifier.clearAndSetSemantics {})
            }
        }
        if (wrong != null) Text(wrong, TextLook.toolDetail, look.brick, Modifier.padding(start = 6.dp, end = 6.dp, top = 6.dp).clearAndSetSemantics {})
    }
}

/**
 * One line of a [FieldBox].
 *
 * @property name what is written here. Only TalkBack says it, because the box has one label for all of its lines.
 * @property text what the page knows of it.
 * @property onType each new text, with every letter.
 * @property onLeft the person has gone on to something else. Then the page can take apart what was pasted, such as an address with its path.
 */
@Immutable
class FieldLine(
    internal val name: Words, internal val text: String, internal val onType: (String) -> Unit, internal val hint: Words? = null, internal val typed: Typed = Typed.Words,
    internal val onLeft: (() -> Unit)? = null,
)

/**
 * Something that is written in several short lines and belongs together, in one box: an address and its path. Or one line without a label, when what
 * stands above it says already what it's for.
 *
 * @param wrong what is wrong with any of the lines, and what to do. It stands in place of the note.
 * @param action what can be done with the whole box, at the end of its first line: "Remove".
 * @param isKept as for a [Field].
 */
@Composable
fun FieldBox(
    label: Words?, lines: List<FieldLine>, note: Words? = null, wrong: List<Words> = emptyList(), action: SectionAction? = null, press: Press = Press.Yes,
    isKept: Boolean = false,
) {
    val look = colors
    // The place of the line that somebody writes in, or -1.
    var writing by remember { mutableIntStateOf(-1) }
    val isWrong = wrong.firstOrNull()
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().alpha(if (press == Press.Yes) 1f else 0.42f)) {
        if (label != null) Text(label, TextLook.label, look.soft, Modifier.padding(start = 6.dp, end = 6.dp, bottom = 5.dp).clearAndSetSemantics {})
        Column(Modifier.fillMaxWidth().box(look.card, 14.dp, lineOf(isWrong, writing >= 0), widthOf(isWrong, writing >= 0))) {
            lines.forEachIndexed { at, line ->
                if (at > 0) Spacer(Modifier.padding(horizontal = 14.dp).fillMaxWidth().height(0.75.dp).background(look.hairline))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(Modifier.weight(1f)) { Written(line, isWrong, press, isKept) { isIn -> if (isIn) writing = at else if (writing == at) writing = -1 } }
                    if (at == 0 && action != null) {
                        val name = "${action.words.said}, ${line.text.ifEmpty { line.name.said }}"
                        Box(
                            Modifier.semantics { contentDescription = name }.roomForFinger().pressed(if (press == Press.Yes) action.press else Press.UnderWay, 12.dp, onPress = action.onPress)
                                .padding(horizontal = 14.dp),
                            Alignment.Center,
                        ) { Linked(action.words, isAddress = false) }
                    }
                }
            }
        }
        val below = Modifier.padding(start = 6.dp, end = 6.dp, top = 6.dp)
        if (wrong.isEmpty()) note?.let { Text(it, TextLook.toolDetail, look.soft, below) } else for (one in wrong) Text(one, TextLook.toolDetail, look.brick, below)
    }
}

/**
 * One of several things of the same sort that are written in one card, each with a button that takes it away.
 *
 * @property key which one it is. It has to stay the same while others come and go, or what somebody writes would end up in its neighbour.
 * @property wrong what is wrong with its text. TalkBack says it as soon as it's known.
 * @property onRemove null for one that has to stay.
 * @property isFirst somebody has just added it to write in it: see [comesFirst].
 */
@Immutable
class FieldInCard(internal val key: Any, internal val line: FieldLine, internal val wrong: Words?, internal val onRemove: (() -> Unit)?, internal val isFirst: Boolean = false)

/**
 * A card with a field for each of a few things, and a last row that adds one. A text that is too long for one line goes on in the next, so that somebody
 * who only reads it sees its end, too. The page has every letter of them, as with `isKept` at a [Field].
 *
 * @param remove the words on each button. TalkBack says with them what stands in the field.
 * @param more null when there can't be another one.
 */
@Composable
fun FieldsCard(fields: List<FieldInCard>, remove: Words, more: SectionAction?, press: Press = Press.Yes) {
    val look = colors
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().cardBack(LocalLook.current)) {
        fields.forEachIndexed { at, field ->
            key(field.key) {
                Column((if (at == 0) Modifier else Modifier.lineAbove(look.hairline)).fillMaxWidth().alpha(if (press == Press.Yes) 1f else 0.42f)) {
                    FieldAndButton(
                        {
                            Column(Modifier.padding(start = 2.dp)) {
                                Written(field.line, field.wrong, press, isKept = true, isFirst = field.isFirst, wraps = true) {}
                                Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
                                    if (field.wrong != null) Text(field.wrong, TextLook.toolDetail, look.brick, Modifier.padding(start = 14.dp, end = 14.dp, bottom = 12.dp))
                                }
                            }
                        },
                        field.onRemove?.let { { SmallButton(remove, it, if (press == Press.Yes) Press.Yes else Press.Not(), ButtonLook.DangerPlain, about = own(field.line.text).takeIf { field.line.text.isNotEmpty() } ?: field.line.name) } },
                    )
                }
            }
        }
        if (more != null) Box(Modifier.lineAbove(look.hairline).fillMaxWidth()) { Row(more.words, onTap = more.onPress, press = more.press) }
    }
}

/** The button stands beside the field as long as that leaves the field most of the width, and below it otherwise. */
@Composable
private fun FieldAndButton(field: @Composable () -> Unit, button: (@Composable () -> Unit)?) = Layout({ Box { field() }; Box { button?.invoke() } }, Modifier.fillMaxWidth()) { (first, second), constraints ->
    val edge = 16.dp.roundToPx()
    val loose = constraints.copy(minWidth = 0, minHeight = 0)
    val end = second.measure(loose.copy(maxWidth = (constraints.maxWidth - 2 * edge).coerceAtLeast(0)))
    val rest = constraints.maxWidth - end.width - if (end.width == 0) 0 else edge
    val isBeside = end.width == 0 || rest >= maxOf(constraints.maxWidth / 2, (150 * fontScale).dp.roundToPx())
    val width = if (isBeside) rest else constraints.maxWidth
    val writes = first.measure(loose.copy(minWidth = width, maxWidth = width))
    if (isBeside) {
        val height = maxOf(writes.height, end.height)
        layout(constraints.maxWidth, height) {
            // Both begin at the height of one line, so the button stands beside the first one of a long text.
            writes.placeRelative(0, 0)
            end.placeRelative(rest, 0)
        }
    } else layout(constraints.maxWidth, writes.height + end.height + 4.dp.roundToPx()) {
        writes.placeRelative(0, 0)
        end.placeRelative(edge, writes.height)
    }
}

@Composable
private fun Written(line: FieldLine, wrong: Words?, press: Press, isKept: Boolean, isFirst: Boolean = false, wraps: Boolean = false, onWriting: (Boolean) -> Unit) {
    val state = rememberTextFieldState(line.text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    Follows(state, line.text, isWriting, line.onType)
    TellsSheet(state, line.text, isKept)
    val says by rememberUpdatedState(onWriting)
    val left by rememberUpdatedState(line.onLeft)
    LaunchedEffect(isWriting) {
        if (!isWriting) return@LaunchedEffect
        says(true)
        try {
            awaitCancellation()
        } finally {
            says(false)
            left?.invoke()
        }
    }
    Writes(state, touches, line.typed, isLong = false, press, wrong, null, Modifier.comesFirst(isFirst).semantics { contentDescription = line.name.said }, isPale = false, wraps = wraps) { inner ->
        Box(Modifier.heightIn(min = 48.dp).padding(horizontal = 14.dp, vertical = 12.dp), Alignment.CenterStart) {
            if (line.hint != null && state.text.isEmpty()) Text(line.hint, TextLook.body, colors.faint, Modifier.clearAndSetSemantics {})
            inner()
        }
    }
}

/**
 * A field for a secret: dots, and an eye that shows it. The keyboard learns nothing of it, no password manager hears of it and offers to keep it, no
 * screenshot can be made while it's on the screen, and its text is only in memory: after an end of the app it's empty.
 *
 * @param onType the whole text after each change, in UTF-8. **The field overwrites the bytes as soon as this returns,** so whoever needs them later has to
 *   copy them, and overwrite the copy.
 * @param isFilled whether the page has a text for this field. When it has none any more although nobody has emptied the field here, the text was
 *   sealed or thrown away, and the field lets go of it, too. Null when the page doesn't know.
 * @param isShown it begins without the dots, for a user name. Everything else that keeps it private stays.
 * @param isKept as for a [Field].
 * @param showsLabel as for a [Field].
 */
@Composable
fun SecretField(
    label: Words, onType: (typed: ByteArray) -> Unit, note: Words? = null, wrong: Words? = null, press: Press = Press.Yes, isFilled: Boolean? = null,
    isShown: Boolean = false, isKept: Boolean = false, onDone: (() -> Unit)? = null,
    editor: SecretEditor? = null, hint: Words? = null, showsLabel: Boolean = true,
) {
    NoScreenshots()
    // Another one for each text that was let go of, because a field remembers what stood in it to undo a change. Not saved, on purpose: Android writes
    // what is saved to the storage.
    var emptied by remember { mutableIntStateOf(0) }
    val state = editor?.state ?: remember(emptied) { TextFieldState() }
    var isOpen by remember { mutableStateOf(isShown) }
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    val frame = remember { FrameInSight() }
    val fade = with(LocalDensity.current) { FADE.toPx() }
    TellsBytes(state, if (editor == null) isFilled else null, onType) { emptied++ }
    val unkept = LocalUnkept.current
    if (unkept != null) {
        val key = remember { Any() }
        LaunchedEffect(state, isKept) { snapshotFlow { !isKept && state.text.isNotEmpty() }.collect { unkept.fields[key] = it } }
        DisposableEffect(unkept) { onDispose { unkept.fields -= key } }
    }
    val look = colors
    BasicSecureTextField(
        state,
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).staysInSight(isWriting) { frame.show(fade) }.fillMaxWidth().alpha(if (press == Press.Yes) 1f else 0.42f)
            .semantics {
                if (!showsLabel) contentDescription = label.said
                if (wrong != null) error(wrong.said)
                // Compose gives the letters themselves to each accessibility service, and only the screen shows dots. This gives the services dots, too:
                // what a modifier around the field says replaces what the field says.
                if (!isOpen) editableText = AnnotatedString("•".repeat(state.text.length))
            },
        enabled = press == Press.Yes,
        textStyle = LocalLook.current.style(TextLook.lineName).merge(color = look.ink, fontWeight = FontWeight.Normal),
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.None, autoCorrectEnabled = false, keyboardType = KeyboardType.Password, imeAction = if (onDone != null) ImeAction.Go else ImeAction.Done),
        onKeyboardAction = onDone?.let { done -> { done() } },
        interactionSource = touches,
        cursorBrush = SolidColor(look.amber),
        // Whether the last letter is seen for a moment is one of Android's own settings.
        textObfuscationMode = if (isOpen) TextObfuscationMode.Visible else TextObfuscationMode.System,
        decorator = { inner ->
            Around(label.takeIf { showsLabel }, note, wrong, hint?.takeIf { state.text.isEmpty() }, isWriting, frame.modifier, end = {
                val name = say(if (isOpen) R.string.field_hide else R.string.field_show)
                Box(Modifier.semantics { contentDescription = name.said }.roomForFinger().pressed(Press.Yes, 12.dp) { isOpen = !isOpen }, Alignment.Center) {
                    Drawn(if (isOpen) Sign.EyeOff else Sign.Eye, 20.dp, look.soft)
                }
            }, inner)
        },
    )
}

/** An editor owned by one open field. It can supply bytes for one press without keeping a second copy of the value. */
class SecretEditor {
    internal val state = TextFieldState()

    val isEmpty: Boolean get() = state.text.isEmpty()

    /** The caller must pass the bytes on synchronously, because they're wiped before this returns. */
    fun withBytes(use: (ByteArray) -> Unit) {
        val bytes = utf8(state.text)
        try {
            use(bytes)
        } finally {
            bytes.fill(0)
        }
    }
}

/**
 * Says each new text of a sealed field to the page, as bytes that are overwritten afterwards, and says when the page has let go of it.
 *
 * No text is made of what was typed, because a text can't be overwritten. The field's own letters are the only ones that stay, and only while they
 * are needed.
 */
@Composable
private fun TellsBytes(state: TextFieldState, isFilled: Boolean?, onType: (ByteArray) -> Unit, letsGo: () -> Unit) {
    val type by rememberUpdatedState(onType)
    val page = remember(state) { AtPage() }
    LaunchedEffect(state) {
        var last: CharSequence = ""
        snapshotFlow { state.text }.collect {
            // It's also another one when only the cursor has moved.
            if (last.contentEquals(it)) return@collect
            // What the page says of an empty field is about this very change.
            if (last.isEmpty() || it.isEmpty()) page.hasIt = false
            last = it
            val bytes = utf8(it)
            try {
                type(bytes)
            } finally {
                bytes.fill(0)
            }
        }
    }
    // This field is new and empty, and the page still has what stood in the one before: the activity was made anew in between. What somebody can't see
    // must not be saved.
    LaunchedEffect(Unit) { if (isFilled == true && state.text.isEmpty()) type(ByteArray(0)) }
    LaunchedEffect(state, isFilled) { if (isFilled == true) page.hasIt = true }
    if (isFilled != false) return
    val isAhead by remember(state) { derivedStateOf { state.text.isNotEmpty() } }
    if (isAhead) LaunchedEffect(state) {
        if (!page.hasIt) {
            // The first letters are on their way, and the page says so in a moment. Counted in frames, because none are drawn while the app is in the back.
            val from = withFrameMillis { it }
            while (withFrameMillis { it } - from < LATEST) Unit
        }
        letsGo()
    }
}

/** Whether the page has had the text that stands in the field. */
private class AtPage {
    var hasIt = false
}

/** Milliseconds after which a page that has nothing of a field really has nothing. */
private const val LATEST = 3_000L

private fun utf8(text: CharSequence): ByteArray {
    val encoder = Charsets.UTF_8.newEncoder().onMalformedInput(CodingErrorAction.REPLACE).onUnmappableCharacter(CodingErrorAction.REPLACE)
    // Large enough from the beginning: one that grows leaves a copy behind that nobody overwrites.
    val whole = ByteBuffer.allocate((text.length * encoder.maxBytesPerChar()).toInt())
    encoder.encode(CharBuffer.wrap(text), whole, true)
    encoder.flush(whole)
    whole.flip()
    val bytes = ByteArray(whole.remaining())
    whole.get(bytes)
    whole.array().fill(0)
    return bytes
}

/**
 * A field for the digits of a code that somebody has got elsewhere. The places that are still empty can be seen.
 *
 * @param count so many digits. Everything else that is typed or pasted is left out.
 * @param takesAll nothing is left out, whatever is typed or pasted, because one digit too many must never become a right code. Then the page says what
 *   is wrong, [text] isn't looked at, and Android doesn't keep what was typed.
 * @param isFirst the page is there for this field: see [comesFirst].
 * @param field what is typed, for a page that has to know when it's empty. Null when nobody else needs it.
 * @param onLastTyped the last place was filled by a key. It isn't called for a pasted code, so that the person can look at that one before it's used.
 *   Only where the field leaves out what isn't a digit.
 * @param isWhole all places are always seen, so with large letters the digits grow only as far as the line has room for them.
 * @param other takes a pasted text that is another kind of code, for which this isn't the place. It says true when it has, and the field stays as it
 *   was.
 */
@Composable
fun DigitsField(
    label: Words, count: Int, text: String, onType: (String) -> Unit, wrong: Words? = null, press: Press = Press.Yes, takesAll: Boolean = false, onDone: (() -> Unit)? = null,
    isFirst: Boolean = false, field: TextFieldState? = null, onLastTyped: (() -> Unit)? = null, isWhole: Boolean = false,
    other: ((String) -> Boolean)? = null,
) {
    if (isWhole) return AsLargeAsFits("_".repeat(count).chunked(4).joinToString(" "), TextLook.typedCode, besides = 64.dp) {
        DigitsField(label, count, text, onType, wrong, press, takesAll, onDone, isFirst, field, onLastTyped, other = other)
    }
    val state = field ?: if (takesAll) remember { TextFieldState() } else rememberTextFieldState(text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    Follows(state, text.takeIf { !takesAll }, isWriting, onType)
    val look = colors
    val last = remember { LastDigit() }
    val typedLast by rememberUpdatedState(onLastTyped)
    if (onLastTyped != null) LaunchedEffect(state, count) {
        snapshotFlow { state.text.length }.collect {
            if (it == count && last.isTyped) typedLast?.invoke()
            last.isTyped = false
        }
    }
    val takesOther by rememberUpdatedState(other)
    val digits = remember(count) {
        InputTransformation {
            // A pasted code comes as one piece. What stood there before isn't part of it.
            val pasted = if (changes.changeCount == 1) asCharSequence().substring(changes.getRange(0).min, changes.getRange(0).max) else null
            if (pasted != null && pasted.length > 1 && takesOther?.invoke(pasted) == true) return@InputTransformation revertAllChanges()
            val only = asCharSequence().filter { it in '0'..'9' }.take(count)
            // A key brings one sign. A pasted code brings all of it at once, also when it takes the place of digits that stood there.
            val isKey = changes.changeCount == 1 && changes.getRange(0).length == 1 && changes.getOriginalRange(0).collapsed
            last.isTyped = isKey && originalText.length == count - 1 && only.length == count
            if (!only.contentEquals(asCharSequence())) replace(0, length, only)
        }
    }
    val places = remember(count) {
        OutputTransformation {
            val typed = length
            // Something else than digits stays as it was typed.
            if (typed > count || asCharSequence().any { it !in '0'..'9' }) return@OutputTransformation
            repeat(count - typed) { append("_") }
            if (count % 4 == 0) for (at in count - 4 downTo 4 step 4) insert(at, " ")
        }
    }
    BasicTextField(
        state,
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 16.dp).staysInSight(isWriting).fillMaxWidth().comesFirst(isFirst).semantics {
            contentDescription = label.said
            if (wrong != null) error(wrong.said)
        },
        enabled = press == Press.Yes,
        inputTransformation = if (takesAll) null else digits,
        textStyle = LocalLook.current.style(TextLook.typedCode).merge(color = look.ink, textAlign = TextAlign.Center),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number, imeAction = if (onDone != null) ImeAction.Go else ImeAction.Done),
        onKeyboardAction = onDone?.let { done -> { done() } },
        lineLimits = TextFieldLineLimits.SingleLine,
        interactionSource = touches,
        cursorBrush = SolidColor(look.amber),
        outputTransformation = places,
        decorator = { inner ->
            Column {
                Box(Modifier.fillMaxWidth().box(look.card, 14.dp, lineOf(wrong, isWriting), widthOf(wrong, isWriting)).padding(horizontal = 14.dp, vertical = 14.dp), Alignment.Center) { inner() }
                if (wrong != null) Text(wrong, TextLook.toolDetail, look.brick, Modifier.padding(start = 6.dp, end = 6.dp, top = 6.dp))
            }
        },
    )
}

/** Letters of one [look] that are as large as the person has set them, or as this [line] needs to stay whole. [besides] is what isn't the line's own. */
@Composable
private fun AsLargeAsFits(line: String, look: TextLook, besides: Dp, content: @Composable () -> Unit) = BoxWithConstraints {
    val density = LocalDensity.current
    val style = LocalLook.current.style(look)
    val measurer = rememberTextMeasurer(cacheSize = 0)
    val fitting = remember(density, style, line, maxWidth) {
        val room = with(density) { (maxWidth - besides).toPx() }
        // Android makes large letters larger by less than small ones, so the size can't be computed in one step.
        generateSequence(density.fontScale) { it - 0.05f }.takeWhile { it > 0.8f }.map { Density(density.density, it) }
            .firstOrNull { measurer.measure(line, style, density = it, maxLines = 1, softWrap = false).size.width <= room } ?: Density(density.density, 0.8f)
    }
    CompositionLocalProvider(LocalDensity provides fitting, content)
}

/** Whether a key has filled the last place of a [DigitsField] just now. */
private class LastDigit {
    var isTyped = false
}

/**
 * For searching in what a page shows. The cross empties it.
 *
 * @param longest so many signs fit into it, as Unicode counts them. What is typed or pasted beyond that is cut off.
 * @param beside another choice for the same list: a high [Picker]. It stands below the field when it would leave too little of it.
 * @param isPrivate Android saves nothing of what is typed, because it writes that to the storage. The page has the text, also after the screen was made anew.
 */
@Composable
fun SearchField(
    hint: Words, text: String, onType: (String) -> Unit, longest: Int = Int.MAX_VALUE, isFirst: Boolean = false, isPrivate: Boolean = false, beside: (@Composable () -> Unit)? = null,
) {
    if (beside == null) return Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp)) { Searching(hint, text, onType, longest, isFirst, isPrivate) }
    Layout({ Box { Searching(hint, text, onType, longest, isFirst, isPrivate) }; Box { beside() } }, Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth()) { (field, choice), constraints ->
        val whole = constraints.maxWidth
        val gap = 8.dp.roundToPx()
        val loose = Constraints(maxWidth = whole)
        val second = choice.measure(loose)
        val rest = whole - gap - second.width
        val fits = rest >= maxOf((140 * fontScale).dp.roundToPx(), whole * 2 / 5)
        val width = if (fits) rest else whole
        val first = field.measure(Constraints(minWidth = width, maxWidth = width))
        layout(whole, if (fits) maxOf(first.height, second.height) else first.height + second.height) {
            first.placeRelative(0, if (fits) (second.height - first.height).coerceAtLeast(0) / 2 else 0)
            if (fits) second.placeRelative(whole - second.width, (first.height - second.height).coerceAtLeast(0) / 2) else second.placeRelative(0, first.height)
        }
    }
}

@Composable
internal fun Searching(hint: Words, text: String, onType: (String) -> Unit, longest: Int, isFirst: Boolean = false, isPrivate: Boolean = false) {
    val state = if (isPrivate) remember { TextFieldState(text) } else rememberTextFieldState(text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    Follows(state, text, isWriting, onType)
    val look = colors
    val first = if (isFirst) Modifier.comesFirst(true) else Modifier
    BasicTextField(
        state,
        Modifier.staysInSight(isWriting).fillMaxWidth().then(first),
        inputTransformation = if (longest == Int.MAX_VALUE) null else InputTransformation {
            val typed = asCharSequence()
            if (typed.length > longest && Character.codePointCount(typed, 0, typed.length) > longest) replace(Character.offsetByCodePoints(typed, 0, longest), typed.length, "")
        },
        textStyle = LocalLook.current.style(TextLook.lineName).merge(color = look.ink, fontWeight = FontWeight.Normal).byFirstLetter(),
        keyboardOptions = KeyboardOptions(autoCorrectEnabled = false, imeAction = ImeAction.Search),
        lineLimits = TextFieldLineLimits.SingleLine,
        interactionSource = touches,
        cursorBrush = SolidColor(look.amber),
        decorator = { inner ->
            Row(
                // 44 are seen, and 48 can be touched.
                Modifier.fillMaxWidth().box(look.card, 22.dp, lineOf(null, isWriting), widthOf(null, isWriting), inside = 2.dp).heightIn(min = 48.dp).padding(start = 15.dp),
                Arrangement.spacedBy(9.dp), Alignment.CenterVertically,
            ) {
                Drawn(Sign.Search, 20.dp, look.soft)
                Box(Modifier.weight(1f)) {
                    if (state.text.isEmpty()) Text(hint, TextLook.body, look.soft)
                    TypedLetters(state, letters = inner)
                }
                if (state.text.isNotEmpty()) {
                    val name = say(R.string.field_empty)
                    Box(Modifier.semantics { contentDescription = name.said }.roomForFinger().pressed(Press.Yes, 22.dp) { state.clearText() }, Alignment.Center) {
                        Drawn(Sign.Close, 18.dp, look.soft)
                    }
                }
            }
        },
    )
}

@Composable
internal fun lineOf(wrong: Words?, isWriting: Boolean) = if (wrong != null) colors.brick else if (isWriting) colors.ink else colors.hairline
internal fun widthOf(wrong: Words?, isWriting: Boolean) = if (wrong != null || isWriting) 1.5.dp else 0.75.dp

/** The label belongs to the field and not to the page, so that TalkBack says it with the field, and a tap on it leads into it. */
@Composable
private fun Around(
    label: Words?, note: Words?, wrong: Words?, hint: Words?, isWriting: Boolean, modifier: Modifier = Modifier, end: (@Composable () -> Unit)?, inner: @Composable () -> Unit,
) {
    val look = colors
    Column {
        if (label != null) Text(label, TextLook.label, look.soft, Modifier.padding(start = 6.dp, end = 6.dp, bottom = 5.dp))
        Row(modifier.fillMaxWidth().box(look.card, 14.dp, lineOf(wrong, isWriting), widthOf(wrong, isWriting)).heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f).padding(horizontal = 14.dp, vertical = 12.dp)) {
                if (hint != null) Text(hint, TextLook.body, look.faint)
                inner()
            }
            end?.invoke()
        }
        val below = wrong ?: note
        if (below != null) Text(below, TextLook.toolDetail, if (wrong != null) look.brick else look.soft, Modifier.padding(start = 6.dp, end = 6.dp, top = 6.dp))
    }
}

/**
 * Says each new text to the page, and takes the page's own.
 *
 * The page answers a letter a moment later, with a text from a moment ago. Such a text was typed here, so it's no news and must not take
 * away what was typed since.
 */
@Composable
internal fun Follows(state: TextFieldState, text: String?, isWriting: Boolean, onType: (String) -> Unit) {
    val type by rememberUpdatedState(onType)
    val told = remember { HashSet<String>().apply { if (text != null) add(text) } }
    LaunchedEffect(state) {
        var last = state.text.toString()
        snapshotFlow { state.text.toString() }.collect {
            if (it == last) return@collect
            last = it
            told += it
            type(it)
        }
    }
    LaunchedEffect(text, isWriting) {
        if (text == null) return@LaunchedEffect
        if (text == state.text.toString()) {
            told.clear()
            told += text
        } else if (!isWriting && text !in told) state.setTextAndPlaceCursorAtEnd(text)
    }
}

/**
 * Says each new text to the core, and writes one of the core's into the field when its number has gone up, and only then.
 *
 * After the core had to begin anew, its text is the one that was kept last, and what stands here can be some letters ahead. So the core hears of
 * that. After an end of the app it's the other way round: then the core has kept the text itself, and what Android has saved of the field counts
 * only where the core has nothing.
 *
 * @param spoken hears where the words stand, when somebody can speak into this field.
 */
@Composable
internal fun FollowsCore(state: TextFieldState, core: FromCore, onType: (String, Long) -> Unit, spoken: SpokenField? = null) {
    val type by rememberUpdatedState(onType)
    val field = rememberSaveable(saver = InField.Saver) { InField(core.opening, core.number, PROCESS) }
    /** What the core has heard last or has written here itself. Null until this field has been compared with it once. */
    val known = remember { arrayOfNulls<String>(1) }
    LaunchedEffect(core) {
        val here = state.text.toString()
        val isSame = field.process == PROCESS && field.opening == core.opening
        val takesIts = when {
            isSame -> core.number > field.number
            field.process == PROCESS -> false
            else -> core.text.isNotBlank() || here.isBlank()
        }
        // While somebody types, the core's text is one from a moment ago, and the letters since are on their way to it.
        val areOnTheirWay = isSame && known[0] != null
        field.process = PROCESS
        field.opening = core.opening
        field.number = if (isSame) maxOf(core.number, field.number) else core.number
        if (takesIts) {
            known[0] = core.text
            if (here != core.text) {
                if (spoken == null) state.setTextAndPlaceCursorAtEnd(core.text) else state.edit {
                    val at = behindWhatCame(here, selection.end, core.text)
                    replace(0, length, core.text)
                    placeCursorBeforeCharAt(at)
                }
            }
        } else if (!areOnTheirWay) {
            known[0] = here
            if (here != core.text) type(here, field.number)
        }
    }
    fun tells(now: String) {
        if (known[0] == null || now == known[0]) return
        known[0] = now
        type(now, field.number)
    }
    if (spoken != null) SideEffect {
        spoken.reads = { field.number }
        spoken.tells = { tells(state.text.toString()) }
    }
    LaunchedEffect(state) { snapshotFlow { state.text.toString() }.collect(::tells) }
}

/**
 * Where the cursor stands in a [new] text of the core. When words were only put in at the cursor, it stands behind them, before everything that stood
 * behind it. Otherwise it's another text, and it stands at the end.
 */
internal fun behindWhatCame(old: String, cursor: Int, new: String): Int {
    val behind = old.length - cursor
    val isPutIn = new.length >= old.length && new.startsWith(old.substring(0, cursor)) && new.endsWith(old.substring(cursor))
    return if (isPutIn) new.length - behind else new.length
}

/** Which text of the core stands in a field. */
private class InField(var opening: Long, var number: Long, var process: String) {
    companion object {
        val Saver = listSaver<InField, Any>({ listOf(it.opening, it.number, it.process) }, { InField(it[0] as Long, it[1] as Long, it[2] as String) })
    }
}

/** Another one after each start of the app. What Android has saved of a field says with it whether it's from before the last end. */
private val PROCESS = UUID.randomUUID().toString()

@Composable
private fun TellsSheet(state: TextFieldState, text: String, isKept: Boolean) {
    val unkept = LocalUnkept.current ?: return
    val first = rememberSaveable { text }
    val key = remember { Any() }
    LaunchedEffect(unkept, isKept) {
        snapshotFlow { !isKept && state.text.isNotBlank() && state.text.toString() != first }.collect { unkept.fields[key] = it }
    }
    DisposableEffect(unkept) { onDispose { unkept.fields -= key } }
}

/**
 * While this stands on a page, Android makes no picture of the window: no screenshot, no recording, and nothing in the list of open apps. And no
 * password manager learns what stands on it, or offers to save it.
 */
@Composable
fun NoScreenshots() {
    val activity = LocalActivity.current ?: return
    DisposableEffect(activity) {
        Secrets.come(activity)
        onDispose { Secrets.go(activity) }
    }
}

/**
 * For as long as this is called, Android keeps no picture of the app for its list of the last apps, and no app that fills in fields sees what is in
 * them. That's for the demo: once somebody leaves it, nothing of it may be found anywhere on the phone.
 *
 * Before Android 13 there's no other way than that for secrets, and then nobody can take a picture of the screen either.
 */
@Composable
fun LeavesNoPicture() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return NoScreenshots()
    val activity = LocalActivity.current ?: return
    DisposableEffect(activity) {
        activity.setRecentsScreenshotEnabled(false)
        Unfilled.come(activity)
        onDispose {
            Unfilled.go(activity)
            activity.setRecentsScreenshotEnabled(true)
        }
    }
}

private object Secrets {
    private val counts = OnWindow({ it.addFlags(WindowManager.LayoutParams.FLAG_SECURE) }, { it.clearFlags(WindowManager.LayoutParams.FLAG_SECURE) })

    fun come(activity: Activity) {
        counts.come(activity)
        Unfilled.come(activity)
    }

    fun go(activity: Activity) {
        Unfilled.go(activity)
        counts.go(activity)
    }
}

/** No app that fills in fields sees the window. */
private val Unfilled = OnWindow(
    { it.decorView.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS }, { it.decorView.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_AUTO },
)

/** Something that holds for a window while at least one asks for it: two pages can be there at once while one slides over the other. */
private class OnWindow(private val begins: (Window) -> Unit, private val ends: (Window) -> Unit) {
    private val counts = WeakHashMap<Window, Int>()

    fun come(activity: Activity) {
        val now = (counts[activity.window] ?: 0) + 1
        counts[activity.window] = now
        if (now == 1) begins(activity.window)
    }

    fun go(activity: Activity) {
        val now = (counts[activity.window] ?: 1) - 1
        counts[activity.window] = now
        if (now == 0) ends(activity.window)
    }
}
