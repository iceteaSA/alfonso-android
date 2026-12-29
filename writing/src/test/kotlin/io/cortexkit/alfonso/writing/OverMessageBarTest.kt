@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.writing

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextLayoutResult
import io.cortexkit.alfonso.bridge.commands.ChoiceOption
import io.cortexkit.alfonso.bridge.commands.CommandKey
import io.cortexkit.alfonso.bridge.commands.Doing
import io.cortexkit.alfonso.bridge.commands.Ended
import io.cortexkit.alfonso.bridge.commands.Field
import io.cortexkit.alfonso.bridge.commands.Given
import io.cortexkit.alfonso.bridge.commands.How
import io.cortexkit.alfonso.bridge.commands.HowPressed
import io.cortexkit.alfonso.bridge.commands.Notice
import io.cortexkit.alfonso.bridge.commands.OpenRun
import io.cortexkit.alfonso.bridge.commands.Opens
import io.cortexkit.alfonso.bridge.commands.OpensKind
import io.cortexkit.alfonso.bridge.commands.Page
import io.cortexkit.alfonso.bridge.commands.Preview
import io.cortexkit.alfonso.bridge.commands.PreviewState
import io.cortexkit.alfonso.bridge.commands.Row
import io.cortexkit.alfonso.bridge.commands.RunButton
import io.cortexkit.alfonso.bridge.commands.Summary
import io.cortexkit.alfonso.bridge.commands.SummaryStep
import io.cortexkit.alfonso.bridge.commands.Table
import io.cortexkit.alfonso.bridge.commands.TableRow
import io.cortexkit.alfonso.bridge.commands.Tone
import io.cortexkit.alfonso.bridge.commands.WhyNothing
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** What stands above the bar: names and commands. */
class OverMessageBarTest : ScreenTest() {
    private val bar = BarPage(toJuniper, hasButton = true, isWriting = true)
    private val rest = bar.copy(isWriting = false)
    private val most = listOf(Display.Light, Display.Large)

    @Test
    fun names() {
        looks("over-names", Display.all) { Stand(bar, TextFieldState("Ask @Ju"), OverPage.Names(people, 1)) }
        looks("over-names-room", Display.all) { Stand(BarPage(toRoom, isWriting = true), TextFieldState("@"), OverPage.Names(inRoom, null)) }
    }

    @Test
    fun commands() {
        looks("over-commands", Display.all) { Stand(bar.copy(choosesCommand = true), TextFieldState("/"), OverPage.Commands(listed, null)) }
        looks("over-card", Display.all) { with(card) { Stand(bar.copy(card = this), over = OverPage.ACard(this)) } }
        fun stands(name: String, card: io.cortexkit.alfonso.bridge.commands.Card, on: List<Display> = listOf(Display.Light)) = looks(name, on) { Stand(rest.copy(card = card), over = OverPage.ACard(card)) }
        val runs = card.copy(canBeChanged = false, canBeDropped = false, run = card.run!!.copy(isOn = false), doing = Doing.Runs)
        stands("over-card-runs", runs)
        stands("over-card-reads", card.copy(preview = Preview(PreviewState.Reads, null), run = card.run!!.copy(isOn = false)))
        stands("over-card-not-read", card.copy(preview = Preview(PreviewState.Failed, null), run = card.run!!.copy(isOn = false)))
        stands("over-card-needs-values", card.copy(rows = listOf(card.rows[0].copy(field = Field.Number("0"), isNotTaken = true)), preview = Preview(PreviewState.NeedsValues, null), run = null))
        stands("over-card-cannot", card.copy(preview = Preview(PreviewState.IsThere, shown.copy(isPossible = false, reason = "summary_running")), run = card.run!!.copy(isOn = false)))
        stands("over-card-joins", card.copy(joinsSummary = true))
        stands("over-card-held", card.copy(run = RunButton(HowPressed(isHeld = true, isChecked = true), isOn = true), notice = Notice.Hold))
        stands("over-card-approval", runs.copy(doing = Doing.WaitsForApproval))
        stands("over-card-nothing-ran", card.copy(notice = Notice.NothingRan(WhyNothing.NotReached)), most)
        stands(
            "over-card-values",
            card.copy(
                rows = listOf(
                    Row("to", "For whom", Field.Fonso("Moss"), false), Row("why", "Reason", Field.Text("The old notes"), false),
                    Row("how", "How much", Field.Choice(listOf(ChoiceOption("a", "Only tools"), ChoiceOption("b", "Everything"), ChoiceOption("c", "Only what is older than a day")), "b"), false),
                    Row("now", "At once", Field.Switch(true), false), Row("x", "Budget", Field.Fixed, false),
                ),
            ),
            most,
        )
        val stops = card.copy(
            key = stopAll, title = "Stop everything", rows = emptyList(), run = RunButton(HowPressed(isHeld = true, isChecked = false), isOn = true),
            preview = Preview(PreviewState.IsThere, shown.copy(effect = "Ends the reply and stops everything this chat started. What is already done stays done.", facts = listOf(fact("Replies being written", "1")))),
        )
        stands("over-card-stop", stops)
        stands("over-card-reply-not-ended", stops.copy(notice = Notice.ReplyNotEnded))
        val summary = Summary(SummaryStep.Runs, 1_199, 340, 1, now - 120_000, 859)
        stands("over-summary", runs.copy(canBeDropped = true, run = null, doing = Doing.Summarizes(summary)), Display.all)
        stands("over-summary-done", runs.copy(canBeDropped = true, run = null, doing = Doing.Summarizes(summary.copy(step = SummaryStep.Finished(now), done = 1_199, runs = 4, started = now - 240_000))))
        stands("over-summary-sign-in", runs.copy(canBeDropped = true, run = null, doing = Doing.Summarizes(summary.copy(step = SummaryStep.WaitsForPerson))))
        stands("over-summary-failed", runs.copy(canBeDropped = true, run = null, doing = Doing.Summarizes(summary.copy(step = SummaryStep.FailedRun(now + 240_000)))))
        val tools = card.copy(
            key = CommandKey("aft", "status"), title = "Code tools status", rows = emptyList(), run = null,
            preview = Preview(
                PreviewState.IsThere,
                shown.copy(
                    effect = null, facts = listOf(fact("Search", "Ready", Tone.Success), fact("Code map", "Ready", Tone.Success), fact("Errors", "2", Tone.Danger), fact("Warnings", null)),
                    table = Table(listOf("Files", "Errors"), listOf(TableRow("Kotlin", listOf(fact("", "812"), fact("", "2", Tone.Danger))), TableRow("Rust", listOf(fact("", "472"), fact("", "0"))))),
                ),
            ),
        )
        stands("over-card-looks", tools)
        looks("over-card-table", most, before = { onNodeWithText("Show details").performTouchInput { click() } }) { Stand(rest.copy(card = tools), over = OverPage.ACard(tools)) }
    }

    @Test
    fun ends() {
        fun ended(name: String, how: How, opens: Opens? = null, on: List<Display> = listOf(Display.Light)) =
            looks(name, on) { Stand(rest, over = OverPage.AnEnd(Ended(summarize, "Summarize history", how, facts.take(2), opens))) }
        ended("over-end", How.Applied, Opens(OpensKind.Artifact, "a"), Display.all)
        ended("over-end-open", How.Open)
        ended("over-end-nothing", How.NothingRan(WhyNothing.Said("approval_declined")))
        ended("over-end-other-word", How.OtherWord("parked"))
        val left = listOf(fact("Stopped", "3"), fact("Paused, can go on later", "1"), fact("May still be running", "1"))
        looks("over-end-stop-incomplete", most) { Stand(rest, over = OverPage.AnEnd(Ended(stopAll, "Stop everything", How.StopIncomplete, left, null))) }
    }

    @Test
    fun `the button that closes an end stays in one line with the largest letters`() =
        screen({ Stand(rest, over = OverPage.AnEnd(Ended(summarize, "Summarize history", How.Applied, facts.take(2), Opens(OpensKind.Artifact, "a")))) }, Display.Large) {
            val layout = ArrayList<TextLayoutResult>()
            onNodeWithText("Dismiss", useUnmergedTree = true).performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(layout) }
            assertEquals(1, layout.single().lineCount)
        }

    @Test
    fun `the line at the end of the chat`() = looks("command-line", most) {
        androidx.compose.foundation.layout.Column {
            CommandAtEnd(Page(emptyList(), null, null, null, Summary(SummaryStep.Runs, 1_199, 340, 1, now, null)), toJuniper)
            CommandAtEnd(Page(emptyList(), null, null, OpenRun(summarize, "Summarize history"), null), toJuniper)
        }
    }

    @Test
    fun `each thing to press`() {
        fun taps(over: OverPage, words: String, expected: OnOver, isSaid: Boolean = false) {
            val heard = ArrayList<OnOver>()
            screen({ Stand(rest, over = over, onOver = { heard += it }) }) {
                (if (isSaid) onNodeWithContentDescription(words) else onNodeWithText(words)).performTouchInput { click() }
                waitForIdle()
                assertEquals(words, listOf(expected), heard)
            }
        }
        taps(OverPage.Names(people, null), "Mention Moss", OnOver.Mentions(people[2]), isSaid = true)
        taps(OverPage.Names(inRoom, null), "Mention everyone in this room", OnOver.Mentions(inRoom[3]), isSaid = true)
        taps(OverPage.Commands(listed, null), "How full the context is, and what fills it.", OnOver.Picks(listed[2].key))
        val end = Ended(summarize, "Summarize history", How.Applied, emptyList(), Opens(OpensKind.Question, "q"))
        taps(OverPage.AnEnd(end), "Open the ask", OnOver.OpensIt(end.opens!!))
        taps(OverPage.AnEnd(end), "Dismiss", OnOver.Dismisses)
    }

    @Test
    fun `a value that is typed and a run`() {
        val heard = ArrayList<Any>()
        screen({ Stand(rest.copy(card = card), over = OverPage.ACard(card), onOver = { heard += it }) { heard += it } }) {
            onNode(hasSetTextAction() and hasText("20")).performTextReplacement("30")
            waitForIdle()
            assertEquals(listOf(OnOver.Sets("keep", Given.Text("30"))), heard)
            heard.clear()
            // The name stands beside the button, and TalkBack hears it with the button.
            onNodeWithText("Summarize history", substring = true, useUnmergedTree = true).assertExists()
            onNodeWithContentDescription("Run Summarize history").performTouchInput { click() }
            onNodeWithContentDescription("Remove command").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(OnBar.Runs(shown.id, wasHeld = false), OnBar.DropsCommand), heard)
        }
    }
}
