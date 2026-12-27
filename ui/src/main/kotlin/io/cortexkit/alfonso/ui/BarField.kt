@file:OptIn(ExperimentalFoundationApi::class)

package io.cortexkit.alfonso.ui

import android.annotation.SuppressLint
import android.content.ClipData
import android.net.Uri
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.content.MediaType
import androidx.compose.foundation.content.ReceiveContentListener
import androidx.compose.foundation.content.TransferableContent
import androidx.compose.foundation.content.consume
import androidx.compose.foundation.content.contentReceiver
import androidx.compose.foundation.content.hasMediaType
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldBuffer
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isAltPressed
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.AndroidClipboard
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.platform.Clipboard
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.Sentence
import kotlin.math.roundToInt

/**
 * Somebody's name in a text, from [from] up to [to]. The `@` before it belongs to it.
 *
 * @property face the one that is called so. Null for a name that means several.
 */
@Immutable
data class NameIn(val from: Int, val to: Int, val face: FaceOf?)

/** Finds the names in a text, the first one first. It's asked after each letter, so it has to be quick also with a long text. */
@Stable
fun interface NamesIn {
    fun of(text: CharSequence): List<NameIn>
}

/** What the person does with a [BarField], apart from typing. */
@Stable
interface OnBarField {
    fun focuses(hasCursor: Boolean) {}

    /** They are in the field from now on, or aren't any more. Sending the keyboard away is leaving it, too. */
    fun writes(isWriting: Boolean)

    /** Return on a real keyboard, without another key. */
    fun returns(): Boolean

    /** A key that a list above the field needs first: the arrows, Return and Escape. False when it doesn't want it, and then the field gets it. */
    fun list(key: ListKey): Boolean
}

enum class ListKey { Up, Down, Choose, Close }

/**
 * The words of a message, from one line up to eight, and then they scroll. The text belongs to [state], and nobody else writes it anew
 * while somebody types.
 *
 * Each letter is drawn by Compose's own field and by nothing here: neither this nor the bar around it is composed for it.
 *
 * @param hint stands there while it's empty.
 * @param names the names in it are drawn as pills in the color of the one who is meant, with their face in the place of the `@`. The text
 *   stays as it is. One deletion right behind a name takes all of it.
 * @param onPictures gets the addresses of pictures that are pasted or that the keyboard gives. They have to be read at once. Without it nothing
 *   but text can be put in.
 * @param quotes what TalkBack says of a quote in the text. Lines with ">" in front stand there as a card, and the text stays as it is.
 * @param removesQuote what the cross on it does.
 * @param asks whenever this number changes, the field takes the cursor and the keyboard comes: words were put into it from elsewhere, and the
 *   person wants to write on.
 * @param isOff nobody can write now.
 * @param isHidden something else stands in its place for a while. It keeps the cursor, so the keyboard stays where it is.
 */
@Composable
fun BarField(
    state: TextFieldState, hint: Words, does: OnBarField, names: NamesIn, quotes: (passage: String) -> Sentence, removesQuote: Words, onPictures: ((List<Uri>) -> Unit)? = null, asks: Int = 0,
    isOff: Boolean = false, isHidden: Boolean = false,
) {
    val look = LocalLook.current
    val faces = LocalFaces.current
    val touches = remember { MutableInteractionSource() }
    val hasCursor by touches.collectIsFocusedAsState()
    val isGone = isKeyboardGone(hasCursor)
    val isWriting = hasCursor && !isGone
    val on by rememberUpdatedState(does)
    LaunchedEffect(isWriting) { on.writes(isWriting) }
    val isDesk = LocalWindowLayout.current is WindowLayout.Desk
    val overlays = LocalOverlays.current
    if (isDesk) LaunchedEffect(does, hasCursor) { on.focuses(hasCursor) }
    val scroll = rememberScrollState()
    val pills = remember(look, faces, names) { Pills(names, faces, look.isDark, look.colors) }
    val takes by rememberUpdatedState(onPictures)
    val pictures = remember(onPictures == null, isDesk) {
        if (onPictures == null) null else ReceiveContentListener { content ->
            val addresses = ArrayList<Uri>()
            val isFileDrop = isDesk && content.source == TransferableContent.Source.DragAndDrop
            val rest = if (!isFileDrop && !content.hasMediaType(MediaType.Image)) content else content.consume { item -> item.uri?.let(addresses::add) == true }
            if (addresses.isNotEmpty()) takes?.invoke(addresses)
            rest
        }
    }
    val style = remember(look) { look.style(TextLook.body).merge(color = look.colors.ink).byFirstLetter() }
    val focus = remember { FocusRequester() }
    val keyboard = LocalSoftwareKeyboardController.current
    val asked = remember { intArrayOf(asks) }
    LaunchedEffect(asks) {
        if (asked[0] == asks) return@LaunchedEffect
        asked[0] = asks
        focus.requestFocus()
        keyboard?.show()
    }
    val clipboard = LocalClipboard.current
    val copies = remember(clipboard, pills, state) { withQuotes(clipboard) { pills.marked(state) } }
    CompositionLocalProvider(LocalClipboard provides copies) {
        BasicTextField(
            state,
            Modifier.fillMaxWidth().focusRequester(focus).then(if (isHidden) HIDDEN else Modifier).then(if (pictures == null) Modifier else Modifier.contentReceiver(pictures))
                .onPreviewKeyEvent { event ->
                    val key = when (event.key) {
                        Key.DirectionUp -> ListKey.Up
                        Key.DirectionDown -> ListKey.Down
                        Key.Enter, Key.NumPadEnter, Key.Tab -> ListKey.Choose
                        Key.Escape -> ListKey.Close
                        else -> return@onPreviewKeyEvent false
                    }
                    // Some keyboards on the screen send their own key for a new line in this way, too.
                    if (event.nativeKeyEvent.flags and android.view.KeyEvent.FLAG_SOFT_KEYBOARD != 0) return@onPreviewKeyEvent false
                    val isReturn = event.key == Key.Enter || event.key == Key.NumPadEnter
                    // A sheet leaves the cursor where it is, so the key still comes here.
                    if (isReturn && overlays.hasDismissibleSurface) return@onPreviewKeyEvent true
                    if (isDesk && isReturn && event.isCtrlPressed && !event.isShiftPressed && !event.isAltPressed) {
                        if (event.type == KeyEventType.KeyDown && event.nativeKeyEvent.repeatCount == 0) on.returns()
                        return@onPreviewKeyEvent true
                    }
                    val isAlone = !event.isShiftPressed && !event.isCtrlPressed && !event.isAltPressed
                    if (!isAlone) return@onPreviewKeyEvent false
                    // The letting go belongs to the press. Without it the field would make a line of a Return that has sent.
                    if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent isReturn
                    on.list(key) || isReturn && on.returns()
                }
                .leftByTab()
                .semantics { contentDescription = hint.said },
            enabled = !isOff,
            inputTransformation = pills,
            textStyle = style,
            // The key for "Return" makes a new line. Sending has a button of its own.
            keyboardOptions = remember { KeyboardOptions(KeyboardCapitalization.Sentences, imeAction = ImeAction.Default) },
            lineLimits = remember { TextFieldLineLimits.MultiLine(maxHeightInLines = 8) },
            onTextLayout = { getResult -> pills.layout = getResult },
            interactionSource = touches,
            cursorBrush = remember(look) { SolidColor(look.colors.amber) },
            outputTransformation = pills,
            decorator = { inner ->
                Box(Modifier.padding(start = 16.dp, top = 10.dp, bottom = 10.dp).clipToBounds().drawWithContent { pills.draw(this, state, scroll.value) }) {
                    if (state.text.isEmpty()) Text(hint, TextLook.body, look.colors.faint, Modifier.clearAndSetSemantics {})
                    TypedLetters(state, letters = inner)
                    Cards(state, pills, scroll, quotes, removesQuote) { focus.requestFocus() }
                }
            },
            scrollState = scroll,
        )
    }
}

/**
 * The cards of the quotes, over the room that the field leaves for them. Each is as high as two of its lines.
 *
 * TalkBack stops at each one. Its cross is an action of that, because it would be a second stop that says the same.
 */
@Composable
private fun BoxScope.Cards(state: TextFieldState, pills: Pills, scroll: ScrollState, quotes: (String) -> Sentence, remove: Words, onTap: () -> Unit) {
    // This list changes only when a quote comes, goes or gets other words, so the cards aren't composed for each letter that somebody types.
    val passages by remember(state, pills) { derivedStateOf { pills.cards(state).map { passageOf(state.text, it.quote) } } }
    if (passages.isEmpty()) return
    Layout(
        {
            passages.forEachIndexed { at, passage ->
                // Its line and its cross change sides with the words, so that the line stands where they begin.
                val side = if (isFromRight(passage)) LayoutDirection.Rtl else LocalLayoutDirection.current
                CompositionLocalProvider(LocalLayoutDirection provides side) { CardOfQuote(
                    passage, say(quotes(passage)), remove, { pills.cards(state).getOrNull(at)?.let { state.selection.min <= it.start && state.selection.max >= it.end } == true },
                    onTap = {
                        pills.cards(state).getOrNull(at)?.let { card ->
                            val behind = pills.cards(state).beside(card.to, isForward = true, state.text.length)
                            state.edit {
                                // Without a line below the last card there's no place for the cursor yet.
                                if (card.to >= length) append(EMPTY_LINE)
                                placeCursorBeforeCharAt(if (card.to >= behind) length else behind)
                            }
                        }
                        onTap()
                    },
                ) { pills.cards(state).getOrNull(at)?.let { card -> state.edit { replace(card.start, card.goesUpTo(length), "") } } } }
            }
        },
        Modifier.matchParentSize(),
    ) { cards, constraints ->
        // Each line by itself: Android makes large sizes grow less than small ones, so twice the size isn't twice as high.
        val high = (2 * LINE.sp.toPx()).roundToInt()
        val placed = cards.map { it.measure(Constraints.fixed(constraints.maxWidth, high)) }
        layout(constraints.maxWidth, constraints.maxHeight) {
            // Read while placing, so scrolling and typing only move them.
            val now = pills.cards(state)
            val result = pills.layoutOf(state, now) ?: return@layout
            placed.forEachIndexed { at, one ->
                val card = now.getOrNull(at) ?: return@forEachIndexed
                one.place(0, result.getLineTop(result.getLineForOffset(now.shown(card.from))).roundToInt() - scroll.value)
            }
        }
    }
}

@Composable
private fun CardOfQuote(passage: String, said: Words, remove: Words, isMarked: () -> Boolean, onTap: () -> Unit, onRemove: () -> Unit) {
    val look = LocalLook.current
    val tap by rememberUpdatedState(onTap)
    val removes by rememberUpdatedState(onRemove)
    Row(
        Modifier.semantics(mergeDescendants = true) {
            contentDescription = said.said
            customActions = listOf(CustomAccessibilityAction(remove.said) { removes(); true })
        }.drawBehind {
            if (isMarked()) drawRect(look.selection.backgroundColor)
            val high = size.height - 8.dp.toPx()
            val x = if (layoutDirection == LayoutDirection.Rtl) size.width - 2.dp.toPx() else 0f
            drawRoundRect(look.colors.soft, Offset(x, 4.dp.toPx()), Size(2.dp.toPx(), high), CornerRadius(1.dp.toPx()))
        },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.weight(1f).fillMaxHeight().pointerInput(Unit) { detectTapGestures { tap() } }.padding(start = 12.dp), Alignment.CenterStart) {
            Text(own(passage), TextLook.second, look.colors.soft, Modifier.clearAndSetSemantics {}, lines = 2)
        }
        Box(Modifier.width(44.dp).fillMaxHeight().pointerInput(Unit) { detectTapGestures { removes() } }, Alignment.Center) { Drawn(Sign.Close, 15.dp, look.colors.soft) }
    }
}

@SuppressLint("VisibleForTests")
private fun withQuotes(real: Clipboard, marked: () -> String?): Clipboard = if (real is AndroidClipboard) WithQuotes(real, marked) else real

/**
 * The field would copy what it shows, and that's only room in the place of a card.
 *
 * It has to be an [AndroidClipboard]: for the menu over marked words, the field asks for Android's own clipboard behind it, and ends the app with
 * any other [Clipboard].
 */
@SuppressLint("VisibleForTests")
private class WithQuotes(private val real: AndroidClipboard, private val marked: () -> String?) : AndroidClipboard by real {
    override suspend fun setClipEntry(clipEntry: ClipEntry?) {
        val words = clipEntry?.clipData?.takeIf { it.itemCount == 1 }?.getItemAt(0)?.text
        val whole = if (words?.contains(ROOM) == true) marked() else null
        real.setClipEntry(if (whole == null) clipEntry else ClipEntry(ClipData.newPlainText(null, whole)))
    }
}

/** The height of one line of a [BarField] in sp, as `TextLook.body` has it. */
private const val LINE = 23
private const val EMPTY_LINE = "\n\n"

/** Stands in the place of a card: two lines with nothing to see in them. */
private const val ROOM = "\u00A0\n\u00A0"

/** Of no height and not to be seen, and still there. */
private val HIDDEN = Modifier.clearAndSetSemantics {}.layout { field, constraints ->
    val placed = field.measure(constraints.copy(minHeight = 0))
    layout(placed.width, 0) { placed.placeWithLayer(0, 0) { alpha = 0f } }
}

/** Draws the names of a field and leaves room for its quotes, and takes each of them away as a whole. */
@Stable
private class Pills(private val names: NamesIn, private val faces: Faces, private val isDark: Boolean, private val colors: Colors) : InputTransformation, OutputTransformation {
    /** Gives the newest measuring of the text. */
    var layout by mutableStateOf<(() -> TextLayoutResult?)?>(null)
    private val looks = HashMap<Int?, PillColors>()
    private val pictures = HashMap<String, State<ImageBitmap?>>()

    /** The person is just typing the quote in which the cursor stands. It stays as it is until they leave it. */
    private var isTyping by mutableStateOf(false)

    /** What was marked last. Copying takes the marks away before it copies. */
    private var marked: String? = null

    private fun colorsOf(face: FaceOf?) = looks.getOrPut(face?.color) { pillColors(face?.color, isDark, colors) }
    private fun pictureOf(face: FaceOf?): ImageBitmap? = face?.file?.let { file -> pictures.getOrPut(file) { faces.picture(file) }.value }

    fun cards(state: TextFieldState) = cardsIn(state.text, if (isTyping) state.selection.end else null)

    /** The measuring, if it's that of the text as it is now. That of the text before the last letter says nothing about places in this one. */
    fun layoutOf(state: TextFieldState, cards: List<QuoteCard>): TextLayoutResult? =
        layout?.invoke()?.takeIf { it.layoutInput.text.length == cards.shown(state.text.length) }

    fun marked(state: TextFieldState): String? = if (state.selection.collapsed) marked else state.text.substring(state.selection.min, state.selection.max)

    override fun TextFieldBuffer.transformInput() {
        val before = originalText
        if (!originalSelection.collapsed) marked = before.substring(originalSelection.min, originalSelection.max)
        val cards = cardsIn(before, if (isTyping) originalSelection.end else null)
        if (changes.changeCount == 0) return moves(cards)
        val gone = theOneGone()
        if (gone >= 0) {
            // One letter was deleted right behind a name.
            val name = if (before[gone] == '@' || !before.contains('@')) null else names.of(before).find { it.to == gone + 1 && originalSelection.end == it.to }
            val card = cards.find { gone in it.start..it.to || gone == it.start - 1 && before.getOrNull(gone - 1) != '\n' }
            if (card != null) {
                val start = if (gone < card.start) card.start - 1 else card.start
                replace(start, card.goesUpTo(before.length) - 1, "")
                placeCursorBeforeCharAt(start)
            } else if (name != null) replace(name.from, name.to - 1, "")
        } else keepsOut(cards)
        val now = asCharSequence()
        isTyping = selection.collapsed && now.contains('>') && quotesIn(now).any { selection.end in it.start..it.end }
    }

    /** The cursor goes somewhere else. It jumps over a card. */
    private fun TextFieldBuffer.moves(cards: List<QuoteCard>) {
        if (!selection.collapsed) return
        val at = selection.end
        if (isTyping) {
            val its = quotesIn(originalText).find { originalSelection.end in it.start..it.end }
            if (its != null && at in its.start..its.end) return
            isTyping = false
        }
        val beside = (if (isTyping) cards else cardsIn(originalText, null)).beside(at, isForward = at > originalSelection.end, length)
        if (beside != at) placeCursorBeforeCharAt(beside)
    }

    /** Words that would become a part of a quote, or take its sign from the beginning of its line, get a line of their own. */
    private fun TextFieldBuffer.keepsOut(cards: List<QuoteCard>) {
        if (changes.changeCount != 1 || !changes.getOriginalRange(0).collapsed) return
        val at = changes.getOriginalRange(0).min
        val card = cards.find { at in it.start..it.to } ?: return
        val new = changes.getRange(0)
        when (at) {
            card.start -> if (charAt(new.max - 1) != '\n') {
                replace(new.max, new.max, if (at == 0) EMPTY_LINE else "\n")
                placeCursorBeforeCharAt(new.max)
            }
            card.end -> if (charAt(new.min) != '\n') {
                replace(new.min, new.min, EMPTY_LINE)
                placeCursorBeforeCharAt(new.max + EMPTY_LINE.length)
            }
            card.to -> if (charAt(new.min) != '\n') {
                replace(new.min, new.min, "\n")
                placeCursorBeforeCharAt(new.max + 1)
            }
        }
    }

    /**
     * The place of the one letter that was deleted, before or behind the cursor, or -1. Some keyboards do that by putting the whole word in anew
     * without its last letter, so the texts before and after are compared, and not what the keyboard says that it has changed.
     */
    private fun TextFieldBuffer.theOneGone(): Int {
        val before = originalText
        val cursor = originalSelection.end
        if (length != before.length - 1 || !originalSelection.collapsed) return -1
        val first = (0 until length).firstOrNull { charAt(it) != before[it] } ?: length
        for (at in first until length) if (charAt(at) != before[at + 1]) return -1
        // Of several equal letters beside each other, the first one that differs is the last of them.
        return listOf(cursor - 1, cursor).firstOrNull { it in 0..first && (it..first).all { same -> before[same] == before[first] } } ?: -1
    }

    override fun TextFieldBuffer.transformOutput() {
        val text = originalText
        val cards = cardsIn(text, if (isTyping) originalSelection.end else null)
        // From the end, so that the places before stay what they are.
        for (card in cards.asReversed()) replace(card.from, card.to, ROOM)
        if (!text.contains('@')) return
        for (name in names.of(text)) {
            if (cards.any { name.from in it.from..<it.to }) continue
            val ink = colorsOf(name.face).ink
            val isDrawn = pictureOf(name.face) != null
            val from = cards.shown(name.from)
            // The face stands over it.
            addStyle(SpanStyle(color = if (isDrawn) Color.Transparent else ink, fontWeight = strong), from, from + 1)
            addStyle(SpanStyle(color = ink, fontWeight = strong), from + 1, cards.shown(name.to))
        }
    }

    fun draw(scope: ContentDrawScope, state: TextFieldState, scrolled: Int) = with(scope) {
        val text = state.text
        val cards = if (text.contains('@')) cards(state) else emptyList()
        val result = if (text.contains('@')) layoutOf(state, cards) else null
        val shown = if (result == null) emptyList() else names.of(text).filterNot { name -> cards.any { name.from in it.from..<it.to } }.map { NameIn(cards.shown(it.from), cards.shown(it.to), it.face) }
        for (name in shown) for (line in result!!.getLineForOffset(name.from)..result.getLineForOffset(name.to - 1)) {
            val from = maxOf(name.from, result.getLineStart(line))
            val last = minOf(name.to, result.getLineEnd(line)) - 1
            if (last < from) continue
            val first = result.getBoundingBox(from)
            // Among words from the right its first and its last letter can stand beside each other, with the others behind them.
            val letters = (from..last).map(result::getBoundingBox)
            val left = letters.minOf { it.left } - 2.dp.toPx()
            val right = letters.maxOf { it.right } + 3.dp.toPx()
            val high = minOf(first.height, 24.sp.toPx())
            val top = first.center.y - high / 2 - scrolled
            drawRoundRect(colorsOf(name.face).fill, Offset(left, top), Size(right - left, high), CornerRadius(high / 2))
        }
        drawContent()
        for (name in shown) {
            val picture = pictureOf(name.face) ?: continue
            val place = result!!.getBoundingBox(name.from)
            val side = minOf(place.height, place.width * 1.2f)
            val scale = minOf(side / picture.width, side / picture.height)
            val size = IntSize((picture.width * scale).roundToInt(), (picture.height * scale).roundToInt())
            val at = IntOffset((place.center.x - size.width / 2f).roundToInt(), (place.center.y - scrolled - size.height / 2f).roundToInt())
            drawImage(picture, dstOffset = at, dstSize = size, filterQuality = FilterQuality.Medium)
        }
    }
}

private class PillColors(val fill: Color, val ink: Color)

/** The colors of a name: the Fonso's own hue, dark for the letters and light behind them, and the other way round in the dark. */
private fun pillColors(color: Int?, isDark: Boolean, colors: Colors): PillColors {
    if (color == null) return PillColors(colors.chosen, colors.ink)
    val hsv = FloatArray(3).also { android.graphics.Color.colorToHSV(color, it) }
    val (hue, saturation) = hsv
    return if (isDark) PillColors(Color.hsv(hue, saturation, 0.85f, 0.22f), Color.hsv(hue, saturation * 0.7f, 0.90f))
    else PillColors(Color.hsv(hue, saturation, 0.70f, 0.15f), Color.hsv(hue, minOf(1f, saturation * 1.2f), 0.45f))
}

/**
 * A small field for one value in a card.
 *
 * @param name what TalkBack says for it. The words stand beside the field.
 * @param isWrong what stands there can't be taken.
 * @param takesFocus the person writes here first, so the keyboard comes to it when it appears.
 */
@Composable
fun SmallField(name: Words, text: String, onType: (String) -> Unit, isNumber: Boolean = false, isOff: Boolean = false, isWrong: Boolean = false, takesFocus: Boolean = false) {
    val state = rememberTextFieldState(text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    Follows(state, text, isWriting, onType)
    val focus = remember { FocusRequester() }
    if (takesFocus) LaunchedEffect(Unit) { focus.requestFocus() }
    val look = colors
    BasicTextField(
        state,
        Modifier.fillMaxWidth().focusRequester(focus).semantics { contentDescription = name.said },
        enabled = !isOff,
        textStyle = LocalLook.current.style(TextLook.lineName).merge(color = if (isOff) look.soft else look.ink, textAlign = if (isNumber) TextAlign.End else TextAlign.Start).byFirstLetter(),
        keyboardOptions = if (isNumber) KeyboardOptions(keyboardType = KeyboardType.Decimal, imeAction = ImeAction.Done) else KeyboardOptions(autoCorrectEnabled = false, imeAction = ImeAction.Done),
        lineLimits = TextFieldLineLimits.SingleLine,
        interactionSource = touches,
        cursorBrush = SolidColor(look.amber),
        decorator = { inner ->
            Box(
                Modifier.fillMaxWidth().box(look.paper, 10.dp, if (isWrong) look.brick else if (isWriting) look.ink else look.hairline, if (isWrong || isWriting) 1.5.dp else 0.75.dp, inside = 5.dp)
                    .heightIn(min = 48.dp).padding(horizontal = 11.dp, vertical = 8.dp),
                Alignment.CenterStart,
            ) { if (isNumber) inner() else TypedLetters(state, letters = inner) }
        },
    )
}
