@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.written

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.runtime.Composable
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.words.Ink
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.ReadingWords
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The work for a file, counted and not timed: a long one must not cost more than a short one. */
class FileListTest : ScreenTest() {
    private val counts = Counts()

    @After
    fun countsNothing() {
        Counts.now = null
    }

    private fun file(count: Int) = SourceLines().apply { put(List(count) { it + 1L to SourceLine("value_$it = high_water(day=$it)") }) }

    /** Other threads measure, and nothing says when they are done. */
    private fun AndroidComposeUiTest<ComponentActivity>.settles() = repeat(6) {
        Thread.sleep(100)
        waitForIdle()
    }

    @Composable
    private fun Shown(lines: SourceLines, count: Long, needs: (Long) -> Unit = {}) = FileList(lines, 1..count, rememberFilePlace("file"), PaddingValues(0.dp), needs)

    @Test
    fun `a file of 90,000 lines measures as many of them as one of 300`() {
        val laid = listOf(300, 90_000).map { count ->
            val lines = file(count)
            counts.reset()
            Counts.now = counts
            screen({ Shown(lines, count.toLong()) }) { settles() }
            Counts.now = null
            counts.lay.get()
        }
        assertEquals(laid[0], laid[1])
        assertTrue("${laid[1]} lines measured", laid[1] in 30..200)
    }

    @Test
    fun `colors that come later measure nothing, and one new line measures one`() {
        val lines = file(299)
        Counts.now = counts
        screen({ Shown(lines, 300) }) {
            settles()
            counts.reset()
            runOnUiThread { lines.color(List(20) { it + 1L to listOf(Styled(Span(0, 5), Style.Ink(Ink.Keyword))) }) }
            settles()
            assertEquals("for colors", 0, counts.lay.get())
            runOnUiThread { lines.put(listOf(5L to SourceLine("another = 1"))) }
            settles()
            assertEquals("for one line", 1, counts.lay.get())
        }
    }

    @Test
    fun `a long press marks a word of a line, and the page gets the number of the line`() {
        val lines = file(40)
        val heard = ArrayList<Pair<Spot, Spot>>()
        lateinit var on: WordsOnPage
        screen({
            on = rememberWordsOnPage(bar = MarkBar(inFront = listOf(MarkBar.Own(ReadingWords.line(1)) { from, to, _ -> heard += from to to })))
            FileList(lines, 1..40L, rememberFilePlace("file"), PaddingValues(0.dp), {}, on = on)
        }) {
            onNodeWithText("Line 3, value_2 = high_water(day=2)").performTouchInput { longClick(center.copy(x = 80 * density)) }
            waitForIdle()
            assertEquals("value_2", on.marking.words())
            assertEquals(Spot(3, 0, 0) to Spot(3, 0, 7), on.marking.from to on.marking.to)
            runOnUiThread { on.marking.all() }
            assertEquals(40, on.marking.words().lines().size)
        }
    }

    @Test
    fun `in a card a long press marks a word, too, and one beside all words leaves nothing that a tap would have to end`() {
        val lines = SourceLines().apply { put(listOf(1L to SourceLine("tide = 4"), 2L to SourceLine("   "))) }
        var taps = 0
        lateinit var on: WordsOnPage
        screen({
            on = rememberWordsOnPage()
            val its = rememberLinesInCard("card", lines)
            BringsLines(its, 1..2L) {}
            Column { for (number in 1..2L) LineInCard(its, number, on, isFirst = number == 1L, isLast = number == 2L, onTap = { taps += 1 }) }
        }) {
            settles()
            onRoot().performTouchInput { longClick(Offset(30 * density, 40 * density)) }
            waitForIdle()
            assertNull("no word", MarkingOnScreen.now)
            onNodeWithText("tide = 4").performTouchInput { click() }
            assertEquals(1, taps)
            onNodeWithText("tide = 4").performTouchInput { longClick(center.copy(x = 25 * density)) }
            waitForIdle()
            assertEquals("tide", on.marking.words())
            assertEquals("the long press itself is no tap", 1, taps)
            repeat(2) { onNodeWithText("tide = 4").performTouchInput { click() } }
            assertEquals("the first tap only ends the marking", 2, taps)
        }
    }

    @Test
    fun `what lies far behind is given back`() {
        val lines = file(90_000)
        screen({ Shown(lines, 90_000) }) {
            repeat(60) { onRoot().performTouchInput { swipeUp(bottom - 60, top + 60, 20) } }
            waitForIdle()
            assertTrue("${lines.held} lines are held", lines.held in 30..1_200)
        }
    }
}
