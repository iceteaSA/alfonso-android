package io.cortexkit.alfonso.chat

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.chat.Edge
import io.cortexkit.alfonso.bridge.chat.Opens
import io.cortexkit.alfonso.bridge.chat.Place
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Window
import io.cortexkit.alfonso.bridge.outbox.ForNow
import io.cortexkit.alfonso.bridge.outbox.NotBack
import io.cortexkit.alfonso.bridge.outbox.State
import io.cortexkit.alfonso.bridge.outbox.WaitsFor
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** The page never moves by itself under somebody who reads, and does no more work than there is. */
@OptIn(ExperimentalTestApi::class)
class CalmTest : ScreenTest() {
    @Before
    fun beginsAnew() = LastChat.forget()

    @After
    fun countsNothing() {
        Counts.now = null
    }

    private fun many(count: Int, first: Int = 1): List<Row> = List(count) {
        val at = first + it
        if (at % 3 == 0) me("r$at", "Question $at about the harbour walk.") else said("r$at", "Answer $at. The upper path stays dry at every tide, and it’s level apart from one short ramp at the lookout.")
    }

    /** How far from the top of the screen these words stand, in pixels. Null when they aren't there. */
    private fun AndroidComposeUiTest<ComponentActivity>.top(words: String): Float? {
        val all = onAllNodes(SemanticsMatcher(words) { node -> node.config.getOrNull(SemanticsProperties.Text)?.any { words in it.text } == true }, useUnmergedTree = true).fetchSemanticsNodes()
        return all.firstOrNull()?.takeIf { it.layoutInfo.isPlaced }?.positionInRoot?.y
    }

    private fun AndroidComposeUiTest<ComponentActivity>.drags(by: Float) {
        onRoot().performTouchInput {
            down(Offset(centerX, centerY))
            repeat(10) { moveBy(Offset(0f, by / 10)) }
            advanceEventTime(200)
            up()
        }
        waitForIdle()
    }

    private val answer = "The upper path stays dry at every tide. ".repeat(8)

    private fun live(words: Int): Row = said("live", answer.repeat(3).split(" ").take(words).joinToString(" "), bubble = false, flow = growing(0))

    @Test
    fun `whoever is at the end stays there while words come in`() {
        var page by mutableStateOf(Shown(many(30) + live(5) + now()))
        screen({ Chat(page) }) {
            val end = top("Working")
            for (words in 6..90) {
                page = Shown(many(30).let { page.rows.dropLast(2) } + live(words) + now())
                waitForIdle()
                assertEquals("after $words words", end, top("Working"))
            }
        }
    }

    /** Whoever reads there needs no alert for what comes in. For everybody else it would be lost. */
    @Test
    fun `it says whether the newest message is in sight`() {
        val heard = ArrayList<Boolean>()
        var page by mutableStateOf<Shown?>(Shown(many(30)))
        screen({ page.let { if (it != null) Chat(it, onNewest = { isThere -> heard += isThere }) } }) {
            assertEquals(true, heard.last())
            page = Shown(many(31))
            waitForIdle()
            assertEquals("one more comes in, and the page stays at the end", true, heard.last())
            drags(400f)
            assertEquals("scrolled up", false, heard.last())
            page = Shown(many(32))
            waitForIdle()
            assertEquals("what comes in below isn't seen", false, heard.last())
            repeat(3) { drags(-900f) }
            assertEquals("back at the end", true, heard.last())
            page = Shown(many(32), facts.copy(below = Edge.More))
            waitForIdle()
            assertEquals("there's more than the page has", false, heard.last())
            page = Shown(many(32))
            waitForIdle()
            assertEquals(true, heard.last())
            onNodeWithContentDescription("Chat detail").performTouchInput { click() }
            waitForIdle()
            assertEquals("a sheet lies over it", false, heard.last())
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertEquals(true, heard.last())
            page = null
            waitForIdle()
            assertEquals("the chat has gone", false, heard.last())
        }
    }

    @Test
    fun `whoever stands higher sees nothing move`() {
        var page by mutableStateOf(Shown(many(30) + live(40) + now()))
        fun others() = page.rows.filter { it.key != "live" && it.key != "now" }
        screen({ Chat(page) }) {
            for (by in listOf(120f, 160f, 400f)) {
                drags(by)
                val before = top("Answer 28.")
                assertTrue(before != null)
                for (words in 41..75) {
                    page = Shown(others() + live(words) + now())
                    waitForIdle()
                    assertEquals("$by, after $words words", before!!, top("Answer 28.")!!, 1f)
                }
                page = Shown(others() + live(40) + now())
                waitForIdle()
                page = Shown(others() + live(40) + me("own$by", "Another one.") + now())
                waitForIdle()
                assertEquals("$by, another row", before!!, top("Answer 28.")!!, 1f)
            }
        }
    }

    @Test
    fun `whoever has just sent something sees it, wherever they were reading`() {
        val old = mine("old", "This one waits since the morning.", State.Waiting(WaitsFor.Refusal(ForNow.VaultNotOpen, null, null), 0, false))
        var page by mutableStateOf(Shown(many(30) + old))
        screen({ Chat(page) }) {
            drags(400f)
            val before = top("Answer 28.")
            assertTrue(before != null)
            page = Shown(many(30) + old + said("late", "One more thing about the tide."))
            waitForIdle()
            assertEquals("what waited before", before!!, top("Answer 28.")!!, 1f)
            page = Shown(page.rows + mine("new", "Then we take the upper path.", State.OnItsWay))
            waitForIdle()
            val seen = top("Then we take the upper path.")
            assertTrue("$seen", seen != null && seen > 0 && seen < onRoot().fetchSemanticsNode().size.height)
        }
    }

    @Test
    fun `a changed waiting strip keeps the reader's place`() {
        val rows = many(30)
        fun page(by: ForNow) = Shown(rows + mine("held", "Send the map to print.", State.Waiting(WaitsFor.Refusal(by, null, null), 0, false)))
        var shown by mutableStateOf(page(ForNow.VaultNotOpen))
        screen({ Chat(shown) }, io.cortexkit.alfonso.ui.checks.Display.Small) {
            drags(190f)
            val before = top("Answer 28.")
            assertTrue(before != null)
            shown = page(ForNow.Restoring(NotBack.NeedsFolder, "/home/mila/meadow/brochures/harbour-walk"))
            waitForIdle()
            assertEquals(before!!, top("Answer 28.")!!, 1f)
        }
    }

    @Test
    fun `one more word composes nothing, and measures one block`() {
        for (count in listOf(100, 10_000)) {
            LastChat.forget()
            var page by mutableStateOf(Shown(many(count) + live(12) + now()))
            val counts = Counts()
            Counts.now = counts
            screen({ Chat(page) }) {
                counts.reset()
                page = Shown(page.rows.dropLast(2) + live(13) + now())
                waitForIdle()
                assertEquals("blocks measured", 1, counts.blocks.get())
                assertTrue("${counts.composed} pieces", counts.composed <= 2)
            }
        }
    }

    @Test
    fun `it opens where the core says`() {
        val rows = many(60)
        screen({ Chat(Shown(rows, opens = Opens(Place.Row("r20", 300), false))) }) {
            assertEquals(null, top("Answer 59."))
            assertTrue("${top("Answer 20.")}", top("Answer 20.")!! in 300f..800f)
        }
    }

    @Test
    fun `chat language makes new layouts without moving the reader`() {
        val rows = many(60)
        var page by mutableStateOf(Shown(rows, opens = Opens(Place.Row("r20", 300), false)))
        val counts = Counts().also { Counts.now = it }
        screen({ Chat(page) }) {
            val before = checkNotNull(top("Answer 20."))
            counts.reset()
            // The chat catalog is English-only. Change the drawing key while leaving every word the same.
            page = Shown(rows.map { it.copy(language = "de") })
            waitForIdle()
            assertTrue("unchanged text gets a new layout", counts.blocks.get() > 0)
            assertEquals(before, checkNotNull(top("Answer 20.")), 1f)
            assertEquals(null, top("Answer 59."))
        }
    }

    /** Older ones of the same day take its line along, and those of the day before leave it where it is. The person sees neither. */
    @Test
    fun `the line of a day goes up with older messages, and what somebody reads stays`() {
        val day = 24 * 3_600_000L
        for (away in listOf(0L, day)) {
            LastChat.forget()
            val rows = many(20, first = 100).map { it at now }
            var page by mutableStateOf(Shown(rows, facts.copy(above = Edge.More)))
            screen({ Chat(page) }) {
                repeat(20) { if (top("Today") == null) drags(300f) }
                assertTrue("the line of the day is in sight", top("Today") != null)
                val before = top("Answer 100.")
                page = Shown(many(99).map { it at now - away } + rows)
                waitForIdle()
                assertEquals("$away", before!!, top("Answer 100.")!!, 1f)
                assertEquals("$away", away == day, top("Today") != null)
            }
        }
    }

    /** The core gives back what it was told, and it knows nothing of the line that stands above the row. */
    @Test
    fun `whoever has left at the line of a day comes back to the same place`() {
        val rows = many(20, first = 100).map { it at now }
        var last: Window? = null
        var place: Float? = null
        screen({ Chat(Shown(rows), does = { does -> ((does as? OnChatPage.Chat)?.what as? OnChat.Sees)?.let { last = it.window } }) }) {
            repeat(20) { if (top("Today") == null) drags(300f) }
            place = top("Answer 100.")
        }
        val seen = checkNotNull(last)
        assertEquals("r100", seen.first)
        LastChat.forget()
        screen({ Chat(Shown(rows, opens = Opens(Place.Row(seen.first, seen.offset), hasNewsBelow = false))) }) { assertEquals(place!!, top("Answer 100.")!!, 1f) }
    }

    @Test
    fun `older messages above move nothing`() {
        var page by mutableStateOf(Shown(many(20, first = 100)))
        screen({ Chat(page) }) {
            repeat(20) { if (top("Answer 104.") == null) drags(300f) }
            val before = top("Answer 104.")
            assertTrue(before != null)
            page = Shown(many(99) + page.rows)
            waitForIdle()
            assertEquals(before, top("Answer 104."))
        }
    }
}
