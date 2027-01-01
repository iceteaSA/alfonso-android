@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.documents

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.LineColors
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.TextColors
import io.cortexkit.alfonso.bridge.TextStands
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Trouble
import io.cortexkit.alfonso.bridge.words.Ink
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

private const val CHANGED = "This file has changed since."

/** A file that the page of a call has named: at the line that was tapped, only to be read. */
class FilesOfCallsTest : ScreenTest() {
    private val ofCall = around.copy(isOfCall = true)

    @Composable
    private fun Shown(paper: Paper?, heard: MutableList<Any> = ArrayList()) =
        DocumentScreen(paper, null, ofCall, SampleFiles(), { heard += (it as? OnPaper.Document)?.what ?: it }, { heard += it })

    /** The lines from number 80 on, as the call has found them and after somebody has changed the file. */
    private val before = """
        }

        /// How high the water stands at a station
        /// now. The gauge answers every minute, so
        /// this is at most that old.
        ///
        /// Panics for a station without a gauge.
        #[must_use]
        pub fn tide_level(at: Station) -> Meters {
            let gauge = GAUGES.get(&at)
                .expect("a gauge");
            match gauge.last() {
                Some(reading) => reading.level,
                None => Meters::ZERO,
            }
        }

        impl Gauge {
            pub fn last(&self) -> Option<Reading> {
                self.readings.back().copied()
            }
        }

        #[cfg(test)]
        mod tests {
            use super::*;
    """.trimIndent().lines()

    private val after = """
        }

        /// The newest reading of a station, or
        /// nothing when its gauge is silent.
        pub fn newest(at: Station) -> Option<Reading> {
            GAUGES.get(&at)?.last()
        }

        impl Gauge {
            pub fn last(&self) -> Option<Reading> {
                self.readings.back().copied()
            }

            /// How many readings are kept
            pub fn kept(&self) -> usize {
                self.readings.len()
            }
        }

        impl Default for Gauge {
            fn default() -> Self {
                Self::with_room_for(1440)
            }
        }
    """.trimIndent().lines()

    private val keywords = Regex("""\b(pub|fn|let|match|impl|mod|use|for)\b""")

    /** Colors as the core gives them, for what these pictures show of them. */
    private fun colored(line: String): List<Styled> {
        fun ink(at: IntRange, ink: Ink) = Styled(Span(at.first.toLong(), at.last + 1L), Style.Ink(ink))
        if (line.trimStart().startsWith("///")) return listOf(ink(line.indices, Ink.Comment))
        val strings = Regex("\"[^\"]*\"").findAll(line).map { ink(it.range, Ink.String) }
        val functions = Regex("""(?<=fn )\w+""").findAll(line).map { ink(it.range, Ink.Function) }
        return (keywords.findAll(line).map { ink(it.range, Ink.Keyword) } + functions + strings).toList()
    }

    /** `gauge.rs` with 214 lines, of which these are the ones from 80 on. */
    private fun gauge(some: List<String>, line: Long? = 88, hasChanged: Boolean = false, count: Long = 214, folder: String = "crates/harbor/src", name: String = "gauge.rs"): Paper {
        val all = (1..count).map { number -> some.getOrNull((number - 80).toInt()) ?: "// $number" }
        val paper = lines(name, all, line = line, inks = listOf(TextColors.Lines(1, all.map { LineColors(colored(it)) })))
        val text = checkNotNull(paper.news.text)
        return paper.copy(news = paper.news.copy(folder = folder, text = text.copy(`is` = (text.`is` as TextStands.Lines).copy(hasChanged = hasChanged))))
    }

    @Test
    fun `the file opens at the line, which is marked`() = looks("file-of-call", Display.all, { comes() }) { Shown(gauge(before)) }

    @Test
    fun `a line that is no longer there`() = looks("file-of-call-changed", Display.all, { comes() }) { Shown(gauge(after, hasChanged = true)) }

    @Test
    fun `why a file can't be read, and what can be done then`() {
        for ((name, why, canPass) in listOf(Triple("gone", Trouble.Gone, false), Triple("away", Trouble.NotReachable, true), Triple("too-large", Trouble.TooLarge, false))) {
            val paper = paper(page("gauge.rs", State.Failed(why, canPass), null), offers = null).let { it.copy(news = it.news.copy(folder = "crates/harbor/src")) }
            looks("file-of-call-$name") { Shown(paper) }
        }
    }

    @Test
    fun `a name and a folder from the right`() = looks("file-of-call-from-the-right", before = { comes() }) {
        Shown(gauge(List(20) { "גאות גבוהה במזח ${it + 1}" }, line = 3, count = 20, folder = "מפות/תעלות", name = "נמל.txt"))
    }

    private fun AndroidComposeUiTest<*>.line(number: Int) = onNodeWithText("Line $number, ", substring = true).fetchSemanticsNode().boundsInRoot

    @Test
    fun `the line stands about a third below the top and stays marked`() = screen({ Shown(gauge(before)) }) {
        comes()
        val top = onNodeWithContentDescription("Back").fetchSemanticsNode().boundsInRoot.bottom
        val whole = onRoot().fetchSemanticsNode().boundsInRoot
        val line = line(88)
        val share = (line.top - top) / (whole.bottom - top)
        assertTrue("$share of the page is above it", share in 0.25f..0.42f)
        fun ground(of: androidx.compose.ui.geometry.Rect) = colorAt(350, (of.center.y / 3).toInt())
        val marked = ground(line)
        assertTrue("it has a ground of its own", marked != ground(line(89)))
        mainClock.advanceTimeBy(60_000)
        waitForIdle()
        assertEquals("also after a minute", marked, ground(line(88)))
    }

    @Test
    fun `at the beginning, at the end and in a file that is shorter now the line is in sight, too`() {
        for ((line, count) in listOf(1L to 214L, 2L to 214L, 214L to 214L, 5L to 5L)) screen({ Shown(gauge(before, line = line, count = count, hasChanged = count == 5L)) }) {
            comes()
            val whole = onRoot().fetchSemanticsNode().boundsInRoot
            val its = onNodeWithText("Line $line, // $line").fetchSemanticsNode().boundsInRoot
            assertTrue("$line of $count: $its", its.height > 0 && its.bottom <= whole.bottom)
            onNodeWithContentDescription("crates/harbor/src · $count lines", substring = true).assertExists()
        }
    }

    @Test
    fun `without a line the file begins at its top and nothing is marked`() = screen({ Shown(gauge(before, line = null)) }) {
        comes()
        onNodeWithText("Line 1, // 1").assertExists()
        onNodeWithText(CHANGED).assertDoesNotExist()
        assertEquals(colorAt(350, (line(3).center.y / 3).toInt()), colorAt(350, (line(4).center.y / 3).toInt()))
    }

    @Test
    fun `the note is there only when the core says so, and it doesn't scroll away`() {
        screen({ Shown(gauge(before)) }) {
            comes()
            onNodeWithText(CHANGED).assertDoesNotExist()
        }
        screen({ Shown(gauge(after, hasChanged = true)) }) {
            comes()
            val at = onNodeWithText(CHANGED).fetchSemanticsNode().boundsInRoot
            onRoot().performTouchInput { swipeUp(bottom - 100, top + 600, 100) }
            waitForIdle()
            assertEquals(at, onNodeWithText(CHANGED).fetchSemanticsNode().boundsInRoot)
        }
    }

    @Test
    fun `the way back is an arrow, and nothing on the page does anything with the file`() {
        val heard = ArrayList<Any>()
        screen({ Shown(gauge(before), heard) }) {
            comes()
            for (other in listOf("Share", "More", "Close")) onNodeWithContentDescription(other).assertDoesNotExist()
            onNodeWithText("Add a note on the whole document").assertDoesNotExist()
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf<Any>(ToPaper.Close), heard)
        }
        // Before anything has come of it the page looks the same.
        screen({ Shown(null) }) { onNodeWithContentDescription("Back").assertExists() }
    }
}
