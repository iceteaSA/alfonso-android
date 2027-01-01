@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.step

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.chat.DetailState
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.StepPage
import io.cortexkit.alfonso.bridge.display.CallFile
import io.cortexkit.alfonso.bridge.display.InFile
import io.cortexkit.alfonso.bridge.display.MatchGroup
import io.cortexkit.alfonso.bridge.display.Matches
import io.cortexkit.alfonso.bridge.display.NumberedLine
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.display.PageCard
import io.cortexkit.alfonso.bridge.display.Part
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Spot
import io.cortexkit.alfonso.bridge.display.StateRow
import io.cortexkit.alfonso.bridge.display.Width
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

private const val SRC = "crates/harbor/src"

/** The files that the page of a call names: how they stand there, and what opens them. */
class FilesOfCallsTest : ScreenTest() {
    @Composable
    private fun Shown(step: ShownStep, goes: (ToStep) -> Unit = {}) {
        Page(own("Juniper"), {}, own("Leave")) {}
        StepScreen(step, AroundStep(), {}, goes)
    }

    private fun file(name: String, folder: String, spot: Spot? = null) = Opens.File(CallFile("/work/$folder/$name", "a computer", name, folder), spot)

    /** What a search has found in a file, as the core sends it. @property opens false while the file can't be read. */
    private fun found(name: String, folder: String, word: String, vararg lines: Pair<Long, String>, opens: Boolean = true): MatchGroup {
        val its = lines.map { (number, text) ->
            val at = text.indexOf(word).toLong()
            NumberedLine(number, text, listOf(at to at + word.length), if (opens) Spot(number, text) else null)
        }
        return MatchGroup(name, "", if (opens) file(name, folder, its.first().spot) else null, InFile(folder, its.size.toLong()), its)
    }

    private fun call(title: String, vararg shows: Shows, detail: String = "") = Samples.shown(
        Samples.step(
            Samples.row(title, detail, took = "41 ms", sign = Sign.Search), First.Nothing, page = StepPage.Card(PageCard(shows.map { Part(null, Width.Whole, it) })), detail = DetailState.None, place = 82L to 139L,
        ),
    )

    private val gauge = found(
        "gauge.rs", SRC, "tide_level", 12L to "use crate::tides::{tide_level, Station};", 88L to "pub fn tide_level(at: Station) -> Meters {", 131L to "    let now = tide_level(station);",
    )

    private fun search(vararg groups: MatchGroup) = call("Searched for “tide_level”", Shows.Matches(Matches(groups.toList(), null, null, 0)))

    private val search = search(gauge, found("report.rs", SRC, "tide_level", 40L to "if tide_level(pier) > limit {", 41L to "    warn(\"High water at the pier: \", tide_level(pier));"))

    private fun rows(vararg rows: StateRow) = Shows.Rows(rows.toList(), 0)
    private fun named(name: String, folder: String, opens: Boolean = true) = StateRow(name, folder, null, if (opens) file(name, folder) else null, isFile = true)
    private fun symbol(name: String, line: Long) = StateRow(name, "$line", null, file("gauge.rs", SRC, Spot(line, null)), isFile = false)

    private val zoom = call(
        "Read 2 symbols", rows(named("gauge.rs", SRC)), rows(symbol("tide_level", 88), symbol("Gauge", 97)), rows(named("report.rs", ""), named("Cargo.toml", "crates/harbor")),
    )

    @Test
    fun `a file has the button beside its name, and each line below it can be tapped`() = looks("file-in-call", Display.all) { Shown(search) }

    @Test
    fun `the rows of files and of what is in them`() = looks("file-in-rows", Display.all) { Shown(zoom) }

    /** The same pages while nothing can be read there: the names stand where they stood, without the buttons. */
    @Test
    fun `files that can't be read now are only named`() {
        val away = call(
            "Searched for “tide_level”", Shows.Matches(Matches(listOf(found("gauge.rs", SRC, "tide_level", 12L to "use crate::tides::{tide_level, Station};", opens = false)), null, null, 0)),
            rows(named("report.rs", SRC, opens = false)),
        )
        looks("file-in-call-away") { Shown(away) }
        val heard = ArrayList<ToStep>()
        screen({ Shown(away) { heard += it } }) {
            onNodeWithText("Open").assertDoesNotExist()
            val line = onNodeWithText("Line 12, use crate::tides::{tide_level, Station};")
            assertNull(line.fetchSemanticsNode().config.getOrNull(SemanticsActions.OnClick))
            line.performTouchInput { click() }
            assertEquals(emptyList<ToStep>(), heard)
        }
    }

    @Test
    fun `names and folders from the right read right`() = looks("file-in-call-from-the-right", listOf(Display.Light, Display.Large)) {
        Shown(call("Searched for “גאות”", Shows.Matches(Matches(listOf(found("נמל.txt", "מפות/תעלות", "גאות", 3L to "גאות גבוהה במזח")), null, null, 0)), rows(named("ميناء.txt", "خرائط/قنوات"))))
    }

    private fun AndroidComposeUiTest<*>.line(words: String) = onNodeWithText(words)

    @Test
    fun `a tap on a line opens the file there, and Open goes to the first line`() {
        val heard = ArrayList<ToStep>()
        screen({ Shown(search(gauge)) { heard += it } }) {
            // On the word that was found, which has a color behind it, and beside all words.
            line("Line 88, pub fn tide_level(at: Station) -> Meters {").performTouchInput { click(Offset(100.dp(), height / 2f)) }
            line("Line 131, let now = tide_level(station);").performTouchInput { click(Offset(width - 5f, height / 2f)) }
            onNodeWithContentDescription("Open, gauge.rs").performTouchInput { click() }
            assertEquals(listOf(88L, 131L, 12L), heard.map { ((it as ToStep.Thing).opens as Opens.File).spot?.line })
            val last = (heard.last() as ToStep.Thing).opens as Opens.File
            assertEquals("the core gets back what it has sent", gauge.opens, last)
            assertEquals("use crate::tides::{tide_level, Station};", last.spot?.found)
        }
    }

    /** In pixels: every display of these tests has three for each. */
    private fun Int.dp() = this * 3f

    @Test
    fun `a long press still marks the words and opens nothing`() {
        val heard = ArrayList<ToStep>()
        screen({ Shown(search(gauge)) { heard += it } }) {
            line("Line 88, pub fn tide_level(at: Station) -> Meters {").performTouchInput { longClick(Offset(100.dp(), height / 2f)) }
            waitForIdle()
            assertEquals(emptyList<ToStep>(), heard)
            // The next tap only ends the marking.
            line("Line 12, use crate::tides::{tide_level, Station};").performTouchInput { click() }
            waitForIdle()
            assertEquals(emptyList<ToStep>(), heard)
            line("Line 12, use crate::tides::{tide_level, Station};").performTouchInput { click() }
            assertEquals(1, heard.size)
        }
    }

    @Test
    fun `a row of a symbol opens its line, and TalkBack says of a line what a tap does`() {
        val heard = ArrayList<ToStep>()
        screen({ Shown(zoom) { heard += it } }) {
            onNodeWithText("Gauge", substring = false).performTouchInput { click() }
            onNodeWithContentDescription("Open, Cargo.toml").performTouchInput { click() }
        }
        val opened = heard.map { (it as ToStep.Thing).opens as Opens.File }
        assertEquals(listOf("/work/$SRC/gauge.rs" to 97L, "/work/crates/harbor/Cargo.toml" to null), opened.map { it.file.path to it.spot?.line })
        heard.clear()
        screen({ Shown(search(gauge)) { heard += it } }) {
            val line = line("Line 88, pub fn tide_level(at: Station) -> Meters {")
            assertEquals("Open", line.fetchSemanticsNode().config[SemanticsActions.OnClick].label)
            line.performSemanticsAction(SemanticsActions.OnClick)
            assertEquals(1, heard.size)
        }
    }

    /** The app keeps the sheet like this while a document lies over it. */
    @Test
    fun `after the way back the page stands where it stood`() {
        val many = search(*Array(12) { at -> found("gauge$at.rs", SRC, "tide", *Array(8) { (it + 1L) to "let tide$at$it = $it;" }) })
        var isCovered by mutableStateOf(false)
        screen({
            val waits = rememberSaveableStateHolder()
            if (!isCovered) waits.SaveableStateProvider("step") { StepScreen(many, AroundStep(), {}) {} }
        }) {
            onNode(hasScrollToIndexAction()).performScrollToIndex(40)
            waitForIdle()
            fun lines() = onAllNodesWithText("Line ", substring = true).fetchSemanticsNodes().map { it.config[androidx.compose.ui.semantics.SemanticsProperties.Text] to it.boundsInRoot.top }
            val before = lines()
            isCovered = true
            waitForIdle()
            isCovered = false
            waitForIdle()
            assertEquals(before, lines())
        }
    }
}
