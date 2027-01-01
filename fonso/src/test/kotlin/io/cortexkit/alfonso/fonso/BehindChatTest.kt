@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.fonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.PersonaSource
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.JourneyPage
import io.cortexkit.alfonso.bridge.features.NameOfModel
import io.cortexkit.alfonso.bridge.features.OnSetup
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.bridge.mailrules.RowWords
import io.cortexkit.alfonso.bridge.makeup.Summary
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line as ProgramLine
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import io.cortexkit.alfonso.bridge.setup.Also
import io.cortexkit.alfonso.bridge.setup.ApplyButton
import io.cortexkit.alfonso.bridge.setup.Begins
import io.cortexkit.alfonso.bridge.setup.Change
import io.cortexkit.alfonso.bridge.setup.Harness
import io.cortexkit.alfonso.bridge.setup.History
import io.cortexkit.alfonso.bridge.setup.Known
import io.cortexkit.alfonso.bridge.setup.Line
import io.cortexkit.alfonso.bridge.setup.Member
import io.cortexkit.alfonso.bridge.setup.Model
import io.cortexkit.alfonso.bridge.setup.ModelList
import io.cortexkit.alfonso.bridge.setup.MoveCard
import io.cortexkit.alfonso.bridge.setup.MoveExplanation
import io.cortexkit.alfonso.bridge.setup.MoveQuestion
import io.cortexkit.alfonso.bridge.setup.MoveSheet
import io.cortexkit.alfonso.bridge.setup.MoveState
import io.cortexkit.alfonso.bridge.setup.Offered
import io.cortexkit.alfonso.bridge.setup.OnItsWay
import io.cortexkit.alfonso.bridge.setup.Page
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.setup.Plan
import io.cortexkit.alfonso.bridge.setup.PlanChanges
import io.cortexkit.alfonso.bridge.setup.PlanNews
import io.cortexkit.alfonso.bridge.setup.PlanRow
import io.cortexkit.alfonso.bridge.setup.PlanSheet
import io.cortexkit.alfonso.bridge.setup.QuestionId
import io.cortexkit.alfonso.bridge.setup.Quiet
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.bridge.setup.QuietRow
import io.cortexkit.alfonso.bridge.setup.ReportsTo
import io.cortexkit.alfonso.bridge.setup.Role
import io.cortexkit.alfonso.bridge.setup.SetupTab
import io.cortexkit.alfonso.bridge.setup.Sign
import io.cortexkit.alfonso.bridge.setup.Start
import io.cortexkit.alfonso.bridge.setup.StartState
import io.cortexkit.alfonso.bridge.setup.Step
import io.cortexkit.alfonso.bridge.setup.StepName
import io.cortexkit.alfonso.bridge.setup.StepState
import io.cortexkit.alfonso.bridge.setup.StopNews
import io.cortexkit.alfonso.bridge.setup.Target
import io.cortexkit.alfonso.bridge.setup.Team
import io.cortexkit.alfonso.bridge.setup.TextChange
import io.cortexkit.alfonso.bridge.setup.TextPart
import io.cortexkit.alfonso.bridge.setup.ToolChange
import io.cortexkit.alfonso.bridge.setup.Trouble
import io.cortexkit.alfonso.bridge.setup.Until
import io.cortexkit.alfonso.bridge.setup.WaitsFor
import io.cortexkit.alfonso.bridge.setup.WayBack
import io.cortexkit.alfonso.bridge.setup.WhyNot
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Team and setup behind a chat, with their sheets. */
class BehindChatTest : ScreenTest() {
    private val juniper = FonsoId("juniper")
    private val tally = FonsoId("tally")
    private val opus = Model("anthropic", "claude-opus-5-6", null, null)
    private val claudeCode = Harness("claude-code", null, Program.ClaudeCode)
    private val names = listOf(NameOfModel("anthropic/claude-opus-5-6", "Claude Opus 5.6"), NameOfModel("anthropic/claude-sonnet-5", "Claude Sonnet 5"))
    private val team = Team(
        "Harbour walk", null, "Makes the printed handout for the harbour walk and keeps it true to the tide.", ReportsTo.Fonso(Member(tally, "Tally", Role.WorkspaceHead, null, null)),
        emptyList(), null,
        listOf(
            Member(juniper, "Juniper", Role.Head, null, null),
            Member(FonsoId("wren"), "Wren", null, "Draws the maps and the signs", Sign.Asleep),
            Member(FonsoId("ember"), "Ember", null, "Answers letters about the walk", Sign.DoNotDisturb),
        ),
    )
    private val sleep = QuietRow(QuietKind.Sleep, null, listOf(Until.OneHour, Until.Morning, Until.IEndIt), canEnd = false, isSending = false, news = null)
    private val disturb = sleep.copy(kind = QuietKind.DoNotDisturb, state = Quiet.ByPerson(now + 3_240_000), canEnd = true)
    private val tab = SetupTab(PersonaInfo("SWE head", PersonaSource.BuiltIn), Harness("opencode2", "OpenCode", Program.OpenCode), opus, PlanRow.Waits, true, Known.Yes, null, null, listOf(disturb, sleep), null, null)
    private val its = Page(juniper, ComputerKey("studio"), Known.Yes, now, isCurrent = true, team = team, setup = tab)
    private val page = SetupPage(
        Place.Setup, "Juniper", Face("juniper.png", Rgb(0x4f9c8a)), ComputerName("studio", null), false, its,
        listOf("juniper", "tally", "wren", "ember").map { FaceOf(FonsoId(it), Face("$it.png", null)) }, names, modelsTrouble = null, refused = emptyList(),
        stoppedExplanation = null,
    )
    private val madeOf = Summary(24, 3, 2)

    private fun with(tab: SetupTab) = page.copy(its = its.copy(setup = tab))
    private fun shows(page: SetupPage?, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit =
        { BehindChatScreen(page, madeOf, null, null, { heard += it }, { heard += it }, { heard += it }, { heard += it }) }

    @Test
    fun team() {
        val shown = page.copy(place = Place.Team)
        looks("116-team", Display.all, content = shows(shown))
        val head = team.copy(reportsTo = ReportsTo.You, reports = team.inProject.drop(1).map { it.copy(purpose = null, role = Role.HeadOfProject("Harbour walk")) }, workspaceMemory = "Harbour", inProject = emptyList())
        looks("116-team-of-a-workspace", content = shows(shown.copy(its = its.copy(team = head))))
        looks("116-team-with-its-project", content = shows(shown.copy(its = its.copy(team = team.copy(projectId = "harbour-walk")))))
        looks("116-team-old", content = shows(shown.copy(its = its.copy(isCurrent = false, readAt = now - 7_200_000))))
        looks("116-team-not-offered", content = shows(shown.copy(its = its.copy(details = Known.NotOffered, team = Team(null, null, null, null, emptyList(), null, emptyList())))))
        looks("116-not-yet", content = shows(shown.copy(its = null)))
    }

    @Test
    fun setup() {
        looks("117-setup", Display.all, content = shows(page))
        looks("117-setup-no-harnesses", content = shows(with(tab.copy(plan = null, canMove = false, targets = Known.Failed))))
        looks("117-setup-quiet-trouble", content = shows(with(tab.copy(quiet = listOf(disturb.copy(isSending = true), sleep.copy(news = Trouble.NotSent))))))
        looks("117-setup-starts", content = shows(with(tab.copy(canMove = false, start = Start(claudeCode, StartState.OnItsWay(OnItsWay.Sending))))))
        looks("117-setup-not-known", content = shows(with(tab.copy(start = Start(claudeCode, StartState.Trouble(Trouble.NotKnown))))))
    }

    private val plan = Plan(
        7, Begins.AtRebuild(Also(now + 9_540_000, atReduction = true)),
        PlanChanges(
            null, listOf(ToolChange("Read a file", "aft", Change.Changed, "{\n  \"path\": \"text\"\n}" to "{\n  \"path\": \"text\",\n  \"from\": \"number\"\n}"), ToolChange("Open a page", "colliculus", Change.Added, null)),
            listOf(TextChange(TextPart.Titled("Project instructions"), "prefrontal", Change.Changed, listOf(Line.Before("Check the walking times."), Line.After("Check the walking times against the tide table.")), false)),
            notices = false,
        ),
        isInternal = false, seesNow = opus, buttons = listOf(ApplyButton.AtReduction, ApplyButton.Now), canTap = true, cannotWait = false, mayLoseThinking = false, isWorking = false, tap = null, news = null,
    )

    private fun waits(plan: Plan) = shows(with(tab.copy(planSheet = PlanSheet.Waits(plan))))

    @Test
    fun plan() {
        looks("118-plan", Display.all, content = waits(plan))
        looks("118-plan-sending", content = waits(plan.copy(canTap = false, tap = OnItsWay.Sending)))
        looks("118-plan-checking", content = waits(plan.copy(canTap = false, tap = OnItsWay.Checking)))
        looks("118-plan-replaced", content = waits(plan.copy(news = PlanNews.Replaced, isWorking = true, mayLoseThinking = true)))
        looks("118-plan-internal", content = waits(plan.copy(changes = PlanChanges(null, emptyList(), emptyList(), false), isInternal = true, buttons = listOf(ApplyButton.WithNextMessage), cannotWait = true, begins = Begins.CannotWait)))
        looks("118-plan-reading", content = shows(with(tab.copy(planSheet = PlanSheet.Reading))))
        looks("118-plan-failed", content = shows(with(tab.copy(planSheet = PlanSheet.Failed))))
        looks("118-plan-nothing", content = shows(with(tab.copy(planSheet = PlanSheet.NothingWaits))))
    }

    @Test
    fun `a button of the plan names the plan that was on the screen`() {
        val heard = ArrayList<Any>()
        screen(waits(plan).let { shows(with(tab.copy(planSheet = PlanSheet.Waits(plan))), heard) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Apply now").performTouchInput { click() }
            assertEquals(listOf<Any>(OnSetup.Apply(7, ApplyButton.Now)), heard)
        }
    }

    private val question = MoveQuestion(QuestionId(3), claudeCode, opus, History.Copied(WayBack.ComesBack), null, false, true)
    private fun asks(question: MoveQuestion, heard: MutableList<Any> = ArrayList()) = shows(with(tab.copy(moveSheet = MoveSheet.Question(question))), heard)

    @Test
    fun move() {
        looks("119-move", Display.all, content = asks(question))
        val harnesses = listOf(
            Target(claudeCode, "corpus", Offered.Yes(History.Copied(WayBack.ComesBack), null)), Target(Harness("opencode2", "OpenCode", Program.OpenCode), "corpus", Offered.No(WhyNot.RunsOnIt)),
            Target(Harness("broca", null, Program.ModelRunner), "broca", Offered.No(WhyNot.NotReady(listOf("hippocampus")))),
        )
        looks("119-harnesses", content = shows(with(tab.copy(moveSheet = MoveSheet.Harnesses(harnesses)))))
        looks("119-models", content = shows(with(tab.copy(moveSheet = MoveSheet.Models(claudeCode, ModelList.Models(listOf(opus, Model("anthropic", "claude-sonnet-5", null, null))))))))
        looks("119-models-none", content = shows(with(tab.copy(moveSheet = MoveSheet.Models(claudeCode, ModelList.NothingToChoose(ModelsWhy.NoLoginFits))))))
        val openCodeLine = ProgramLine(ComputerKey("studio"), Program.OpenCode, Says.Found, InstallKind.SetUp("1.2"), OpenWith.SetUp, null, null)
        looks(
            "119-models-program", Display.all,
            content = shows(with(tab.copy(moveSheet = MoveSheet.Models(Harness("opencode2", "OpenCode 2", Program.OpenCode), ModelList.NothingToChoose(ModelsWhy.Program(openCodeLine)))))),
        )
        looks("119-models-reading", content = shows(with(tab.copy(moveSheet = MoveSheet.Models(claudeCode, null)))))
        looks("119-move-notice", content = asks(question.copy(notice = LONG, canConfirm = false, hasChanged = true)))
    }

    @Test
    fun `a move sheet for a missing program opens the sheet over it and keeps the move open`() {
        val line = ProgramLine(ComputerKey("studio"), Program.OpenCode, Says.Found, InstallKind.SetUp("1.2"), OpenWith.SetUp, null, null)
        val harness = Harness("opencode2", "OpenCode 2", Program.OpenCode)
        var moveSheet by mutableStateOf<MoveSheet>(MoveSheet.Models(harness, ModelList.NothingToChoose(ModelsWhy.Program(line))))
        val opened = ArrayList<Pair<ComputerKey, Program>>()
        val heard = ArrayList<Any>()
        screen({
            BehindChatScreen(
                with(tab.copy(moveSheet = moveSheet)), madeOf, null, null, { heard += it }, { heard += it }, { heard += it }, { heard += it }, null,
                opensProgram = { computer, program -> opened += computer to program },
            )
        }) {
            onAllNodesWithText("Needs OpenCode 2, and yours on", substring = true).assertCountEquals(1)
            onNodeWithText("Set up…").performTouchInput { click() }
            assertEquals(listOf(ComputerKey("studio") to Program.OpenCode), opened)
            // Opening the program's sheet sent no command to the move itself, and once the program is there the model rows are back.
            assertEquals(emptyList<Any>(), heard)
            moveSheet = MoveSheet.Models(harness, ModelList.Models(listOf(opus)))
            mainClock.advanceTimeBy(1_000)
            onAllNodesWithText("Set up…").assertCountEquals(0)
        }
    }

    @Test
    fun `the whole notice has to be in sight before the yes`() {
        val heard = ArrayList<Any>()
        screen(asks(question.copy(notice = LONG, canConfirm = false), heard)) {
            mainClock.advanceTimeBy(1_000)
            draw()
            assertEquals(emptyList<Any>(), heard)
            var presses = 0
            while (heard.isEmpty() && presses++ < 12) {
                onNodeWithText("Scroll down to move").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                draw()
            }
            assertEquals(listOf<Any>(OnSetup.NoticeShown(QuestionId(3))), heard)
        }
    }

    private val moving = MoveCard(
        "sw_1", claudeCode, MoveState.Moves,
        listOf(
            Step(StepName.Pause, StepState.Done, null), Step(StepName.Summarize, StepState.Running, 340L to 880L), Step(StepName.Translate, StepState.NotYet, null),
            Step(StepName.Check, StepState.NotYet, null), Step(StepName.MoveMemory, StepState.NotYet, null), Step(StepName.SetUp, StepState.NotYet, null), Step(StepName.Start, StepState.NotYet, null),
        ),
        canStop = true, stop = null, stopNews = null, canTryAgain = false,
    )

    private fun moves(card: MoveCard) = shows(with(tab.copy(plan = null, canMove = false, card = card)))

    @Test
    fun moving() {
        looks("120-moving", Display.all, content = moves(moving))
        looks("120-moving-waits", content = moves(moving.copy(steps = listOf(Step(StepName.Pause, StepState.Waiting(now + 600_000, WaitsFor.ToolCall), null)), stop = OnItsWay.Sending)))
        looks("120-moving-stuck", content = moves(moving.copy(state = MoveState.Stuck(null), steps = listOf(Step(StepName.Pause, StepState.Done, null), Step(StepName.Import, StepState.Failed, null)), canTryAgain = true, stopNews = StopNews.TooLate, canStop = false)))
        looks("120-moving-stopped", content = moves(moving.copy(state = MoveState.Stopped(true, StepName.Summarize, null), steps = emptyList(), canStop = false)))
        looks("120-moving-stuck-says", content = moves(moving.copy(state = MoveState.Stuck(REFUSED), steps = listOf(Step(StepName.Pause, StepState.Done, null), Step(StepName.MoveMemory, StepState.Failed, null)), canTryAgain = true, canStop = false)))
        looks("120-moving-stopped-says", Display.all, content = moves(moving.copy(state = MoveState.Stopped(false, StepName.Import, STAYED), steps = emptyList(), canStop = false)))
        looks("120-moving-done", content = moves(moving.copy(state = MoveState.Done, steps = emptyList(), canStop = false)))
    }

    @Test
    fun `a stopped move keeps its heading and steps and says what to do before starting a new move`() {
        val help = "Raise the limit or wait for it to reset before starting a new move."
        val explanation = MoveExplanation(
            Sentence(Language.English, listOf(
                Piece.Words("The Fonso’s chat needed a summary first, but a spending limit is reached. Nothing moved. Limit reset: "),
                Piece.Time(1_700_007_200_000L, TimeForm.Moment), Piece.Words("."),
            )),
            Sentence(Language.English, listOf(Piece.Words(help))),
        )
        fun withMove(card: MoveCard) = with(tab.copy(plan = null, canMove = false, card = card))
        val stopped = moving.copy(
            state = MoveState.Stopped(false, StepName.Summarize, null), canStop = false,
            steps = moving.steps.map { if (it.name == StepName.Summarize) it.copy(state = StepState.Failed, count = null) else it },
        )
        var current by mutableStateOf(withMove(moving))
        screen({ shows(current)() }) {
            onNodeWithText("Moving to Claude Code").assertExists()
            runOnUiThread { current = withMove(stopped) }
            onNodeWithText("It stopped while summarizing its history.").assertExists()
            runOnUiThread { current = current.copy(stoppedExplanation = explanation) }
            onNodeWithText("The move stopped.", substring = true).assertExists()
            val reason = onNodeWithText("Nothing moved. Limit reset:", substring = true).fetchSemanticsNode()
            val written = reason.config[SemanticsProperties.Text].joinToString()
            assertTrue(written, Regex("""\b\d{1,2}:\d{2}\b""").containsMatchIn(written))
            onNodeWithText(help).assertExists()
            onNodeWithText("Summarizing its history").assertExists()
            onNodeWithText("It stopped while summarizing its history.").assertDoesNotExist()
            onNodeWithText("Try again").assertDoesNotExist()
            onNodeWithText("Stop the move").assertDoesNotExist()
        }
    }

    @Test
    fun sleep() {
        fun opens(row: String): AndroidComposeUiTest<*>.() -> Unit = {
            onNode(hasScrollToNodeAction()).performScrollToNode(hasText(row))
            onNodeWithText(row).performTouchInput { click() }
        }
        looks("121-sleep", Display.all, before = opens("Sleep"), content = shows(page))
        looks("121-do-not-disturb", before = opens("Do not disturb"), content = shows(page))
    }

    @Test
    fun `each thing to press on the setup says what it is`() {
        val heard = ArrayList<Any>()
        screen(shows(page, heard)) {
            for (text in listOf("New plan", "Move to another harness…", "Made of", "Team", "Context")) onNodeWithText(text).performTouchInput { click() }
            onNodeWithText("Sleep").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("For 1 hour").performTouchInput { click() }
            assertEquals(
                listOf(
                    OnSetup.OpenPlan, OnSetup.OpenMove, ToBehind.MadeOf, OnSetup.Turn(Place.Team), OnSetup.Turn(Place.Context), OnSetup.Quieten(QuietKind.Sleep, Until.OneHour),
                ),
                heard,
            )
        }
    }

    private val studio = ComputerKey("studio")
    private fun offers(vararg lacks: AppPart) = Offers(listOf(studio), if (lacks.isEmpty()) emptyList() else listOf(Lacks(studio, lacks.toList())))

    @Test
    fun `a way is only there where the Fonso's computer offers it, or hasn't said yet`() {
        val journey = JourneyPage("Juniper", io.cortexkit.alfonso.bridge.journey.Page(juniper, io.cortexkit.alfonso.bridge.journey.Row(canOpen = true), null, null, null, null), null)
        val ways = listOf(
            Triple(Place.Setup, "Made of", AppPart.MadeOf), Triple(Place.Setup, "Move to another computer…", AppPart.Move), Triple(Place.Setup, "Context", AppPart.Context),
            Triple(Place.Team, "Hire a Fonso…", AppPart.Hiring),
        )
        fun isThere(place: Place, words: String, offers: Offers): Boolean {
            var isThere = false
            screen({ CompositionLocalProvider(LocalOffers provides offers) { BehindChatScreen(page.copy(place = place), null, null, journey, {}, {}, {}, {}, computer = studio) } }, Display.Long) {
                isThere = onAllNodesWithText(words).fetchSemanticsNodes().isNotEmpty()
            }
            return isThere
        }
        for ((place, words, part) in ways) {
            assertEquals("$words, on a computer without it", false, isThere(place, words, offers(part)))
            assertEquals("$words, on one that has it", true, isThere(place, words, offers(*(ways.map { it.third } - part).toTypedArray())))
            assertEquals("$words, and nobody knows yet", true, isThere(place, words, offers()))
        }
    }

    private fun words(text: String) = Sentence(Language.English, listOf(Piece.Words(text)))

    /** What the core says of the row that leads to the addresses of the Fonso. */
    private fun mail(isShown: Boolean, addresses: Long?) =
        MailContent(io.cortexkit.alfonso.bridge.mailrules.Row(isShown, addresses), RowWords(words("Mail"), addresses?.let { words("$it addresses") }), null, null, null)

    @Test
    fun `the row with the addresses is there when the core says so`() {
        val heard = ArrayList<Any>()
        fun row(mail: MailContent?): @Composable () -> Unit = { BehindChatScreen(page, madeOf, null, null, {}, {}, {}, { heard += it }, mail = mail) }
        looks("117-setup-mail", Display.all) { row(mail(isShown = true, 2))() }
        for (hidden in listOf(null, mail(isShown = false, 2))) screen(row(hidden)) { onNodeWithText("Mail").assertDoesNotExist() }
        // Nobody has read how many there are, and the row leads there all the same.
        screen(row(mail(isShown = true, null))) {
            onNodeWithText("Mail").performTouchInput { click() }
            assertEquals(listOf<Any>(ToBehind.Mail), heard)
        }
    }

    @Test
    fun `the project leads to its page once the computer has said which one it is, and where that page is offered`() {
        val id = "harbour-walk"
        for ((project, offers, leads) in listOf(Triple(null, offers(), false), Triple(id, offers(), true), Triple(id, offers(AppPart.Move), true), Triple(id, offers(AppPart.Project), false))) {
            val heard = ArrayList<Any>()
            val team = page.copy(place = Place.Team, its = its.copy(team = team.copy(projectId = project)))
            screen({ CompositionLocalProvider(LocalOffers provides offers) { BehindChatScreen(team, madeOf, null, null, {}, {}, {}, { heard += it }, computer = studio) } }) {
                onNodeWithText("Harbour walk").performTouchInput { click() }
                assertEquals(if (leads) listOf<Any>(ToBehind.Project(studio, id)) else emptyList(), heard)
            }
        }
    }

    /** Some computers name the project only by its id. That is never shown, and the page that opens has the name. */
    @Test
    fun `a project without a name is a row that leads to it, and with nothing to lead to there's none`() {
        for ((offers, isThere) in listOf(offers() to true, offers(AppPart.Project) to false)) {
            val heard = ArrayList<Any>()
            val unnamed = page.copy(place = Place.Team, its = its.copy(team = team.copy(project = null, projectId = "pj-harbour")))
            screen({ CompositionLocalProvider(LocalOffers provides offers) { BehindChatScreen(unnamed, madeOf, null, null, {}, {}, {}, { heard += it }, computer = studio) } }) {
                onNodeWithText("pj-harbour", substring = true).assertDoesNotExist()
                if (isThere) onNodeWithText("Project").performTouchInput { click() } else onNodeWithText("Project").assertDoesNotExist()
                assertEquals(if (isThere) listOf<Any>(ToBehind.Project(studio, "pj-harbour")) else emptyList(), heard)
            }
        }
    }

    @Test
    fun `the tab in front stays although it isn't offered, and whoever leaves it finds it again`() {
        var place by mutableStateOf(Place.Context)
        screen({ CompositionLocalProvider(LocalOffers provides offers(AppPart.Context)) { BehindChatScreen(page.copy(place = place), madeOf, null, null, {}, {}, {}, {}, computer = studio) } }) {
            onNodeWithText("Context").assertExists()
            place = Place.Team
            waitForIdle()
            onNodeWithText("Context").assertExists()
        }
    }

    @Test
    fun `a Fonso of the team leads to its page, and the one whose page this is doesn't`() {
        val heard = ArrayList<Any>()
        screen(shows(page.copy(place = Place.Team), heard)) {
            onNodeWithText("Tally").performTouchInput { click() }
            onNodeWithText("Wren").performTouchInput { click() }
            assertEquals(listOf<Any>(ToBehind.Fonso(tally), ToBehind.Fonso(FonsoId("wren"))), heard)
        }
    }

    @Test
    fun `a refusal in the computer's own words stands in the place of ours`() {
        for ((says, ours) in listOf(STAYED to 0, null to 1, " " to 1)) screen(moves(moving.copy(state = MoveState.Stopped(false, null, says), steps = emptyList(), canStop = false))) {
            onAllNodesWithText("The move stopped.", substring = true).assertCountEquals(ours)
            onAllNodesWithText(STAYED).assertCountEquals(1 - ours)
        }
    }

    private companion object {
        const val REFUSED = "Context and Memory Manager refused a step of the move, so the move couldn’t finish."
        const val STAYED = "Third-Party Harnesses refused a step of the move, so nothing moved. The Fonso goes on where it was."
        val LONG = (1..14).joinToString("\n\n") { "$it. Messages that Juniper hasn’t read yet are kept in the old chat, and somebody has to pass them on by hand." }
    }
}
