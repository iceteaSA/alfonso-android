@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.CanAdd
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Armed
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.FormField
import io.cortexkit.alfonso.bridge.question.FormOption
import io.cortexkit.alfonso.bridge.question.FormRow
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.Photos
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** Where the page of a question has a button to speak. What the button does, the module `writing` tests. */
class VoiceTest : ScreenTest() {
    private val displays = listOf(Display.Light, Display.Dark, Display.Large, Display.Small)
    private val withPhotos = page().copy(backPhotos = Photos(emptyList(), CanAdd.More(4), true))
    private val languages = FormField.Options(listOf(FormOption("en", "English", null, true)), several = true, ownIsOn = true, field("Welsh"))
    private val form = Answering.Form(
        listOf(
            FormRow("signs", "Which languages?", null, languages, null),
            FormRow("paper", "Which paper?", null, languages.copy(ownIsOn = false), null),
            FormRow("many", "How many?", null, FormField.Number(field("200"), "sheets", canGoUp = true, canGoDown = true), null),
            FormRow("title", "What should stand on top?", "One line is enough.", FormField.Text(field("The upper path"), 200), null),
        ),
        emptyList(),
    )
    private val canAll = page().can.copy(send = Allowed.Yes, sendWords = Allowed.Yes)

    private fun AndroidComposeUiTest<*>.to(words: String) {
        onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words) or hasContentDescription(words))
        waitForIdle()
    }

    @Test
    fun answer() = looks("question-voice", displays, before = { to("Send answer") }) { QuestionScreen(withPhotos, 1, emptyList(), BluePhotos, {}, {}, Microphones()) }

    @Test
    fun back() = looks("question-voice-back", displays, before = { to("Send question") }) { QuestionScreen(withPhotos, 1, emptyList(), BluePhotos, {}, {}, Microphones()) }

    @Test
    fun form() = looks("question-voice-form", displays, before = { to("Send answers") }) { QuestionScreen(page(form).copy(can = canAll), 1, emptyList(), BluePhotos, {}, {}, Microphones()) }

    @Test
    fun `words can be spoken into the answers and the question back, and into nothing else`() {
        fun asked(page: Page) = Microphones<Field>().also { all -> screen({ QuestionScreen(page, 1, emptyList(), BluePhotos, {}, {}, all) }, Display.Long) {} }.asked
        assertEquals(setOf(Field.Words, Field.Back), asked(page()))
        assertEquals("no number, and no own words that aren't wanted", setOf(Field.Own("signs"), Field.Question("title"), Field.Back), asked(page(form)))
    }

    @Test
    fun `an answer waits for what was said for it`() {
        val heard = ArrayList<Any>()
        val armed = page(Answering.Plain(options.mapIndexed { at, one -> one.copy(isChosen = at == 0) }, field())).copy(armed = Armed.Answer, can = canAll)
        screen({ QuestionScreen(armed, 1, emptyList(), BluePhotos, { heard += it }, {}, Microphones(setOf(Field.Words))) }, Display.Long) {
            onNodeWithText("Tap again to send", substring = true).performTouchInput { click() }
            onNodeWithText("Finish the last recording first.").assertExists()
        }
        for (field in listOf(Field.Own("signs"), Field.Question("title"))) {
            screen({ QuestionScreen(page(form).copy(can = canAll), 1, emptyList(), BluePhotos, { heard += it }, {}, Microphones(setOf(field))) }, Display.Long) {
                onNodeWithText("Send answers").assertIsNotEnabled()
            }
        }
        assertEquals("nothing was sent", emptyList<Any>(), heard)
        screen({ QuestionScreen(page(form).copy(can = canAll), 1, emptyList(), BluePhotos, { heard += it }, {}, Microphones(setOf(Field.Own("paper"), Field.Back))) }, Display.Long) {
            onNodeWithText("Send answers").performTouchInput { click() }
        }
        assertEquals("those say nothing about this answer", listOf<Any>(OnQuestion.Send(7)), heard)
    }
}
