package io.cortexkit.alfonso.home

import android.graphics.Bitmap
import android.graphics.BlurMaskFilter
import android.graphics.Canvas
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Shader
import android.graphics.Typeface
import androidx.core.graphics.createBitmap
import androidx.core.graphics.withClip
import androidx.core.graphics.withTranslation
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sign
import kotlin.math.sin
import kotlin.math.sqrt

/** One creature of the dock. Made when the Fonsos change, and never while the dock moves. */
internal class DockCreature(
    /** Whose it is. Two docks with the same ones in the same order are the same dock with other faces. */
    val id: Any,
    /** Null until the picture was read. Its place stays empty then. */
    val picture: Bitmap?,
    /** The color of the quiet circle that stands there as long as there's no [picture]: none was made yet, or it's still being read. */
    val circle: Int,
    /** How many wait for the person, as it's written. */
    val number: String?,
    /** One of them stops the Fonso. */
    val isUrgent: Boolean,
    /** The small dot in the place of the number. Drawn only when there's no number. */
    val dot: DockDot?,
    val isAsleep: Boolean,
)

/** What the small dot at the shoulder of a creature stands for. */
internal enum class DockDot {
    /** Something else than a question is for the person to decide. */
    Decide,

    /** Its last turn has ended with an error that the person hasn't seen yet. */
    Failed,
}

/** The colors and sizes that the dock draws with. */
internal data class DockLook(val density: Float, val ground: Int, val amber: Int, val brick: Int, val onNumber: Int, val hasShadow: Boolean, val letters: Typeface?, val letterSize: Float)

/** What the dock tells. All of it comes on the main thread, within the frame in which it happens. */
internal interface DockHears {
    /**
     * Another creature is in the middle.
     *
     * @param isByHand under a finger or in its throw. Not when the dock goes somewhere by itself.
     */
    fun inMiddle(at: Int, isByHand: Boolean)

    /** The dock has come to rest, and the finger is gone. */
    fun rests(at: Int)

    /** A finger is put on it, or leaves. */
    fun touched(isOn: Boolean)

    /** It has to be drawn again. */
    fun looksDifferent()

    /** It moves by itself from now on, so [Dock.frame] has to be called for each frame until that says false. */
    fun moves()

    /** The dock was pulled up far enough, or thrown up. The finger may still be on it, and moves nothing any more. */
    fun opens()
}

/** Where the creatures are while the dock and the list of all Fonsos turn into each other. */
internal interface DockFlight {
    /** How far they are: 0 in the dock, and 1 in the list. */
    val part: Float

    /** Looks for the row of this one, whether it's in sight or not. From then on [x] and [y] are the middle of its place there. */
    fun finds(id: Any): Boolean

    /** In pixels from the corner of the dock. */
    val x: Float
    val y: Float
}

/**
 * The row of creatures at the bottom of the home page: one shape, a band with a round part in its middle, in which the chosen one stands larger.
 *
 * This class draws and moves, and knows neither Compose nor Android's views, so it can stand in both. **While it moves it makes no objects:** what
 * it needs is made in [resize] and [show]. On a cheap phone each cleaning up of the memory would cost a frame.
 *
 * Places are counted in creatures: 0 is the first one, and 1.5 lies between the second and the third. One grows only on
 * the last part of its way into the middle, and pushes the others aside by as much as it has grown. The iPhone's app has the same curves.
 *
 * A finger that goes up bends the whole shape as if it were elastic, and beyond a certain way the dock lets go: [DockHears.opens].
 */
internal class Dock(private val look: DockLook, private val hears: DockHears) {
    private var creatures: Array<DockCreature> = emptyArray()

    /** Comes in once the dock rests: a creature that moves away under the finger is a bad thing to happen. */
    private var waiting: Array<DockCreature>? = null

    /** What is in the middle of the round part. */
    var place = 0f
        private set

    /** The creature nearest to it. */
    var middle = 0
        private set

    /** Who stands there. Null when nobody does. */
    fun idAt(at: Int): Any? = creatures.getOrNull(at)?.id

    /** At which place this one stands, or -1. */
    fun placeOf(id: Any): Int {
        for (at in creatures.indices) if (creatures[at].id == id) return at
        return -1
    }

    /** With "Remove animations" it goes to each place at once. */
    var isStill = false

    /** Whether something opens when it's pulled up. Otherwise a finger that goes up does nothing. */
    var canOpen = false

    /** How fast a finger has to be for Android to call it a throw, in pixels for each millisecond. */
    var leastThrow = 0f

    private var width = 0
    private var step = 0f
    private var picture: Bitmap? = null
    private var left: LinearGradient? = null
    private var right: LinearGradient? = null

    private val scaled = Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG)
    private val plain = Paint(Paint.ANTI_ALIAS_FLAG)
    private val fade = Paint()
    private val shaped = Paint(Paint.FILTER_BITMAP_FLAG)
    private val letters = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        typeface = look.letters
        textSize = look.letterSize
        textAlign = Paint.Align.CENTER
        color = look.onNumber
    }

    /** From the middle of a number down to the line on which it's written. */
    private val lower = -(letters.ascent() + letters.descent()) / 2
    private val area = RectF()

    /** Where the piece of the shape's picture between two columns goes, as Android wants it: the upper edge, then the lower one. */
    private val bent = FloatArray((COLUMNS + 1) * 4)

    private enum class Is { Resting, Held, Gliding }

    private var state = Is.Resting

    private fun dp(size: Float) = size * look.density

    // ---- What it shows ----

    /** How wide it is, in pixels. It's always [HEIGHT] high. */
    fun resize(width: Int) {
        if (width == this.width || width <= 0) return
        this.width = width
        step = dp(min(WIDEST_STEP, STEP * max(1f, width / dp(360f))))
        picture = outlined(width)
        val from = dp(FADE_FROM)
        val to = dp(FADE_TO)
        val clear = look.ground and 0xffffff
        left = LinearGradient(from, 0f, to, 0f, look.ground, clear, Shader.TileMode.CLAMP)
        right = LinearGradient(width - to, 0f, width - from, 0f, clear, look.ground, Shader.TileMode.CLAMP)
    }

    /**
     * Shows these. The one in the middle stays there, wherever it stands in the new order. While the dock moves, new ones wait until it rests, and
     * only what is new about the same ones is shown at once.
     *
     * @param first who stands in the middle when the dock was empty until now.
     */
    fun show(all: Array<DockCreature>, first: Any? = null) {
        val isSame = all.size == creatures.size && all.indices.all { all[it].id == creatures[it].id }
        if (!isSame && state != Is.Resting) {
            waiting = all
            return
        }
        waiting = null
        if (!isSame) {
            val id = if (creatures.isEmpty()) first else idAt(middle)
            middle = max(0, all.indexOfFirst { it.id == id })
            place = middle.toFloat()
        }
        creatures = all
        hears.looksDifferent()
    }

    private fun letsIn() = waiting?.let { show(it) }

    /** Goes to one of them. The page above goes there at once, and not over all that lie between. */
    fun goTo(at: Int) {
        if (at !in creatures.indices) return
        if (at != middle) {
            middle = at
            hears.inMiddle(at, isByHand = false)
        }
        if (!isStill) return glides(at, SETTLES, isThrown = false)
        place = at.toFloat()
        rests()
    }

    /** This one stands in the middle from now on, without a way there, because nobody sees the dock meanwhile. */
    fun standsAt(at: Int) {
        if (at !in creatures.indices || at == middle && place == at.toFloat()) return
        val isNew = at != middle
        middle = at
        place = at.toFloat()
        if (isNew) hears.inMiddle(at, isByHand = false)
        if (state == Is.Gliding) rests()
        hears.looksDifferent()
    }

    /** Nobody draws it any more, so nobody would move it to its end either. */
    fun stops() {
        straight()
        if (state == Is.Resting) return
        if (state == Is.Held) hears.touched(false)
        place = middle.toFloat()
        rests()
    }

    // ---- The finger ----

    /** What the finger does is decided once, by the way that it has gone first, and stays so until it leaves. */
    private var isDragged = false
    private var isPulled = false
    private var wasMoving = false
    private var downAt = 0f
    private var downY = 0f
    private var downPlace = 0f

    /** Where the finger was last, and when, as a ring. */
    private val xs = FloatArray(8)
    private val ys = FloatArray(8)
    private val times = LongArray(8)
    private var seen = 0

    /** @param time in milliseconds, of the clock that Android puts on each touch. */
    fun down(x: Float, time: Long, y: Float = 0f) {
        wasMoving = state == Is.Gliding
        state = Is.Held
        isDragged = false
        isPulled = false
        downAt = x
        downY = y
        downPlace = place
        seen = 0
        sees(x, y, time)
        hears.touched(true)
    }

    fun move(x: Float, time: Long, y: Float = 0f) {
        if (state != Is.Held) return
        sees(x, y, time)
        val up = downY - y
        if (canOpen && !isDragged && !isPulled && up >= dp(SLOP) && up > abs(x - downAt)) {
            isPulled = true
            isStraightening = false
        }
        if (isPulled) {
            if (up >= dp(LETS_GO)) return letsGo()
            // Without a jump over the way that has decided it.
            bend = bendOf(up - dp(SLOP))
            return hears.looksDifferent()
        }
        if (!isDragged) {
            if (abs(x - downAt) < dp(SLOP)) return
            isDragged = true
            // From here on the creature stays below the finger, without a jump over the way that has decided it.
            downAt += dp(SLOP) * sign(x - downAt)
        }
        val wanted = downPlace - (x - downAt) / step
        val last = max(0, creatures.size - 1).toFloat()
        // Beyond the first and the last one it goes on, but only a third of the way.
        place = if (wanted < 0) wanted * 0.33f else if (wanted > last) last + (wanted - last) * 0.33f else wanted
        passes()
        hears.looksDifferent()
    }

    fun up(x: Float, time: Long, y: Float = 0f) {
        if (state != Is.Held) return
        if (isPulled) {
            val speed = -speed(ys, time)
            if (downY - y >= dp(LEAST_FLICK) && speed > 0f && speed >= leastThrow) return letsGo()
            return cancel()
        }
        val speed = -speed(xs, time) / step
        hears.touched(false)
        if (isDragged) return comesToRest(speed)
        val tapped = at(x)
        if (!wasMoving && tapped >= 0) goTo(tapped) else comesToRest(0f)
    }

    /** Something else has taken the finger, or it has pulled the dock up and let go too early. */
    fun cancel() {
        if (state != Is.Held) return
        hears.touched(false)
        straightens()
        comesToRest(0f)
    }

    private fun letsGo() {
        hears.touched(false)
        straightens()
        comesToRest(0f)
        hears.opens()
    }

    private fun sees(x: Float, y: Float, time: Long) {
        xs[seen % xs.size] = x
        ys[seen % ys.size] = y
        times[seen % times.size] = time
        seen++
    }

    /** How fast the finger was in the last moment before it left, in pixels for each millisecond. */
    private fun speed(places: FloatArray, now: Long): Float {
        val last = (seen - 1) % xs.size
        if (now - times[last] > 40) return 0f
        var first = last
        for (back in 1 until min(seen, xs.size)) {
            val at = (seen - 1 - back) % xs.size
            if (times[last] - times[at] > 80) break
            first = at
        }
        val span = times[last] - times[first]
        return if (span <= 0) 0f else (places[last] - places[first]) / span
    }

    /** Which one stands at this place of the dock, or -1. */
    fun at(x: Float): Int {
        var best = -1
        var least = step * 0.6f
        for (at in creatures.indices) {
            val far = abs(x - x(at - place))
            if (far < least) {
                least = far
                best = at
            }
        }
        return best
    }

    // ---- Pulled up ----

    /** How much higher its middle is than its ends, in pixels. Below 0 for a moment while it springs back. */
    var bend = 0f
        private set
    private var isStraightening = false
    private var bendFrom = 0f
    private var bendBegan = -1L

    /** Less and less the further the finger goes, and never more than [MOST_BENT]. */
    private fun bendOf(way: Float): Float {
        val most = dp(MOST_BENT)
        return if (way <= 0f) 0f else most * (1 - 1 / (way * YIELDS / most + 1))
    }

    /** It springs back. */
    private fun straightens() {
        if (bend == 0f) return
        if (isStill) return straight()
        isStraightening = true
        bendFrom = bend
        bendBegan = -1
        hears.moves()
    }

    /** It's straight at once. */
    fun straight() {
        isStraightening = false
        if (bend == 0f) return
        bend = 0f
        hears.looksDifferent()
    }

    /** The next frame of springing back. False when it's straight. */
    private fun springs(now: Long): Boolean {
        if (!isStraightening) return false
        if (bendBegan < 0) bendBegan = now
        val seconds = (now - bendBegan) / 1_000_000_000f
        if (seconds >= STRAIGHTENS) {
            straight()
            return false
        }
        bend = bendFrom * exp(-14 * seconds) * cos(16 * seconds)
        hears.looksDifferent()
        return true
    }

    /** How much higher the shape is at this place. All of the round part goes up as it is, and the ends, where the creatures fade, stay. */
    private fun lift(x: Float): Float {
        if (bend == 0f) return 0f
        val flat = dp(HEIGHT / 4)
        val slope = width / 2f - dp(FADE_TO) - flat
        val way = ((abs(x - width / 2f) - flat) / slope).coerceIn(0f, 1f)
        return bend * (0.5f + 0.5f * cos(way * PI.toFloat()))
    }

    // ---- Moving by itself ----

    private var from = 0f
    private var to = 0
    private var began = -1L
    private var lasts = 0f
    private var isThrown = false

    /**
     * As on the iPhone: a throw goes as far as its speed carries it and stops at the last creature that it has reached, and at the next one at
     * least. A finger that let go without a throw leaves the nearest one in the middle.
     *
     * @param speed in creatures for each millisecond.
     */
    private fun comesToRest(speed: Float) {
        val last = creatures.size - 1
        if (last < 0) {
            state = Is.Resting
            return
        }
        val far = place + speed * CARRIES
        val isFlick = abs(speed) * step > dp(FLICK)
        val target = when {
            !isFlick -> place.roundToInt()
            speed > 0 -> max(floor(far).toInt(), floor(place).toInt() + 1)
            else -> min(ceil(far).toInt(), ceil(place).toInt() - 1)
        }.coerceIn(0, last)
        // It begins with the finger's speed: the curve below is three times as fast at its beginning as on the whole.
        val time = if (isFlick) 3 * abs(target - place) / abs(speed) else SETTLES
        if (!isStill) return glides(target, time.coerceIn(SETTLES, LONGEST), isThrown = true)
        place = target.toFloat()
        passes()
        rests()
    }

    private fun glides(at: Int, time: Float, isThrown: Boolean) {
        from = place
        to = at
        lasts = time
        began = -1
        this.isThrown = isThrown
        state = Is.Gliding
        hears.moves()
    }

    /**
     * The next frame.
     *
     * @param now in nanoseconds, by the clock of the frames.
     * @return whether there are more to come.
     */
    fun frame(now: Long): Boolean {
        val isSpringing = springs(now)
        return glides(now) || isSpringing
    }

    private fun glides(now: Long): Boolean {
        if (state != Is.Gliding) return false
        if (began < 0) began = now
        val left = 1 - ((now - began) / 1_000_000f / lasts).coerceIn(0f, 1f)
        place = to + (from - to) * left * left * left
        if (isThrown) passes()
        hears.looksDifferent()
        if (left > 0f && abs(to - place) * step > 0.3f) return true
        place = to.toFloat()
        rests()
        return false
    }

    private fun rests() {
        state = Is.Resting
        letsIn()
        hears.looksDifferent()
        hears.rests(middle)
    }

    private fun passes() {
        if (creatures.isEmpty()) return
        val now = place.roundToInt().coerceIn(0, creatures.size - 1)
        if (now == middle) return
        middle = now
        hears.inMiddle(now, isByHand = true)
    }

    // ---- Drawing ----

    /** Where one stands that is so many places away from the middle: the larger one in the middle pushes the others aside. */
    private fun x(far: Float): Float {
        val near = min(abs(far), REACH)
        val aside = GROWS * (0.5f * near + REACH / (2 * PI.toFloat()) * sin(near * PI.toFloat() / REACH))
        return width / 2f + step * (far + aside * sign(far))
    }

    private fun scale(far: Float) = 1 + GROWS * (0.5f + 0.5f * cos(min(abs(far), REACH) / REACH * PI.toFloat()))

    /** Where one is drawn, set by [stands]: its middle, half of its size, and how much of it is seen. */
    private var itsX = 0f
    private var itsY = 0f
    private var itsHalf = 0f
    private var itsStrength = 1f

    /** The first and the last one in sight. */
    private val firstSeen get() = max(0, ceil(place - seenBeside).toInt())
    private val lastSeen get() = min(creatures.size - 1, floor(place + seenBeside).toInt())
    private val seenBeside get() = (width / 2f - dp(FADE_FROM)) / step + 0.5f

    /** Whether this one is in sight, and so flies between the dock and the list. */
    fun shows(id: Any): Boolean {
        for (at in firstSeen..lastSeen) if (creatures[at].id == id) return true
        return false
    }

    /** @param flight null while it's only the dock. */
    fun draw(canvas: Canvas, flight: DockFlight? = null) {
        val shape = picture ?: return
        val part = if (flight == null) 0f else flight.part
        // The shape is gone soon, and its numbers and faded ends are there only on the last part of the way back.
        shaped.alpha = ((1 - part / SHAPE_GOES).coerceIn(0f, 1f) * 255).roundToInt()
        val landed = (1 - part / LANDS).coerceIn(0f, 1f)
        if (shaped.alpha > 0) shape(canvas, shape)
        if (creatures.isEmpty()) return
        val first = firstSeen
        val last = lastSeen
        val high = abs(bend)
        // Whoever leaves the dock can go anywhere on the page, and is cut off at the ends of the band again when it's back.
        val side = if (landed == 0f) -dp(FAR) else dp(FADE_FROM) - (1 - landed) * dp(BESIDE)
        val beyond = high + (if (part > 0f) dp(FAR) else 0f)
        canvas.withClip(side, -beyond, width - side, dp(HEIGHT) + beyond) {
            for (at in first..last) if (stands(at, flight, landed)) face(canvas, creatures[at], part)
        }
        if (landed == 0f) return
        // The band has one color, so what fades out at its ends is covered with it. A real mask would need a second picture for each frame.
        val half = dp(REST / 2 + 1)
        val middle = dp(HEIGHT / 2)
        fade.alpha = (landed * 255).roundToInt()
        fade.shader = left
        canvas.drawRect(dp(FADE_FROM), middle - half, dp(FADE_TO), middle + half, fade)
        fade.shader = right
        canvas.drawRect(width - dp(FADE_TO), middle - half, width - dp(FADE_FROM), middle + half, fade)
        for (at in first..last) if (stands(at, flight, landed)) mark(canvas, creatures[at], landed)
    }

    /** The one picture, and bent all of it is bent, with its shadow. */
    private fun shape(canvas: Canvas, shape: Bitmap) {
        val room = dp(ROOM)
        if (bend == 0f) return canvas.drawBitmap(shape, -room, -room, shaped)
        val lower = (COLUMNS + 1) * 2
        for (at in 0..COLUMNS) {
            val x = -room + shape.width * at / COLUMNS.toFloat()
            val top = -room - lift(x)
            bent[at * 2] = x
            bent[at * 2 + 1] = top
            bent[lower + at * 2] = x
            bent[lower + at * 2 + 1] = top + shape.height
        }
        canvas.drawBitmapMesh(shape, COLUMNS, 1, bent, 0, null, 0, shaped)
    }

    /**
     * Finds out where this one is.
     *
     * @param landed how much of the faded ends is there. What of them isn't yet, the creature has as its own strength, so that it doesn't jump.
     * @return whether anything of it is seen.
     */
    private fun stands(at: Int, flight: DockFlight?, landed: Float): Boolean {
        val far = at - place
        itsX = x(far)
        itsY = dp(HEIGHT / 2) - lift(itsX)
        itsHalf = dp(REST / 2) * scale(far)
        itsStrength = 1f
        if (flight == null) return true
        val part = flight.part
        val isFound = flight.finds(creatures[at].id)
        itsStrength = if (isFound) 1 - (1 - strengthAt(itsX)) * (1 - part) * (1 - landed) else 1 - part
        if (isFound) {
            itsX += (flight.x - itsX) * part
            itsY += (flight.y - itsY) * part
            itsHalf += (dp(IN_LIST / 2) - itsHalf) * part
        }
        return itsStrength > 0f
    }

    /** How much of something is seen at this place of the band, by its faded ends. */
    private fun strengthAt(x: Float) = ((min(x, width - x) - dp(FADE_FROM)) / dp(FADE_TO - FADE_FROM)).coerceIn(0f, 1f)

    private fun face(canvas: Canvas, one: DockCreature, part: Float) {
        val picture = one.picture
        if (picture == null) {
            plain.color = one.circle
            plain.alpha = (plain.alpha * itsStrength).roundToInt()
            // In a row the circle fills its place, and here there's a little room around it.
            canvas.drawCircle(itsX, itsY, itsHalf * (0.9f + 0.1f * part), plain)
            return
        }
        // In its own shape, as high or as wide as the place.
        val size = itsHalf * 2 / max(picture.width, picture.height)
        area.set(itsX - picture.width * size / 2, itsY - picture.height * size / 2, itsX + picture.width * size / 2, itsY + picture.height * size / 2)
        scaled.alpha = ((if (one.isAsleep) 128 else 255) * itsStrength).roundToInt()
        canvas.drawBitmap(picture, null, area, scaled)
    }

    /** The number at the shoulder. It keeps its size and its height, whatever the creature does, and goes with it at the ends. */
    private fun mark(canvas: Canvas, one: DockCreature, landed: Float) {
        val number = one.number
        if (number == null && one.dot == null) return
        val strength = strengthAt(itsX) * landed
        if (strength == 0f) return
        val alpha = (strength * 255).roundToInt()
        val right = itsX + dp(24f) * itsHalf / dp(REST / 2)
        val middle = itsY - dp(HEIGHT / 2 - NUMBER_TOP - 8)
        val ring = dp(1.5f)
        val ground = if (one.isUrgent) look.brick else look.amber
        if (number == null) {
            circle(canvas, right - dp(8f), middle, dp(4f) + ring, look.ground, alpha)
            circle(canvas, right - dp(8f), middle, dp(4f), if (one.dot == DockDot.Failed) look.brick else look.amber, alpha)
            return
        }
        val wide = if (number.length == 1) dp(16f) else dp(if (number.length == 2) 21f else 26f)
        val half = dp(8f)
        pill(canvas, right - wide - ring, right + ring, middle, half + ring, look.ground, alpha)
        pill(canvas, right - wide, right, middle, half, ground, alpha)
        letters.alpha = alpha
        canvas.drawText(number, right - wide / 2, middle + lower, letters)
    }

    private fun circle(canvas: Canvas, x: Float, y: Float, radius: Float, color: Int, alpha: Int) {
        plain.color = color
        plain.alpha = alpha
        canvas.drawCircle(x, y, radius, plain)
    }

    private fun pill(canvas: Canvas, left: Float, right: Float, middle: Float, half: Float, color: Int, alpha: Int) {
        plain.color = color
        plain.alpha = alpha
        canvas.drawRoundRect(left, middle - half, right, middle + half, half, half, plain)
    }

    /** The shape with its shadow, drawn once. While the dock moves it's only a picture. */
    private fun outlined(width: Int): Bitmap {
        val room = dp(ROOM)
        val bitmap = createBitmap(ceil(width + 2 * room).toInt(), ceil(dp(HEIGHT) + 2 * room).toInt())
        val canvas = Canvas(bitmap)
        canvas.translate(room, room)
        val shape = outline(width.toFloat())
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        if (look.hasShadow) {
            paint.color = 0x1c000000
            // Android turns the radius into the width of the blur by this formula.
            paint.maskFilter = BlurMaskFilter((dp(7f) - 0.5f) / 0.57735f, BlurMaskFilter.Blur.NORMAL)
            canvas.withTranslation(0f, dp(3f)) { drawPath(shape, paint) }
            paint.maskFilter = null
        }
        paint.color = look.ground
        canvas.drawPath(shape, paint)
        bitmap.prepareToDraw()
        return bitmap
    }

    /**
     * One line around the band and the round part, with soft corners where they meet. Drawn as two shapes on top of each other, the edge of the
     * circle would run through the creatures beside it.
     */
    private fun outline(width: Float): Path {
        val soft = dp(6f)
        val half = dp(BAND / 2)
        val lens = dp(HEIGHT / 2)
        val y = lens
        val start = dp(EDGE)
        val end = width - start
        val middle = width / 2
        val foot = sqrt((lens + soft) * (lens + soft) - (half + soft) * (half + soft))
        val angle = Math.toDegrees(Math.atan2((half + soft).toDouble(), foot.toDouble())).toFloat()

        fun arc(path: Path, x: Float, y: Float, radius: Float, from: Float, sweep: Float) = path.arcTo(x - radius, y - radius, x + radius, y + radius, from, sweep, false)
        return Path().apply {
            moveTo(start + half, y - half)
            // To the soft corner above at the left, over the round part, and into the one at the right.
            arc(this, middle - foot, y - half - soft, soft, 90f, angle - 90f)
            arc(this, middle, y, lens, 180f + angle, 180f - 2 * angle)
            arc(this, middle + foot, y - half - soft, soft, 180f - angle, angle - 90f)
            arc(this, end - half, y, half, -90f, 180f)
            arc(this, middle + foot, y + half + soft, soft, -90f, angle - 90f)
            arc(this, middle, y, lens, angle, 180f - 2 * angle)
            arc(this, middle - foot, y + half + soft, soft, -angle, angle - 90f)
            arc(this, start + half, y, half, 90f, 180f)
            close()
        }
    }

    companion object {
        /** In dp, as all of these: the round part, and so the whole. */
        const val HEIGHT = 80f

        /** On a phone it's as wide as the page. On anything wider it stays in reach of a thumb, and shows about seven, too. */
        const val WIDEST = 420f
        private const val BAND = 54f
        private const val EDGE = 10f

        /** For the shadow around it. */
        private const val ROOM = 26f
        private const val STEP = 48f
        private const val WIDEST_STEP = 56f

        /** How large a creature is beside the middle. */
        private const val REST = 44f
        private const val NUMBER_TOP = 15f
        private const val FADE_FROM = 24f
        private const val FADE_TO = 50f

        /** How much larger one gets in the middle, and from how many places away on. */
        private const val GROWS = 0.45f
        private const val REACH = 0.6f

        private const val SLOP = 6f

        /** A throw goes as far as the finger would have come in so many milliseconds at its last speed. The iPhone's lists take the same number. */
        private const val CARRIES = 499f

        /** In dp for each millisecond. */
        private const val FLICK = 0.3f
        private const val SETTLES = 260f
        private const val LONGEST = 1_500f

        /** So far up it lets go under the finger, counted from where the finger was put down. A throw needs [LEAST_FLICK]. */
        const val LETS_GO = 124f
        const val LEAST_FLICK = 48f

        /** The middle comes near to this, and never up to it. */
        private const val MOST_BENT = 60f

        /** How much of the finger's way it follows at first. */
        private const val YIELDS = 0.55f

        /** In seconds, until what is left of its springing can't be seen. */
        private const val STRAIGHTENS = 0.45f

        /** Into so many pieces the picture of the shape is cut to bend it. With these nobody sees a corner. */
        private const val COLUMNS = 48

        /** How large a creature is in the list. That's the size of a face in a row. */
        const val IN_LIST = 38f

        /** On these parts of the way the shape is still there, and its numbers and faded ends. */
        private const val SHAPE_GOES = 0.35f
        private const val LANDS = 0.15f

        /** Further than any page is high, in dp. */
        private const val FAR = 4_000f

        /** The way of that cut from where it's back to beyond whoever is still arriving. */
        private const val BESIDE = 90f
    }
}
