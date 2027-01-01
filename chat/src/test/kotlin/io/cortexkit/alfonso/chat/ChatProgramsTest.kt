package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.features.CardOfMessage
import io.cortexkit.alfonso.bridge.features.ProgramsPage
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.chat.ProgramCard
import io.cortexkit.alfonso.bridge.programs.Bar
import io.cortexkit.alfonso.bridge.programs.Card
import io.cortexkit.alfonso.bridge.programs.CardId
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.programs.NoInstall
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.bridge.programs.Broken
import io.cortexkit.alfonso.bridge.programs.Explanation
import io.cortexkit.alfonso.bridge.programs.ExplanationPlace
import io.cortexkit.alfonso.bridge.programs.TheirWords
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.things.TroubleActions
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class ChatProgramsTest : ScreenTest() {
    private val id = CardId("m5")
    private fun stopped(program: ProgramCard? = null) = mine(
        id.text, "The printer needs the size of the back page.", standing(MessageLook.Stopped, "Couldn’t be sent", code = "runner_refused"),
        resend, programCard = program,
    )

    private val missingRow = stopped(ProgramCard(studio, Program.ClaudeCode, "claude-code", false, 0))
    private val missing = Card(Line(studio, Program.ClaudeCode, Says.Missing, InstallKind.Install, OpenWith.Install, null, null), couldNotBeRead = false, sendAgain = false)
    private fun page(card: Card) = ProgramsPage(listOf(CardOfMessage(id, card)), emptyList(), null, listOf(studio to studioName))

    @Test fun `opening the actual problem card starts sight reporting and ready waits for a tap`() {
        val heard = mutableListOf<OnChatPage.Message>()
        val sight = mutableListOf<Boolean>()
        val opened = mutableListOf<Program>()
        var card by mutableStateOf(missing)
        var covers by mutableStateOf(false)
        screen({
            val programs = ChatPrograms(page(card), { cardId, seen -> assertEquals(id, cardId); sight += seen }, {}, { computer, program ->
                assertEquals(studio, computer)
                opened += program
                covers = true
            })
            Chat(Shown(conversation + missingRow), does = { if (it is OnChatPage.Message) heard += it }, programs = programs)
            if (covers) Sheet({ covers = false }, own("Other page")) {}
        }) {
            waitForIdle()
            assertFalse(true in sight)
            onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
            waitForIdle()
            assertEquals(true, sight.last())
            onNodeWithText("Send again").assertDoesNotExist()
            onNodeWithText("Install…").performTouchInput { click() }
            waitForIdle()
            assertEquals(false, sight.last())
            assertEquals(listOf(Program.ClaudeCode), opened)
            runOnIdle { card = missing.copy(line = missing.line.copy(says = Says.Ready, button = null), sendAgain = true); covers = false }
            waitForIdle()
            assertEquals(true, sight.last())
            assertTrue(heard.isEmpty())
            onNodeWithText("Claude Code is ready").assertIsDisplayed()
            onNodeWithText("Send again").performTouchInput { click() }
            assertEquals(listOf(OnChatPage.Message(MessageId(id.text), OnMessage.SendAgain)), heard)
        }
    }

    @Test fun `a refusal with no program address can still be sent again from its problem card`() {
        val heard = mutableListOf<OnChatPage.Message>()
        val old = stopped()
        screen({ Chat(Shown(listOf(old)), does = { if (it is OnChatPage.Message) heard += it }) }) {
            onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
            onNodeWithText("Install…").assertDoesNotExist()
            onNodeWithText("Send again").performTouchInput { click() }
            assertEquals(listOf(OnChatPage.Message(MessageId(id.text), OnMessage.SendAgain)), heard)
        }
    }

    @Test fun `missing running and ready program cards`() {
        fun shows(card: Card): @Composable () -> Unit = {
            Chat(Shown(conversation + missingRow), programs = ChatPrograms(page(card), { _, _ -> }, {}, { _, _ -> }))
        }
        fun picture(name: String, card: Card) = looks(name, Display.all + Display.LargeDark, before = {
            onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
        }, content = shows(card))
        picture("210-program-missing", missing)
        picture("program-installing-card", missing.copy(line = missing.line.copy(says = Says.Installing(Bar.Loading(84_000_000, 162_000_000)), button = null)))
        picture("213-program-ready", missing.copy(line = missing.line.copy(says = Says.Ready, button = null), sendAgain = true))
    }

    @Test fun `old switched-off and unavailable refusals offer no install`() {
        val denied = missing.copy(line = missing.line.copy(button = null, noInstall = NoInstall.NoList))
        for ((row, card) in listOf(stopped() to page(missing), missingRow to page(denied))) {
            screen({ Chat(Shown(listOf(row)), programs = ChatPrograms(card, { _, _ -> }, {}, { _, _ -> })) }) {
                onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
                onNodeWithText("Install…").assertDoesNotExist()
            }
        }
    }

    @Test fun `a refused message shows the same known fault as the sheet`() {
        val old = "Exits while reading café"
        val broken = Broken("2.1.9", TheirWords(old))
        val sentence = Sentence(Language.English, listOf(Piece.Words("Claude Code 2.1.9 has a known fault, so it isn’t used.")))
        val why = Trouble(says = sentence, short = null, help = null, doubt = null, reason = null, command = null, link = null,
            quotes = emptyList(), step = null, canTryAgain = false, code = null, details = "thalamus-harness: program_has_fault\n$old", computer = studio.text)
        val card = missing.copy(line = missing.line.copy(says = Says.Broken("2.1.9", TheirWords(old)), kind = InstallKind.Beside(broken), explanation = Explanation(ExplanationPlace.Reason, why)))
        looks("210-cause-program-has-fault", before = { onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() } }) {
            Chat(Shown(conversation + missingRow), programs = ChatPrograms(page(card), { _, _ -> }, {}, { _, _ -> }), troubleActions = TroubleActions({ _, _ -> }, {}, { false }))
        }
    }
}
