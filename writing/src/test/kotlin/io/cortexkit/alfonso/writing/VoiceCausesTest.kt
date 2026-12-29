package io.cortexkit.alfonso.writing

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import io.cortexkit.alfonso.bridge.voice.Failure
import io.cortexkit.alfonso.bridge.voice.Offers
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.bridge.voice.Why
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.TroubleActions
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class VoiceCausesTest : ScreenTest() {
    private val quiet = TroubleActions({ _, _ -> }, {}, { false })
    private val signIns = Leads.SignIns("openai")
    private val key = Trouble(
        says = line("OpenAI doesn’t accept the saved key."), short = null,
        help = line("Save a new key."), doubt = null, reason = null, command = null, link = null, quotes = emptyList(),
        step = signIns, canTryAgain = false, code = null, details = null, computer = "studio",
    )
    private val disk = key.copy(
        says = Sentence(Language.English, listOf(Piece.Words("The disk is full, so "), Piece.Name("Voice and Media", Of.Module, "colliculus"), Piece.Words(" can’t save anything."))),
        help = line("Free up some space, then try again."), step = null,
    )
    private val limit = key.copy(
        says = line("The spending limit for this key is reached."), step = null,
        help = Sentence(Language.English, listOf(Piece.Words("Raise the limit, wait until "), Piece.Time(now + 4 * 3_600_000, TimeForm.Moment), Piece.Words(", when it starts anew, or choose a model of another provider."))),
    )

    private fun line(words: String) = Sentence(Language.English, listOf(Piece.Words(words)))

    private fun failed(trouble: Trouble, card: String? = null) = BarPage(
        toJuniper, strip = Strip.Failed(RecordingId("voice-one"), Failure(if (card == null) Why.Refused else Why.SpendingLimit(card), null)),
        offers = Offers(true, card), trouble = trouble,
    )

    @Test fun pictures() {
        val displays = listOf(Display.Light, Display.Large, Display.LargeDark)
        looks("voice-cause-key", displays) { Stand(failed(key), troubleActions = quiet) }
        looks("voice-cause-disk", displays) { Stand(failed(disk), troubleActions = quiet) }
        looks("voice-cause-limit", displays) { Stand(failed(limit, "el_1"), troubleActions = quiet) }
    }

    @Test fun `the strip reads the cause and opens its provider unless there is an approval`() {
        val opened = mutableListOf<Pair<Leads, String?>>()
        val actions = quiet.copy(step = { step, computer -> opened += step to computer })
        screen({ Stand(failed(key), troubleActions = actions) }) {
            onNodeWithContentDescription("OpenAI doesn’t accept the saved key.\nSave a new key.").assertIsDisplayed()
            onNodeWithText("Open sign-ins").performClick()
            onNodeWithText("Try again").assertIsDisplayed()
            onNodeWithText("Couldn’t turn the recording into text.").assertDoesNotExist()
        }
        val taps = mutableListOf<OnBar>()
        screen({ Stand(failed(key, "el_1"), troubleActions = actions) { taps += it } }) {
            onNodeWithText("Open sign-ins").assertDoesNotExist()
            onNodeWithText("Open approval").performClick()
        }
        assertEquals(listOf(signIns to "studio"), opened)
        assertEquals(listOf(OnBar.OpensApproval("el_1")), taps)
    }
}
