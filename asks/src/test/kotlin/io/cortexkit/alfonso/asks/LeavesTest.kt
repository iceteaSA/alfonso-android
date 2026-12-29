@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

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
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.question.Along
import io.cortexkit.alfonso.bridge.question.AnsweredBy
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Armed
import io.cortexkit.alfonso.bridge.question.Leaves
import io.cortexkit.alfonso.bridge.question.NotYet
import io.cortexkit.alfonso.bridge.question.Notice
import io.cortexkit.alfonso.bridge.question.OwnWords
import io.cortexkit.alfonso.bridge.question.OwnWordsFor
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.RecordedWhole
import io.cortexkit.alfonso.bridge.question.ReviewedDocument
import io.cortexkit.alfonso.bridge.question.Settled
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** Somebody has written an answer and then taps an option. Only the option goes out, and they have to know that before it does. */
class LeavesTest : ScreenTest() {
    private val mine = "The map, but please turn it so that the harbour is at the bottom."

    /** The first option is armed, as the core shows it with this text in the field and these notes on the document. */
    private fun armed(text: String, notes: Long = 0) = armed(text, Count(notes, 0, 0))

    private fun armed(text: String, count: Count, going: Count = count): Page {
        val leaves = Leaves(text.isNotBlank(), count)
        return page(Answering.Plain(options.mapIndexed { at, it -> if (at == 0) it.copy(isChosen = true, leaves = leaves) else it }, field(text))).run {
            copy(
                armed = Armed.Answer, can = can.copy(send = Allowed.Yes, sendWords = if (text.isBlank()) Allowed.No(NotYet.Nothing) else Allowed.Yes),
                document = if (going == Count(0, 0, 0)) null else ReviewedDocument(ReviewId("r"), going, 0, 0, Along.Go(going)),
            )
        }
    }

    private fun AndroidComposeUiTest<*>.to(words: String) {
        onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words) or hasContentDescription(words))
        waitForIdle()
    }

    @Test
    fun `an armed option beside the person's own text`() = looks("question-leaves", Display.all, before = { to("Or answer in your own words") }) {
        QuestionScreen(armed(mine), 1, emptyList(), BluePhotos, {}, {})
    }

    @Test
    fun `an armed option with notes, beside the person's own text`() = looks("question-leaves-notes", listOf(Display.Light, Display.Large), before = { to("Or answer in your own words") }) {
        QuestionScreen(armed(mine, notes = 2), 1, emptyList(), BluePhotos, {}, {})
    }

    @Test
    fun `an armed option with notes, replies and marks`() = looks("question-leaves-counts", Display.all, before = { to("Or answer in your own words") }) {
        QuestionScreen(armed(mine, Count(2, 1, 3)), 1, emptyList(), BluePhotos, {}, {})
    }

    @Test
    fun `the answer without the text, and the text below it`() = looks("question-left", Display.all, before = { to("Delete") }) {
        QuestionScreen(answered, 1, emptyList(), BluePhotos, {}, {})
    }

    private val answered = page(null).copy(
        state = State.Settled(Settled.Answered(AnsweredBy.Here, RecordedWhole.Words(options[0].label), isDelivered = true)), back = null, note = null, silence = null,
        notice = Notice.AnswerSent, ownWords = listOf(OwnWords(OwnWordsFor.Answer, mine)),
    )

    /** What another tap on the option leaves out stands on the option alone: the button beside the text sends the text, and its words say no other thing. */
    @Test
    fun `the option says what its second tap leaves out, and the button beside the text sends the text`() {
        for ((page, says, button) in listOf(
            Triple(armed(""), "Tap again to send this answer", "Send answer"), Triple(armed(mine), "Tap again to answer without your text", "Send answer"),
            Triple(armed(mine, 1), "Tap again to send it with 1 note, without your text", "Send answer with 1 note"),
            Triple(armed(mine, 2), "Tap again to send it with 2 notes, without your text", "Send answer with 2 notes"), Triple(armed(" ", 2), "Tap again to send it with 2 notes", "Send answer with 2 notes"),
            Triple(armed(mine, Count(2, 1, 3)), "Tap again to send it with 2 notes, 1 reply and 3 marks, without your text", "Send answer with 2 notes, 1 reply and 3 marks"),
        )) {
            val heard = ArrayList<Any>()
            screen({ QuestionScreen(page, 1, emptyList(), BluePhotos, { heard += it }, { heard += it }) }, Display.Long) {
                assertEquals(says, 1, onAllNodesWithText(says).fetchSemanticsNodes().size)
                onNodeWithText(says).performTouchInput { click() }
                assertEquals(listOf<Any>(OnQuestion.Send(7)), heard)
                onNodeWithText(button).performTouchInput { click() }
                val hasText = page.can.sendWords == Allowed.Yes
                assertEquals(says, if (hasText) listOf<Any>(OnQuestion.Send(7), OnQuestion.SendWords(7)) else listOf<Any>(OnQuestion.Send(7)), heard)
            }
        }
    }

    @Test
    fun `the line above the field names only what the armed option sends and keeps its room when empty`() {
        val all = Count(2, 1, 3)
        var page by mutableStateOf(armed(mine, all))
        screen({ QuestionScreen(page, 1, emptyList(), BluePhotos, {}, {}) }, Display.Long) {
            val label = "Or answer in your own words"
            val field = onNode(hasSetTextAction() and hasContentDescription(label))
            fun room() = field.fetchSemanticsNode().boundsInRoot.top - onNodeWithText(label, ignoreCase = true).fetchSemanticsNode().boundsInRoot.bottom
            to(label)
            onNodeWithText("2 notes, 1 reply and 3 marks go with your answer").assertExists()
            val before = room()

            page = armed(mine, Count(0, 1, 0), going = all)
            onNodeWithText("1 reply goes with your answer").assertExists()
            onNodeWithText("2 notes, 1 reply and 3 marks go with your answer").assertDoesNotExist()
            assertEquals(before, room(), 0.1f)

            page = armed(mine, Count(0, 0, 0), going = all)
            onNodeWithText("go with your answer", substring = true).assertDoesNotExist()
            onNodeWithText("goes with your answer", substring = true).assertDoesNotExist()
            assertEquals(before, room(), 0.1f)

            page = page.copy(document = page.document?.copy(along = Along.NotSent(all, null)))
            onNodeWithText("Your notes couldn’t be sent yet", substring = true).assertExists()
        }
    }

    @Test
    fun `the words follow the text, the option stays armed, and the field stays where it is`() {
        // On the long one the option is in sight together with the field, and only it says what stays behind.
        for (display in listOf(Display.Light, Display.Small, Display.Long)) for (notes in listOf(0L, 2L)) {
            var page by mutableStateOf(armed("", notes))
            screen({ QuestionScreen(page, 1, emptyList(), BluePhotos, {}, {}) }, display) {
                to("Or answer in your own words")
                val field = hasSetTextAction() and hasContentDescription("Or answer in your own words")
                val before = onNode(field).fetchSemanticsNode().boundsInRoot.top
                val with = if (notes == 0L) "Tap again to answer without your text" else "Tap again to send it with 2 notes, without your text"
                assertEquals(0, onAllNodesWithText(with).fetchSemanticsNodes().size)
                page = armed("The", notes)
                waitForIdle()
                if (display == Display.Long) assertEquals(1, onAllNodesWithText(with).fetchSemanticsNodes().size)
                assertEquals("$display, $notes notes", before, onNode(field).fetchSemanticsNode().boundsInRoot.top)
                page = armed(" ", notes)
                waitForIdle()
                assertEquals(0, onAllNodesWithText(with).fetchSemanticsNodes().size)
                assertEquals(before, onNode(field).fetchSemanticsNode().boundsInRoot.top)
            }
        }
    }

    @Test
    fun `the text that was left behind can be copied and deleted below the answer`() {
        val heard = ArrayList<Any>()
        screen({ QuestionScreen(answered, 1, emptyList(), BluePhotos, { heard += it }, { heard += it }) }, Display.Long) {
            fun top(words: String) = onAllNodesWithText(words).onFirst().fetchSemanticsNode().boundsInRoot.top
            assertEquals(true, top(options[0].label) < top(mine))
            onAllNodesWithText("Copy").onFirst().performTouchInput { click() }
            onAllNodesWithText("Delete").onFirst().performTouchInput { click() }
            assertEquals(listOf(ToQuestion.Copy(mine), OnQuestion.DeleteWords(7)), heard)
        }
    }
}
