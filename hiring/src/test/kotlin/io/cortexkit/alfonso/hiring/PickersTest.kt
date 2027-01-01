@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.PickerRow
import io.cortexkit.alfonso.bridge.features.PickerSection
import io.cortexkit.alfonso.bridge.features.Picks
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PickersTest : ScreenTest() {
    @Test
    fun `a row says what it picks, and the list closes with it`() {
        val taps = listOf(
            Triple(projects(), "Boats", OnHiring.Project("boats")),
            Triple(workspaces(), "Home", OnHiring.Workspace("home")),
            Triple(workspaces(), "No workspace", OnHiring.Workspace(null)),
            Triple(workspaces(), "Head of Harbour", OnHiring.WorkspaceHead("harbour")),
        )
        for ((page, title, input) in taps) {
            val heard = ArrayList<OnHiring>()
            screen({ PlacePicker(page, emptyList()) { heard += it } }) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithText(title).performTouchInput { click() }
                assertEquals(listOf(input, OnHiring.Look(null)), heard)
            }
        }
    }

    @Test
    fun `each letter goes to the core, which searches`() {
        val heard = ArrayList<OnHiring>()
        screen({ PlacePicker(projects(), emptyList()) { heard += it } }) {
            mainClock.advanceTimeBy(1_000)
            onNode(hasSetTextAction()).performTextReplacement("har")
            waitForIdle()
            assertEquals(listOf(OnHiring.Search("har")), heard)
            onNode(hasSetTextAction() and hasText("har")).assertExists()
        }
    }

    /** What the rows of a long list leave out is still said to somebody who listens. */
    @Test
    fun `what a new Fonso becomes in a project is said although it isn't written`() {
        screen({ PlacePicker(projects(), emptyList()) {} }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithContentDescription("Garden No head yet: the new Fonso becomes its head", substring = true).assertExists()
            onNodeWithText("No head yet: the new Fonso becomes its head").assertDoesNotExist()
        }
    }

    /** Somebody can have hundreds of projects, and the weakest phone has to open the list at once. */
    @Test
    fun `of two hundred projects only the visible ones are made`() {
        val rows = List(200) { PickerRow(words("Project ${it + 1}"), null, false, false, Picks.Project("$it"), null) }
        val page = projects(sections = listOf(PickerSection(words("Projects"), rows)))
        screen({ PlacePicker(page, emptyList()) {} }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Project 1").assertExists()
            val made = onAllNodesWithText("Project ", substring = true).fetchSemanticsNodes().size
            assertTrue("$made rows are made", made in 5..40)
        }
    }
}
