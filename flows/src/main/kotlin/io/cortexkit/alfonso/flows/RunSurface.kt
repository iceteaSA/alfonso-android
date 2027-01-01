package io.cortexkit.alfonso.flows

import android.view.accessibility.AccessibilityManager
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationState
import androidx.compose.animation.core.AnimationVector2D
import androidx.compose.animation.core.VectorConverter
import androidx.compose.animation.core.animateDecay
import androidx.compose.animation.core.tween
import androidx.compose.animation.splineBasedDecay
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculateCentroid
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.referentialEqualityPolicy
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.input.pointer.util.addPointerInputChange
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.ScrollAxisRange
import androidx.compose.ui.semantics.horizontalScrollAxisRange
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.scrollBy
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.verticalScrollAxisRange
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.run.Card
import io.cortexkit.alfonso.bridge.run.Picture
import io.cortexkit.alfonso.ui.Found
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberCardBack
import io.cortexkit.alfonso.ui.rememberNow
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.stop
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.timedAll
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.RunWords
import kotlin.coroutines.CoroutineContext
import kotlin.math.abs
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Where a run is measured. A test puts its own thread here, so that it needn't wait. */
internal val LocalMeasuring = staticCompositionLocalOf<CoroutineContext> { Dispatchers.Default }

/**
 * The part of the picture that is drawn: what is seen and as much again around it. As long as a finger moves the picture within it, nothing is
 * drawn anew, and Android only moves what it has. So a run of sixty steps moves as easily as an empty one.
 */
private data class Part(val area: Rect, val isFar: Boolean) {
    fun holds(seen: Rect, scale: Float) = isFar != hasWords(scale) && seen.left >= area.left && seen.right <= area.right && seen.top >= area.top && seen.bottom <= area.bottom &&
        // After an enlargement most of it would lie outside of the screen.
        area.width <= 6 * seen.width

    companion object {
        fun around(seen: Rect, scale: Float) = Part(Rect(seen.left - seen.width / 2, seen.top - seen.height / 2, seen.right + seen.width / 2, seen.bottom + seen.height / 2), !hasWords(scale))
    }
}

/**
 * What a finger does to the picture of a run, and where it stands.
 *
 * @param start where it was when the page was left. Null for one that hasn't been seen yet: it opens where something runs.
 */
@Stable
internal class RunHand(start: Camera? = null) {
    var camera by mutableStateOf(start)
        private set
    private var part by mutableStateOf<Part?>(null)
    var run by mutableStateOf<LaidRun?>(null, referentialEqualityPolicy())
        private set
    var room: Room? = null
        private set
    private var size = Size.Zero
    private var lower = 0f
    lateinit var scope: CoroutineScope
    private var moving: Job? = null

    /** How far each step is still away from its place, and how much of that is left: 1 at the beginning. */
    private var aside: Map<Int, Offset> = emptyMap()
    private val left = Animatable(0f)
    var pressed by mutableStateOf<String?>(null)

    val offersWhatsRunning by derivedStateOf {
        val camera = camera
        val seen = camera?.let { room?.seen(it) }
        seen != null && run?.picture?.offersWhatsRunning(seen, camera.scale) == true
    }

    /** Whether the steps are so large that a finger finds one of them. */
    val canPress by derivedStateOf { camera?.let { canPress(it.scale) } == true }
    private fun canPress(scale: Float) = room?.canPress(scale, run?.picture?.cards?.firstOrNull()?.place?.height ?: 0f) == true

    fun hasRoom(size: Size, lower: Float) {
        this.size = size
        this.lower = lower
        measures()
    }

    private fun measures() {
        val picture = run?.picture ?: return
        if (size.isEmpty()) return
        val room = Room(size, lower, Size(picture.width, picture.height))
        this.room = room
        puts(camera?.let { room.held(it, it) } ?: room.opens(picture))
    }

    private fun puts(new: Camera) {
        camera = new
        val seen = room?.seen(new) ?: return
        if (part?.holds(seen, new.scale) != true) part = Part.around(seen, new.scale)
    }

    /** A new answer: the step nearest to the middle stays where it is, and the others move around it. */
    suspend fun shows(new: LaidRun) {
        val before = run
        val camera = camera
        if (before?.picture === new.picture || before == null || camera == null) {
            run = new
            if (before == null || camera == null) measures()
            return
        }
        val moved = new.picture.movedSince(before.picture, camera.middle)
        val now = new.picture.cards.withIndex().associate { it.value.id to it.index }
        aside = before.picture.cards.mapNotNull { card ->
            val at = now[card.id] ?: return@mapNotNull null
            val place = new.picture.cards[at].place
            val away = Offset(card.place.left + moved.x - place.left, card.place.top + moved.y - place.top)
            if (abs(away.x) < 0.5f && abs(away.y) < 0.5f) null else at to away
        }.toMap()
        left.snapTo(if (aside.isEmpty()) 0f else 1f)
        run = new
        room = Room(size, lower, Size(new.picture.width, new.picture.height))
        puts(camera.copy(middle = camera.middle + moved))
        left.animateTo(0f, tween(MOVES))
    }

    // What the finger does

    fun stops() {
        moving?.cancel()
    }

    fun pinches(by: Float, around: Offset, moved: Offset) {
        val room = room ?: return
        puts(room.pinched(camera ?: return, by, around, moved))
    }

    /** It goes on for a while in the direction of the finger. */
    fun flies(speed: Offset, density: Density) {
        if (speed.getDistance() < SLOW) return
        moves {
            var before = Offset.Zero
            AnimationState(Offset.VectorConverter, Offset.Zero, speed.run { AnimationVector2D(x, y) }).animateDecay(splineBasedDecay(density)) {
                val at = camera
                pinches(1f, Offset.Zero, value - before)
                before = value
                if (camera == at && value != Offset.Zero) cancelAnimation()
            }
        }
    }

    fun turns(at: Offset) = room?.let { room -> camera?.let { goes(room.turned(it, at)) } }
    fun goesToRunning() = room?.let { room -> run?.let { goes(room.opens(it.picture)) } }

    /** To one step, at the size at which it's read. */
    fun goesTo(card: Card) = room?.let { goes(it.held(Camera(Offset(card.place.left + card.place.width / 2, card.place.top + card.place.height / 2), 1f))) }

    /** For somebody who doesn't see the page and scrolls it by TalkBack. */
    fun scrolls(by: Offset): Boolean {
        val before = camera ?: return false
        pinches(1f, Offset.Zero, -by)
        return camera != before
    }

    private fun goes(to: Camera) {
        val from = camera ?: return
        moves {
            Animatable(0f).animateTo(1f, tween(MOVES)) {
                // The scale changes by the same part in each moment, so that it looks even.
                val scale = from.scale * Math.pow((to.scale / from.scale).toDouble(), value.toDouble()).toFloat()
                val part = if (abs(to.scale - from.scale) < 0.001f) value else (1 / scale - 1 / from.scale) / (1 / to.scale - 1 / from.scale)
                puts(Camera(from.middle + (to.middle - from.middle) * part, scale))
            }
            puts(to)
        }
    }

    private fun moves(how: suspend () -> Unit) {
        stops()
        moving = scope.launch { how() }
    }

    // What is drawn

    /** The step below this point of the room, where it's drawn at this moment. */
    fun at(point: Offset): Int? {
        val there = room?.inPicture(point, camera ?: return null) ?: return null
        val cards = run?.picture?.cards ?: return null
        val rest = left.value
        return cards.indices.reversed().firstOrNull { at ->
            val here = there - offsetOf(at, rest)
            cards[at].place.run { here.x in left..left + width && here.y in top..top + height }
        }
    }

    private fun offsetOf(at: Int, rest: Float) = aside[at]?.times(rest) ?: Offset.Zero

    /** Where the pressed step is drawn at this moment. */
    fun pressedPlace(): Rect? {
        val id = pressed ?: return null
        val cards = run?.picture?.cards ?: return null
        val at = cards.indexOfFirst { it.id == id }
        val place = cards.getOrNull(at)?.place ?: return null
        return Rect(Offset(place.left, place.top) + offsetOf(at, left.value), Size(place.width, place.height))
    }

    fun draw(canvas: android.graphics.Canvas, ink: RunInk) {
        val run = run ?: return
        val part = part ?: return
        val rest = left.value
        ink.draw(canvas, run, part.area, part.isFar, { at -> offsetOf(at, rest) }, isMoving = rest > 0f && aside.isNotEmpty())
    }

    companion object {
        private const val MOVES = 200

        /** Dp in a second. */
        private const val SLOW = 40f

        val Saver = listSaver<RunHand, Float>(
            { hand -> hand.camera?.let { listOf(it.middle.x, it.middle.y, it.scale) }.orEmpty() },
            { if (it.size == 3) RunHand(Camera(Offset(it[0], it[1]), it[2])) else RunHand() },
        )
    }
}

/**
 * The picture of a run, on one surface that draws all of it: no view for each step, and no work while a finger moves it.
 *
 * @param tint the Fonso's color.
 * @param onFinger whether a finger is on the picture. A new one waits for as long.
 * @param opens the chat of this step.
 */
@Composable
internal fun RunSurface(picture: Picture, hand: RunHand, tint: Int?, lower: Float, onFinger: (Boolean) -> Unit, opens: (Card) -> Unit) {
    val context = LocalContext.current
    val density = LocalDensity.current
    val fontScale = density.fontScale
    val letters = remember(context, fontScale, density.density) { RunLetters(context) }
    val measuring = LocalMeasuring.current
    val look = colors
    val back = rememberCardBack(RunInk.CORNER.dp)
    val ink = remember(look, tint, back) { RunInk(look, tint?.let { Color(it) }, back, density.density) }
    hand.scope = rememberCoroutineScope()
    val now = rememberNow()
    LaunchedEffect(picture, letters) {
        val before = hand.run
        val at = now()
        hand.shows(withContext(measuring) { LaidRun.of(picture, letters, before, at) })
    }
    // Only the few steps whose time goes on are measured here, and only when it's another one.
    val run = hand.run
    val times = timedAll { now -> run?.moving.orEmpty().map { RunWords.status(run!!.cards[it].card, now) } }
    LaunchedEffect(run, times) { if (run != null && times.size == run.moving.size) hand.shows(run.at(times)) }

    val finger by rememberUpdatedState(onFinger)
    val leads by rememberUpdatedState(opens)
    val touch = Modifier.pointerInput(hand) {
        fun Offset.inDp() = this / density.density
        // Chosen at the press: a tap is only said when the time for a second one is over, and until then the cards can have moved on.
        var tap: Pair<Card, Boolean>? = null
        detectTapGestures(
            onDoubleTap = { tap = null; hand.turns(it.inDp()) },
            onPress = { at ->
                val card = hand.at(at.inDp())?.let { hand.run?.picture?.cards?.getOrNull(it) }
                val canPress = hand.canPress
                // Not at once: most fingers that go down on a step only want to move the picture.
                val shows = hand.scope.launch {
                    delay(100)
                    hand.pressed = card?.takeIf { canPress && it.opens != null }?.id
                }
                try {
                    // A second press that was cancelled doesn't take the place of the first tap.
                    if (tryAwaitRelease()) tap = card?.let { it to canPress }
                } finally {
                    shows.cancel()
                    hand.pressed = null
                }
            },
            onTap = {
                val (card, canPress) = tap ?: return@detectTapGestures
                tap = null
                if (!canPress) hand.run?.picture?.cards?.find { it.id == card.id }?.let(hand::goesTo)
                else if (card.opens != null) leads(card)
            },
        )
    }.pointerInput(hand) { followsFingers(hand, density) { finger(it) } }
    Box(
        Modifier.fillMaxSize().onSizeChanged { hand.hasRoom(Size(it.width / density.density, it.height / density.density), lower) }.then(touch),
    ) {
        Spacer(Modifier.fillMaxSize().stands(hand, density.density).drawBehind { drawIntoCanvas { hand.draw(it.nativeCanvas, ink) } })
        // Over the picture and not in it, so that a press draws nothing of the picture anew.
        Pressed(hand, density.density)
        if (isRead()) Stops(hand, density.density) { leads(it) }
    }
}

/** Moves and enlarges what is drawn once. It's read when the layer is placed, so nothing is composed, measured or drawn for it. */
private fun Modifier.stands(hand: RunHand, density: Float) = graphicsLayer {
    val camera = hand.camera ?: return@graphicsLayer
    transformOrigin = TransformOrigin(0f, 0f)
    scaleX = camera.scale
    scaleY = camera.scale
    translationX = size.width / 2 - camera.middle.x * density * camera.scale
    translationY = size.height / 2 - camera.middle.y * density * camera.scale
}

@Composable
private fun Pressed(hand: RunHand, density: Float) {
    val ink = colors.ink
    Spacer(
        Modifier.fillMaxSize().stands(hand, density).drawBehind {
            val place = hand.pressedPlace() ?: return@drawBehind
            drawRoundRect(ink.copy(alpha = 0.08f), Offset(place.left, place.top) * density, Size(place.width, place.height) * density, CornerRadius(RunInk.CORNER * density))
        },
    )
}

private suspend fun PointerInputScope.followsFingers(hand: RunHand, density: Density, onFinger: (Boolean) -> Unit) = awaitEachGesture {
    val perDp = density.density
    awaitFirstDown(requireUnconsumed = false, PointerEventPass.Initial)
    onFinger(true)
    hand.stops()
    val speed = VelocityTracker()
    var isMoving = false
    var way = Offset.Zero
    var fingers = 1
    try {
        do {
            val event = awaitPointerEvent()
            val down = event.changes.filter { it.pressed }
            if (event.changes.any { it.isConsumed }) break
            // With another finger the point between them jumps, and that's no movement.
            if (down.size != fingers) {
                fingers = down.size
                // Lifting the last one is the end of the movement, and its speed is what counts.
                if (down.isNotEmpty()) speed.resetTracking()
            }
            val pan = event.calculatePan()
            val zoom = event.calculateZoom()
            if (!isMoving) {
                way += pan
                isMoving = way.getDistance() > viewConfiguration.touchSlop || down.size > 1 && zoom != 1f
            }
            if (isMoving) {
                val around = event.calculateCentroid(useCurrent = false)
                if (around != Offset.Unspecified) hand.pinches(zoom, around / perDp, pan / perDp)
                // Also the lifting itself: after a finger has rested there's no speed any more.
                (down.firstOrNull() ?: event.changes.firstOrNull())?.let { speed.addPointerInputChange(it) }
                event.changes.forEach { if (it.positionChanged()) it.consume() }
            }
        } while (down.isNotEmpty())
        if (isMoving && fingers <= 1) speed.calculateVelocity().let { hand.flies(Offset(it.x, it.y) / perDp, density) }
    } finally {
        onFinger(false)
    }
}

/** Whether somebody uses a service such as TalkBack that asks the page what is on it. */
@Composable
private fun isRead(): Boolean {
    val manager = LocalContext.current.getSystemService(AccessibilityManager::class.java)
    var isOn by remember(manager) { mutableStateOf(manager.isEnabled) }
    DisposableEffect(manager) {
        val hears = AccessibilityManager.AccessibilityStateChangeListener { isOn = it }
        manager.addAccessibilityStateChangeListener(hears)
        onDispose { manager.removeAccessibilityStateChangeListener(hears) }
    }
    return isOn
}

/**
 * The steps for TalkBack, in the order in which they are read, also those that aren't on the screen. They draw nothing, lie where the steps are drawn, and
 * are only there while somebody needs them.
 */
@Composable
private fun Stops(hand: RunHand, density: Float, opens: (Card) -> Unit) {
    val picture = hand.run?.picture ?: return
    val canPress = hand.canPress
    Layout(
        { for (card in picture.cards) key(card.id) { Stop(card, picture, canPress) { opens(card) } } },
        Modifier.fillMaxSize().semantics {
            isTraversalGroup = true
            fun range(of: Rect.() -> Float, first: Float, last: Float) = ScrollAxisRange({ hand.camera?.let { hand.room?.seen(it) }?.of()?.minus(first)?.coerceAtLeast(0f) ?: 0f }, { last - first })
            verticalScrollAxisRange = range({ top }, 0f, picture.height)
            horizontalScrollAxisRange = range({ left }, 0f, picture.width)
            scrollBy { x, y -> hand.scrolls(Offset(x, y) / density) }
        }.stands(hand, density),
    ) { measurables, constraints ->
        val placed = measurables.mapIndexed { at, one ->
            val place = picture.cards[at].place
            one.measure(Constraints.fixed((place.width * density).toInt(), (place.height * density).toInt()))
        }
        layout(constraints.maxWidth, constraints.maxHeight) {
            placed.forEachIndexed { at, one ->
                val place = picture.cards[at].place
                one.place((place.left * density).toInt(), (place.top * density).toInt())
            }
        }
    }
}

/** "Seat 2, Claude Opus 5.6 · high, Running · 4m, after “Gather”", and that a double tap opens its chat. */
@Composable
private fun Stop(card: Card, picture: Picture, canPress: Boolean, onPress: () -> Unit) {
    val clock = clock()
    val status = timed { now -> RunWords.spokenStatus(card, now, clock) } ?: return
    val all = listOfNotNull(
        say(RunWords.name(card)), RunWords.model(card)?.let { say(it) }, status, RunWords.detail(card)?.let { say(it) }, RunWords.after(card, picture)?.let { say(it) },
        // These two are whole sentences, so nothing follows them.
        card.pausedReason?.text?.takeIf { it.isNotBlank() }?.let(::own), RunWords.why(card)?.let { say(it) },
    )
    val name = together(all.flatMapIndexed { at, one -> if (at == 0) listOf(Found(one)) else listOf(Found(own(", ")), Found(one)) }).words
    val opens = RunWords.opens(card)?.takeIf { canPress }?.let { say(it) }
    Spacer(Modifier.stop(name, opens, onPress))
}
