@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.question.AgainAction
import io.cortexkit.alfonso.bridge.question.AgainBlocked
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.ClosedActions
import io.cortexkit.alfonso.bridge.question.EarlierOutcome
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.Previous
import io.cortexkit.alfonso.bridge.question.RecordedWhole
import io.cortexkit.alfonso.bridge.question.ReopenedBy
import io.cortexkit.alfonso.bridge.question.Settled
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.bridge.question.Who
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class AgainTest : ScreenTest() {
    private val offered = ClosedActions.Offered(open = true, park = true, ready = true, noteFits = true, editing = null, note = null)
    private val answer = RecordedWhole.Words("Settings")
    private val prompt = about("Which name should we ship?").copy(context = null)
    private val closed = page(null).copy(
        who = Who(null, false), about = prompt, state = State.Settled(Settled.Answered(null, answer, false)), back = null,
        note = null, silence = null, closedActions = offered,
    )
    private val note = closed.copy(closedActions = offered.copy(editing = AgainAction.Open, note = field()))
    private val reopened = page(Answering.Plain(emptyList(), field())).copy(
        who = Who(null, false), about = prompt,
        previous = Previous(ReopenedBy.Person, NOW - 5 * MINUTE, "I tapped the wrong option.", EarlierOutcome.Answered(answer)),
    )

    @Composable
    private fun Shown(page: Page, does: (OnQuestion) -> Unit = {}) =
        Seen(page.number) { seen -> QuestionScreen(page, 1, emptyList(), BluePhotos, { does(it.seenOn(seen())) }, {}) }

    @Test
    fun closed() = looks("question-again-closed", Display.all, before = { to("Park for later") }) { Shown(closed) }

    @Test
    fun note() = looks("question-again-note", Display.all, before = { to("Why, if you want to say it") }) {
        Shown(note.copy(closedActions = offered.copy(editing = AgainAction.Open, note = field("I tapped the wrong option."))))
    }

    @Test
    fun reopened() = looks("question-again-open", Display.all, before = { to("Your earlier answer") }) { Shown(reopened) }

    @Test
    fun `open and park expand first and only the button beside the note confirms`() {
        for ((action, title) in listOf(AgainAction.Open to "Open again", AgainAction.Park to "Park for later")) {
            var showing by mutableStateOf(closed)
            val taps = mutableListOf<OnQuestion>()
            screen({ Shown(showing) { taps += it } }) {
                press(title)
                assertEquals(listOf(OnQuestion.Again(closed.number, action, false)), taps)
                showing = closed.copy(number = 8, closedActions = offered.copy(editing = action, note = field()))
                to("Why, if you want to say it")
                onNode(hasSetTextAction()).performTextInput("After review")
                waitForIdle()
                assertEquals(OnQuestion.Typed(Field.AgainNote, 1, "After review"), taps.last())
                press("Cancel")
                assertEquals(OnQuestion.CancelAgain(8), taps.last())
                press(title)
                assertEquals(OnQuestion.Again(8, action, true), taps.last())
            }
        }
    }

    @Test
    fun `a finger already on confirm counts for the old page`() {
        var showing by mutableStateOf(note)
        val taps = mutableListOf<OnQuestion>()
        screen({ Shown(showing) { taps += it } }) {
            to("Open again")
            val point = onNodeWithText("Open again").fetchSemanticsNode().boundsInRoot.center
            onRoot().performTouchInput { down(point) }
            showing = note.copy(number = 8)
            waitForIdle()
            onRoot().performTouchInput { up() }
            waitForIdle()
            assertEquals(listOf(OnQuestion.Again(note.number, AgainAction.Open, true)), taps)
            press("Open again")
            assertEquals(OnQuestion.Again(8, AgainAction.Open, true), taps.last())
        }
    }

    @Test
    fun `a closed question blocked from reopening says why instead of offering buttons`() = screen({ Shown(closed.copy(closedActions = ClosedActions.Blocked(AgainBlocked.Review))) }) {
        to("The verdict of a review can’t be opened again.")
        onNodeWithText("Open again").assertDoesNotExist()
        onNodeWithText("Park for later").assertDoesNotExist()
    }

    private fun AndroidComposeUiTest<*>.to(words: String) {
        onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words) or hasContentDescription(words))
        waitForIdle()
    }

    private fun AndroidComposeUiTest<*>.press(words: String) {
        to(words)
        onNodeWithText(words).performTouchInput { click() }
        waitForIdle()
    }
}
