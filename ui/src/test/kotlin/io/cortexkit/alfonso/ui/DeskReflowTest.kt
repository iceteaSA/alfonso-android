@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.WritingWords
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test

class DeskReflowTest : ScreenTest() {
    private var width by mutableStateOf(840.dp)

    @Composable
    private fun room(contents: @Composable () -> Unit) {
        val layout = windowLayout(width, 900.dp)
        CompositionLocalProvider(LocalWindowLayout provides layout, content = contents)
    }

    @Test fun `the draft and cursor survive four changes of room with restoration`() {
        lateinit var field: TextFieldState
        val keys = object : OnBarField {
            override fun writes(isWriting: Boolean) {}
            override fun returns() = false
            override fun list(key: ListKey) = false
        }
        restoringScreen({
            room {
                val draft = rememberTextFieldState()
                field = draft
                Bar(false) { BarBox { BarField(draft, own("Message Juniper"), keys, NamesIn { emptyList() }, WritingWords::quote, own("Remove quote")) } }
            }
        }, Display.Desk840) { restore ->
            runOnIdle { field.edit { append("Take the upper path"); selection = TextRange(9) } }
            repeat(4) { step ->
                runOnIdle { width = if (step % 2 == 0) 500.dp else 840.dp }
                restore()
                runOnIdle {
                    assertEquals("Take the upper path", field.text.toString())
                    assertEquals(TextRange(9), field.selection)
                }
            }
        }
    }

    @Test fun `a half read talk keeps its anchor when the room and composition change`() {
        lateinit var state: TalkState
        val kept = TalkPlace()
        val lines = List(80) { "Walking time $it" }
        restoringScreen({
            room {
                val talk = rememberTalk("juniper", isCalm = true, retainedPlace = kept)
                state = talk
                val widest = if (LocalWindowLayout.current is WindowLayout.Desk) 720.dp else 600.dp
                Box(Modifier.width(widest).fillMaxHeight()) {
                    TalkPage(own("Juniper"), {}, own("Back"), lines, { it }, { Unit }, null, talk, isLow = true, widest = widest) { _, line ->
                        Paragraph(own(line))
                    }
                }
            }
        }, Display.Desk840) { restore ->
            onNode(hasScrollAction()).performScrollToIndex(30)
            val anchor = runOnIdle { state.seen()?.last }
            assertNotNull(anchor)
            repeat(4) { step ->
                runOnIdle { width = if (step % 2 == 0) 500.dp else 840.dp }
                restore()
                assertEquals(anchor, runOnIdle { state.seen()?.last })
            }
        }
    }

    @Test fun `an open form remains filled when its sheet moves or is restored`() {
        restoringScreen({
            room {
                var name by rememberSaveable { mutableStateOf("") }
                Sheet({}, own("New room")) { Field(own("Name"), name, { name = it }, isKept = true) }
            }
        }, Display.Desk840) { restore ->
            val sheet = onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "New room"), useUnmergedTree = true)
            assertEquals(480 * Display.PIXELS, sheet.fetchSemanticsNode().size.width)
            onNodeWithText("Name").assertExists()
            onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.EditableText)).performTextInput("Studio")
            repeat(4) { step ->
                runOnIdle { width = if (step % 2 == 0) 500.dp else 840.dp }
                restore()
                sheet.assertExists()
                onNodeWithText("Studio").assertExists()
            }
        }
    }

    @Test
    fun `Ctrl Enter does not send a draft behind a list sheet`() {
        var covered by mutableStateOf(false)
        var sends = 0
        val draft = TextFieldState()
        val keys = object : OnBarField {
            override fun writes(isWriting: Boolean) {}
            override fun returns(): Boolean { sends++; return true }
            override fun list(key: ListKey) = false
        }
        screen({
            room {
                UnderSheets(covered) {
                    BarField(draft, own("Message Juniper"), keys, NamesIn { emptyList() }, WritingWords::quote, own("Remove quote"))
                }
                if (covered) ListSheet({}, own("Bell")) {}
            }
        }, Display.Desk840) {
            onNode(hasSetTextAction()).performTextInput("Keep this unsent")
            runOnIdle { covered = true }
            onNodeWithText("Bell").assertExists()
            onRoot().performKeyInput { keyDown(Key.CtrlLeft); pressKey(Key.Enter); keyUp(Key.CtrlLeft) }
            assertEquals("Ctrl Enter sent the draft behind the Bell", 0, sends)
            assertEquals("Keep this unsent", draft.text.toString())
        }
    }

    @Test
    fun `Ctrl Enter sends once only at the desk`() {
        var sends = 0
        val keys = object : OnBarField {
            override fun writes(isWriting: Boolean) {}
            override fun returns(): Boolean { sends++; return true }
            override fun list(key: ListKey) = false
        }
        screen({
            room { BarField(rememberTextFieldState(), own("Message Juniper"), keys, NamesIn { emptyList() }, WritingWords::quote, own("Remove quote")) }
        }, Display.Desk840) {
            val field = onNode(hasSetTextAction())
            field.performTextInput("Studio")
            field.performKeyInput { keyDown(Key.CtrlLeft); pressKey(Key.Enter); keyUp(Key.CtrlLeft) }
            assertEquals(1, sends)
            runOnIdle { width = 500.dp }
            field.performKeyInput { keyDown(Key.CtrlLeft); pressKey(Key.Enter); keyUp(Key.CtrlLeft) }
            assertEquals(1, sends)
        }
    }
}
