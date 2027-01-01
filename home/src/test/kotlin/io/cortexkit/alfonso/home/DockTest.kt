package io.cortexkit.alfonso.home

import android.graphics.Canvas
import androidx.core.graphics.createBitmap
import java.lang.management.ManagementFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.GraphicsMode

/** How the dock moves, without a screen around it. One pixel is one dp here, so a creature has 48 of them. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class DockTest {
    private val heard = ArrayList<String>()
    private val hears = object : DockHears {
        override fun inMiddle(at: Int, isByHand: Boolean) {
            heard += if (isByHand) "passes $at" else "goes to $at"
        }
        override fun rests(at: Int) {
            heard += "rests $at"
        }
        override fun touched(isOn: Boolean) = Unit
        override fun looksDifferent() = Unit
        override fun moves() = Unit
        override fun opens() {
            heard += "opens"
        }
    }
    private val look = DockLook(1f, -1, 0xffc96d12.toInt(), 0xffc24538.toInt(), -1, true, null, 10f)

    private fun creatures(ids: List<Any>, number: String? = "2") = Array(ids.size) { DockCreature(ids[it], createBitmap(96, 90), 0, number, false, null, false) }
    private fun dock(count: Int, first: Int = 0, hears: DockHears = this.hears) = Dock(look, hears).apply {
        resize(360)
        show(creatures(List(count) { it }), first)
    }

    /** Lets it move to its end, 60 times in a second, and says how many frames that took. */
    private fun Dock.moves(): Int {
        var frames = 0
        while (frame(frames * 16_666_667L)) frames++
        return frames
    }

    private fun Dock.drags(by: Float, steps: Int = 10, each: Long = 16, waits: Long = 0) {
        val from = if (by < 0) 300f else 60f
        down(from, 0)
        for (at in 1..steps) move(from + by * at / steps, at * each)
        up(from + by, steps * each + waits)
    }

    @Test
    fun `a drag that is let go rests on the nearest one`() {
        val dock = dock(7, 3)
        dock.drags(-6f - 48 * 1.4f, waits = 100)
        assertEquals(4.4f, dock.place, 0.01f)
        dock.moves()
        assertEquals(4f, dock.place, 0f)
        assertEquals(listOf("passes 4", "rests 4"), heard)
    }

    @Test
    fun `a throw goes as far as it carries, passes each one on its way, and rests on one`() {
        val dock = dock(40)
        dock.drags(-120f, steps = 6)
        dock.moves()
        assertEquals(dock.middle.toFloat(), dock.place, 0f)
        assertTrue("${dock.middle}", dock.middle in 8..20)
        assertEquals((1..dock.middle).map { "passes $it" } + "rests ${dock.middle}", heard)
    }

    @Test
    fun `a slow finger throws nothing`() {
        val dock = dock(7, 3)
        dock.drags(-20f, steps = 10, each = 20)
        dock.moves()
        assertEquals(3, dock.middle)
    }

    @Test
    fun `it stops at both ends`() {
        val dock = dock(5)
        dock.drags(200f, steps = 3)
        dock.moves()
        assertEquals(0f, dock.place, 0f)
        dock.drags(-280f, steps = 2)
        dock.moves()
        assertEquals(4f, dock.place, 0f)
    }

    @Test
    fun `one alone comes back, and an empty dock takes a finger, too`() {
        dock(1).apply {
            drags(-90f)
            moves()
            assertEquals(0f, place, 0f)
        }
        dock(0).apply {
            drags(-90f)
            assertFalse(frame(0))
        }
    }

    @Test
    fun `a tap goes there without the ones between`() {
        val dock = dock(7, 3)
        dock.down(180f + 48 * 2, 0)
        dock.up(180f + 48 * 2, 60)
        assertEquals(listOf("goes to 5"), heard)
        dock.moves()
        assertEquals(listOf("goes to 5", "rests 5"), heard)
        assertEquals(5f, dock.place, 0f)
    }

    @Test
    fun `a finger that stops a throw doesn't choose what is below it`() {
        val dock = dock(40)
        dock.drags(-120f, steps = 6)
        repeat(5) { dock.frame(it * 16_666_667L) }
        val near = Math.round(dock.place)
        dock.down(320f, 500)
        dock.up(320f, 540)
        dock.moves()
        assertEquals(near, dock.middle)
    }

    @Test
    fun `without animations it's there at once`() {
        val dock = dock(7, 3)
        dock.isStill = true
        dock.goTo(6)
        assertEquals(6f, dock.place, 0f)
        assertEquals(listOf("goes to 6", "rests 6"), heard)
    }

    @Test
    fun `another order waits until it rests, and the one in the middle stays there`() {
        val dock = dock(7, 3)
        dock.down(180f, 0)
        dock.move(120f, 10)
        dock.show(creatures(listOf(9, 4, 3, 0, 1)))
        assertEquals(4, dock.idAt(4))
        dock.up(120f, 200)
        dock.moves()
        assertEquals(1, dock.middle)
        assertEquals(4, dock.idAt(1))
        // Who is gone leaves the first one there.
        dock.show(creatures(listOf(9, 3)))
        assertEquals(0, dock.middle)
    }

    /** The finger goes up in steps of 16 milliseconds, and leaves so long after the last one. */
    private fun Dock.pulls(up: Float, aside: Float = 0f, steps: Int = 10, waits: Long = 0, leaves: Boolean = true) {
        canOpen = true
        leastThrow = 0.05f
        down(180f, 0, 40f)
        for (at in 1..steps) move(180f + aside * at / steps, at * 16L, 40f - up * at / steps)
        if (leaves) up(180f + aside, steps * 16L + waits, 40f - up)
    }

    @Test
    fun `it lets go under the finger after 124, and then the finger moves nothing any more`() {
        val dock = dock(7, 3)
        dock.pulls(123f, leaves = false)
        assertEquals(emptyList<String>(), heard)
        assertTrue("${dock.bend}", dock.bend > 20f)
        dock.move(180f, 170, 40f - 124)
        assertEquals(listOf("opens"), heard)
        dock.move(80f, 180, 40f - 300)
        dock.up(80f, 190, 40f - 300)
        dock.moves()
        assertEquals(listOf("opens", "rests 3"), heard)
        assertEquals("it's straight again", 0f, dock.bend, 0f)
        assertEquals(3f, dock.place, 0f)
    }

    @Test
    fun `a throw of 48 is enough, and neither a shorter nor a slower one`() {
        fun opens(up: Float, steps: Int = 3, waits: Long = 0, least: Float = 0.05f): Boolean {
            heard.clear()
            val dock = dock(7, 3)
            dock.pulls(up, steps = steps, waits = waits, leaves = false)
            dock.leastThrow = least
            dock.up(180f, steps * 16L + waits, 40f - up)
            assertTrue("it never stays bent", dock.moves() > 0 && dock.bend == 0f)
            return "opens" in heard
        }
        assertTrue(opens(48f))
        assertFalse(opens(47f))
        assertFalse("the finger has stopped before it left", opens(60f, waits = 100))
        assertFalse("slower than Android's throws", opens(60f, least = 2f))
        assertFalse("without a throw", opens(120f, waits = 100))
    }

    @Test
    fun `it bends less and less, and springs back`() {
        val dock = dock(7, 3)
        dock.canOpen = true
        dock.down(180f, 0, 40f)
        val bends = (1..12).map { at ->
            dock.move(180f, at * 16L, 40f - at * 10)
            dock.bend
        }
        val steps = bends.zipWithNext { one, next -> next - one }
        assertTrue("$bends", steps.all { it > 0 } && steps.zipWithNext().all { (one, next) -> next < one })
        dock.up(180f, 400, -80f)
        dock.frame(0)
        assertEquals(bends.last(), dock.bend, 0.01f)
        val frames = dock.moves()
        assertTrue("$frames frames", frames in 10..30)
        assertEquals(0f, dock.bend, 0f)
        assertEquals("nothing more to draw", false, dock.frame(10_000_000_000))
        assertEquals(listOf("rests 3"), heard)
    }

    @Test
    fun `the way that a finger has gone first decides what it does`() {
        val aside = dock(7, 3)
        aside.canOpen = true
        aside.down(180f, 0, 40f)
        aside.move(170f, 16, 38f)
        aside.move(170f, 32, -200f)
        assertEquals(0f, aside.bend, 0f)
        aside.up(170f, 200, -200f)
        assertFalse("opens" in heard)
        val up = dock(7, 3)
        up.canOpen = true
        up.down(180f, 0, 40f)
        up.move(182f, 16, 30f)
        up.move(60f, 32, 20f)
        assertEquals("it's no drag any more", 3f, up.place, 0f)
        assertTrue(up.bend > 0f)
        val more = dock(7, 3)
        more.pulls(130f, aside = -140f, leaves = false)
        assertEquals("more to the side than up", 0f, more.bend, 0f)
        assertTrue(more.place > 5f)
    }

    @Test
    fun `a cancelled finger opens nothing, a tap stays a tap, and an empty dock doesn't bend`() {
        val dock = dock(7, 3)
        dock.pulls(120f, steps = 3, leaves = false)
        dock.cancel()
        dock.moves()
        assertEquals(0f, dock.bend, 0f)
        assertEquals(listOf("rests 3"), heard)
        heard.clear()
        dock.down(180f + 48 * 2, 1_000, 40f)
        dock.move(180f + 48 * 2, 1_010, 36f)
        dock.up(180f + 48 * 2, 1_060, 36f)
        assertEquals(listOf("goes to 5"), heard)
        heard.clear()
        val still = dock(7, 3)
        still.pulls(100f, leaves = false)
        still.isStill = true
        still.up(180f, 400, -60f)
        assertEquals("without animations it's straight at once", 0f, still.bend, 0f)
        heard.clear()
        val none = dock(0)
        none.down(180f, 0, 40f)
        none.move(180f, 16, -200f)
        none.up(180f, 32, -200f)
        assertEquals(0f, none.bend, 0f)
        assertEquals(emptyList<String>(), heard)
    }

    /** Holds an object, so that Java can't leave out making it. */
    @Volatile private var kept: Any? = null

    @Test
    fun `it makes no objects while it moves`() {
        // Without a list that writes down what it hears.
        val dock = dock(40, 5, Silent)
        val canvas = Canvas(createBitmap(360, 100))
        val counts = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
        val me = Thread.currentThread().threadId()
        // Java itself makes some objects now and then, when it loads a class or compiles a function. What the dock makes in each frame is there in
        // every round, so the round with the fewest has all of it and nothing else.
        fun made(does: () -> Unit): Long = (1..8).minOf {
            val before = counts.getThreadAllocatedBytes(me)
            does()
            counts.getThreadAllocatedBytes(me) - before
        }
        val counting = made {}
        assertTrue("one object for each frame is noticed", made { repeat(100) { kept = Any() } } >= counting + 1_600)
        var time = 0L
        val moving = made {
            repeat(50) { round ->
                val way = if (round % 2 == 0) -4f else 4f
                dock.down(180f, time)
                for (at in 1..30) dock.move(180f + way * at, time + at * 4)
                dock.up(180f + way * 30, time + 121)
                time += 1_000
                // Half of the time also pulled up a little, and it springs back.
                if (round % 4 < 2) {
                    dock.canOpen = true
                    dock.down(180f, time, 40f)
                    for (at in 1..20) dock.move(180f, time + at * 4, 40f - at * 5)
                    dock.cancel()
                }
                var frame = time * 1_000_000
                while (dock.frame(frame)) frame += 16_666_667
            }
        }
        assertEquals("moving", counting, moving)
        // Robolectric itself may make objects when Android's own functions are called, so those are counted for the same number of calls alone.
        val paint = android.graphics.Paint()
        val area = android.graphics.RectF(0f, 0f, 44f, 44f)
        val picture = createBitmap(96, 90)
        val androids = made { repeat(100) { repeat(40) { canvas.drawBitmap(picture, null, area, paint) } } }
        val drawing = made { repeat(100) { dock.draw(canvas) } }
        dock.down(180f, time, 40f)
        dock.move(180f, time + 10, -60f)
        assertTrue("it's bent", dock.bend > 0f)
        val vertices = FloatArray(49 * 4)
        val bends = made { repeat(100) { canvas.drawBitmapMesh(picture, 48, 1, vertices, 0, null, 0, paint) } }
        val bent = made { repeat(100) { dock.draw(canvas) } }
        assertTrue("bent it makes $bent bytes in 100 frames, Android's own calls $androids and $bends", bent <= androids + bends + counting)
        assertTrue("drawing makes $drawing bytes in 100 frames, Android's own calls $androids", drawing <= androids + counting)
    }
}
