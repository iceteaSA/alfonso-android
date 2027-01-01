package io.cortexkit.alfonso.flows

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import io.cortexkit.alfonso.bridge.automations.CameFrom
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.Details
import io.cortexkit.alfonso.bridge.automations.Fires
import io.cortexkit.alfonso.bridge.automations.FiresOn
import io.cortexkit.alfonso.bridge.automations.Full
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.LineKey
import io.cortexkit.alfonso.bridge.automations.More
import io.cortexkit.alfonso.bridge.automations.Offer
import io.cortexkit.alfonso.bridge.automations.RemovedOn
import io.cortexkit.alfonso.bridge.automations.Sheet
import io.cortexkit.alfonso.bridge.automations.Shows
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.RowExplanation
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Test

class RemovedTest : ScreenTest() {
    private val id = "undo-once_df29283b8276d00e"
    private val reminderText = "This reminder came due while a restored copy of the data was in use. It may already have been sent, so it was not sent again."
    private val automationText = "This automation came due while a restored copy of the data was in use. It may already have run, so it was not run again."
    private val fallbackText = "The computer gives a newer reason for this removal."
    private val reminder = flow(id, named("One-time reminder"), Standing.Removed, null, icon = "alarm-clock", offer = Offer(false, false, false))
    private val automation = flow(id, named("One-time automation"), Standing.Removed, null, on = studio, offer = Offer(false, false, false))
    private val unknown = automation.copy(key = automation.key.copy(id = "future"), name = named("Future automation"))
    private val ordinary = reminder.copy(key = reminder.key.copy(id = "ordinary"), name = named("Ordinary removal"))

    private fun cause(text: String) = Trouble(
        says = Sentence(Language.English, listOf(Piece.Words(text))), short = null, help = null, doubt = null, reason = null,
        command = null, link = null, quotes = emptyList(), step = null, canTryAgain = false, code = null, details = null, computer = null,
    )

    private fun heading(computer: ComputerName, count: Long) =
        Line(LineKey.Computer(computer.key), Shows.Removed(RemovedOn(computer, count, count, More.No)))

    @Test
    fun `a reminder that was not sent again on the removed list`() {
        val list = page(View.Removed, listOf(heading(onPc, 1), line(reminder)), headOfRemoved)
            .copy(rowExplanations = listOf(RowExplanation(reminder.key, cause(reminderText))))
        looks("removed-undo-reminder", listOf(Display.Light, Display.Large)) { Area(list) }
    }

    @Test
    fun `the removed list puts each reason on its own row`() {
        val list = page(View.Removed, listOf(heading(onPc, 2), line(reminder), line(ordinary), heading(onStudio, 2), line(automation), line(unknown)), headOfRemoved)
            .copy(rowExplanations = listOf(
                RowExplanation(reminder.key, cause(reminderText)), RowExplanation(automation.key, cause(automationText)), RowExplanation(unknown.key, cause(fallbackText)),
            ))
        screen({ Area(list) }, display = Display.Long) {
            onNode(hasText("One-time reminder") and hasText(reminderText)).assertIsDisplayed()
            onNode(hasText("One-time automation") and hasText(automationText)).assertIsDisplayed()
            onNode(hasText("Future automation") and hasText(fallbackText)).assertIsDisplayed()
            onNode(hasText("Ordinary removal")).assertIsDisplayed()
            for (reason in listOf(reminderText, automationText, fallbackText)) onAllNodesWithText(reason).assertCountEquals(1)
        }
    }

    private fun details(card: Card, reason: String?) = page(
        View.Removed, listOf(line(card)), headOfRemoved,
        sheet = Sheet(
            card, if (card.key.computer == pc) onPc else onStudio,
            CameFrom.Template("undo-once", null, null), Fires(FiresOn.Once(1_777_595_400_000L), null), false, null,
            emptyList(), lastRuns(0), null, Details.Here(Full(null, null, emptyList(), emptyList(), 0, null)), null,
        ),
    ).copy(standingExplanation = reason?.let(::cause))

    @Test
    fun `a reminder that was not sent again in the details`() = looks("sheet-undo-reminder") { Area(details(reminder, reminderText)) }

    @Test
    fun `the details show the reason only when there is one`() {
        for ((card, reason) in listOf(reminder to reminderText, automation to automationText, unknown to fallbackText, ordinary to null)) {
            screen({ Area(details(card, reason)) }) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithContentDescription("Close").assertExists()
                for (text in listOf(reminderText, automationText, fallbackText)) {
                    onAllNodesWithContentDescription(text).assertCountEquals(if (text == reason) 1 else 0)
                }
            }
        }
    }
}
