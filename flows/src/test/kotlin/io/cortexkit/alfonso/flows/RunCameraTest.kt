package io.cortexkit.alfonso.flows

import androidx.compose.runtime.MonotonicFrameClock
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import kotlin.math.abs
import kotlin.random.Random
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import io.cortexkit.alfonso.bridge.run.Rect as CardBounds

/** Where the picture stands. Only numbers, and Android is there for reading the cases alone. */
@RunWith(RobolectricTestRunner::class)
class RunCameraTest {
    private val screen = Size(360f, 640f)
    private fun room(name: String, size: Size = screen) = Runs[name].picture.let { Room(size, 48f, Size(it.width, it.height)) }

    /** The same two rules stand in `rust/phone-run`, whose test writes its answers into `for-kotlin.json`. */
    @Test
    fun `it moves as far as Rust says, and offers what's running when Rust does`() {
        assertTrue(Runs.moves.size >= 40)
        for ((at, one) in Runs.moves.withIndex()) {
            val moved = one.after.movedSince(one.before, Offset(one.middle.x, one.middle.y))
            assertEquals("case $at", one.moved.x, moved.x, 0.01f)
            assertEquals("case $at", one.moved.y, moved.y, 0.01f)
            val sees = one.sees.run { Rect(left, top, left + width, top + height) }
            assertEquals("case $at", one.offers, one.after.offersWhatsRunning(sees, one.scale))
        }
        assertTrue("some offer it and some don't", Runs.moves.any { it.offers } && Runs.moves.any { !it.offers })
    }

    @Test
    fun `a page opens at what runs, and never beside the picture`() {
        val run = Runs["campaign"].picture
        val room = room("campaign")
        val seen = room.seen(room.opens(run))
        val runs = run.whatsRunning.first()
        assertTrue("$runs in $seen", runs.y > seen.top + 84 && runs.y < seen.top + 0.5f * seen.height)
        assertTrue(!run.offersWhatsRunning(seen, 1f))
        // A small one stands whole on the screen, with its beginning at the top.
        val small = room("consult", Size(360f, 700f))
        assertEquals(-20f, small.seen(small.opens(Runs["consult"].picture)).top, 0.01f)
    }

    @Test
    fun `everything at once is everything`() {
        for (name in listOf("consult", "campaign", "sixty", "states")) {
            val picture = Runs[name].picture
            val room = room(name)
            val all = room.turned(room.opens(picture), Offset(180f, 300f))
            val seen = room.seen(if (room.whole < 1f) all else room.opens(picture))
            assertTrue("$name $seen", seen.left <= 0f && seen.top <= 0f && seen.right >= picture.width && seen.bottom >= picture.height)
        }
    }

    @Test
    fun `a double tap leads to everything and back to where it was tapped`() {
        val picture = Runs["campaign"].picture
        val room = room("campaign")
        val all = room.turned(room.opens(picture), Offset(100f, 100f))
        assertEquals(room.whole, all.scale, 0.001f)
        val last = picture.cards.last().place
        val tapped = Offset(180f, 320f) + (Offset(last.left + last.width / 2, last.top) - all.middle) * all.scale
        val near = room.turned(all, tapped)
        assertEquals(1f, near.scale, 0.001f)
        assertTrue(room.seen(near).run { last.top > top && last.top + last.height < bottom })
    }

    /** What lies between two fingers stays there, and no way of moving leads away from the picture. */
    @Test
    fun `two fingers hold what is between them`() {
        val random = Random(7)
        for (name in listOf("consult", "campaign", "sixty")) {
            val room = room(name)
            var camera = room.opens(Runs[name].picture)
            repeat(500) {
                val around = Offset(random.nextFloat() * 360, random.nextFloat() * 640)
                val by = 0.8f + random.nextFloat() * 0.5f
                val moved = Offset(random.nextFloat() * 80 - 40, random.nextFloat() * 80 - 40)
                val before = room.inPicture(around, camera)
                val new = room.pinched(camera, by, around, moved)
                assertTrue(new.scale in room.whole - 0.001f..Room.LARGEST)
                val seen = room.seen(new)
                assertTrue("$seen", seen.right > 0 && seen.left < Runs[name].picture.width && seen.bottom > 0 && seen.top < Runs[name].picture.height)
                val isFree = abs(new.middle.x - (before.x - (around.x + moved.x - 180) / new.scale)) < 0.01f && abs(new.middle.y - (before.y - (around.y + moved.y - 320) / new.scale)) < 0.01f
                if (isFree) assertTrue((room.inPicture(around + moved, new) - before).getDistance() < 0.1f)
                camera = new
            }
        }
    }

    @Test
    fun `what a new answer has pushed over an edge isn't torn back`() {
        val room = room("campaign")
        val over = Camera(Offset(177f, -500f), 1f)
        assertEquals(over, room.held(over, over))
        val back = room.held(over.copy(middle = Offset(177f, -400f)), over)
        assertEquals(-400f, back.middle.y, 0f)
        assertEquals("not further away", -500f, room.held(over.copy(middle = Offset(177f, -600f)), over).middle.y, 0f)
    }

    @Test
    fun `a tap finds the card that is drawn while the layout changes`() {
        val picture = Runs["consult"].picture
        val (anchor, first, second) = picture.cards.take(3)
        val left = CardBounds(20f, 210f, 120f, 80f)
        val right = left.copy(left = 240f)
        val before = picture.copy(
            width = 380f, height = 640f, grounds = emptyList(), lines = emptyList(),
            cards = listOf(anchor.copy(place = CardBounds(130f, 280f, 120f, 80f)), first.copy(place = left), second.copy(place = right)),
        )
        val after = before.copy(cards = listOf(before.cards[0], first.copy(place = right), second.copy(place = left)))
        val hand = RunHand(Camera(Offset(190f, 320f), 1f))
        hand.hasRoom(Size(380f, 640f), 0f)
        val point = Offset(80f, 250f)
        val frames = object : MonotonicFrameClock {
            var time = 0L
            override suspend fun <R> withFrameNanos(onFrame: (Long) -> R): R {
                if (time == 0L) {
                    val card = hand.at(point)?.let { hand.run?.picture?.cards?.get(it) }
                    assertEquals("The tap should pick the card still drawn on the left", first.id, card?.id)
                }
                time += 16_000_000
                return onFrame(time)
            }
        }
        val letters = RunLetters(RuntimeEnvironment.getApplication())
        runBlocking(frames) {
            hand.shows(LaidRun.of(before, letters, null, 0))
            hand.shows(LaidRun.of(after, letters, hand.run, 0))
        }
        assertTrue("The layout changed on the frame clock", frames.time > 0)
        assertEquals(second.id, hand.at(point)?.let { after.cards[it].id })
    }

    @Test
    fun `a run without a step has no room to move in`() {
        val room = Room(screen, 48f, Size.Zero)
        assertEquals(1f, room.whole, 0f)
        room.held(Camera(Offset(10f, 10f), 1f))
    }
}
