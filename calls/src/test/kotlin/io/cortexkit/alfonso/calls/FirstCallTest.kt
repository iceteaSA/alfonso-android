@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.calls

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.CallConsent
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The question before the first call with a provider. */
class FirstCallTest : ScreenTest() {
    private fun notice(provider: String, getsUpdates: Boolean) = CallConsent(CallNumber(1, 2), FonsoId("juniper"), provider, getsUpdates)

    private val openAi = notice("OpenAI", getsUpdates = true)
    private val google = notice("Google", getsUpdates = false)
    private val title = "Your voice goes to OpenAI"
    private val sentences = listOf(
        title,
        "Your phone sends your voice to OpenAI, the provider you chose on your computer. If you turn on the camera, it sends video too.",
        "The provider can also receive the Fonso’s name, instructions, recent chat messages, work summaries, open board items and answers. OpenAI can receive chat and board updates during the call.",
        "Your computer keeps a temporary copy of the call text. The parts that reach the Fonso stay in the chat.",
    )
    private val did = ArrayList<String>()

    private fun AndroidComposeUiTest<ComponentActivity>.taps(words: String) = onNodeWithText(words).performTouchInput { click() }

    private fun asked(after: AndroidComposeUiTest<ComponentActivity>.() -> Unit) {
        var isAsked by mutableStateOf(true)
        did.clear()
        screen({
            if (isAsked) FirstCallSheet(openAi, { did += "yes"; isAsked = false }, { did += "no"; isAsked = false })
        }) {
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertEquals("it does nothing by itself", emptyList<String>(), did)
            after()
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText(title).assertDoesNotExist()
        }
    }

    @Test
    fun `it looks like its picture`() = looks("284-first-call", Display.all + Display.Side) { FirstCallSheet(openAi, {}, {}) }

    @Test
    fun `it looks like its picture for a provider that only the phone talks to`() =
        looks("284-first-call-google", Display.all + Display.Side) { FirstCallSheet(google, {}, {}) }

    @Test
    fun `the bottom of the large sheet looks like its picture`() = looksAfterScroll(
        "284-first-call-end", Display.Large, { onNodeWithText("Agree and call").performScrollTo() },
    ) { FirstCallSheet(openAi, {}, {}) }

    @Test
    fun `without the updates it says nothing about them, and it names whoever it is`() {
        for (notice in listOf(google, notice("Quiet-harbour", getsUpdates = false))) screen({ FirstCallSheet(notice, {}, {}) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Your voice goes to ${notice.provider}").assertExists()
            onNodeWithText("Your phone sends your voice to ${notice.provider}, the provider you chose on your computer. If you turn on the camera, it sends video too.").assertExists()
            onNodeWithText("The provider can also receive the Fonso’s name, instructions, recent chat messages, work summaries, open board items and answers.").assertExists()
            onAllNodesWithText("updates during the call", substring = true).assertCountEquals(0)
            onAllNodesWithText("OpenAI", substring = true).assertCountEquals(0)
        }
    }

    @Test
    fun `TalkBack reads the title with the name, for the sheet as well as for its heading`() = screen({ FirstCallSheet(google, {}, {}) }) {
        mainClock.advanceTimeBy(1_000)
        onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "Your voice goes to Google")).assertExists()
        onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading) and hasText("Your voice goes to Google")).assertExists()
    }

    @Test
    fun `at double text size all three paragraphs can be read before the buttons`() = screen({ FirstCallSheet(openAi, {}, {}) }, Display.Large) {
        mainClock.advanceTimeBy(1_000)
        onNodeWithText(title).assertIsDisplayed()
        val agree = onNodeWithText("Agree and call").assertIsNotDisplayed()
        for (paragraph in sentences.drop(1)) {
            val text = onNodeWithText(paragraph).performScrollTo().assertIsDisplayed()
            val layouts = mutableListOf<TextLayoutResult>()
            text.performSemanticsAction(SemanticsActions.GetTextLayoutResult) { assertTrue(it(layouts)) }
            assertFalse(paragraph, layouts.single().hasVisualOverflow)
            val bounds = text.fetchSemanticsNode()
            assertEquals(paragraph, bounds.size.height.toFloat(), bounds.boundsInRoot.height, 1f)
        }
        agree.performScrollTo().assertIsDisplayed()
    }

    @Test
    fun `it says to whom the voice goes, word for word`() = asked {
        for (sentence in sentences) onNodeWithText(sentence).assertExists()
        taps("Not now")
    }

    @Test
    fun `only its one button is a yes`() {
        asked { taps("Agree and call") }
        assertEquals(listOf("yes"), did)
        asked { onNodeWithText("Agree and call").performSemanticsAction(SemanticsActions.OnClick) }
        assertEquals("with TalkBack", listOf("yes"), did)
    }

    @Test
    fun `every other way out of it is a no`() {
        val ways = listOf<AndroidComposeUiTest<ComponentActivity>.() -> Unit>(
            { taps("Not now") },
            { runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() } },
            { onRoot().performTouchInput { click(Offset(width / 2f, 100f)) } },
            // What TalkBack offers for a sheet beside its buttons.
            { onNode(SemanticsMatcher.keyIsDefined(SemanticsActions.Dismiss)).performSemanticsAction(SemanticsActions.Dismiss) },
        )
        for ((at, way) in ways.withIndex()) {
            asked(way)
            assertEquals("way $at", listOf("no"), did)
        }
    }
}
