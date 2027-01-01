@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.catalog

import androidx.activity.ComponentActivity
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.TouchInjectionScope
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertHasNoClickAction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import io.cortexkit.alfonso.bridge.approval.RowsId
import io.cortexkit.alfonso.bridge.features.Drawn
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.Changelog
import io.cortexkit.alfonso.bridge.install.ChangelogEntry
import io.cortexkit.alfonso.bridge.install.Changes
import io.cortexkit.alfonso.bridge.install.ChoicesVersion
import io.cortexkit.alfonso.bridge.install.Failure
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.Page
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.bridge.install.Text
import io.cortexkit.alfonso.bridge.install.Version
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The review of an installation or an update, the yes, and what comes after it. */
class InstallTest : ScreenTest() {
    private fun sheet(its: Page, text: Text? = null, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit = {
        val page = over(its).let { it.copy(text = text, words = installSampleWords(it.words, its)) }
        PackageScreen(page, Pictures(), fonsos, {}, {})
        InstallSheet(page, Pictures(), fonsos, Means.Fingerprint, { heard += it }, { heard += it })
    }

    private val lead = sheet(addPersona, installPersona)
    private val tidyUp = sheet(updateTidy, updateFlow)
    private val nothingNew = sheet(tapLinear, updateLinear)
    private val wider = sheet(updateLead, updatePersona, noYes = NoYes.AllowMoreAccess).copy(access = listOf(box(false)))

    private fun AndroidComposeUiTest<ComponentActivity>.scrollsTo(words: String) {
        mainClock.advanceTimeBy(1_000)
        onAllNodesWithScroll().performScrollToNode(hasText(words, substring = true))
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.opens(tab: String) {
        mainClock.advanceTimeBy(1_000)
        // A row of the review can have the same words.
        onNode(isSelectable() and hasText(tab)).performTouchInput { click() }
        waitForIdle()
    }




    /** The list of the sheet lies over the one of the page. */
    private fun AndroidComposeUiTest<ComponentActivity>.onAllNodesWithScroll() = onAllNodes(hasScrollToKeyAction()).onLast()





    // ---- What a tap does ----

    @Test
    fun `the yes names what was on the screen`() {
        val heard = ArrayList<Any>()
        screen(sheet(lead, heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Install, then verify it’s you").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf<Any>(OnCatalog.Yes(Drawn(Version(7), ChoicesVersion(3), "review-1", "d1")), OnCatalog.CloseSheet), heard)
        }
    }

    @Test
    fun `a review that comes while the finger is down isn't the one that is said yes to`() {
        val heard = ArrayList<Any>()
        var shown by mutableStateOf(lead)
        screen({ sheet(shown, heard = heard)() }) {
            mainClock.advanceTimeBy(1_000)
            val button = onNodeWithText("Install, then verify it’s you")
            button.performTouchInput { down(center) }
            shown = lead.copy(version = Version(8), review = installPersona.copy(id = "review-9", digest = "d9"))
            waitForIdle()
            button.performTouchInput { up() }
            waitForIdle()
            assertEquals(listOf<Any>(OnCatalog.Yes(Drawn(Version(7), ChoicesVersion(3), "review-1", "d1"))), heard)
        }
    }

    @Test
    fun `without a yes nothing can be installed`() {
        for (no in listOf(NoYes.Expired, NoYes.UpdateTheApp(1), NoYes.NotClear(1), NoYes.Hidden(1), NoYes.Incomplete(2), NoYes.NotWhatWasAsked, NoYes.ForAProposal, NoYes.TooLarge, NoYes.ReadingTicks, NoYes.AllowMoreAccess)) {
            val heard = ArrayList<Any>()
            screen(sheet(sheet(addPersona, installPersona, noYes = no), heard = heard)) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithText("Install, then verify it’s you").performTouchInput { click() }
                waitForIdle()
                assertTrue("$no: $heard", heard.none { it is OnCatalog.Yes })
            }
        }
    }

    @Test
    fun `the box for more access`() {
        val heard = ArrayList<Any>()
        screen(sheet(wider, heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            // The pale yes only leads to the box, also from the tab that has none.
            opens("Details")
            assertTrue(onAllNodesWithText("Allow more access for GitHub activity").fetchSemanticsNodes().isEmpty())
            onNodeWithText("Update, then verify it’s you").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Allow more access for GitHub activity").performTouchInput { click() }
            assertEquals(listOf<Any>(OnCatalog.TickAccess(Version(7), "@cortexkit/flow-github", true)), heard)
        }
    }

    @Test
    fun `what opens from the review`() {
        val heard = ArrayList<Any>()
        screen(sheet(tidyUp, heard = heard)) {
            opens("Details")
            for (words in listOf("Compare files", "Source code")) {
                scrollsTo(words)
                onNodeWithText(words).performTouchInput { click() }
            }
            assertEquals(listOf<Any>(OnCatalog.OpenFiles(Version(7), "@cortexkit/flow-board-tidy"), OnCatalog.OpenSource(Version(7), "@cortexkit/flow-board-tidy")), heard)
        }
    }

    @Test
    fun `a tick, and the sentences that it leads to`() {
        val heard = ArrayList<Any>()
        screen(sheet(ticked(wasRead = false), heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            opens("Details")
            draw()
            assertTrue("the sentences aren't in sight yet: $heard", heard.none { it is OnCatalog.RowsWereRead })
            scrollsTo("Moss")
            onNodeWithText("Moss").performTouchInput { click() }
            assertEquals(OnCatalog.Choose(Version(7), "fonsos", "agent_moss", true), heard.last { it !is OnCatalog.RowsWereRead })
            scrollsTo("You can approve before connecting")
            scrollsTo("On studio and home-pc")
            onAllNodesWithScroll().performTouchInput { swipeToEnd() }
            draw()
            assertEquals(OnCatalog.RowsWereRead(RowsId(5)), heard.last())
        }
    }

    private fun TouchInjectionScope.swipeToEnd() {
        swipe(Offset(centerX, height * 0.8f), Offset(centerX, height * 0.1f), 100)
    }

    @Test
    fun `nobody can say yes before the last sentence was in sight`() {
        val heard = ArrayList<Any>()
        screen(sheet(ticked(wasRead = false), heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            assertTrue(onAllNodes(hasText("Install") and hasClickAction()).fetchSemanticsNodes().isEmpty())
            draw()
            assertTrue("the first tab doesn't have them: $heard", heard.isEmpty())
            // The first press only opens the tab on which they stand.
            repeat(4) {
                onNodeWithText("Scroll down to allow").performTouchInput { click() }
                waitForIdle()
            }
            draw()
            waitForIdle()
            assertEquals(listOf<Any>(OnCatalog.RowsWereRead(RowsId(5))), heard)
        }
    }

    // ---- The two tabs ----

    private fun AndroidComposeUiTest<ComponentActivity>.isOn(tab: String) = onNode(isSelectable() and hasText(tab)).assertIsSelected()
    private fun AndroidComposeUiTest<ComponentActivity>.press(words: String) {
        onNode(hasText(words) and hasClickAction()).performTouchInput { click() }
        waitForIdle()
    }

    @Test
    fun `another tab changes nothing about the yes`() {
        for (its in listOf(reportNeedsTick, nothingNew, wider)) {
            val heard = ArrayList<Any>()
            screen(sheet(its, heard = heard)) {
                repeat(2) {
                    opens("Details")
                    opens("Changes")
                }
                assertEquals("a tab grants nothing, ticks nothing and asks for nothing", emptyList<Any>(), heard)
                opens("Details")
                onNodeWithText(yesWords(its)).performTouchInput { click() }
                waitForIdle()
                val drawn = its.review!!.let { Drawn(its.version, its.choices, it.id, it.digest) }
                assertEquals(if (its.canSayYes) listOf<Any>(OnCatalog.Yes(drawn)) else emptyList(), heard)
                isOn(if (its.canSayYes) "Details" else "Changes")
            }
        }
    }

    @Test
    fun `another review begins on its first tab, and a tick leaves the person where they are`() {
        val heard = ArrayList<Any>()
        var shown by mutableStateOf(reportNeedsTick)
        screen({ sheet(shown, heard = heard)() }) {
            opens("Details")
            shown = shown.copy(choices = ChoicesVersion(4), access = shown.access.map { it.copy(ticked = true) }, noYes = null, canSayYes = true)
            waitForIdle()
            isOn("Details")
            shown = reportNeedsTick.copy(version = Version(8), review = updateReport.withoutNotes().copy(id = "review-9", digest = "d9"))
            waitForIdle()
            isOn("Changes")
            assertTrue("no note of the review before", onAllNodesWithText("Small fixes.").fetchSemanticsNodes().isEmpty())
            scrollsTo("No release notes are available. See Details to compare files.")
            assertEquals(emptyList<Any>(), heard)
        }
    }

    @Test
    fun `each tab keeps its place, also when Android makes the page anew`() = restoringScreen(sheet(nothingNew), Display.Small) { restore ->
        opens("Details")
        scrollsTo("Cedar")
        opens("Changes")
        onNodeWithText("Linear").assertIsDisplayed()
        opens("Details")
        onNodeWithText("Cedar").assertIsDisplayed()
        restore()
        waitForIdle()
        isOn("Details")
        onNodeWithText("Cedar").assertIsDisplayed()
    }

    @Test
    fun `the rows of the first tab lead to their place on the second`() {
        for (display in listOf(Display.Light, Display.Small, Display.Large)) {
            val heard = ArrayList<Any>()
            screen(sheet(nothingNew, heard = heard), display) {
                scrollsTo("Used by 44 Fonsos")
                press("Used by 44 Fonsos")
                isOn("Details")
                onNodeWithText("Cedar").assertIsDisplayed()
                // Once more, from another place of the second tab.
                scrollsTo("Compare files")
                opens("Changes")
                press("Used by 44 Fonsos")
                onNodeWithText("Cedar").assertIsDisplayed()
                assertEquals(emptyList<Any>(), heard)
            }
            screen(sheet(sheet(addNotion, installNotionWithNotes), heard = heard), display) {
                scrollsTo("Which Fonsos may use Notion?")
                press("Which Fonsos may use Notion?")
                isOn("Details")
                onNodeWithText("Juniper").assertIsDisplayed()
                assertEquals(emptyList<Any>(), heard)
            }
        }
    }

    @Test
    fun `what a publisher writes stands below what the computer has found out, and leads nowhere`() {
        val link = "**Bold** [here](https://example.invalid) #tag"
        val strange = updateReport.copy(packages = updateReport.packages.map { it.copy(changelog = Changelog(listOf(ChangelogEntry("1.0.3", listOf(prose(link)))), false)) })
        screen(sheet(reportNeedsTick.copy(review = strange)), Display.Long) {
            mainClock.advanceTimeBy(1_000)
            val written = onNodeWithText(link)
            written.assertHasNoClickAction()
            fun top(words: String) = onNodeWithText(words).fetchSemanticsNode().boundsInRoot.top
            val inOrder = listOf("This package is from an outside publisher.", "Allow more access for Morning report", "What’s new", link).map(::top)
            assertEquals(inOrder.sorted(), inOrder)
            onNodeWithText("Written by @orchard").assertExists()
        }
    }

    @Test
    fun `without a review there are no tabs, and a first installation says nothing about missing notes`() {
        for (its in listOf(sheet(addPersona, null, State.Checking), sheet(updateTidy, null, State.Failed(Failure.NoAnswer)))) screen(sheet(its)) {
            mainClock.advanceTimeBy(1_000)
            onAllNodes(isSelectable()).assertCountEquals(0)
        }
        screen(sheet(lead), Display.Long) {
            mainClock.advanceTimeBy(1_000)
            isOn("Overview")
            assertTrue(onAllNodesWithText("No release notes", substring = true).fetchSemanticsNodes().isEmpty())
        }
    }

    @Test
    fun `check status asks once more`() {
        val heard = ArrayList<Any>()
        screen(sheet(lead.copy(state = State.NoReply(false), canCheckAgain = true), heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Check status").performTouchInput { click() }
            onNodeWithText("Close").performTouchInput { click() }
            assertEquals(listOf<Any>(OnCatalog.CheckAgain, OnCatalog.CloseSheet), heard)
        }
    }
}
