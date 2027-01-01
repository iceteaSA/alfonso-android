@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.text.TextRange
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** The form in which somebody reports what a Fonso wrote. */
class ReportTest : ScreenTest() {
    private val words = "It’s level apart from one short ramp, and it stays dry at every tide."

    /** What the app keeps while the form is open. */
    private inner class Kept(reason: ReportReason? = null, note: String = "", stands: ReportStands = ReportStands.ToFillIn, val reported: String = words) {
        var reason by mutableStateOf(reason)
        var note by mutableStateOf(note)
        var stands by mutableStateOf(stands)
        var isOpen by mutableStateOf(true)
        var sent = 0

        @Composable
        fun Form() {
            if (isOpen) ReportSheet(reported, this.reason, this.note, this.stands, { this.reason = it }, { this.note = it }, { sent++ }) { isOpen = false }
        }
    }

    private fun looks(name: String, kept: Kept, on: List<Display> = listOf(Display.Light), before: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {}) = looks(name, on, before) { kept.Form() }

    @Test
    fun `what leaves the phone`() = looks("report", Kept(ReportReason.Deceptive), Display.all + Display.LargeDark + Display.Side)

    /** Nothing is hidden for good where the form is higher than the screen. */
    @Test
    fun `the end of the form on a small phone and with large letters`() = looks(
        "report-end", Kept(ReportReason.Other, "The café is at the lower loop."), listOf(Display.Small, Display.Large),
        before = { repeat(4) { onRoot().performTouchInput { swipeUp(height * 0.8f, height * 0.3f) } } },
    )

    @Test
    fun `writing more`() = looks("report-more", Kept(ReportReason.Other), listOf(Display.Keyboard, Display.KeyboardLarge), before = {
        onNode(hasSetTextAction()).performScrollTo()
        onNode(hasSetTextAction()).performTouchInput { click() }
    })

    @Test
    fun `it goes out`() = looks("report-under-way", Kept(ReportReason.Hate, stands = ReportStands.UnderWay))

    @Test
    fun `it didn't go out`() = looks("report-failed", Kept(ReportReason.Hate, "The third word", ReportStands.Failed), listOf(Display.Light, Display.Small, Display.Large))

    @Test
    fun `the service is busy`() = looks("report-later", Kept(ReportReason.Hate, stands = ReportStands.Later))

    @Test
    fun `too many on one day`() = looks("report-limited", Kept(ReportReason.Hate, stands = ReportStands.Limited))

    @Test
    fun `in the demo`() = looks("report-demo", Kept(ReportReason.Hate, stands = ReportStands.InDemo), listOf(Display.Light, Display.Dark))

    @Test
    fun `afterwards`() = looks("report-thanks", Kept(ReportReason.Hate, stands = ReportStands.Sent), listOf(Display.Light, Display.Dark, Display.Small, Display.Large))

    @Test
    fun `words from the right`() = looks("report-arabic", Kept(reported = "المنحدر عند lookout: 8 m"))

    private val ways = listOf<AndroidComposeUiTest<ComponentActivity>.() -> Unit>(
        { onNodeWithText("Cancel").performTouchInput { click() } },
        { onRoot().performTouchInput { click(Offset(width / 2f, 100f)) } },
        { runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() } },
    )

    @Test
    fun `it can only be sent with one of the six reasons, and TalkBack says what is missing`() {
        val kept = Kept()
        screen({ kept.Form() }) {
            val send = onNodeWithText("Send")
            send.assertIsNotEnabled()
            assertEquals("What’s wrong with it?", send.fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription))
            send.performTouchInput { click() }
            assertEquals(0, kept.sent)
            val reasons = listOf("Sexual content", "Hate or harassment", "Violence or self-harm", "Help with something illegal or dangerous", "Deceives people", "Something else")
            for ((name, reason) in reasons.zip(ReportReason.entries)) {
                onNodeWithText(name).performScrollTo()
                onNodeWithText(name).performTouchInput { click() }
                waitForIdle()
                assertEquals(reason, kept.reason)
                onNodeWithText(name).assertIsSelected()
            }
            assertEquals(6, ReportReason.entries.size)
            send.assertIsEnabled()
            send.performTouchInput { click() }
            assertEquals(1, kept.sent)
        }
    }

    @Test
    fun `an empty form closes at once, and one with something in it asks first`() {
        for (way in ways) {
            val kept = Kept()
            screen({ kept.Form() }) {
                mainClock.advanceTimeBy(1_000)
                way()
                mainClock.advanceTimeBy(1_000)
                assertEquals(false, kept.isOpen)
            }
        }
        for (way in ways) for (kept in listOf(Kept(ReportReason.Hate), Kept(note = "The third word"), Kept(ReportReason.Hate, stands = ReportStands.Failed))) screen({ kept.Form() }) {
            mainClock.advanceTimeBy(1_000)
            val before = kept.reason to kept.note
            way()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Discard your changes?").assertExists()
            onNodeWithText("Keep editing").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(true to before, kept.isOpen to (kept.reason to kept.note))
            way()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Discard").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(false, kept.isOpen)
        }
    }

    @Test
    fun `while it's under way nothing closes it, changes it or sends it again`() {
        for (way in ways) {
            val kept = Kept(ReportReason.Hate, stands = ReportStands.UnderWay)
            screen({ kept.Form() }) {
                mainClock.advanceTimeBy(1_000)
                way()
                onNodeWithText("Send").performTouchInput { click() }
                onNodeWithText("Sexual content").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                assertEquals(true, kept.isOpen)
                assertEquals(ReportReason.Hate, kept.reason)
                assertEquals(0, kept.sent)
                onNodeWithText("Discard your changes?").assertDoesNotExist()
            }
        }
    }

    @Test
    fun `the thanks close without a question`() {
        val kept = Kept(ReportReason.Hate, "The third word", ReportStands.UnderWay)
        screen({ kept.Form() }) {
            kept.stands = ReportStands.Sent
            waitForIdle()
            onNodeWithText("Thank you").assertExists()
            onNodeWithText("Send").assertDoesNotExist()
            onNodeWithText("Close").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(false, kept.isOpen)
        }
    }

    /** An emoji is one letter for a person and for the service, and two for Java. */
    @Test
    fun `a note takes 1,000 letters, and what stands in it isn't cut for new ones`() {
        val kept = Kept()
        screen({ kept.Form() }) {
            val field = onNode(hasSetTextAction())
            field.performTextInput("🌊".repeat(999) + "ab")
            waitForIdle()
            assertEquals("🌊".repeat(999) + "a", kept.note)
            field.performTextInputSelection(TextRange(0))
            field.performTextInput("c")
            waitForIdle()
            assertEquals("🌊".repeat(999) + "a", kept.note)
        }
        val other = Kept(note = "first last")
        screen({ other.Form() }) {
            val field = onNode(hasSetTextAction())
            field.performTextInputSelection(TextRange(6))
            field.performTextInput("🐚".repeat(1_200))
            waitForIdle()
            assertEquals("first " + "🐚".repeat(990) + "last", other.note)
        }
    }

    /** Android's saved state can end in a file. */
    @Test
    fun `forbidden controls in pasted notes do not take space from the last letter`() {
        val kept = Kept()
        screen({ kept.Form() }) {
            onNode(hasSetTextAction()).performTextInput("\u001B\u0085" + "🌊".repeat(999) + "ab")
            waitForIdle()
            assertEquals("🌊".repeat(999) + "a", kept.note)
        }
    }

    @Test
    fun `Android saves nothing of the note`() = restoringScreen({ ReportSheet(words, null, "", ReportStands.ToFillIn, {}, {}, {}, {}) }, Display.Light) { restore ->
        onNode(hasSetTextAction()).performTextInput("The third word")
        waitForIdle()
        onNodeWithText("The third word").assertExists()
        restore()
        waitForIdle()
        onNodeWithText("The third word").assertDoesNotExist()
    }

    @Test
    fun `all of the longest words are there`() {
        val long = "Dry until five. ".repeat(125)
        screen({ Kept(reported = long).Form() }) { onNodeWithText(long).assertExists() }
    }
}
