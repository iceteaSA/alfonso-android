package io.cortexkit.alfonso.ui

import android.view.View
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalContext
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.currentCompositionLocalContext
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.GraphicsLayerScope
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.layer.drawLayer
import androidx.compose.ui.graphics.rememberGraphicsLayer
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.SubcomposeLayout
import androidx.compose.ui.node.RootForTest
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.getOrNull

/**
 * What lies over the page: sheets, menus, and the few words that go by themselves. They are drawn in the same window as the page, because
 * a window of their own takes a cheap phone some frames to open. So this is where the page gets out of reach for fingers, for TalkBack and for the
 * keys of a keyboard as long as something lies over it.
 */
@Stable
internal class Overlays {
    val open = mutableStateListOf<Over>()

    /** How much of the lower edge the page's own buttons and Android's bar take, in pixels. What is only said stands above it. */
    var foot by mutableIntStateOf(0)

    /** The page can't be seen as a whole, so nobody can have read its end. */
    val isCovered get() = open.any { it.kind != Over.Kind.Said }

    val hasDismissibleSurface get() = when (open.lastOrNull { !it.isLeaving && it.kind != Over.Kind.Said }?.kind) {
        Over.Kind.Sheet, Over.Kind.Side, Over.Kind.Menu, Over.Kind.Card -> true
        else -> false
    }

    /** Whether this one can be seen as a whole: it stands, and nothing lies over it. */
    fun isSeen(one: Over) = one.isUp && open.lastOrNull { it.kind != Over.Kind.Said } === one

    /** What hides the page and everything else below it. Null while nothing does. */
    private val uppermost get() = open.lastOrNull { it.kind != Over.Kind.Said && !it.isLeaving }

    private val page = FocusRequester()

    /** Where the focus of a keyboard is: on the [page], or in the [Over.keys] of what lies over it. */
    private var focused: FocusRequester? = null
    private var isClearing = false

    @Composable
    fun Page(content: @Composable () -> Unit) {
        val top = uppermost
        val focus = LocalFocusManager.current
        // After a finger the cursor stays in its field, because the keyboard on the screen would go with it.
        if (top != null && LocalInputModeManager.current.inputMode == InputMode.Keyboard) LaunchedEffect(top) {
            if (focused == null || focused === top.keys) return@LaunchedEffect
            isClearing = true
            focus.clearFocus()
            isClearing = false
        }
        val behind = if (top != null) Modifier.clearAndSetSemantics {} else Modifier
        Box(Modifier.fillMaxSize().then(behind).keysOnlyOnTop(page)) { content() }
    }

    /**
     * The focus gets into the page, or into what lies over it, only while nothing lies over that. `canFocus` wouldn't do: it ends at the next list.
     *
     * @param its the [page], or the [Over.keys] of what lies over it.
     */
    private fun Modifier.keysOnlyOnTop(its: FocusRequester) = onFocusChanged {
        if (it.hasFocus) focused = its else if (focused === its) focused = null
    }.focusRequester(its).focusProperties {
        onEnter = {
            val top = uppermost?.keys
            val to = requestedFocusDirection
            if (top != null && top !== its) {
                // Tab goes on until something takes the focus, but an arrow only tries what is nearest, and that can be covered.
                val isArrow = to != FocusDirection.Next && to != FocusDirection.Previous && to != FocusDirection.Enter
                if (isClearing || !isArrow || focused === top || !top.requestFocus(to)) cancelFocusChange()
            } else if (isClearing || to != FocusDirection.Enter && open.any { it.isLeaving && it.openedFrom != null }) {
                // With keys, Android gives the focus to the first thing it finds as soon as nothing has it.
                cancelFocusChange()
            }
        }
    }.focusGroup()

    /** What has the focus of the keyboard while something opens. A menu that opens a sheet goes itself, so then it's what has opened the menu. */
    fun opener(view: View): Int? {
        val leaving = open.lastOrNull { it.isLeaving }
        val its = if (focused == null || focused === leaving?.keys) null else node(view) { it.config.getOrNull(SemanticsProperties.Focused) == true }
        return its?.id ?: leaving?.openedFrom
    }

    /** Not if the focus has gone somewhere else already, such as into the field that a menu was about. */
    private fun givesBack(one: Over, view: View, hasKeys: Boolean) {
        val from = one.openedFrom ?: return
        one.openedFrom = null
        if (hasKeys && (focused == null || focused === one.keys)) {
            node(view) { it.id == from }?.config?.getOrNull(SemanticsActions.RequestFocus)?.action?.invoke()
        }
    }

    @Composable
    fun Over() {
        val top = uppermost
        for (one in open) key(one) {
            val isBelow = top != null && one !== top && one.kind != Over.Kind.Said
            AfterThePage(Modifier.fillMaxSize().then(if (isBelow) Modifier.clearAndSetSemantics {} else Modifier).keysOnlyOnTop(one.keys)) { Shown(one) }
        }
    }

    @Composable
    private fun Shown(one: Over) {
        val picture = rememberGraphicsLayer()
        val shown = remember { Animatable(0f) }
        val view = LocalView.current
        val input = LocalInputModeManager.current
        LaunchedEffect(one.isLeaving) {
            if (one.isLeaving) givesBack(one, view, input.inputMode == InputMode.Keyboard)
            shown.animateTo(if (one.isLeaving) 0f else 1f, tween(one.kind.time))
            if (one.isLeaving) open -= one else one.isUp = true
        }
        // The page that has opened it may be gone, and with it everything that its content reads. So while it leaves, only its last picture moves.
        if (one.isLeaving) {
            Box(
                Modifier.fillMaxSize().drawBehind { drawBelow(one, shown.value) }
                    .graphicsLayer { one.kind.moves(this, shown.value, one) }.drawBehind { drawLayer(picture) },
            )
            return
        }
        val touch = if (one.kind == Over.Kind.Said) Modifier else Modifier.pointerInput(one) { detectTapGestures { one.onOutside() } }
        Box(Modifier.fillMaxSize().then(touch).drawBehind { drawBelow(one, shown.value) }) {
            Box(
                Modifier.fillMaxSize().graphicsLayer { one.kind.moves(this, shown.value, one) }.drawWithContent {
                    picture.record { this@drawWithContent.drawContent() }
                    drawLayer(picture)
                },
            ) { one.locals?.let { CompositionLocalProvider(it) { one.content() } } }
        }
    }
}

/**
 * Composes [content] for the first time only when the page below it has been composed and measured.
 *
 * A page in a pager or a list is a composition of its own, and it makes the content of what lies over it. If that content changed in the frame in
 * which it's composed here for the first time, Compose would look for its reader, not find it yet, and never tell it of any later change either.
 */
@Composable
private fun AfterThePage(modifier: Modifier, content: @Composable () -> Unit) = SubcomposeLayout(modifier) { room ->
    val all = subcompose(Unit, content).map { it.measure(room) }
    layout(room.maxWidth, room.maxHeight) { all.forEach { it.place(0, 0) } }
}

/**
 * What has just been over the page is gone at once and isn't seen moving away. For the moment in which somebody else may look at the screen, because
 * the phone is locked.
 */
@Composable
fun NothingLeaves() {
    val overlays = LocalOverlays.current
    // It runs when everything that is taken away in the same moment has said that it leaves.
    DisposableEffect(overlays) {
        overlays.open.removeAll { it.isLeaving }
        onDispose {}
    }
}

/** Whether something lies over the page, such as a sheet or a menu. To be asked in an effect, and not while the page is composed. */
@Composable
fun rememberIsCovered(): () -> Boolean {
    val overlays = LocalOverlays.current
    return remember(overlays) { { overlays.isCovered } }
}

internal val LocalOverlays = staticCompositionLocalOf<Overlays> { error("A part stands outside of AlfonsoLook") }

/** Escape uses the active surface's Back handler, including a form's discard confirmation. */
@Composable
fun rememberHasDismissibleSurface(): () -> Boolean {
    val overlays = LocalOverlays.current
    return remember(overlays) { { overlays.hasDismissibleSurface } }
}

/** One thing over the page. */
@Stable
internal class Over(val kind: Kind) {
    enum class Kind(val dims: Float, val time: Int) {
        Sheet(0.47f, 250), Side(0.32f, 200), Menu(0.12f, 200),

        /** Says something about a part of the page, which stays as bright as it was. */
        Card(0f, 200), Said(0f, 150), Full(0f, 200)
    }

    var content: @Composable () -> Unit by mutableStateOf({})
    var locals: CompositionLocalContext? by mutableStateOf(null)
    var onOutside: () -> Unit by mutableStateOf({})
    var isLeaving by mutableStateOf(false)

    /** It has come up and stands. */
    var isUp by mutableStateOf(false)
    var isCentered by mutableStateOf(false)

    /** What stands in front of the page beside it: the message that a menu is about. */
    var brings by mutableStateOf<Lifted?>(null)

    /** How high a sheet is, in pixels, and so how far it has to go. Until it's measured, further than any screen is high. */
    var height by mutableFloatStateOf(10_000f)

    /** Its place for the focus of a keyboard. */
    val keys = FocusRequester()

    /** The number of what had the focus of a keyboard when it opened. */
    var openedFrom: Int? = null

    /** Where it grows from, as a part of the screen's width and height. */
    var fromX = 0f
    var fromY = 0f
}

private fun DrawScope.drawBelow(one: Over, shown: Float) {
    drawRect(Color.Black, alpha = one.kind.dims * shown)
    one.brings?.pieces?.forEach { it.draw(this) }
}

private fun Over.Kind.moves(scope: GraphicsLayerScope, shown: Float, one: Over) = with(scope) {
    when (this@moves) {
        // The sheet lies at the lower edge, so the whole screen can move with it. It has its own height, which is what it has to travel.
        Over.Kind.Sheet -> if (one.isCentered) alpha = shown else translationY = (1 - shown) * one.height
        Over.Kind.Menu, Over.Kind.Card -> {
            alpha = shown
            scaleX = 0.85f + 0.15f * shown
            scaleY = 0.85f + 0.15f * shown
            transformOrigin = TransformOrigin(one.fromX, one.fromY)
        }
        Over.Kind.Said, Over.Kind.Full, Over.Kind.Side -> alpha = shown
    }
}

/** Puts [content] over the page for as long as the caller is there. */
@Composable
internal fun LiesOver(kind: Over.Kind, onOutside: () -> Unit, prepare: (Over) -> Unit = {}, content: @Composable (Over) -> Unit) {
    val overlays = LocalOverlays.current
    val view = LocalView.current
    val one = remember { Over(kind) }
    val locals = currentCompositionLocalContext
    SideEffect {
        one.locals = locals
        one.onOutside = onOutside
        one.content = { content(one) }
        prepare(one)
    }
    DisposableEffect(one) {
        // Whoever can't see comes back to the button that has opened it, and not to the top of the page.
        val reader = view.context.getSystemService(AccessibilityManager::class.java)
        val from = if (kind != Over.Kind.Said && reader.isTouchExplorationEnabled) focusOfReader(view) else null
        if (kind != Over.Kind.Said) one.openedFrom = overlays.opener(view)
        overlays.open += one
        onDispose {
            if (one in overlays.open) one.isLeaving = true
            if (from != null) {
                view.postDelayed({ view.accessibilityNodeProvider?.performAction(from, AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS, null) }, kind.time + 100L)
            }
        }
    }
}

/**
 * A whole page over the one that has opened it, such as a [BlackPage]. The page below stays as it is, with its place in the list and its words,
 * and nobody reaches it meanwhile. The button "back" belongs to [content].
 */
@Composable
fun WholePageOver(content: @Composable () -> Unit) {
    val focus = LocalFocusManager.current
    // Otherwise the keyboard of the page below would stand over it.
    LaunchedEffect(Unit) { focus.clearFocus() }
    // Most pages draw no background of their own, so the page below would show through.
    LiesOver(Over.Kind.Full, {}) { Box(Modifier.fillMaxSize().background(colors.paper)) { content() } }
}

/** Android tells only for each single element whether TalkBack is at it. */
private fun focusOfReader(view: View): Int? {
    val provider = view.accessibilityNodeProvider ?: return null
    return node(view) { provider.createAccessibilityNodeInfo(it.id)?.isAccessibilityFocused == true }?.id
}

private fun node(view: View, isIt: (SemanticsNode) -> Boolean): SemanticsNode? {
    fun look(node: SemanticsNode): SemanticsNode? = if (isIt(node)) node else node.children.firstNotNullOfOrNull(::look)
    return (view as? RootForTest)?.semanticsOwner?.unmergedRootSemanticsNode?.let(::look)
}
