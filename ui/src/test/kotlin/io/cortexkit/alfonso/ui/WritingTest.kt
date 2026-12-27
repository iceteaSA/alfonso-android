@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.shadows.ShadowInstrumentation

/** Writing in a card, the talk below a question, choosing above a list, and a list in a sheet. */
class WritingTest : ScreenTest() {
    private val displays = listOf(Display.Light, Display.Dark, Display.Large)
    private val notRead = mutableStateOf<ImageBitmap?>(null)

    @Test
    fun talk() = looks("talk", displays) {
        Page(own("Juniper asks"), {}, say(R.string.page_close), isOver = true) {
            item("answer") {
                WritingCard(own("Your answer"), FromCore(1, 1, ""), { _, _ -> }, own("Type an answer"), own("Send answer"), {}, Press.Not(own("Choose an answer first.")))
            }
            item("mine") { Bubble(true, own("You"), own("14:04"), Reached.There, own("Reached Juniper at 14:04")) { Paragraph(own("Is there room for a second picture?"), Letters.Second, Tone.Ink) } }
            item("theirs") { Bubble(false, own("Juniper"), own("14:05")) { Paragraph(own("Only if the text gets smaller. I’d keep one."), Letters.Second, Tone.Ink) } }
            item("sent") { Bubble(true, own("You"), own("14:06"), Reached.Sent, own("Sent")) { Paragraph(own("And on the back?"), Letters.Second, Tone.Ink) } }
            item("under way") { Bubble(true, own("You"), null, Reached.OnItsWay, own("Sending…")) { Paragraph(own("Thanks."), Letters.Second, Tone.Ink) } }
            item("back") {
                WritingCard(
                    own("Ask Juniper a question"), FromCore(1, 1, "Which of the two is brighter?"), { _, _ -> }, own("Ask for clarification"), own("Send question"), {}, Press.Yes,
                    own("This asks for more information without sending an answer or closing the question."),
                    start = { RoundButton(Sign.Picture, own("Add photos"), {}) },
                ) {
                    Photos {
                        PhotoTile(notRead, own("Photo of the sign"), own("Remove photo"), {}, isWrong = true)
                        PhotoTile(null, own("Photo of the ramp"), own("Remove photo"), {})
                    }
                }
            }
        }
    }

    @Test
    fun listSheet() = looks("list-sheet", displays) {
        Page(own("Permissions"), {}, say(R.string.page_back), pull = Pull(own("Refresh"), true) {}) {
            item("pickers") { Pickers { Picker(own("You"), {}, rememberMenuPlace(), own("Answered by")); Picker(own("All Fonsos"), {}, rememberMenuPlace()) } }
            item("note") { Fact(Sign.Computer, own("studio needs an update to keep a history.")) }
            item("row") {
                RowsCard {
                    Row(
                        own("Install the plugin Notion"), own("Wren"), Start.AFace(FaceOf("wren.png"), FaceSize.Small), End.Value(own("11:20")), {}, note = own("Not allowed · Alfonso on studio"),
                        noteTone = Tone.Soft, noteMarks = listOf(Mark(own("Not allowed"), MarkLook.Wrong)),
                    )
                }
            }
        }
        ListSheet(
            {}, own("Needs you"),
            actions = { RoundButton(Sign.Sort, own("Order"), {}); RoundButton(Sign.Close, say(R.string.page_close), {}) },
            above = { Chips(listOf("All 5", "Approvals 1", "Asks 3").map(::own), setOf(0), {}, isFilter = true) },
        ) {
            section(own("Asks"), 40)
            for (at in 1..40) item(at) { AskCard(own("May sign $at get its own picture?"), {}, own("${at}h")) }
        }
    }

    @Composable
    private fun Writes(text: FromCore, heard: MutableList<Pair<String, Long>>) = Page(own("Juniper asks"), {}, say(R.string.page_close)) {
        item("field") { WritingCard(own("Your answer"), text, { words, number -> heard += words to number }, own("Type"), own("Send"), {}, Press.Yes) }
    }

    private val field = hasSetTextAction()

    @Test
    fun `the core's text is written only with a higher number, and then also while somebody writes`() {
        var text by mutableStateOf(FromCore(1, 1, ""))
        val heard = ArrayList<Pair<String, Long>>()
        screen({ Writes(text, heard) }) {
            onNode(field).performTextInput("Fri")
            waitForIdle()
            assertEquals("Fri" to 1L, heard.last())
            // The core is some letters behind.
            text = FromCore(1, 1, "F")
            waitForIdle()
            onNode(field and hasText("Fri")).assertExists()
            // It has sent the words, and the field is empty again although nobody has left it.
            text = FromCore(1, 2, "")
            waitForIdle()
            onNode(field and hasText("Fri")).assertDoesNotExist()
            val before = heard.size
            onNode(field).performTextInput("Mon")
            waitForIdle()
            assertEquals("what the core has written itself isn't told to it", listOf("Mon" to 2L), heard.drop(before))
        }
    }

    @Test
    fun `another core hears what stands in the field, and takes nothing away`() {
        var text by mutableStateOf(FromCore(1, 3, "Fri"))
        val heard = ArrayList<Pair<String, Long>>()
        screen({ Writes(text, heard) }) {
            onNode(field).performTextInput("day")
            waitForIdle()
            text = FromCore(2, 1, "Fri")
            waitForIdle()
            assertEquals("Friday" to 1L, heard.last())
            onNode(field and hasText("Friday")).assertExists()
        }
    }

    @Test
    fun `pulling a page down reads it once, and a short pull doesn't`() {
        var reads = 0
        screen({
            Page(own("Permissions"), {}, say(R.string.page_back), pull = Pull(own("Refresh"), false) { reads++ }) {
                for (at in 1..3) item(at) { RowsCard { Row(own("Row $at")) } }
            }
        }) {
            onRoot().performTouchInput { swipeDown(startY = height * 0.3f, endY = height * 0.33f) }
            waitForIdle()
            assertEquals(0, reads)
            onRoot().performTouchInput { swipeDown(startY = height * 0.3f, endY = height * 0.8f) }
            waitForIdle()
            assertEquals(1, reads)
        }
    }

    /** Otherwise nobody with a keyboard alone gets from the field to the button below it. */
    @Test
    fun `tab goes from a field with several lines to what comes next, and writes nothing`() {
        // Android knows a finger and keys, and a button only gets the focus with keys.
        ShadowInstrumentation.getInstrumentation().setInTouchMode(false)
        var text by mutableStateOf("")
        screen({
            Page(own("Juniper asks"), {}, say(R.string.page_close)) {
                item("answer") { Field(own("Your answer"), text, { text = it }, isLong = true) }
                item("send") { MainButton(own("Send answer"), {}) }
            }
        }) {
            onNode(hasSetTextAction()).requestFocus()
            onNode(hasSetTextAction()).performKeyInput { pressKey(Key.Tab) }
            waitForIdle()
            assertEquals("", text)
            onNodeWithText("Send answer").assertIsFocused()
        }
    }

    /** The line with the cursor alone isn't enough: nobody would see the end of the field, and how to send what they write. */
    @Test
    fun `the keyboard leaves the whole field in sight, with its button`() {
        screen({
            Page(own("Juniper asks"), {}, say(R.string.page_close), isOver = true) {
                item("above") { Box(Modifier.height(390.dp)) }
                item("answer") { WritingCard(own("Your answer"), FromCore(1, 1, "Tuesday"), { _, _ -> }, own("Type an answer"), own("Send answer"), {}, Press.Yes) }
                item("below") { Box(Modifier.height(600.dp)) }
            }
        }) {
            onNode(hasSetTextAction()).requestFocus()
            waitForIdle()
            keyboard(Display.Light, 300)
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            val button = onNodeWithText("Send answer").getUnclippedBoundsInRoot()
            assertTrue("the button ends at ${button.bottom}", button.bottom <= (Display.Light.height - 300).dp)
        }
    }

    @Test
    fun `what stands on a sheet with a list can be pressed`() {
        val heard = ArrayList<String>()
        screen({
            ListSheet({ heard += "closes" }, own("Needs you"), { RoundButton(Sign.Close, say(R.string.page_close), { heard += "cross" }) }) {
                for (at in 1..40) item(at) { AskCard(own("Sign $at?"), { heard += "$at" }) }
            }
        }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Sign 2?").performTouchInput { click() }
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf("2", "cross"), heard)
            onNodeWithText("Sign 40?").assertDoesNotExist()
        }
    }
}
