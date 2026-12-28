@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Sheets on a phone that lies on its side, where the keyboard leaves them 144 dp, and the bar with the clock stands in that, too. */
class LowSheetTest : ScreenTest() {
    private val both = listOf(Display.Side, Display.SideKeyboard)
    private var text by mutableStateOf("")

    @Composable
    private fun Behind() = Page(own("Bramble asks"), {}, say(R.string.page_back)) { item("card") { Card { Paragraph(own("Which sign shall I order?")) } } }

    @Composable
    private fun Later() {
        Behind()
        Sheet({}, own("Park for later"), own("Bramble hears nothing of it until you come back."), foot = {
            MainButton(own("Park for later"), {})
            MainButton(own("Cancel"), {}, look = ButtonLook.Plain)
        }) { Field(own("Note"), text, { text = it }, isLong = true, isKept = true, showsLabel = false) }
    }

    @Composable
    private fun UnderLongText() {
        Behind()
        val title = own("A note")
        Sheet({}, title, top = { SheetTop(title, { Button44(own("Discard"), {}, look = ButtonLook.DangerPlain) }, { Button44(own("Done"), {}, look = ButtonLook.Dark) }) }) {
            Box(Modifier.padding(horizontal = 22.dp, vertical = 8.dp)) { Paragraph(own("The rail is on the left of the stairs, and the light comes from the harbour. ".repeat(24))) }
            Field(own("Note"), text, { text = it }, isLong = true, isKept = true)
        }
    }

    @Composable
    private fun Form() {
        Behind()
        FullSheet({}, own("Add a secret"), own("Cancel"), { Button44(own("Save"), {}, look = ButtonLook.Dark) }, foot = { Card(Tone.Brick) { Paragraph(own("The computer didn’t answer.")) } }) {
            Chips(listOf("API key", "Site login").map(::own), setOf(0), {})
            Field(own("Name"), text, { text = it }, own("Fonsos ask for it by this name."), isKept = true)
        }
    }

    @Composable
    private fun Listed() {
        Behind()
        ListSheet({}, own("New room"), top = { close -> SheetTop(own("New room"), end = { RoundButton(Sign.Close, own("Close"), close) }) }, foot = { MainButton(own("Create"), {}) }) {
            item("name") { Field(own("Name"), text, { text = it }, isKept = true) }
            rowsCard(List(12) { "Fonso $it" }, { it }) { Row(own(it)) }
        }
    }

    /** One picture is drawn after the other, and each begins without the text of the one before. */
    @Composable
    private fun Empty(content: @Composable () -> Unit) {
        remember { "".also { text = it } }
        content()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.field() = onNode(hasSetTextAction())

    private fun AndroidComposeUiTest<ComponentActivity>.taps() {
        field().performScrollTo()
        field().performTouchInput { click() }
        waitForIdle()
    }

    /** The cursor stands behind the last letter then, and not where a finger was. */
    private fun AndroidComposeUiTest<ComponentActivity>.focuses() {
        val focus = field().fetchSemanticsNode().config[SemanticsActions.RequestFocus].action!!
        runOnUiThread { focus() }
        waitForIdle()
    }

    private val writes: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {
        taps()
        field().performTextInput("After lunch")
    }

    @Test
    fun `a field above two buttons`() = looks("low-note", both, writes) { Empty { Later() } }

    @Test
    fun `a field below a long text and two buttons in the title`() = looks("low-long", both, writes) { Empty { UnderLongText() } }

    @Test
    fun `a form`() = looks("low-form", both, writes) { Empty { Form() } }

    @Test
    fun `a list with a field`() = looks("low-list", both, writes) { Empty { Listed() } }

    /** Where the line with the cursor stands in the window, in dp. The field has no label, so its text begins 12 dp below its edge. */
    private fun AndroidComposeUiTest<ComponentActivity>.line(): ClosedFloatingPointRange<Float> {
        val node: SemanticsNode = field().fetchSemanticsNode()
        val texts = ArrayList<TextLayoutResult>()
        runOnUiThread { node.config[SemanticsActions.GetTextLayoutResult].action!!(texts) }
        val cursor = texts.single().getCursorRect(texts.single().layoutInput.text.length)
        val top = node.positionInRoot.y / Display.PIXELS + 12
        return top + cursor.top / Display.PIXELS..top + cursor.bottom / Display.PIXELS
    }

    private fun AndroidComposeUiTest<ComponentActivity>.top(words: String) = onNodeWithText(words).fetchSemanticsNode().positionInRoot.y / Display.PIXELS

    private fun assertSeen(why: String, line: ClosedFloatingPointRange<Float>) = assertTrue("$why: the line stands at $line", line.start >= 50 && line.endInclusive <= 144 - 10)

    /** On a real phone somebody taps first, and the keyboard comes a moment later. */
    @Test
    fun `the line with the cursor is in sight when the keyboard comes, and the buttons stand where they stood when it goes`() {
        text = "One\nTwo\nThree\nFour\nFive\nSix"
        screen({ Later() }, Display.Side) {
            val before = top("Cancel")
            focuses()
            keyboard(Display.Side, 249)
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertSeen("after the keyboard has come", line())
            keyboard(Display.Side, 0)
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            field().assertIsFocused()
            assertEquals(before, top("Cancel"))
        }
    }

    @Test
    fun `the line with the cursor stays in sight while the text grows`() = screen({ Later() }, Display.SideKeyboard) {
        focuses()
        waitForIdle()
        for (word in listOf("One", "Two", "Three", "Four", "Five")) {
            field().performTextInput("$word\n")
            waitForIdle()
            assertSeen("after $word", line())
        }
    }

    @Test
    fun `the buttons are the last of what scrolls, and work`() {
        var parked = 0
        screen({
            Sheet({}, own("Park for later?"), foot = { MainButton(own("Park"), { parked++ }) }) { Field(own("Note"), text, { text = it }, isKept = true) }
        }, Display.SideKeyboard) {
            taps()
            assertTrue("below the edge", top("Park") > 144 - 10)
            onNodeWithText("Park").performScrollTo()
            onNodeWithText("Park").performTouchInput { click() }
            waitForIdle()
            assertEquals(1, parked)
        }
    }

    /** A phone on its side has no room for a keyboard and a sheet that nobody writes in. */
    @Test
    fun `a sheet takes the cursor away from the page below, and gives it to its own field only when it is there for that`() {
        var opens by mutableStateOf<String?>(null)
        screen({
            Page(own("Harbour"), {}, say(R.string.page_back)) { item("message") { Field(own("Message"), text, { text = it }, isKept = true) } }
            when (opens) {
                "members" -> Sheet({ opens = null }, own("Members")) { Paragraph(own("Juniper")) }
                "name" -> Sheet({ opens = null }, own("Rename")) { Field(own("Name"), "", {}, isKept = true, isFirst = true) }
            }
        }, Display.Side) {
            for ((sheet, hasCursor) in listOf("members" to false, "name" to true)) {
                focuses()
                field().assertIsFocused()
                opens = sheet
                waitForIdle()
                assertEquals(sheet, if (hasCursor) 1 else 0, onAllNodes(isFocused()).fetchSemanticsNodes().size)
                opens = null
                waitForIdle()
                field().assertIsNotFocused()
            }
        }
    }

    @Test
    fun `nothing fades beside what is lower than two fades`() {
        screen({
            Column(Modifier.fillMaxWidth().drawBehind { drawRect(Color.Red) }) {
                Box(Modifier.height(60.dp))
                Box(Modifier.fillMaxWidth().height(0.dp).fades({ 100 }) { true })
                Box(Modifier.height(60.dp))
            }
        }) {
            for (y in 0 until 120 step 2) assertEquals("$y dp below the top", Color.Red, Color(colorAt(100, y)))
        }
    }
}
