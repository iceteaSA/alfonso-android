package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextLayoutResult
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.approval.Allow
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approvalwords.Heading
import io.cortexkit.alfonso.bridge.approvalwords.RequestProgramWords
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Layout and tap tests use an invented Once choice. The recorded service page exercises the reader separately. */
@OptIn(ExperimentalTestApi::class)
class ProgramRequestTest : AllowingTest() {
    private val arguments = listOf("backup", "\"/Users/mila/Garden notes\"")
    private val warning = "restic gets the password named “Garden backup”. CortexKit can’t check what restic does with it."
    private val allow = "Allow once"
    private fun sentence(text: String) = Sentence(Language.English, listOf(Piece.Words(text)))

    @Composable
    private fun Draw(page: Page, complete: Boolean = true, send: (OnApproval) -> Unit = {}) {
        val base = fixtureWords(sudo())
        val labels = RequestProgramWords(sentence("Program"), sentence("Actual program file"), sentence("Arguments"),
            sentence("Folder"), sentence("Computer"), sentence("studio"))
        val signed = checkNotNull(base.signed)
        val request = signed.requests.single().copy(program = labels, why = sentence("Why, in Juniper’s words"),
            expects = sentence("What Juniper expects"), undoable = sentence("Juniper doesn’t know whether it can be undone."))
        val heading = Heading(sentence("Juniper wants to run restic on studio"), if (complete) sentence(warning) else null, null)
        val words = base.copy(
            head = base.head.copy(title = sentence("Juniper asks"), place = sentence("On studio")),
            signed = signed.copy(question = heading, requests = listOf(request), reach = sentence("Only on studio"), yes = sentence(allow)),
        )
        ApprovalScreen(page, null, juniperFace, Means.Fingerprint, { null }, send, {}, words)
    }

    @Test fun oneRun() {
        val page = programRequest(arguments)
        val displays = Display.all + Display.LargeDark
        looks("one-program", displays, before = { draw() }) { Draw(page) }
        looks("one-program-end", displays, before = { draw(); scrollsToAllow() }) { Draw(page) }
    }

    @Test fun argumentsStayInOrderAndKeepEmptyStrings() {
        val lines = listOf("backup", "\"\"", "\"garden notes\"", "\"say \\\"hi\\\"\\\\now\"", "שלום")
        val layout = lookAt(listOf(programRequest(lines)), { "arguments" }, Display.Long) { Draw(it) }.single()
        assertTrue(layout.wrong.toString(), layout.wrong.isEmpty())
        val words = layout.says.replace(Regex("[\u200B\u2060\u2068\u2069]"), "")
        var after = words.indexOf("Arguments")
        assertTrue(words, after > 0)
        for (line in lines) {
            val at = words.indexOf(line, after)
            assertTrue(words, at >= after)
            after = at + line.length
        }
        assertTrue(words, words.indexOf("Folder", after) >= after)
    }

    @Test fun adjacentFoldersKeepTheirOrderAndNamesRemainReadable() {
        val path = "/root/אב/גד/file"
        screen({ Draw(programRequest(listOf(path))) }, Display.Long) {
            draw()
            val node = onNodeWithContentDescription(path, useUnmergedTree = true).fetchSemanticsNode()
            val results = mutableListOf<TextLayoutResult>()
            runOnUiThread { node.config[SemanticsActions.GetTextLayoutResult].action!!(results) }
            val layout = results.single()
            val shown = layout.layoutInput.text.text
            fun x(letter: Char) = layout.getBoundingBox(shown.indexOf(letter)).left
            assertEquals(1, layout.lineCount)
            assertTrue("First folder ${x('א')}, second ${x('ג')}", x('א') < x('ג'))
            assertTrue("Read the letters within each folder right to left", x('א') > x('ב') && x('ג') > x('ד'))
        }
    }

    @Test fun aChangedArgumentNeedsAnotherRead() {
        var page by mutableStateOf(programRequest(arguments))
        val heard = mutableListOf<OnApproval>()
        screen({ Draw(page) { heard += it } }) {
            draw()
            onNodeWithText("Decline").assertIsDisplayed()
            onNodeWithText(allow).assertDoesNotExist()
            scrollsToAllow()
            onNodeWithText(allow).performTouchInput { click() }
            assertEquals(listOf<OnApproval>(OnApproval.Allow(Allow(page.version, "once", listOf("r1")))), heard)
            page = programRequest(List(64) { "file-$it" })
            waitForIdle()
            draw()
            onNodeWithText(allow).assertDoesNotExist()
            onNodeWithText("Decline").assertIsDisplayed()
        }
    }

    @Test fun noWarningMeansNoApprovalEvenWhenAllTheFactsFit() {
        screen({ Draw(programRequest(arguments), complete = false) }, Display.Long) {
            draw()
            onNodeWithText(allow).assertDoesNotExist()
            onNodeWithText("Decline").assertIsDisplayed()
        }
    }
}
