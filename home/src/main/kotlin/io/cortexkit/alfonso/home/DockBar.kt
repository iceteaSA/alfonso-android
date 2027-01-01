package io.cortexkit.alfonso.home

import android.animation.ValueAnimator
import android.content.res.Configuration.UI_MODE_NIGHT_MASK
import android.content.res.Configuration.UI_MODE_NIGHT_YES
import android.graphics.Bitmap
import android.view.ViewConfiguration
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.MotionDurationScale
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.PointerEvent
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerId
import androidx.compose.ui.input.pointer.changedToDown
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.node.DrawModifierNode
import androidx.compose.ui.node.LayoutAwareModifierNode
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.node.PointerInputModifierNode
import androidx.compose.ui.node.invalidateDraw
import androidx.compose.ui.platform.InspectorInfo
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.runtime.withFrameNanos
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Unsent
import io.cortexkit.alfonso.design.Face
import io.cortexkit.alfonso.ui.Typefaces
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.faces
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.then
import kotlin.coroutines.CoroutineContext
import kotlin.math.roundToInt
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

/**
 * The dock as the home page knows it: who is in the middle, and whether it stands. It stays the same one when the look of the app changes, and
 * only what it draws with is new then.
 */
@Stable
internal class DockState(
    /** What the dock turns into when it's pulled up. */
    val list: FonsoList = FonsoList(),
) : DockHears {
    /** Whose page has to stand above the dock. Whoever reads it is told only when it's somebody else. */
    var middle by mutableStateOf<FonsoId?>(null)
        private set

    /** Neither a finger nor a throw moves it. */
    var isResting by mutableStateOf(true)
        private set

    /** What has to happen when one passes, set anew with each composition. */
    var onPass: (FonsoId) -> Unit = {}
    var onChoose: (FonsoId) -> Unit = {}
    var onRest: (FonsoId) -> Unit = {}
    var onTouch: (Boolean) -> Unit = {}
    var tick: () -> Unit = {}

    /** The person means another Fonso from outside of this page, for example with an alert. */
    var onLed: () -> Unit = {}

    lateinit var dock: Dock
        private set
    private var look: DockLook? = null

    /** Who was in the middle and what the core hasn't confirmed yet. Its next word about them is an answer and no wish of its own. */
    private val told = ArrayDeque<FonsoId>()
    private var chosen: FonsoId? = null

    /** The node that draws it, while there is one. */
    var draws: DockNode? = null

    fun takes(look: DockLook) {
        if (this.look == look) return
        this.look = look
        dock = Dock(look, this)
        dock.resize(width)
    }

    private var width = 0

    fun resize(width: Int) {
        this.width = width
        dock.resize(width)
    }

    /** @param chosen who is chosen, by the core. It counts when it's news: a tapped alert leads to somebody else. */
    fun shows(ids: List<FonsoId>, all: Array<DockCreature>, chosen: FonsoId?) {
        // The home page was away with its list open, and meanwhile the person has gone to somebody else.
        if (middle == null && chosen != null && list.isOpen && list.over != chosen.text) list.isGone()
        dock.show(all, first = middle ?: chosen)
        if (chosen != null && chosen != this.chosen) {
            this.chosen = chosen
            val answer = told.indexOf(chosen)
            if (answer >= 0) repeat(answer + 1) { told.removeFirst() }
            else if (chosen != middle && middle != null && isResting) ids.indexOf(chosen).let {
                if (it < 0) return@let
                onLed()
                dock.goTo(it)
            }
        }
        stands()
    }

    /**
     * This one was chosen in the list, and stands in the middle when the list has gone.
     *
     * @return false when it isn't there any more.
     */
    fun chooses(fonso: FonsoId): Boolean {
        val at = dock.placeOf(fonso)
        if (at < 0) return false
        // Of somebody else the dock itself says that it's chosen.
        if (fonso == middle) onChoose(fonso) else dock.standsAt(at)
        return true
    }

    /** Somebody else can be in the middle without a move, when the one who was there is gone. */
    private fun stands() {
        val now = dock.idAt(dock.middle) as FonsoId?
        if (now != middle) isInMiddle(now)
    }

    private fun isInMiddle(now: FonsoId?) {
        middle = now ?: return
        told.addLast(now)
        if (told.size > 200) told.removeFirst()
        onPass(now)
    }

    override fun inMiddle(at: Int, isByHand: Boolean) {
        val now = dock.idAt(at) as FonsoId? ?: return
        isInMiddle(now)
        if (isByHand) tick() else onChoose(now)
    }

    override fun rests(at: Int) {
        isResting = true
        stands()
        middle?.let(onRest)
    }

    override fun touched(isOn: Boolean) {
        if (isOn) isResting = false
        onTouch(isOn)
    }

    override fun looksDifferent() {
        draws?.invalidateDraw()
    }

    override fun moves() {
        isResting = false
        draws?.runs()
    }

    override fun opens() {
        tick()
        opensList()
    }

    fun opensList() = list.opens(middle)
}

/** The dock at its place. Without rows it's the empty shape, as in the first frame of the app. While the list is open nobody can touch it. */
@Composable
internal fun DockBar(state: DockState, rows: List<HomeRow>, chosen: FonsoId?) {
    val context = LocalContext.current
    val density = LocalDensity.current
    val colors = colors
    val isDark = LocalConfiguration.current.uiMode and UI_MODE_NIGHT_MASK == UI_MODE_NIGHT_YES
    val letters = remember(context) { Typefaces.of(context.applicationContext, Face.LABEL, 700) }
    val look = remember(density, colors, isDark) {
        DockLook(
            density.density, colors.dock.toArgb(), colors.amber.toArgb(), colors.brick.toArgb(), colors.onBadge.toArgb(), hasShadow = !isDark, letters,
            letterSize = 10 * density.density * minOf(density.fontScale, 1.3f),
        )
    }
    state.takes(look)
    val source = faces
    val seen = remember(source) { HashMap<FonsoId, Bitmap>() }
    val pictures = remember(source, rows) { rows.map { row -> row.face.file?.let(source::picture) } }
    val creatures = Array(rows.size) { at ->
        val row = rows[at]
        // While a new mood is read, the creature keeps its old one.
        val picture = pictures[at]?.value?.asAndroidBitmap()?.also { seen[row.fonso] = it } ?: seen[row.fonso].takeIf { row.face.file != null }
        val color = row.face.color
        val circle = if (color != null) color.number or (0x40 shl 24) else colors.chosen.toArgb()
        val number = row.badge.waiting.let { if (it == 0L) null else if (it > 99) "99+" else it.toString() }
        val dot = if (row.standing is Standing.Failed) DockDot.Failed else if (row.unsent == Unsent.Stopped) DockDot.Decide else null
        DockCreature(row.fonso, picture, circle, number, row.badge.stopping > 0, dot, row.quiet == Quiet.Asleep || row.quiet == Quiet.AsleepForRestart)
    }
    val leastThrow = remember(context) { ViewConfiguration.get(context).scaledMinimumFlingVelocity / 1_000f }
    SideEffect {
        state.shows(rows.map { it.fonso }, creatures, chosen)
        state.dock.canOpen = rows.isNotEmpty()
        state.dock.leastThrow = leastThrow
    }
    val list = state.list
    // Android's way back begins at the edges, and there the dock's band ends. Whoever turns it must not leave the app by that.
    val hand = if (list.isOpen) Modifier else Modifier.systemGestureExclusion().then(if (rows.isEmpty()) Modifier else Modifier.spoken(state, rows)).then(DockHandElement(state))
    Spacer(
        Modifier.widthIn(max = Dock.WIDEST.dp).fillMaxWidth().height(Dock.HEIGHT.dp)
            .then(hand)
            // A layer of its own, so that a frame of the dock draws nothing of the page anew. Its shadow lies beyond its edges, so nothing may be
            // cut off there while it fades.
            .graphicsLayer {
                alpha = list.dockStrength
                compositingStrategy = CompositingStrategy.ModulateAlpha
            }.then(DockElement(state)),
    )
}

/**
 * For TalkBack the dock is one thing with a value: up and down go to the next one, and it says who that is and how they stand. Nobody can pull it up
 * with TalkBack, so there's an action for that.
 */
@Composable
private fun Modifier.spoken(state: DockState, rows: List<HomeRow>): Modifier {
    val at = rows.indexOfFirst { it.fonso == state.middle }.coerceAtLeast(0)
    val row = rows[at]
    val stands = timed { now -> HomeWords.standing(row, now).let { said -> said.copy(words = said.words.then(HomeWords.badge(row.badge))) } }
    val showsAll = text(say(R.string.fonso_list_show))
    return saidAs(say(row.named().name), stands).semantics {
        customActions = listOf(
            CustomAccessibilityAction(showsAll) {
                state.opensList()
                true
            },
        )
        progressBarRangeInfo = ProgressBarRangeInfo(at.toFloat(), 0f..maxOf(1, rows.lastIndex).toFloat(), maxOf(0, rows.size - 2))
        setProgress {
            state.dock.goTo(it.roundToInt())
            true
        }
    }
}

private data class DockElement(private val state: DockState) : ModifierNodeElement<DockNode>() {
    override fun create() = DockNode(state)
    override fun update(node: DockNode) = node.takes(state)
    override fun InspectorInfo.inspectableProperties() {
        name = "dock"
    }
}

/** Gives the dock its frames and its canvas. It's a node and not `drawBehind`, because its frames keep no objects. */
internal class DockNode(private var state: DockState) : Modifier.Node(), DrawModifierNode, LayoutAwareModifierNode {
    private val dock get() = state.dock
    private var frames: Job? = null

    /** One function for all frames. */
    private val next: (Long) -> Boolean = { dock.frame(it) }

    /** With "Remove animations" the person wants to see no way, only where it leads. */
    fun asksForAnimations() {
        dock.isStill = coroutineScope.coroutineContext.scaleOfMotion() == 0f
    }

    override fun onAttach() {
        state.draws = this
        asksForAnimations()
    }

    override fun onDetach() {
        if (state.draws === this) state.draws = null
        state.list.dockAt = null
        dock.stops()
    }

    fun takes(state: DockState) {
        this.state = state
        state.draws = this
        asksForAnimations()
        invalidateDraw()
    }

    fun runs() {
        if (frames?.isActive == true) return
        frames = coroutineScope.launch {
            var goesOn = true
            while (goesOn) goesOn = withFrameNanos(next)
        }
    }

    /** Before the first drawing, because a finger can be there earlier than that. */
    override fun onRemeasured(size: IntSize) = state.resize(size.width)

    override fun onPlaced(coordinates: LayoutCoordinates) {
        state.list.dockAt = coordinates
    }

    override fun ContentDrawScope.draw() {
        val list = state.list
        // The rows have the creatures then.
        if (list.isWhole) return
        dock.draw(drawContext.canvas.nativeCanvas, list.takeIf { it.flies })
    }
}

private data class DockHandElement(private val state: DockState) : ModifierNodeElement<DockHand>() {
    override fun create() = DockHand(state)
    override fun update(node: DockHand) = node.takes(state)
    override fun InspectorInfo.inspectableProperties() {
        name = "dock's hand"
    }
}

/**
 * Gives the dock its fingers. It's a node and not `pointerInput`, because that starts a coroutine for each gesture and keeps objects for each event.
 * It's another one than [DockNode], because the creatures still fly when the list below them has the fingers already.
 */
private class DockHand(private var state: DockState) : Modifier.Node(), PointerInputModifierNode {
    private val dock get() = state.dock
    private var finger = NONE

    fun takes(state: DockState) {
        this.state = state
    }

    override fun onDetach() {
        // A finger that has opened the list was let go by the dock already, so then nothing happens here.
        if (finger != NONE) dock.cancel()
        finger = NONE
    }

    override fun onPointerEvent(pointerEvent: PointerEvent, pass: PointerEventPass, bounds: IntSize) {
        if (pass != PointerEventPass.Main) return
        val changes = pointerEvent.changes
        for (at in changes.indices) {
            val change = changes[at]
            if (finger == NONE && change.changedToDown()) {
                finger = change.id.value
                state.draws?.asksForAnimations()
                dock.down(change.position.x, change.uptimeMillis, change.position.y)
            } else if (change.id == PointerId(finger)) {
                if (change.pressed) dock.move(change.position.x, change.uptimeMillis, change.position.y)
                else {
                    finger = NONE
                    dock.up(change.position.x, change.uptimeMillis, change.position.y)
                }
            }
            // Also before it's a drag: otherwise the pages beside this one would begin to move with the finger.
            change.consume()
        }
    }

    override fun onCancelPointerInput() {
        finger = NONE
        dock.cancel()
    }

    private companion object {
        const val NONE = Long.MIN_VALUE
    }
}

/** How much longer than usual everything takes that moves, by the phone's settings. 0 with "Remove animations". */
internal fun CoroutineContext.scaleOfMotion(): Float = if (ValueAnimator.areAnimatorsEnabled()) this[MotionDurationScale]?.scaleFactor ?: 1f else 0f
