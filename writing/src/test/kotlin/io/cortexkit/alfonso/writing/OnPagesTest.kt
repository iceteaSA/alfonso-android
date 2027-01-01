@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.writing

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextRange
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FieldFacts
import io.cortexkit.alfonso.bridge.FieldsFacts
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnVoice
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.notes.Document
import io.cortexkit.alfonso.bridge.notes.NoteKey
import io.cortexkit.alfonso.bridge.notes.Field as InNote
import io.cortexkit.alfonso.bridge.question.Field as InQuestion
import io.cortexkit.alfonso.bridge.voice.NotBegun
import io.cortexkit.alfonso.bridge.voice.Failure
import io.cortexkit.alfonso.bridge.voice.Offers
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.bridge.voice.Stopped
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.bridge.voice.Why as VoiceFailure
import io.cortexkit.alfonso.ui.AnswerField
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.FromCore
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.WritingCard
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.voice.Hold
import io.cortexkit.alfonso.voice.HoldState
import io.cortexkit.alfonso.voice.RecordingEnd
import io.cortexkit.alfonso.voice.Why
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

private typealias Screen = AndroidComposeUiTest<ComponentActivity>

private const val BUTTON = "Dictate text in this field"

/** Speaking into the fields of a page: with the real fields, and with a core and a clock that the test plays. */
class OnPagesTest : ScreenTest() {
    private val core = PlayedCore()
    private val time = PlayedTime()
    private val writings = Writings(core, time, { 0 }, { Hold(1f, 400) { true } }, {}, Previews { _, _ -> })
    private val answer = WritingField.Question(QuestionId("a"), InQuestion.Words)
    private val back = WritingField.Question(QuestionId("a"), InQuestion.Back)

    /** What the page has heard, and what the core has heard of the voice, each in its order. */
    private val heard = ArrayList<Any>()
    private fun voices() = core.all.map { (it.kind as Kind.Voice).what }

    private fun facts(field: WritingField, edition: Long = 1, strip: Strip? = null, hasButton: Boolean = true) =
        FieldFacts(field, edition, strip, null, trouble = null, hasButton, inRoom = null, left = null, tooManyBytes = null, recordingOn = null, recordingComputer = null)

    private var facts by mutableStateOf(FieldsFacts(listOf(facts(answer), facts(back))))
    private var text by mutableStateOf(FromCore(1, 1, ""))

    @Composable
    private fun speaks() = spokenFields<WritingField>(writings, facts, home, { heard += it }, null) { it }

    @Composable
    private fun Card(field: WritingField = answer, isLocked: Boolean = false) = Page(own("Juniper asks"), {}, say(R.string.page_close)) {
        item("card") {
            WritingCard(
                own("Your answer"), text, { words, number -> heard += "$words, $number, ${voices().size}" }, own("Type an answer"), own("Send answer"), { heard += "sent" }, Press.Yes,
                isLocked = isLocked, start = { RoundButton(Sign.Picture, own("Add photos"), {}) }, speaks = speaks().into(field),
            )
        }
    }

    private fun Screen.words() = onNode(hasSetTextAction()).fetchSemanticsNode().config[SemanticsProperties.EditableText].text
    private fun Screen.cursor() = onNode(hasSetTextAction()).fetchSemanticsNode().config[SemanticsProperties.TextSelectionRange]

    /** The clock of the test isn't the one of the fingers, so it goes until the hold has begun. */
    private fun Screen.holds() {
        onNodeWithContentDescription(BUTTON).performTouchInput { down(center) }
        val before = core.all.size
        for (at in 0..100_000) {
            if (core.all.size > before) break
            runOnUiThread { time.goes(100) }
        }
        waitForIdle()
        assertEquals("it records", before + 1, core.all.size)
    }

    /** As TalkBack does it. A finger's tap says nothing, because a short hold is one, too. */
    private fun Screen.speaksByName() = onNodeWithContentDescription(BUTTON).performSemanticsAction(SemanticsActions.OnClick)

    private fun begun() = voices().last { it is OnVoice.Begin } as OnVoice.Begin

    @Test
    fun `the approval belongs to the recording computer not the page computer`() {
        val origin = ComputerKey("recording-computer")
        val failed = Strip.Failed(RecordingId("voice-one"), Failure(VoiceFailure.SpendingLimit("limit"), null))
        facts = FieldsFacts(listOf(facts(answer, strip = failed, hasButton = false).copy(offers = Offers(true, "limit"), recordingOn = origin)))
        screen({ Card() }) {
            onNodeWithText("Open approval").performClick()
            assertEquals(listOf(ToWriting.Approval("limit", origin)), heard)
        }
    }

    @Test
    fun `a separate send button sees the hold before the core reports it`() {
        // A selected option can stand above the field. Its send condition is
        // read before Compose has remembered the microphone for that field.
        var waiting = false
        screen({
            val fields = speaks()
            waiting = fields.waits(answer)
            Card()
        }) {
            assertTrue(!waiting)
            speaksByName()
            waitForIdle()
            assertEquals(answer, begun().field)
            assertTrue(waiting)
            onNodeWithText("Cancel").performClick()
            waitForIdle()
            assertTrue(!waiting)
        }
    }

    /** The core has the words of the recording, and they stand on the storage. */
    private fun Screen.comes(words: String) {
        text = FromCore(1, text.number + 1, words)
        facts = FieldsFacts(listOf(facts(answer, text.number), facts(back)))
        waitForIdle()
    }

    @Test
    fun `what is said stands at the cursor behind a picture sign, and nothing is sent`() = screen({ Card() }) {
        onNode(hasSetTextAction()).performTextInput("Hi 👋 there")
        // Two units for the hand, as the core counts them.
        onNode(hasSetTextAction()).performTextInputSelection(TextRange(5))
        holds()
        val begin = begun()
        assertEquals(answer to 5L, begin.field to begin.cursor)
        onNodeWithContentDescription(BUTTON).performTouchInput { advanceEventTime(2_000); up() }
        waitForIdle()
        assertEquals(listOf(begin, OnVoice.LetGo(begin.recording)), voices())
        facts = FieldsFacts(listOf(facts(answer, strip = Strip.Working(begin.recording))))
        waitForIdle()
        onNodeWithText("Send answer").assertIsNotEnabled()
        comes("Hi 👋 good morning there")
        assertEquals("Hi 👋 good morning there", words())
        assertEquals("behind what was said", TextRange(18), cursor())
        onNode(hasSetTextAction()).performTextInput(",")
        waitForIdle()
        assertEquals("Hi 👋 good morning, there", words())
        assertEquals(listOf("Hi 👋 there, 1, 0", "Hi 👋 good morning, there, 2, 2"), heard)
    }

    @Test
    fun `the core has the last letters before it hears of the recording`() = screen({ Card() }) {
        onNode(hasSetTextAction()).performTextInput("Tues")
        waitForIdle()
        mainClock.autoAdvance = false
        onNode(hasSetTextAction()).performTextInput("day")
        speaksByName()
        assertEquals(listOf("Tues, 1, 0", "Tuesday, 1, 0"), heard)
        assertEquals(7L, begun().cursor)
        mainClock.autoAdvance = true
        waitForIdle()
        assertEquals("told once", 2, heard.size)
    }

    @Test
    fun `away from the button letting go throws it away, and the words stay`() = screen({ Card() }) {
        onNode(hasSetTextAction()).performTextInput("Tuesday")
        holds()
        onNodeWithContentDescription(BUTTON).performTouchInput { moveTo(center + Offset(0f, -400f)) }
        waitForIdle()
        onNodeWithText("Release to cancel").assertExists()
        onNodeWithContentDescription(BUTTON).performTouchInput { advanceEventTime(2_000); up() }
        waitForIdle()
        assertEquals(OnVoice.Discard(begun().recording), voices().last())
        assertEquals("Tuesday", words())
        assertEquals(listOf("Tuesday, 1, 0"), heard)
    }

    @Test
    fun `the button stays below the finger although the words were higher than the strip`() = screen({ Card() }) {
        onNode(hasSetTextAction()).performTextInput(List(5) { "One line" }.joinToString("\n"))
        waitForIdle()
        val before = onNodeWithContentDescription(BUTTON).fetchSemanticsNode().boundsInRoot
        holds()
        assertEquals(before, onNodeWithContentDescription(BUTTON).fetchSemanticsNode().boundsInRoot)
    }

    @Test
    fun `nobody writes before the words are on the screen, also when the strip has gone already`() = screen({ Card() }) {
        onNode(hasSetTextAction()).performTextInput("Tuesday")
        waitForIdle()
        facts = FieldsFacts(listOf(facts(answer, edition = 2)))
        waitForIdle()
        onNode(hasSetTextAction()).performTextInput("!")
        waitForIdle()
        assertEquals("the core wouldn't take it any more", "Tuesday", words())
        speaksByName()
        assertNull("this place is one in an older text", begun().cursor)
        val recording = writings.shows(answer).speaking
        runOnUiThread { recording.cancels(begun().recording) }
        comes("Tuesday morning")
        onNode(hasSetTextAction()).performTextInput("!")
        waitForIdle()
        assertEquals("Tuesday morning!", words())
    }

    @Test
    fun `there is no button where nothing can be said`() {
        var isLocked by mutableStateOf(false)
        screen({ Card(isLocked = isLocked) }) {
            onNodeWithContentDescription(BUTTON).assertExists()
            isLocked = true
            waitForIdle()
            onNodeWithContentDescription(BUTTON).assertDoesNotExist()
            isLocked = false
            for (none in listOf(FieldsFacts(listOf(facts(answer, hasButton = false), facts(back))), FieldsFacts(emptyList()))) {
                facts = none
                waitForIdle()
                onNodeWithContentDescription(BUTTON).assertDoesNotExist()
            }
        }
        assertEquals(emptyList<Any>(), core.all)
    }

    @Test
    fun `without a finger the strip has its two buttons, and an old one has to be finished first`() = screen({ Card() }) {
        speaksByName()
        waitForIdle()
        onNodeWithText("Stop").performClick()
        waitForIdle()
        speaksByName()
        waitForIdle()
        onNodeWithText("Cancel").performClick()
        waitForIdle()
        // Less than half a second each, so the first one counts as none.
        assertEquals(listOf("Begin", "Discard", "Begin", "Discard"), voices().map { it::class.simpleName })
        val old = RecordingId("old")
        facts = FieldsFacts(listOf(facts(answer, strip = Strip.Stopped(old, Stopped.CutOff))))
        waitForIdle()
        speaksByName()
        waitForIdle()
        runOnUiThread { core.waiting().last().then(End.Refused(Refused.Voice(NotBegun.StripStands(old)))) }
        waitForIdle()
        onNodeWithText("Finish the last recording first.").assertExists()
        onNodeWithText("Use it").performClick()
        assertEquals(OnVoice.Use(old), voices().last())
        onNodeWithText("Discard").performClick()
        assertEquals(OnVoice.Discard(old), voices().last())
        assertEquals("nothing was typed or sent", emptyList<Any>(), heard)
    }

    @Test
    fun `without the right to the microphone the field says so until it is read`() = screen({ Card() }) {
        val speaking = writings.shows(answer).speaking
        runOnUiThread { speaking.microphoneIs(isOff = true) }
        waitForIdle()
        onNodeWithText("Microphone access is off for Alfonso. You can turn it on in Settings.").assertExists()
        onNodeWithText("OK").performClick()
        waitForIdle()
        onNode(hasSetTextAction()).performTextInput("Tuesday")
        waitForIdle()
        assertEquals("Tuesday", words())
        assertEquals(emptyList<Any>(), voices())
    }

    @Test
    fun `each field has its own, for as long as it is shown or something is recorded for it`() {
        var shown by mutableStateOf<WritingField?>(answer)
        screen({ shown?.let { Card(it) } }) {
            val first = writings.shows(answer).run { speaking.also { onForgotten() } }
            speaksByName()
            waitForIdle()
            val recording = begun().recording
            shown = back
            waitForIdle()
            onNodeWithText("Stop").assertDoesNotExist()
            onNodeWithContentDescription(BUTTON).assertExists()
            assertTrue("it goes on without its page", first.state is HoldState.Recording)
            shown = answer
            waitForIdle()
            assertSame(first, writings.shows(answer).run { speaking.also { onForgotten() } })
            onNodeWithText("Stop").assertExists()
            shown = null
            waitForIdle()
            runOnUiThread { writings.ended(recording, RecordingEnd.Kept(Why.LeftScreen)) }
            assertEquals("the recorder has ended it", HoldState.Idle, first.state)
            assertNotSame("nobody needs it any more", first, writings.shows(answer).run { speaking.also { onForgotten() } })
        }
    }

    private val note = WritingField.Note(Document.File(FonsoId("juniper"), "handout.md"), InNote.Words(NoteKey("one")))

    @Composable
    private fun Fields(strip: Strip?) {
        facts = FieldsFacts(listOf(facts(answer, strip = strip), facts(note, strip = strip), facts(back, strip = strip)))
        val speaks = speaks()
        Page(own("Juniper asks"), {}, say(R.string.page_close)) {
            item("card") {
                WritingCard(
                    own("Your answer"), FromCore(1, 1, "The map."), { _, _ -> }, own("Type an answer"), own("Send answer"), {}, Press.Yes, start = { RoundButton(Sign.Picture, own("Add photos"), {}) },
                    speaks = speaks.into(answer),
                )
            }
            item("field") { Field(own("Why (optional)"), FromCore(1, 1, "Mention the upper path."), { _, _ -> }, isLong = true, speaks = speaks.into(note)) }
            item("answer") { AnswerField(own("Answer"), FromCore(1, 1, "Thanks"), { _, _ -> }, own("Add answer"), {}, speaks = speaks.into(back)) }
        }
    }

    @Test
    fun `how the fields look`() {
        val id = RecordingId("one")
        looks("pages-rest", Display.all) { Fields(null) }
        looks("pages-recording", listOf(Display.Light, Display.Large)) { Fields(Strip.Recording(id, steady - 14_000)) }
        looks("pages-working", listOf(Display.Light, Display.Dark, Display.Large)) { Fields(Strip.Working(id)) }
        looks("pages-stopped", listOf(Display.Light, Display.Small, Display.Large)) { Fields(Strip.Stopped(id, Stopped.CutOff)) }
    }
}
