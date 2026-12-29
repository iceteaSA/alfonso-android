package io.cortexkit.alfonso.calls

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.call.Why
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.TroubleActions
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class CallCausesTest : ScreenTest() {
    private val quiet = TroubleActions({ _, _ -> }, {}, { false })
    private val signIns = Leads.SignIns("openai")
    private val key = Trouble(
        says = line("OpenAI doesn’t accept the saved key."), short = null,
        help = line("Save a new key."), doubt = null, reason = null, command = null, link = null, quotes = emptyList(),
        step = signIns, canTryAgain = false, code = null, details = null, computer = "studio",
    )
    private val card = ApprovalKey(ComputerKey("studio"), ApprovalId("el_1"))
    private val refused = over(Why.CouldNotStart).copy(trouble = key)
    private val limited = over(Why.SpendLimit("el_1"), wasRunning = true).copy(
        card = card,
        trouble = key.copy(
            says = line("The spending limit for this key is reached."), step = null,
            help = Sentence(Language.English, listOf(Piece.Words("Raise the limit, wait until "), Piece.Time(now + 4 * 3_600_000, TimeForm.Moment), Piece.Words(", when it starts anew, or choose a model of another provider."))),
        ),
    )

    private fun line(words: String) = Sentence(Language.English, listOf(Piece.Words(words)))

    @Test fun pictures() {
        val displays = listOf(Display.Light, Display.Large, Display.LargeDark)
        val withActions = around.copy(troubleActions = quiet)
        looks("call-cause-key", displays) { CallScreen(refused, withActions, {}, {}) {} }
        looks("call-cause-limit", displays) { CallScreen(limited, withActions, {}, {}) {} }
    }

    @Test fun `the call draws the cause and opens sign-ins unless an approval takes precedence`() {
        val opened = mutableListOf<Pair<Leads, String?>>()
        val actions = quiet.copy(step = { step, computer -> opened += step to computer })
        val withActions = around.copy(troubleActions = actions)
        screen({ CallScreen(refused, withActions, {}, {}) {} }) {
            onNodeWithContentDescription("OpenAI doesn’t accept the saved key.\nSave a new key.").assertIsDisplayed()
            onNodeWithText("Couldn’t start the call").assertDoesNotExist()
            onNodeWithText("Open sign-ins").performClick()
        }
        val went = mutableListOf<ToCall>()
        screen({ CallScreen(limited.copy(trouble = limited.trouble?.copy(step = signIns)), withActions, {}, { went += it }) {} }) {
            onNodeWithText("Open sign-ins").assertDoesNotExist()
            onNodeWithText("Open the card").performClick()
        }
        assertEquals(listOf(signIns to "studio"), opened)
        assertEquals(listOf(ToCall.Card(card)), went)
    }
}
