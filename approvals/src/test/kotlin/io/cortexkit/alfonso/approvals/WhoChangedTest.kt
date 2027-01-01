package io.cortexkit.alfonso.approvals

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.approval.Allow
import io.cortexkit.alfonso.bridge.approval.Author
import io.cortexkit.alfonso.bridge.approval.ChangedBy
import io.cortexkit.alfonso.bridge.approval.Fonso
import io.cortexkit.alfonso.bridge.approval.Line
import io.cortexkit.alfonso.bridge.approval.NoDoes
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Tap
import io.cortexkit.alfonso.bridge.approval.Version
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Who changed a setting, below its values, and what a no does to a project's own file. */
@OptIn(ExperimentalTestApi::class)
class WhoChangedTest : AllowingTest() {
    private val displays = listOf(Display.Light, Display.Dark, Display.Large)

    @Composable
    private fun Shown(page: Page, does: (OnApproval) -> Unit = {}) =
        ApprovalScreen(page, null, juniperFace, Means.Fingerprint, { Face("$it.png", null) }, does, {}, fixtureWords(page))

    /** At the end of the page, because with the largest letters the names stand below the first screen. */
    private fun looks(name: String, page: Page) = looks("settings-$name", displays, before = { toTheEnd() }) { Shown(page) }

    private fun AndroidComposeUiTest<ComponentActivity>.toTheEnd() {
        draw()
        repeat(6) {
            onRoot().performTouchInput { swipeUp(startY = height * 0.4f, endY = height * 0.15f) }
            waitForIdle()
        }
        draw()
    }

    @Test fun `one Fonso`() = looks("by-one", changedSetting(cedar))
    @Test fun `a command, with a long text about it`() = looks("by-command", changedSetting(mapleAtLength))
    @Test fun `two, and somebody else`() = looks("by-two", changedSetting(cedarAndMaple))
    @Test fun `a worker`() = looks("by-worker", changedSetting(aWorker))
    @Test fun `a quick session`() = looks("by-quick", changedSetting(aQuickSession))
    @Test fun `nobody is known`() = looks("by-unknown", changedSetting(nobodyKnown))
    @Test fun `two that this phone doesn't know`() = looks("by-not-known-here", changedSetting(notKnownHere))
    @Test fun `somebody that this phone doesn't know asks`() = looks("asker-not-known-here", listOf(Display.Light, Display.Large)) { Shown(siteForUnknown) }
    @Test fun `the file of a project`() = looks("project", changedSetting(cedar, NoDoes.LeavesTheFile))

    @Test
    fun `declining without a file action never promises to undo a change`() {
        val page = changedSetting(cedar, NoDoes.NotSaid)
        for (display in listOf(Display.Light, Display.Large, Display.Small)) {
            val heard = ArrayList<OnApproval>()
            screen({ Shown(page, heard::add) }, display) {
                draw()
                onNodeWithText("Undo the change", substring = true).assertDoesNotExist()
                onNodeWithText("Don’t use the new settings").assertIsDisplayed().performTouchInput { click() }
                assertEquals(listOf<OnApproval>(OnApproval.Tap(Tap(page.version, page.choices, "decline"))), heard)
            }
        }
    }

    /** Several long ones, so that the last can't be on the first screen. */
    private val many = ChangedBy(mapleAtLength.authors + mapleAtLength.authors + cedar.authors, others = true)

    @Test
    fun `who changed it has to be seen before the yes, and the no never waits`() {
        val heard = ArrayList<OnApproval>()
        val page = changedSetting(many, NoDoes.LeavesTheFile)
        screen({ Shown(page, heard::add) }) {
            draw()
            onNodeWithText("Use the new settings", substring = true).assertDoesNotExist()
            onNodeWithText("If you keep the approved ones", substring = true).assertIsDisplayed()
            onNodeWithText("Keep the approved ones").performTouchInput { click() }
            assertEquals(listOf<OnApproval>(OnApproval.Tap(Tap(page.version, page.choices, "decline"))), heard)
            scrollsToAllow()
            onNodeWithText("A person or another program changed it, too.").assertIsDisplayed()
            onNodeWithText("Use the new settings", substring = true).performTouchInput { click() }
            assertEquals(OnApproval.Allow(Allow(page.version, "approve", emptyList())), heard.last())
        }
    }

    @Test
    fun `what a no does stands right above the buttons`() {
        for (display in listOf(Display.Light, Display.Large, Display.Small)) screen({ Shown(changedSetting(cedar, NoDoes.LeavesTheFile)) }, display) {
            toTheEnd()
            val note = onNodeWithText("If you keep the approved ones", substring = true).assertIsDisplayed().fetchSemanticsNode().boundsInRoot
            val yes = onNodeWithText("Use the new settings", substring = true).assertIsDisplayed().fetchSemanticsNode().boundsInRoot
            assertTrue("$display: $note, $yes", yes.top - note.bottom in 0f..24f * Display.PIXELS)
            onNodeWithText("Keep the approved ones").assertIsDisplayed()
        }
    }

    @Test
    fun `names that come while the card is open move neither what is read nor the buttons`() {
        var page by mutableStateOf(changedSetting(null))
        screen({ Shown(page) }) {
            draw()
            fun places() = listOf("Longest output of a command", "Approve", "Undo the change").map { onNodeWithText(it, useUnmergedTree = true) }
                .plus(onNodeWithContentDescription("Before: 100 lines. After: 200 lines."))
                .map { it.assertIsDisplayed().fetchSemanticsNode().boundsInRoot }
            val before = places()
            page = changedSetting(cedar).copy(version = Version(2), line = Line.Changed)
            waitForIdle()
            draw()
            onNodeWithText("The request changed", substring = true).assertIsDisplayed()
            onNodeWithText("Changed by Cedar").assertIsDisplayed()
            assertEquals(before, places())
        }
    }

    @Test
    fun `somebody new has to be seen, and a name that the phone learns later doesn't`() {
        var page by mutableStateOf(changedSetting(null))
        screen({ Shown(page) }) {
            draw()
            onNodeWithText("Approve").assertIsDisplayed()
            page = changedSetting(many).copy(version = Version(2), line = Line.Changed)
            waitForIdle()
            draw()
            onNodeWithText("Approve").assertDoesNotExist()
            scrollsToAllow()
            repeat(3) {
                onRoot().performTouchInput { swipe(center, center.copy(y = center.y * 1.6f)) }
                waitForIdle()
            }
            draw()
            page = page.copy(signed = page.signed!!.copy(changes = page.signed!!.changes.map { row -> row.copy(changedBy = ChangedBy(many.authors.map(::renamed), many.others)) }))
            waitForIdle()
            draw()
            onNodeWithText("Approve").assertIsDisplayed()
        }
    }

    private fun renamed(author: Author) = author.copy(who = Who.Fonso(Fonso((author.who as Who.Fonso).fonso.id, "Robin", needsId = false)))
}
