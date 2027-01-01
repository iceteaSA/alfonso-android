@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.fonso

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.context.Breakdown
import io.cortexkit.alfonso.bridge.context.Cache
import io.cortexkit.alfonso.bridge.context.Cause
import io.cortexkit.alfonso.bridge.context.Facts
import io.cortexkit.alfonso.bridge.context.Fills
import io.cortexkit.alfonso.bridge.context.NoSteps
import io.cortexkit.alfonso.bridge.context.Older
import io.cortexkit.alfonso.bridge.context.Part
import io.cortexkit.alfonso.bridge.context.PartRow
import io.cortexkit.alfonso.bridge.context.Progress
import io.cortexkit.alfonso.bridge.context.Share
import io.cortexkit.alfonso.bridge.context.StepKey
import io.cortexkit.alfonso.bridge.context.StepRow
import io.cortexkit.alfonso.bridge.context.StepsStand
import io.cortexkit.alfonso.bridge.context.Stretch
import io.cortexkit.alfonso.bridge.context.Summary
import io.cortexkit.alfonso.bridge.context.SummaryStands
import io.cortexkit.alfonso.bridge.context.Tokens
import io.cortexkit.alfonso.bridge.context.Verdict
import io.cortexkit.alfonso.bridge.features.ContextOf
import io.cortexkit.alfonso.bridge.features.ContextOn
import io.cortexkit.alfonso.bridge.features.ContextPage
import io.cortexkit.alfonso.bridge.features.ContextShown
import io.cortexkit.alfonso.bridge.features.ContextTab
import io.cortexkit.alfonso.bridge.features.NameOfModel
import io.cortexkit.alfonso.bridge.features.OnContext
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.features.StepsPiece
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.setup.Known
import io.cortexkit.alfonso.bridge.setup.Model
import io.cortexkit.alfonso.bridge.setup.Page
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.setup.SetupTab
import io.cortexkit.alfonso.bridge.setup.Team
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.TroubleActions
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What fills the context of a chat, and its steps. */
class ContextTest : ScreenTest() {
    private val minute = 60_000L
    private val juniper = FonsoId("juniper")
    private val face = Face("juniper.png", Rgb(0x4f9c8a))
    private val behind = SetupPage(
        Place.Context, "Juniper", face, ComputerName("studio", null), false,
        Page(
            juniper, ComputerKey("studio"), Known.Yes, now, true, Team(null, null, null, null, emptyList(), null, emptyList()),
            SetupTab(null, null, Model("anthropic", "claude-opus-5-6", null, null), null, false, Known.NotYet, null, null, emptyList(), null, null),
        ),
        emptyList(), listOf(NameOfModel("anthropic/claude-opus-5-6", "Claude Opus 5.6")), modelsTrouble = null, refused = emptyList(),
        stoppedExplanation = null,
    )

    private fun part(part: Part, tokens: Long, isEstimate: Boolean = true, things: Long? = null) = PartRow(part, Tokens(tokens, isEstimate), things)
    private val parts = listOf(
        part(Part.SystemPrompt, 9_400, false), part(Part.ToolDefinitions, 18_200, false), part(Part.Memory, 6_100, things = 31), part(Part.ProjectDocs, 3_800), part(Part.Summaries, 21_500),
        part(Part.Reasoning, 7_900), part(Part.RecentMessages, 24_600), part(Part.ToolCalls, 32_700),
    )
    private val breakdown = Breakdown(
        Tokens(124_200, false), 200_000, null, Share(0.621, false), false, parts, null, parts.map { Stretch(it.part, (it.tokens?.count ?: 0) / 200_000.0) }, true, now - 2 * minute,
    )

    private fun step(id: Int, at: Long, verdict: Verdict, kept: Double?, read: Long, wrote: Long, new: Long, out: Long, isBust: Boolean = false, cause: Cause? = null) = StepRow(
        StepKey("s$id"), at, verdict, isBust, kept, Tokens(read, false), Tokens(wrote, false), Tokens(new, false), Tokens(out, false), false, false, false, cause, null,
    )

    private val steps = listOf(
        step(1, now - 2 * minute, Verdict.Stable, 0.98, 121_000, 2_100, 318, 1_200),
        step(2, now - 25 * minute, Verdict.Bust, 0.22, 18_400, 61_000, 402, 840, isBust = true, cause = Cause.HistoryRebuilt),
        step(3, now - 26 * minute, Verdict.Stable, 0.99, 118_000, 1_400, 96, 310),
    )
    private val facts = Facts(StepsStand.Current, Older.Nothing, null, 0, 0, Cache(Share(0.94, false), 1, 212), Fills.Measured(breakdown), false, null)

    private fun page(facts: Facts, steps: List<StepRow> = this.steps, isStarting: Boolean = false, heardAt: Long? = null, summaryTrouble: Trouble? = null) = ContextPage(
        ContextOf(juniper, "Juniper", face), ContextOn(ComputerName("studio", null), Reach.Answering), isStarting,
        ContextShown.Tab(ContextTab(steps.chunked(2).map(::StepsPiece), facts, summaryTrouble, heardAt)),
    )

    private fun shows(page: ContextPage?, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit = { BehindChatScreen(behind, null, page, null, { heard += it }, { heard += it }, { heard += it }, { heard += it }) }

    private fun goesDown(to: Int): AndroidComposeUiTest<*>.() -> Unit = { onNode(hasScrollToIndexAction()).performScrollToIndex(to) }

    @Test
    fun context() {
        looks("122-context", Display.all, content = shows(page(facts)))
        looks("123-context-down", Display.all, goesDown(3), shows(page(facts)))
        looks("122-context-past", content = shows(page(facts.copy(fills = Fills.Measured(breakdown.copy(isPastTheWindow = true, rest = Tokens(1_300, true))), fillsFailed = true))))
        looks("122-context-summary", content = shows(page(facts.copy(summary = Summary(SummaryStands.Running, null, Progress(34, 120), null, 2, now - 5 * minute, null, null), fills = Fills.StartsWithNextMessage))))
        val noModel = Summary(SummaryStands.NoModel, "Context and Memory Manager may use no model on studio. Allow one in its settings, and the older messages are summarized again.", null, 5, null, null, null, null)
        looks("122-context-no-model", content = shows(page(facts.copy(summary = noModel))))
        looks("122-context-not-managed", content = shows(page(facts.copy(fills = Fills.NotManaged(Tokens(88_000, false)), steps = StepsStand.Unavailable(NoSteps.NotOffered), cache = Cache(null, 0, 0)), emptyList())))
        looks("122-context-reading", content = shows(page(facts.copy(fills = Fills.Reading, steps = StepsStand.Unavailable(NoSteps.NotOffered), cache = Cache(null, 0, 0)), emptyList(), isStarting = true)))
        val silent = Reach.Silent(now - 2 * 60 * minute, SilentReason.NoAnswer)
        val unread = page(facts.copy(fills = Fills.Reading, steps = StepsStand.Reading, older = Older.Exist, cache = Cache(null, 0, 0)), emptyList())
        looks("122-context-silent", content = shows(unread.copy(on = ContextOn(ComputerName("studio", null), silent))))
        looks("122-context-nowhere", content = shows(page(facts).copy(on = null)))
        looks("122-context-not-yet", content = shows(null))
    }

    @Test
    fun `what stopped a summary`() {
        fun line(words: String) = Sentence(Language.English, listOf(Piece.Words(words)))
        fun trouble(says: String, help: String, reason: String? = null, details: String? = null) = Trouble(
            says = line(says), short = null, help = line(help), doubt = null, reason = reason?.let(::line), command = null,
            link = null, quotes = emptyList(), step = null, canTryAgain = false, code = null, details = details, computer = "studio",
        )
        val noModel = trouble(
            "No AI model can summarize this chat at the moment.",
            "If you want that, allow it in the settings of AI Model Routing.",
            "A model that can do this needs your key for example-provider, which costs money for each use. You haven’t allowed the key to be used automatically, so nothing was spent.",
            "The pay-per-use key for example-provider could take this job, but it is used only when a model is named.",
        )
        val approval = trouble(
            "The price or the account for this chat’s summary changed after your spending limit was checked.",
            "The limit is checked again for the next summary.",
            details = "The earlier spending approval no longer covers this summary. The next one asks for the current cost.",
        )
        val checking = trouble(
            "This chat’s summaries wait because the spending on your other computers couldn’t be checked.",
            "It’s tried again every few minutes.",
        )
        fun summary(name: String, stands: SummaryStands, trouble: Trouble?, next: Long? = null) {
            val row = Summary(stands, null, null, 36, null, null, next, null)
            val page = page(facts.copy(summary = row, fills = Fills.StartsWithNextMessage), summaryTrouble = trouble)
            looks(name) {
                BehindChatScreen(behind, null, page, null, {}, {}, {}, {}, troubleActions = TroubleActions({ _, _ -> }, {}, { true }))
            }
        }
        summary("context-summary-reason", SummaryStands.NoModel, noModel)
        summary("context-summary-approval", SummaryStands.Paused, approval)
        summary("context-summary-spending-limit", SummaryStands.WaitsForSpendLimit, null, now + 60 * minute)
        summary("context-summary-spending-check", SummaryStands.WaitsForSpendCheck, checking, now + 5 * minute)
    }

    @Test
    fun older() {
        looks("123-older-not-loaded", before = goesDown(6), content = shows(page(facts.copy(steps = StepsStand.Resting, older = Older.NotLoaded, wholeDownTo = StepKey("s1"), undated = 2, unreadable = 3), heardAt = now - 60 * minute)))
        looks("123-older-loading", before = goesDown(6), content = shows(page(facts.copy(older = Older.Loading))))
    }

    /** The next ones are asked for before the last row is reached, and once for each page that has come. */
    @Test
    fun `older steps are asked for near the end and not before`() {
        val many = (1..300).map { step(it, now - it * minute, Verdict.Stable, 0.98, 121_000, 2_100, 318, 1_200) }
        val heard = ArrayList<Any>()
        screen(shows(page(facts.copy(older = Older.Exist), many), heard)) {
            assertEquals(emptyList<Any>(), heard)
            goesDown(150)()
            assertEquals(emptyList<Any>(), heard)
            goesDown(295)()
            mainClock.advanceTimeBy(100)
            waitForIdle()
            assertTrue(heard.isNotEmpty() && heard.all { it == OnContext.NearTheEnd })
        }
    }

    @Test
    fun `try again asks for the older ones`() {
        val heard = ArrayList<Any>()
        screen(shows(page(facts.copy(older = Older.NotLoaded)), heard)) {
            goesDown(8)()
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf<Any>(OnContext.NearTheEnd), heard)
        }
    }
}
