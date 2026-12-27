@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class DiscardChangesTest : ScreenTest() {
    @Composable
    private fun Form(choice: Boolean, chooses: () -> Unit, closes: () -> Unit) {
        Sheet(closes, own("New rule"), closeAtStart = true, isUnkept = { choice }) {
            Option(own("Only for Juniper"), choice, chooses)
        }
    }

    /** On a phone on its side the keyboard leaves no room for the two buttons. */
    @Test
    fun `the question closes the keyboard of the form`() {
        var name by mutableStateOf("")
        var isWriting = false
        screen({
            Sheet({}, own("New rule"), closeAtStart = true, isUnkept = { name.isNotEmpty() }) {
                Box(Modifier.onFocusChanged { isWriting = it.hasFocus }) { Field(own("Name"), name, { name = it }) }
            }
        }) {
            mainClock.advanceTimeBy(1_000)
            onNode(hasSetTextAction()).performTextInput("Harbour")
            waitForIdle()
            assertEquals("while somebody types", true, isWriting)
            onNodeWithContentDescription("Close").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Keep editing").assertExists()
            assertEquals("while it asks", false, isWriting)
        }
    }

    @Test
    fun `all four ways out ask for a changed choice`() {
        val ways = listOf<AndroidComposeUiTest<ComponentActivity>.() -> Unit>(
            { onNodeWithContentDescription("Close").performTouchInput { click() } },
            { onNodeWithText("New rule").performTouchInput { swipeDown(startY = 0f, endY = 1_500f) } },
            { onRoot().performTouchInput { click(Offset(width / 2f, 100f)) } },
            { runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() } },
        )
        for ((nth, way) in ways.withIndex()) {
            var open by mutableStateOf(true)
            var choice by mutableStateOf(false)
            var closes = 0
            screen({ if (open) Form(choice, { choice = !choice }) { open = false; closes++ } }) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithText("Only for Juniper").performTouchInput { click() }
                // The form hears of the choice with its next frame, and "back" doesn't wait for one.
                waitForIdle()
                way()
                mainClock.advanceTimeBy(1_000)
                assertEquals("way $nth asks", 1, onAllNodesWithText("Discard your changes?").fetchSemanticsNodes().size)
                assertEquals(0, closes)
                onNodeWithText("Keep editing").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                way()
                mainClock.advanceTimeBy(1_000)
                onNodeWithText("Discard").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                assertEquals(1, closes)
                onNodeWithText("New rule").assertDoesNotExist()
            }
        }
    }

    @Test
    fun `the discard question`() = looks("discard-changes", before = {
        onNodeWithContentDescription("Close").performTouchInput { click() }
        mainClock.advanceTimeBy(1_000)
    }) { Form(true, {}, {}) }
}
