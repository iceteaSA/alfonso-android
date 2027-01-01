package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.State
import io.cortexkit.alfonso.bridge.approval.Without
import io.cortexkit.alfonso.bridge.approvalwords.Heading
import io.cortexkit.alfonso.bridge.approvalwords.NoteWords
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class KeyStandingTest : AllowingTest() {
    private fun sentence(text: String) = Sentence(Language.English, listOf(Piece.Words(text)))
    private fun heading(title: String, line: String) = Heading(sentence(title), sentence(line), null)
    private val waits = NoteWords(heading("studio asks once about this phone", "Answer here, then say yes to this phone on studio. After that, your answer counts."), null)
    private val refused = NoteWords(heading("This phone can’t approve on studio", "studio doesn’t accept answers from this phone. Approve or undo this change on studio itself."), sentence("This phone on studio"))
    private val page = changedSetting(cedar)
    private val stopped = page.copy(state = State.Open(Without.KeyNotListed), options = emptyList(), signed = page.signed?.copy(yes = null))
    private val displays = listOf(Display.Light, Display.Large, Display.Small)

    @Composable
    private fun Shown(page: Page, note: NoteWords, goes: (ToApproval) -> Unit = {}) =
        ApprovalScreen(page, null, juniperFace, Means.Fingerprint, { null }, {}, goes, fixtureWords(page).copy(keyNote = note))

    @Test fun waitsForTheComputer() = looks("settings-key-waits", displays, before = {
        draw()
        repeat(5) { onRoot().performTouchInput { swipeUp(startY = height * 0.4f, endY = height * 0.15f) }; waitForIdle() }
        draw()
    }) { Shown(page, waits) }

    @Test fun noFromTheComputer() = looks("settings-key-not-listed", displays, before = { draw() }) { Shown(stopped, refused) }

    @Test fun notListedCanOnlyOpenTheComputerOrClose() {
        val went = mutableListOf<ToApproval>()
        screen({ Shown(stopped, refused, went::add) }) {
            draw()
            onNodeWithText("Approve", substring = false).assertDoesNotExist()
            onNodeWithText("Undo the change").assertDoesNotExist()
            onNodeWithText("This phone on studio").assertIsDisplayed().performClick()
            assertEquals(listOf(ToApproval.Computer), went)
        }
    }
}
