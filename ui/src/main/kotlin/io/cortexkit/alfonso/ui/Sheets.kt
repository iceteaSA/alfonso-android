@file:OptIn(ExperimentalFoundationApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.gestures.BringIntoViewSpec
import androidx.compose.foundation.gestures.LocalBringIntoViewSpec
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsBottomHeight
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.dismiss
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.Velocity
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** How far a sheet is scrolled. */
@Stable
class SheetState internal constructor() {
    internal val scroll = ScrollState(0)

    /**
     * How high the content is as a whole. When it has become larger, the sheet grows to it with an animation, and for so long its end is cut
     * off although nothing can be scrolled.
     */
    internal var whole by mutableIntStateOf(Int.MAX_VALUE)

    /** Its end was drawn, and nobody has heard of it yet. */
    internal var isEndDrawn by mutableStateOf(false)

    /**
     * Nothing of it lies further down at this moment. For a sheet whose words change while it's open, where `onEnd` of [Sheet], which is said
     * once, isn't enough.
     */
    val isAtEnd: Boolean get() = scroll.value + scroll.viewportSize >= whole

    /** Scrolls one screen further, less two lines, so that nobody loses the place. */
    suspend fun goOn() {
        scroll.animateScrollBy(scroll.viewportSize * 0.85f)
    }
}

/** @param about what the sheet is about. With another one it begins at the top, and its end wasn't seen. */
@Composable
fun rememberSheet(about: Any? = null): SheetState = remember(about) { SheetState() }

/**
 * A sheet from below, over the page. It's there for as long as it's called, so the page says with an `if` whether it's open.
 *
 * It's as high as its content, and follows when that changes. A drag down, a tap beside it and "back" ask for [onClose].
 *
 * @param isHeld something is under way that can't be taken back. Then nothing closes it.
 * @param foot the buttons, which stay in sight when the content is long, unless the window [isLow][SheetRoom.isLow]. Use its callback for a button that
 *   closes the sheet.
 * @param onBack what "back" does when it isn't the same as [onClose]. It does it also while the sheet [isHeld].
 * @param onEnd the end of the content was really drawn, while the sheet stood and nothing lay over it. Said once for each [state].
 * @param over a small caption above the title, as on a sheet about one account.
 * @param closeAtStart a close button alongside the title, even when there is no caption.
 * @param top a [SheetTop] in place of the title, for a sheet that is closed with a button of its own. Use its callback for that button.
 * @param isUnkept whether the form has changes it would lose on close, beyond what its fields report.
 * @param isFull whether it takes the available height even when the words need less room.
 */
@Composable
fun Sheet(
    onClose: () -> Unit, title: Words, words: Words? = null, isHeld: Boolean = false, foot: (@Composable ColumnScope.(close: () -> Unit) -> Unit)? = null,
    state: SheetState = rememberSheet(), onBack: (() -> Unit)? = null, onEnd: (() -> Unit)? = null,
    over: Words? = null, closeAtStart: Boolean = over != null, top: (@Composable (close: () -> Unit) -> Unit)? = null, isUnkept: () -> Boolean = { false },
    isFull: Boolean = false, content: @Composable ColumnScope.() -> Unit = {},
) = Rising(onClose, title, isHeld, isFull = isFull, onBack = onBack, isUnkept = isUnkept) { layer, close ->
    val scroll = state.scroll
    val overlays = LocalOverlays.current
    val looks = if (onEnd == null || state.isEndDrawn) Modifier else Modifier.drawWithContent {
        drawContent()
        if (overlays.isSeen(layer) && scroll.value + size.height >= state.whole) state.isEndDrawn = true
    }
    if (onEnd != null && state.isEndDrawn) LaunchedEffect(state) { onEnd() }
    val isLow = LocalSheetRoom.current.isLow
    if (!isLow) top?.invoke(close)
    // A low sheet takes all of its room anyway. While its content grew with an animation, the line that is being written couldn't be scrolled to.
    val grows = if (isLow) Modifier else Modifier.animateContentSize(tween(200))
    Scrolls(scroll, Modifier.weight(1f, fill = false).then(looks), grows) {
        Column(Modifier.onSizeChanged { state.whole = it.height }) {
            if (isLow) top?.invoke(close)
            if (closeAtStart || over != null) SheetTitle(title, over, close.takeIf { closeAtStart }, isHeld)
            else if (top == null) Text(title, TextLook.sheetTitle, colors.ink, Modifier.padding(horizontal = 22.dp).semantics { heading() })
            if (words != null) Text(words, TextLook.sheetWords, colors.soft, Modifier.padding(start = 22.dp, end = 22.dp, top = 7.dp))
            Spacer(Modifier.size(if (closeAtStart && words == null) 4.dp else 16.dp))
            content()
        }
        if (isLow && foot != null) foot(close)
    }
    // With very large letters on a small phone the foot would leave nothing of the sheet, or be cut off itself.
    if (!isLow && foot != null) Column(
        Modifier.layout { its, room ->
            val placed = its.measure(room.copy(maxHeight = room.maxHeight * 3 / 4))
            layout(placed.width, placed.height) { placed.place(0, 0) }
        }.verticalScroll(rememberScrollState()),
        content = { foot(close) },
    )
}

/**
 * What a sheet scrolls as a whole.
 *
 * @param inside changes what is scrolled, and not how much of it is seen.
 */
@Composable
private fun Scrolls(scroll: ScrollState, modifier: Modifier, inside: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val room = LocalSheetRoom.current
    val fade = with(LocalDensity.current) { SHEET_FADE.toPx() }
    val usual = LocalBringIntoViewSpec.current
    val clear = remember(scroll, fade) { ClearOfFades(scroll, fade) }
    CompositionLocalProvider(LocalBringIntoViewSpec provides if (room.isLow) clear else usual) {
        Column(modifier.fades(scroll::value) { scroll.canScrollForward }.verticalScroll(scroll).then(inside)) {
            // What is scrolled inside of this one, such as a line of choices, does it as always.
            CompositionLocalProvider(LocalBringIntoViewSpec provides usual) { content() }
        }
    }
}

/** Scrolls a field so far that it doesn't stand below the fades. In a low window they would hide most of the line that is being written. */
private class ClearOfFades(private val scroll: ScrollState, private val fade: Float) : BringIntoViewSpec {
    override fun calculateScrollDistance(offset: Float, size: Float, containerSize: Float): Float {
        val besides = ((containerSize - size) / 2).coerceIn(0f, fade)
        // Never further than it can be scrolled: the sheet would take the rest for a finger that pulls it down.
        return super.calculateScrollDistance(offset - besides, size + 2 * besides, containerSize)
            .coerceIn(-scroll.value.toFloat(), maxOf(0, scroll.maxValue - scroll.value).toFloat())
    }
}

@Composable
private fun SheetTitle(title: Words, over: Words?, close: (() -> Unit)?, isHeld: Boolean) {
    Row(Modifier.fillMaxWidth().padding(start = if (close == null) 22.dp else 16.dp, end = 22.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        if (close != null) RoundButton(Sign.Close, say(R.string.page_close), close, if (isHeld) Press.UnderWay else Press.Yes)
        Column(Modifier.weight(1f)) {
            if (over != null) Text(over.inCapitals(), TextLook.section, colors.soft)
            Text(title, TextLook.sheetTitle, colors.ink, Modifier.semantics { heading() })
        }
    }
}

/**
 * The upper line of a sheet with its title and the buttons that end it: "Discard" at the start, "Done" at the end.
 *
 * @param start and [end] usually a [Button44].
 * @param lines so many lines of the title are seen at most. TalkBack says all of it. For a title that can be a whole command.
 * @param below small words about the thing, between the title and the line: when it was and how it stands.
 */
@Composable
fun SheetTop(
    title: Words, start: (@Composable () -> Unit)? = null, end: (@Composable () -> Unit)? = null, lines: Int = Int.MAX_VALUE, below: (@Composable () -> Unit)? = null,
) {
    val line = colors.hairline
    Column(Modifier.fillMaxWidth().drawBehind { drawRect(line, Offset(0f, size.height - 0.75.dp.toPx()), Size(size.width, 0.75.dp.toPx())) }) {
        TitleAndButtons(title, lines, start, end)
        if (below != null) Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { below() }
    }
}

@Composable
private fun TitleAndButtons(title: Words, lines: Int, start: (@Composable () -> Unit)?, end: (@Composable () -> Unit)?) = CompositionLocalProvider(LocalDensity provides barDensity()) {
    Layout(
        {
            Text(title, TextLook.sheetTitle, colors.ink, Modifier.semantics { heading() }, lines = lines)
            Box { start?.invoke() }
            Box { end?.invoke() }
        },
        Modifier.fillMaxWidth().padding(start = if (start == null) 22.dp else 16.dp, end = 16.dp, bottom = 8.dp),
    ) { (words, first, last), constraints ->
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        val one = first.measure(loose)
        val gap = 13.dp.roundToPx()
        val from = if (one.width == 0) 0 else one.width + gap
        // Two buttons with long words and large letters don't fit beside each other. The second one then has two lines.
        val other = last.measure(loose.copy(maxWidth = maxOf(0, constraints.maxWidth - from)))
        val room = constraints.maxWidth - from - if (other.width == 0) 0 else other.width + gap
        // A title that would break inside of a word stands below the buttons.
        val isBelow = words.minIntrinsicWidth(constraints.maxHeight) > room
        val middle = words.measure(loose.copy(maxWidth = if (isBelow) constraints.maxWidth else room))
        val besides = if (isBelow) listOf(one, other) else listOf(one, other, middle)
        val line = besides.maxOf { it.twiceInLine }
        fun top(one: Placeable) = (line - one.twiceInLine) / 2
        val high = besides.maxOf { top(it) + it.height }
        layout(constraints.maxWidth, if (isBelow) high + middle.height else high) {
            one.placeRelative(0, top(one))
            other.placeRelative(constraints.maxWidth - other.width, top(other))
            middle.placeRelative(if (isBelow) 0 else from, if (isBelow) high else top(middle))
        }
    }
}

/**
 * A sheet for a form: nearly as high as the screen, with "Cancel" at the left and its button at the right.
 *
 * @param start usually "Cancel", which asks for [onClose].
 * @param end usually a [Button44].
 * @param foot what stays in sight below the form, unless the window [isLow][SheetRoom.isLow]: that something hasn't worked, and what can be done about it.
 * @param isUnkept whether the form has changes it would lose on close, beyond what its fields report.
 */
@Composable
fun FullSheet(
    onClose: () -> Unit, title: Words, start: Words, end: @Composable () -> Unit, isHeld: Boolean = false,
    foot: (@Composable ColumnScope.() -> Unit)? = null, isUnkept: () -> Boolean = { false }, content: @Composable ColumnScope.() -> Unit,
) = Rising(onClose, title, isHeld, isFull = true, isUnkept = isUnkept) { _, close ->
    val isLow = LocalSheetRoom.current.isLow
    val buttons = @Composable {
        Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
            Box(Modifier.alignBy { it.twiceInLine / 2 }.roomForFinger().pressed(if (isHeld) Press.UnderWay else Press.Yes, 12.dp, onPress = close).padding(horizontal = 6.dp), Alignment.Center) {
                Text(start, TextLook.lineName, colors.ink)
            }
            Box(Modifier.alignBy { it.twiceInLine / 2 }) { end() }
        }
    }
    if (!isLow) buttons()
    Scrolls(rememberScrollState(), Modifier.weight(1f)) {
        if (isLow) buttons()
        Text(title, TextLook.sheetTitle, colors.ink, Modifier.padding(start = 22.dp, end = 22.dp, top = 8.dp, bottom = 14.dp).semantics { heading() })
        content()
        Spacer(Modifier.size(24.dp))
        if (isLow) foot?.invoke(this)
    }
    if (!isLow) foot?.invoke(this)
}

/**
 * A sheet with a list of any length, such as the bell: nearly as high as the screen, and only what is seen is made.
 *
 * @param actions [RoundButton]s at the right, as in the bar of a page. Use its callback for a button that closes the sheet.
 * @param start a [RoundButton] at the left, for what can be added to the list or for the way back to another one.
 * @param onBack what "back" does when it isn't the same as [onClose]: it leads to the list before.
 * @param above what always stays in sight above the list, also when the window [isLow][SheetRoom.isLow]: a line of filters, or the field to search with.
 * @param state how far it's scrolled. Whoever keeps it finds the list where it was when the sheet is opened again.
 * @param top a [SheetTop] in place of the bar with the title and the [actions]. Use its callback for a button that closes the sheet.
 * @param isAboutOne the sheet is about one thing, and its title is that thing's name. It stands at the left then, whole and in the letters of a sheet's
 *   title, however long it is.
 * @param foot the buttons, which stay in sight below the list, unless the window [isLow][SheetRoom.isLow]. A sheet with one of them that closes it needs
 *   no [actions].
 * @param watches hears when a piece of the list was read to its end, as on a [Page].
 * @param isHeld something is under way that nobody may cut off by closing the sheet. Then neither a finger nor "back" does it.
 * @param isUnkept whether the form has changes it would lose on close. Give list fields `isKept = true`, because they don't all stay composed.
 */
@Composable
fun ListSheet(
    onClose: () -> Unit, title: Words, actions: (@Composable (close: () -> Unit) -> Unit)? = null, state: PageState = rememberPage(), above: (@Composable () -> Unit)? = null,
    isAboutOne: Boolean = false, top: (@Composable (close: () -> Unit) -> Unit)? = null, foot: (@Composable ColumnScope.() -> Unit)? = null, watches: Watched? = null,
    start: (@Composable () -> Unit)? = null, onBack: (() -> Unit)? = null, isUnkept: () -> Boolean = { false }, isHeld: Boolean = false, content: PageScope.() -> Unit,
) = Rising(onClose, title, isHeld, isFull = true, onBack = onBack, isUnkept = isUnkept) { over, close ->
    val texts = LocalLook.current.texts
    val list = state.list
    val overlays = LocalOverlays.current
    val piece = watches?.key
    val seen by rememberUpdatedState(watches?.onSeen)
    if (piece != null && piece in state.drawn) LaunchedEffect(state, piece) { seen?.invoke() }
    val head = @Composable {
        if (top != null) top(close) else if (isAboutOne) {
            Row(Modifier.fillMaxWidth().padding(start = 22.dp, end = if (actions == null) 22.dp else 12.dp), Arrangement.spacedBy(8.dp)) {
                Text(title, TextLook.sheetTitle, colors.ink, Modifier.weight(1f).padding(top = if (actions == null) 0.dp else 10.dp, bottom = 4.dp).semantics { heading() })
                if (actions != null) CompositionLocalProvider(LocalDensity provides barDensity()) { Row { actions(close) } }
            }
        } else Bar(title, null, null, title, isOver = true, actions = if (actions == null) null else ({ actions(close) }), start = start)
    }
    val isLow = LocalSheetRoom.current.isLow
    if (!isLow) head()
    above?.invoke()
    val looks = if (piece == null || piece in state.drawn) Modifier else Modifier.drawWithContent {
        drawContent()
        if (overlays.isSeen(over) && list.hasEndOf(piece)) state.drawn += piece
    }
    LazyColumn(
        Modifier.fillMaxWidth().weight(1f).then(looks).tells(state)
            .fades({ if (list.firstVisibleItemIndex > 0) Int.MAX_VALUE else list.firstVisibleItemScrollOffset }) { list.canScrollForward },
        list, PaddingValues(top = 4.dp, bottom = 12.dp),
    ) {
        if (isLow) item(HEAD_ITEM) { head() }
        OnPage(this, texts).content()
        if (isLow && foot != null) item(FOOT_ITEM) { Column { foot() } }
    }
    if (!isLow) foot?.invoke(this)
}

/** The keys of what scrolls with a list only as long as the window is low. */
private const val HEAD_ITEM = "head of the sheet"
private const val FOOT_ITEM = "foot of the sheet"

/**
 * A sheet for something that is done in one step and has an end: first a list of any length with something to choose and write, nearly as high as
 * the screen, and then only what came of it. With [short] in its place the sheet shrinks to what that needs, in 200 ms.
 *
 * @param name what TalkBack says when it opens.
 * @param title in the middle of the bar.
 * @param close what TalkBack says of the cross at the left. Null when there's nothing to close it with but [end].
 * @param end usually a [Button44], at the right end of the bar.
 * @param isUnkept somebody has written something here that nobody keeps, so the sheet asks before it closes. A [Field] can't say that by itself in a
 *   list, because it isn't there any more when it's scrolled out of sight. So give it `isKept = true`.
 * @param hasCome false while nobody knows what stands here. Then there's the bar, and after a moment the wheel.
 * @param above what stays in sight above the list, unless the window [isLow][SheetRoom.isLow].
 */
@Composable
fun StepSheet(
    onClose: () -> Unit, name: Words, title: Words?, close: Words?, end: (@Composable () -> Unit)?, isHeld: Boolean = false, isUnkept: () -> Boolean = { false },
    hasCome: Boolean = true, state: PageState = rememberPage(), above: (@Composable () -> Unit)? = null, short: (@Composable ColumnScope.() -> Unit)? = null,
    content: PageScope.() -> Unit,
) = Rising(onClose, name, isHeld, isFull = short == null, follows = true, isUnkept = isUnkept) { _, closes ->
    val texts = LocalLook.current.texts
    val head = @Composable { Bar(title, null, closes.takeIf { close != null }, close ?: name, isOver = true, end) }
    val isLow = LocalSheetRoom.current.isLow
    val isListed = short == null && hasCome
    if (!isLow || !isListed) head()
    if (short != null) return@Rising Scrolls(rememberScrollState(), Modifier.fillMaxWidth().weight(1f, fill = false), content = short)
    if (!isLow || !isListed) above?.invoke()
    if (!hasCome) return@Rising Box(Modifier.weight(1f)) { ComesLate() }
    val list = state.list
    LazyColumn(
        Modifier.fillMaxWidth().weight(1f).tells(state).fades({ if (list.firstVisibleItemIndex > 0) Int.MAX_VALUE else list.firstVisibleItemScrollOffset }) { list.canScrollForward },
        list, PaddingValues(top = 6.dp, bottom = 12.dp),
    ) {
        if (isLow) item(HEAD_ITEM) {
            Column {
                head()
                above?.invoke()
            }
        }
        OnPage(this, texts).content()
    }
}

internal fun Modifier.tells(state: PageState) = pointerInput(state) {
    awaitEachGesture {
        awaitFirstDown(requireUnconsumed = false, PointerEventPass.Initial)
        state.isTouched = true
        try {
            // The last pass, so that the row below the finger has done its work before anything moves.
            do { val event = awaitPointerEvent(PointerEventPass.Final) } while (event.changes.any { it.pressed })
        } finally {
            state.isTouched = false
        }
    }
}

/** Which fields on a sheet hold words that nobody has kept. */
@Stable
internal class Unkept {
    val fields = mutableStateMapOf<Any, Boolean>()
    val isAny get() = fields.values.any { it }
}

internal val LocalUnkept = staticCompositionLocalOf<Unkept?> { null }

/** How much height the window leaves for a sheet: the keyboard of a phone on its side takes most of it. */
@Stable
internal class SheetRoom(high: () -> Int, least: () -> Int) {
    /** In pixels, without the page that is seen above the sheet. */
    val high by derivedStateOf(high)

    /** Buttons that stay in sight would leave nothing for the rest. So the title and the buttons are the first and the last of what scrolls. */
    val isLow by derivedStateOf { this.high < least() }
}

internal val LocalSheetRoom = staticCompositionLocalOf { SheetRoom({ Int.MAX_VALUE }, { 0 }) }

@Composable
private fun sheetRoom(isCentered: Boolean): SheetRoom {
    val window = LocalWindowInfo.current
    val density = LocalDensity.current
    val taken = WindowInsets.safeDrawing
    val above = LocalTakenAbove.current
    return remember(window, density, taken, above, isCentered) {
        val besides = with(density) { if (isCentered) (BESIDE_CENTERED * 2).roundToPx() else ABOVE_SHEET.roundToPx() }
        SheetRoom(
            {
                // What stands above all pages begins below the clock, and the sheet ends below it.
                val line = maxOf(0, above.height - taken.getTop(density))
                window.containerSize.height - line - besides - taken.getBottom(density) - if (isCentered) taken.getTop(density) else 0
            },
            { with(density) { LOW.roundToPx() } },
        )
    }
}

/** What is seen of the page above a sheet, with the clock. */
private val ABOVE_SHEET = 64.dp
private val BESIDE_CENTERED = 24.dp

/** A title, two buttons and one line to write in, with large enough places for a finger, need as much as this. */
private val LOW = 260.dp

@Composable
private fun Rising(
    onClose: () -> Unit, title: Words, isHeld: Boolean, isFull: Boolean = false, onBack: (() -> Unit)? = null, follows: Boolean = false, isUnkept: () -> Boolean = { false },
    content: @Composable ColumnScope.(over: Over, close: () -> Unit) -> Unit,
) {
    val unkept = remember { Unkept() }
    var asks by remember { mutableStateOf(false) }
    val closes = {
        if (!isHeld) {
            if (unkept.isAny || isUnkept()) asks = true else onClose()
        }
    }
    LeavesFieldBelow()
    SheetOver(closes) { over -> Risen(over, title, isHeld, isFull, closes, unkept, follows, content) }
    BackHandler(onBack = onBack ?: closes)
    if (asks) DiscardChanges({ asks = false }) {
        if (asks) {
            asks = false
            onClose()
        }
    }
}

/** The confirmation a form shares with sheets. Back or a tap outside keeps the form open. */
@Composable
fun DiscardChanges(keepsEditing: () -> Unit, discards: () -> Unit) {
    val title = say(R.string.discard_title)
    SheetOver(keepsEditing) { over ->
        Risen(over, title, isHeld = false, isFull = false, keepsEditing, remember { Unkept() }) { _, _ ->
            // The keyboard of the form below can still be open, and then a phone on its side has no room for both buttons.
            Scrolls(rememberScrollState(), Modifier.weight(1f, fill = false)) {
                Text(title, TextLook.sheetTitle, colors.ink, Modifier.padding(start = 22.dp, end = 22.dp, bottom = 16.dp).semantics { heading() })
                MainButton(say(R.string.makeup_keep_editing), keepsEditing)
                MainButton(say(R.string.makeup_discard_yes), discards, look = ButtonLook.DangerPlain)
            }
        }
    }
    BackHandler(onBack = keepsEditing)
}

@Composable
private fun SheetOver(onOutside: () -> Unit, content: @Composable (Over) -> Unit) {
    val isCentered = LocalWindowLayout.current is WindowLayout.Desk
    // Keep the same overlay while the window changes; the field inside can still be editing.
    LiesOver(Over.Kind.Sheet, onOutside, prepare = { it.isCentered = isCentered }, content = content)
}

@Composable
private fun Risen(
    over: Over, title: Words, isHeld: Boolean, isFull: Boolean, close: () -> Unit, unkept: Unkept, follows: Boolean = false,
    content: @Composable ColumnScope.(over: Over, close: () -> Unit) -> Unit,
) {
    val drag = remember { Drag(over) }
    drag.scope = rememberCoroutineScope()
    drag.close = rememberUpdatedState(close).value
    drag.isHeld = isHeld
    val paper = colors.paper
    val handle = colors.faint.copy(alpha = 0.6f)
    val isCentered = LocalWindowLayout.current is WindowLayout.Desk
    val safe = WindowInsets.safeDrawing.only(if (isCentered) WindowInsetsSides.Horizontal + WindowInsetsSides.Vertical else WindowInsetsSides.Horizontal)
    val room = sheetRoom(isCentered)
    val position = when {
        isCentered -> Modifier.padding(start = BESIDE_CENTERED, end = BESIDE_CENTERED, top = if (room.isLow) 0.dp else BESIDE_CENTERED, bottom = BESIDE_CENTERED).widthIn(max = 480.dp)
        room.isLow -> Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top)).widthIn(max = WIDEST)
        else -> Modifier.padding(top = ABOVE_SHEET).widthIn(max = WIDEST)
    }
    CompositionLocalProvider(LocalUnkept provides unkept, LocalSheetRoom provides room) {
        Box(Modifier.fillMaxSize().windowInsetsPadding(safe), if (isCentered) Alignment.Center else Alignment.BottomCenter) {
            Column(
                position.fillMaxWidth().then(if (isFull && !follows) Modifier.fillMaxHeight() else Modifier)
                    .onSizeChanged { over.height = it.height.toFloat() }
                    .graphicsLayer { translationY = drag.down.value }
                    .semantics {
                        isTraversalGroup = true
                        // TalkBack says it when the sheet opens, and goes there.
                        paneTitle = title.said
                        if (!isHeld) dismiss {
                            close()
                            true
                        }
                    }
                    // A tap on the sheet itself isn't one beside it.
                    .pointerInput(Unit) { detectTapGestures {} }
                    .drawBehind {
                        val corner = 28.dp.toPx()
                        // Goes on below the screen, so that a sheet that is pulled up a little shows no gap.
                        drawRoundRect(paper, Offset.Zero, Size(size.width, size.height + if (isCentered) 0f else corner), CornerRadius(corner))
                    }
                    .nestedScroll(drag)
                    .draggable(rememberDraggableState { drag.moves(it) }, Orientation.Vertical, onDragStopped = { drag.ends(it) })
                    // After the paper is drawn, so that the paper is as high as the sheet is at each moment while it shrinks.
                    .then(if (follows) Modifier.animateContentSize(tween(200)).then(if (isFull) Modifier.fillMaxHeight() else Modifier) else Modifier),
            ) {
                Box(Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 14.dp), Alignment.Center) {
                    Spacer(Modifier.size(36.dp, 4.dp).box(handle, 2.dp))
                }
                content(over, close)
                Spacer(Modifier.size(10.dp))
                if (!isCentered) Spacer(Modifier.windowInsetsBottomHeight(WindowInsets.navigationBars.union(WindowInsets.ime)))
            }
        }
    }
}

/** The finger that pulls a sheet down, by its upper edge or by its content when that is at its beginning. */
@Stable
private class Drag(private val over: Over) : NestedScrollConnection {
    val down = Animatable(0f)
    lateinit var scope: CoroutineScope
    var close: () -> Unit = {}
    var isHeld = false

    /** Where the finger has it. [down] follows a moment later, and a quick finger has gone further until then. Null without a finger. */
    private var to: Float? = null

    fun moves(by: Float) {
        if (isHeld) return
        val next = ((to ?: down.value) + by).coerceAtLeast(0f)
        to = next
        scope.launch { down.snapTo(next) }
    }

    fun ends(speed: Float) {
        val at = to ?: down.value
        to = null
        val isGone = at > over.height / 4 || speed > FAST && at > 0f
        if (isGone && !isHeld) close()
        // Also when it's closed: it may ask first, and then it has to be back in its place.
        scope.launch { down.animateTo(0f, tween(200)) }
    }

    override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
        val at = to ?: down.value
        if (at <= 0f || available.y >= 0f || source != NestedScrollSource.UserInput) return Offset.Zero
        val used = maxOf(available.y, -at)
        moves(used)
        return Offset(0f, used)
    }

    override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource): Offset {
        if (available.y <= 0f || source != NestedScrollSource.UserInput || isHeld) return Offset.Zero
        moves(available.y)
        return Offset(0f, available.y)
    }

    override suspend fun onPreFling(available: Velocity): Velocity {
        if ((to ?: down.value) <= 0f) return Velocity.Zero
        ends(available.y)
        return available
    }

    private companion object {
        /** Pixels in a second. */
        const val FAST = 1_500f
    }
}

/** Lower than on a page, because a sheet can be low itself. */
private val SHEET_FADE = 20.dp

/**
 * What is scrolled fades where it goes on. Nothing fades on what is lower than two of them: no line between them would be left to read, and on less than
 * one they would be drawn outside of it.
 */
@Composable
internal fun Modifier.fades(value: () -> Int, goesOn: () -> Boolean): Modifier {
    val paper = colors.paper
    return drawWithContent {
        drawContent()
        val height = SHEET_FADE.toPx()
        if (size.height < 2 * height) return@drawWithContent
        val none = paper.copy(alpha = 0f)
        val top = minOf(1f, value() / height)
        if (top > 0f) drawRect(Brush.verticalGradient(listOf(paper, none), 0f, height), size = Size(size.width, height), alpha = top)
        if (goesOn()) {
            val from = size.height - height
            drawRect(Brush.verticalGradient(listOf(none, paper), from, size.height), Offset(0f, from), Size(size.width, height))
        }
    }
}

/** Where a [Menu] opens. The [RoundButton] that opens it gets it as `at`. */
@Stable
class MenuPlace {
    internal var bounds by mutableStateOf(Rect.Zero)
    internal var lifted: Lifted? = null

    /** For something that isn't a button, such as a link among words: where it lies, in pixels from the corner of the window's content. */
    fun lies(bounds: Rect) {
        this.bounds = bounds
    }

    /** The menu stands at this, which is drawn in front of the page. Null when nothing comes to the front. */
    internal fun brings(lifted: Lifted?) {
        this.lifted = lifted
        lifted?.let { bounds = it.bounds }
    }
}

@Composable
fun rememberMenuPlace(): MenuPlace = remember { MenuPlace() }

/**
 * @param isApart a line stands above it.
 * @param dot behind the words, for something that is new there.
 * @param face before the words in the place of a sign, for a choice among the Fonsos.
 */
@Immutable
data class MenuItem(
    val words: Words, val sign: Sign? = null, val isOn: Boolean = false, val tone: Tone = Tone.Ink, val press: Press = Press.Yes, val isApart: Boolean = false,
    val dot: Dotted? = null, val face: FaceOf? = null, val onPress: () -> Unit,
)

/**
 * A menu that grows out of the button at [at]. It closes itself before it does what was chosen.
 *
 * @param about what the items are about, above them, when the thing itself doesn't say it: the whole address of a link.
 */
@Composable
fun Menu(items: List<MenuItem>, at: MenuPlace, onClose: () -> Unit, about: Words? = null) {
    BackHandler(onBack = onClose)
    LiesOver(Over.Kind.Menu, onClose, { it.brings = at.lifted }) { over -> Opened(items, at, over, onClose, about) }
}

@Composable
private fun Opened(items: List<MenuItem>, at: MenuPlace, over: Over, onClose: () -> Unit, about: Words?) {
    val look = colors
    Layout(
        {
            Column(
                Modifier.semantics { isTraversalGroup = true }.pointerInput(Unit) { detectTapGestures {} }
                    .cardBack(LocalLook.current, 20.dp, Shadow.Floating).verticalScroll(rememberScrollState()).padding(8.dp),
            ) {
                if (about != null) Text(about, TextLook.toolDetail, look.soft, Modifier.padding(horizontal = 12.dp, vertical = 8.dp))
                for (item in items) {
                    if (item.isApart) Spacer(Modifier.padding(horizontal = 12.dp, vertical = 6.dp).fillMaxWidth().size(0.75.dp).background(look.hairline))
                    Row(
                        Modifier.fillMaxWidth().then(if (item.dot == null) Modifier else Modifier.semantics { stateDescription = item.dot.means.said })
                            .then(if (item.isOn) Modifier.semantics { selected = true }.box(look.chosen, 13.dp) else Modifier)
                            .pressed(item.press, 13.dp) {
                                onClose()
                                item.onPress()
                            }.alpha(if (item.press.isPale) 0.45f else 1f).heightIn(min = 48.dp).padding(horizontal = 12.dp, vertical = 8.dp),
                        Arrangement.spacedBy(13.dp), Alignment.CenterVertically,
                    ) {
                        if (item.face != null) Face(item.face, FaceSize.Choice) else if (item.sign != null) Drawn(item.sign, 20.dp, item.tone.color(look))
                        Column {
                            Text(item.words, if (item.isOn) TextLook.cardTitle else TextLook.lineName, item.tone.color(look))
                            item.press.reason?.let { Text(it, TextLook.toolDetail, look.soft) }
                        }
                        if (item.dot != null) Dot(item.dot.stands)
                    }
                }
            }
        },
        Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing),
    ) { (menu), constraints ->
        // As wide as in the pictures, and with larger letters as wide as its longest word needs, as far as there's room.
        val width = menu.maxIntrinsicWidth(constraints.maxHeight).coerceAtMost(constraints.maxWidth - 24.dp.roundToPx()).coerceAtLeast(218.dp.roundToPx())
        val placed = menu.measure(constraints.copy(minWidth = width, maxWidth = width, minHeight = 0))
        layout(constraints.maxWidth, constraints.maxHeight) {
            val origin = coordinates?.localToRoot(Offset.Zero) ?: Offset.Zero
            val button = at.bounds.translate(-origin)
            val gap = 6.dp.roundToPx()
            val edge = 12.dp.roundToPx()
            val isAtRight = button.center.x > constraints.maxWidth / 2
            val x = (if (isAtRight) button.right.toInt() - placed.width else button.left.toInt()).coerceIn(edge, maxOf(edge, constraints.maxWidth - placed.width - edge))
            val isBelow = button.bottom + gap + placed.height <= constraints.maxHeight || button.top - gap - placed.height < 0
            val y = if (isBelow) minOf(button.bottom.toInt() + gap, maxOf(0, constraints.maxHeight - placed.height)) else button.top.toInt() - gap - placed.height
            over.fromX = ((if (isAtRight) x + placed.width else x) + origin.x) / (constraints.maxWidth + 2 * origin.x)
            over.fromY = ((if (isBelow) y else y + placed.height) + origin.y) / (constraints.maxHeight + 2 * origin.y)
            placed.place(x, y)
        }
    }
}

internal fun Modifier.isPlace(at: MenuPlace) = onGloballyPositioned { at.bounds = it.boundsInRoot() }

/** Says something for three seconds at the foot of the page: only what has no place on the page, such as "Copied". Nothing important, because it goes by itself. */
@Composable
fun Said(words: Words, onGone: () -> Unit) {
    val gone by rememberUpdatedState(onGone)
    LaunchedEffect(words) {
        delay(3_000)
        gone()
    }
    LiesOver(Over.Kind.Said, {}) {
        val look = colors
        val overlays = LocalOverlays.current
        Box(Modifier.fillMaxSize().offset { IntOffset(0, -overlays.foot) }.padding(bottom = 14.dp, start = 16.dp, end = 16.dp), Alignment.BottomCenter) {
            Box(Modifier.box(look.ink, 20.dp).semantics { liveRegion = LiveRegionMode.Polite }.padding(horizontal = 18.dp, vertical = 11.dp)) {
                Text(words, TextLook.halfButton, look.paper)
            }
        }
    }
}
