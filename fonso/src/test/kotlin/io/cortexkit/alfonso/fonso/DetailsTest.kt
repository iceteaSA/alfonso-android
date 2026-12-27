@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.fonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.Badge
import io.cortexkit.alfonso.bridge.Bead
import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.ClosedLine
import io.cortexkit.alfonso.bridge.ComputerId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DetailsFacts
import io.cortexkit.alfonso.bridge.EventLine
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.Lanes
import io.cortexkit.alfonso.bridge.ListFacts
import io.cortexkit.alfonso.bridge.Mood
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.OnDetails
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.Speech
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.WorkFacts
import io.cortexkit.alfonso.bridge.WorkLine
import io.cortexkit.alfonso.bridge.WorkPart
import io.cortexkit.alfonso.bridge.details.Card
import io.cortexkit.alfonso.bridge.details.ClosedAsk
import io.cortexkit.alfonso.bridge.details.Doing
import io.cortexkit.alfonso.bridge.details.Event
import io.cortexkit.alfonso.bridge.details.First
import io.cortexkit.alfonso.bridge.details.Happened
import io.cortexkit.alfonso.bridge.details.Session
import io.cortexkit.alfonso.bridge.details.How
import io.cortexkit.alfonso.bridge.details.ItemChange
import io.cortexkit.alfonso.bridge.details.KindChoice
import io.cortexkit.alfonso.bridge.details.ModelName
import io.cortexkit.alfonso.bridge.details.Older
import io.cortexkit.alfonso.bridge.details.Outcome
import io.cortexkit.alfonso.bridge.details.Score
import io.cortexkit.alfonso.bridge.details.Tab
import io.cortexkit.alfonso.bridge.details.Transcript
import io.cortexkit.alfonso.bridge.details.WholeRequest
import io.cortexkit.alfonso.bridge.details.WorkKey
import io.cortexkit.alfonso.bridge.details.WorkKind
import io.cortexkit.alfonso.bridge.details.WorkRow
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.features.Lines
import io.cortexkit.alfonso.bridge.features.OnShells
import io.cortexkit.alfonso.bridge.features.OnWorker
import io.cortexkit.alfonso.bridge.features.OpenWorker
import io.cortexkit.alfonso.bridge.features.Part
import io.cortexkit.alfonso.bridge.features.ShellsPage
import io.cortexkit.alfonso.bridge.features.WorkerPage
import io.cortexkit.alfonso.bridge.shells.Choice
import io.cortexkit.alfonso.bridge.shells.Commands
import io.cortexkit.alfonso.bridge.shells.How as Ran
import io.cortexkit.alfonso.bridge.shells.ListState
import io.cortexkit.alfonso.bridge.shells.Phase
import io.cortexkit.alfonso.bridge.shells.Place
import io.cortexkit.alfonso.bridge.shells.ShellOutput
import io.cortexkit.alfonso.bridge.shells.ShellPage
import io.cortexkit.alfonso.bridge.shells.ShellRow
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.StepLines
import io.cortexkit.alfonso.bridge.shells.StopButton
import io.cortexkit.alfonso.bridge.shells.StopSaid
import io.cortexkit.alfonso.bridge.shells.Text
import io.cortexkit.alfonso.bridge.shells.TextId
import io.cortexkit.alfonso.bridge.shells.What
import io.cortexkit.alfonso.bridge.shells.Who
import io.cortexkit.alfonso.bridge.worker.Action
import io.cortexkit.alfonso.bridge.worker.Loss
import io.cortexkit.alfonso.bridge.worker.Notice
import io.cortexkit.alfonso.bridge.worker.Question
import io.cortexkit.alfonso.bridge.worker.State as WorkerState
import io.cortexkit.alfonso.bridge.worker.View as WorkerView
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.ui.FrameOfFonso
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Standing as Shown
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.StandsRow
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What a Fonso has done, and the commands that run for it. */
class DetailsTest : ScreenTest() {
    private val minute = 60_000L
    private val hour = 60 * minute
    private val studio = ComputerName("studio", null)
    private val juniper = FonsoId("juniper")
    private val row = HomeRow(
        juniper, "Juniper", null, emptyList(), "Harbour walk", Face("juniper.png", Rgb(0x4f9c8a)), Mood.Working, Badge(1, 0, exact = true), null, Standing.Working,
        Speech.Words(StyledText("The map is drawn.", emptyList())), Lanes.NoBoard, studio, ComputerKey("studio"), Reach.Answering, emptyList(), null,
    )

    private fun work(
        id: String, title: String?, doing: Doing, time: WorkTime, kind: WorkKind = WorkKind.Mason, part: WorkPart = WorkPart.Other, model: String? = null, score: Long? = null, below: Long = 0,
        of: String? = null, day: Long? = now,
    ) = WorkLine(
        part, WorkRow(WorkKey(kind, id), title?.let(::OwnWords), doing, null, time, model?.let { ModelName("Anthropic", it) }, score?.let(::Score), below, of?.let(::OwnWords), null, true, if (part == WorkPart.Other) day else null),
    )

    private val works = listOf(
        work("w1", "Measure the lower loop again", Doing.Running, WorkTime.Since(now - 12 * minute, 0), part = WorkPart.Running, model = "Opus 5.6"),
        work("w2", "Which signs stand at the lookout?", Doing.WaitsForAnswer, WorkTime.InState(now - 3 * minute), WorkKind.Sidekick, WorkPart.Running, below = 1),
        work("w3", "Draw the map for the handout", Doing.Ended(How.Done), WorkTime.Took(38 * minute, began = now - 47 * minute, ended = now - 9 * minute), score = 94),
        work("w4", "Find the tide tables of the last two years", Doing.Ended(How.Done), WorkTime.Took(4 * minute, began = now - 44 * minute, ended = now - 40 * minute), WorkKind.Sidekick, below = 1),
        work("w5", "Is the upper path safe in winter?", Doing.Ended(How.Failed), WorkTime.Took(11 * minute, began = now - 90 * minute, ended = now - 79 * minute), WorkKind.Consult),
        work("w6", "Count the benches", Doing.Ended(How.Stopped), WorkTime.Unknown, WorkKind.Campaign, of = "The handout", day = now - 26 * hour),
    )
    private val live = works[0].let { line -> line.copy(row = line.row.copy(transcript = Transcript("broca", "opencode2", "ses_2"))) }
    private val ask = NeedsRow(
        NeedsKey.Question(QuestionId("q1")), ComputerKey("studio"), 1, Asker(juniper, "Juniper", row.face), false, Words.Text("Is a wider sign all right for the east entrance?"),
        approvalWords = null, false, false, null, false, now - 3 * hour, null, null, false, studio, Reach.Answering, true, false,
    )
    private fun closed(id: String, question: String, outcome: Outcome, answer: String?, at: Long) = ClosedLine(ClosedAsk(QuestionId(id), OwnWords(question), outcome, answer, at))
    private val closed = listOf(
        closed("c1", "Which path should we recommend?", Outcome.Answered, "The upper path", now - 21 * hour),
        closed("c2", "Print the handout in color?", Outcome.Dismissed, null, now - 53 * hour),
        closed("c3", "May I ask the harbour office for the ferry times?", Outcome.Expired, null, now - 216 * hour),
    )
    private fun event(id: String, at: Long, what: Happened) = EventLine(Event(id, at, what))
    private fun item(text: String, change: ItemChange, bead: Bead) = Happened.Item(OwnWords(text), null, change, bead)
    private val timeline = listOf(
        event("e1", now - 8 * minute, Happened.Said(OwnWords("The map is drawn. I’m checking the walking times now."))),
        event("e2", now - 9 * minute, item("Draw the map for the handout", ItemChange.Done, Bead.Done)),
        event("e3", now - 9 * minute, item("Check the walking times against the tide table", ItemChange.Started, Bead.Active)),
        event("e4", now - 154 * minute, Happened.Said(OwnWords("The harbour office sent the ferry times."))),
        event("e5", now - 20 * hour, item("Decide about the wider sign", ItemChange.Waits(Target.YourAnswer(null, null)), Bead.WaitsForYou)),
        event("e6", now - 20 * hour, Happened.LaneAdded(OwnWords("Signs at the east entrance"), 3)),
        event("e7", now - 22 * hour, item("Ask for a second price", ItemChange.Removed, Bead.Pending)),
        event("e8", now - 22 * hour, Happened.LaneRetired(OwnWords("The old leaflet"))),
    )
    private val list = ListFacts(First.Read, Older.Nothing, 0)
    private val kinds = listOf(KindChoice(WorkKind.Mason, 1), KindChoice(WorkKind.Sidekick, 1), KindChoice(WorkKind.Consult, 0))
    private val facts = DetailsFacts(row, WorkFacts(list, kinds, null, 2, 2, 0), list, list, shellsOffered = true, null, null, null, null)
    private val details = Details(juniper, works, listOf(ask), closed, timeline, facts)

    /** In the frame of the home page, with its two buttons, its head, and an empty place for the dock. */
    private fun shows(
        details: Details?, shells: ShellsPage? = null, heard: MutableList<Any> = ArrayList(), fonso: FonsoId = juniper, on: ComputerKey = ComputerKey("studio"),
        wantsShells: Boolean = false, worker: WorkerPage? = null,
    ): @Composable () -> Unit = {
        val named = row.named()
        FrameOfFonso(say(named.name), named.face.color, { RoundButton(Sign.Menu, say(R.string.menu), {}) }, { RoundButton(Sign.Filter, say(R.string.home_filter), {}) }, {}, 80.dp) { room ->
            val head = @Composable { StandsRow(named.face, "juniper", Shown(Stands.Well, own("Working")), own("Harbour walk · studio")) }
            DetailsScreen(fonso, "Juniper", details, shells, room, head, { heard += it }, { heard += it }, { heard += it }, {}, computer = on, wantsShells = wantsShells,
                worker = worker, doesWorker = { heard += it })
        }
    }

    private fun opens(tab: String): AndroidComposeUiTest<*>.() -> Unit = { onNodeWithText(tab, substring = true).performScrollTo().performTouchInput { click() } }

    @Test
    fun work() {
        looks("32-work", Display.all, content = shows(details))
        looks("32-work-live-transcript", content = shows(details.copy(work = listOf(live) + works.drop(1))))
        looks("32-work-no-shells") { CompositionLocalProvider(LocalOffers provides offers(AppPart.Shells)) { shows(details)() } }
        looks("32-work-older", content = shows(details.copy(work = works.take(4), facts = facts.copy(work = facts.work.copy(list = ListFacts(First.Read, Older.Reading, 2))))))
        looks("32-work-nothing", content = shows(details.copy(work = emptyList(), facts = facts.copy(work = WorkFacts(list, emptyList(), null, 0, 0, 0)))))
        looks("32-work-of-a-kind", content = shows(details.copy(work = emptyList(), facts = facts.copy(work = facts.work.copy(list = list.copy(first = First.Reading), chosen = WorkKind.Mason)))))
        looks("32-old", content = shows(details.copy(facts = facts.copy(silent = studio, asOf = now - 2 * hour))))
        looks("32-refresh-failed", content = shows(details.copy(facts = facts.copy(trouble = BoardTrouble.Fails))))
        looks("32-away", content = shows(Details(juniper, emptyList(), emptyList(), emptyList(), emptyList(), facts.copy(silent = studio))))
        looks("32-not-yet", content = shows(null))
    }

    @Test
    fun asks() {
        looks("33-asks", Display.all, opens("Asks"), shows(details))
        looks("33-asks-none", before = opens("Asks"), content = shows(details.copy(open = emptyList(), closed = emptyList())))
    }

    @Test
    fun timeline() {
        looks("34-timeline", Display.all, opens("Timeline"), shows(details))
        looks("34-timeline-none", before = opens("Timeline"), content = shows(details.copy(timeline = emptyList())))
    }

    private val card = Card(
        works[2].row.copy(model = ModelName("Anthropic", "Claude Opus 5.6")),
        WholeRequest.Words(OwnWords("Draw one map of the harbour walk for a handout on A5. Show the upper path and the lower loop in two colors that also differ in black and white. Mark the ramp at the lookout, the two benches and the ferry.\n\nKeep the names of the streets as they are on the signs.")),
        "high", Transcript("broca", "opencode2", "ses_1"), emptyList(), null, false,
    )

    private fun with(card: Card) = details.copy(facts = facts.copy(card = card))

    @Test
    fun `a failure is cut in the list and whole on its card`() {
        val reason = "The map service could not open the saved chart.\nThe other charts were not changed."
        val failed = works[4].let { it.copy(row = it.row.copy(failure = OwnWords(reason))) }
        val list = shows(details.copy(work = listOf(failed)))
        val sheet = shows(with(card.copy(row = failed.row, transcript = null, effort = null, request = WholeRequest.Nothing)))
        looks("work-failure-row", Display.all + Display.LargeDark, content = list)
        looks("work-failure-card", Display.all + Display.LargeDark, content = sheet)
        screen(list) {
            val laid = mutableListOf<TextLayoutResult>()
            onNodeWithText("The map service could not open", substring = true, useUnmergedTree = true)
                .performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(laid) }
            assertEquals(1, laid.single().lineCount)
            assertTrue(laid.single().isLineEllipsized(0))
        }
        screen(sheet) { onNodeWithText(reason).assertIsDisplayed() }
    }

    @Test
    fun oneWork() {
        looks("35-one-work", Display.all, content = shows(with(card)))
        looks("35-one-work-no-transcript", content = shows(with(card.copy(transcript = null))))
        looks("35-one-work-runs", content = shows(with(card.copy(row = works[0].row, request = WholeRequest.Reading, effort = null))))
        looks("35-one-work-of-several", content = shows(with(card.copy(row = works[4].row, transcript = null, effort = null))))
        val overnight = WorkTime.Took(6 * hour, began = now - 20 * hour, ended = now - 9 * hour)
        looks("35-one-work-overnight", content = shows(with(card.copy(transcript = null, row = card.row.copy(time = overnight)))))
        looks("35-one-work-paused", content = shows(with(card.copy(transcript = null, row = works[0].row.copy(doing = Doing.Paused(OwnWords("Until the tide is out")), time = WorkTime.InState(now - hour)), request = WholeRequest.Nothing))))
    }

    private val workerCard = card.copy(
        row = works[0].row.copy(model = ModelName("Anthropic", "Claude Opus 5.6"), time = WorkTime.Since(now - 12 * minute, 0)),
        request = WholeRequest.Words(OwnWords("Walk the lower loop on the map again and measure it. Take the way behind the boathouse, which is open since Monday, and note where the path gets steeper than six percent.")),
        execution = "bg_lower_loop",
    )
    private val workerPage = WorkerPage(OpenWorker(juniper, workerCard.row.key), studio,
        WorkerView(1, true, WorkerState.Running, listOf(Action.Pause, Action.Cancel), null, null, null))

    @Test
    fun workerPictures() {
        val displays = listOf(Display.Light, Display.Dark, Display.Large, Display.LargeDark)
        val work = with(workerCard).copy(work = listOf(live) + works.drop(1))
        looks("worker-running", displays, content = shows(work, worker = workerPage))
        looks("worker-paused", displays, content = shows(work, worker = workerPage.copy(controls = workerPage.controls.copy(
            state = WorkerState.PausedByYou, actions = listOf(Action.Resume, Action.Cancel),
        ))))
        looks("worker-stop-question", displays, content = shows(work, worker = workerPage.copy(controls = workerPage.controls.copy(
            question = Question(Loss(1, true), true, 2),
        ))))
        looks("worker-campaign-step", displays, content = shows(work, worker = workerPage.copy(controls = workerPage.controls.copy(
            actions = emptyList(), notice = Notice.Campaign,
        ))))
    }

    @Test
    fun workerButtonsSendOnlyTheirOwnIntent() {
        val heard = ArrayList<Any>()
        val work = with(workerCard)
        screen(shows(work, heard = heard, worker = workerPage)) {
            onNodeWithText("Pause").performTouchInput { click() }
            onNodeWithText("Stop…").performTouchInput { click() }
        }
        assertEquals(listOf(OnWorker.Press(Action.Pause, 1), OnWorker.Press(Action.Cancel, 1)), heard)
        heard.clear()
        val losses = Loss(1, true)
        val asking = workerPage.copy(controls = workerPage.controls.copy(question = Question(losses, false, 2)))
        screen(shows(work, heard = heard, worker = asking)) {
            onNodeWithText("Stop and lose it").assertIsNotEnabled()
            onNodeWithText("Don’t stop").performTouchInput { click() }
        }
        assertEquals(listOf(OnWorker.Dismiss), heard)
        heard.clear()
        val ready = asking.copy(controls = asking.controls.copy(question = Question(losses, true, 2)))
        screen(shows(work, heard = heard, worker = ready)) {
            onNodeWithText("Stop and lose it").performTouchInput { click() }
        }
        assertEquals(listOf(OnWorker.Confirm(2, losses)), heard)
    }

    /** The card opens before the computer has said what can be done, and on a slow phone the answer can come at any moment of its way up. */
    @Test
    fun `the worker's buttons come into their place whenever the answer comes`() {
        val waiting = workerPage.copy(controls = workerPage.controls.copy(state = null, actions = emptyList()))
        // The clock of this test only goes on when it's told to, so Compose has to hear of each change by itself.
        fun hears(changes: () -> Unit) {
            changes()
            Snapshot.sendApplyNotifications()
        }
        for (frames in 0..30) {
            var isOpen by mutableStateOf(false)
            var worker by mutableStateOf(waiting)
            screen({ shows(if (isOpen) with(workerCard) else details, worker = worker.takeIf { isOpen })() }, isMoving = true) {
                mainClock.advanceTimeBy(500)
                hears { isOpen = true }
                repeat(frames) { mainClock.advanceTimeByFrame() }
                if (frames >= 10) {
                    assertEquals("the card is there without an answer after $frames frames", 1, onAllNodesWithText("Since").fetchSemanticsNodes().size)
                    assertEquals("nothing can be pressed yet", 0, onAllNodesWithText("Pause").fetchSemanticsNodes().size)
                }
                hears { worker = workerPage }
                mainClock.advanceTimeBy(2_000)
                for (button in listOf("Pause", "Stop…")) assertEquals("$button after $frames frames", 1, onAllNodesWithText(button).fetchSemanticsNodes().size)
                // As when the person leaves the app and comes back.
                hears { worker = waiting }
                mainClock.advanceTimeBy(500)
                hears { worker = workerPage }
                mainClock.advanceTimeBy(500)
                assertEquals("asked once more after $frames frames", 1, onAllNodesWithText("Pause").fetchSemanticsNodes().size)
            }
        }
    }

    @Test
    fun `a tap on a work opens its card, and a kind is chosen`() {
        val heard = ArrayList<Any>()
        screen(shows(details, heard = heard)) {
            onNodeWithText("Measure the lower loop again").performTouchInput { click() }
            onNodeWithText("Sidekicks", substring = true).performTouchInput { click() }
            assertEquals(listOf<Any>(OnDetails.Card(WorkKey(WorkKind.Mason, "w1")), OnDetails.Choose(WorkKind.Sidekick)), heard)
        }
    }

    @Test
    fun `a running work leads to what is said in it, and a consult to its picture`() {
        val heard = ArrayList<Any>()
        screen(shows(details.copy(work = listOf(live)), heard = heard)) {
            onNodeWithText("Live transcript").performTouchInput { click() }
            assertEquals(listOf<Any>(ToDetails.Read(Transcript("broca", "opencode2", "ses_2"))), heard)
        }
        heard.clear()
        screen(shows(with(card.copy(row = works[4].row, transcript = null)), heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Show how it ran").performTouchInput { click() }
            assertEquals(listOf<Any>(ToDetails.Run("w5")), heard)
        }
    }

    @Test
    fun `the card of a finished work and its sessions lead to their transcripts wherever the core has one`() {
        val oneSession = Session(OwnWords("First session"), null, null, Transcript("broca", "opencode2", "ses_a"))
        val otherSession = Session(OwnWords("Second session"), null, null, Transcript("broca", "opencode2", "ses_b"))
        val withoutSession = Session(OwnWords("No session kept"), null, null, null)
        val withSessions = card.copy(sessions = listOf(oneSession, otherSession, withoutSession))
        val heard = ArrayList<Any>()
        screen(shows(with(withSessions), heard = heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Transcript").performTouchInput { click() }
            onNodeWithText("First session").performTouchInput { click() }
            onNodeWithText("Second session").performTouchInput { click() }
            onNodeWithText("No session kept").performTouchInput { click() }
            assertEquals(
                listOf<Any>(ToDetails.Read(Transcript("broca", "opencode2", "ses_1")), ToDetails.Read(oneSession.transcript!!), ToDetails.Read(otherSession.transcript!!)),
                heard,
            )
        }
        // While the work runs, the card's row says so; a session that nobody can read has no arrow and no tap.
        val running = withSessions.copy(row = withSessions.row.copy(doing = Doing.Running))
        val heardRunning = ArrayList<Any>()
        screen(shows(with(running), heard = heardRunning)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Live transcript").performTouchInput { click() }
            assertEquals(listOf<Any>(ToDetails.Read(card.transcript!!)), heardRunning)
        }
    }

    /** Of two computers, only this one has said what it offers. */
    private fun offers(vararg lacks: AppPart) = ComputerKey("studio").let { Offers(listOf(it, ComputerKey("home-pc")), if (lacks.isEmpty()) emptyList() else listOf(Lacks(it, lacks.toList()))) }

    @Test
    fun `the tab with the commands is there unless its computer has said that it has none`() {
        for ((offers, isThere) in listOf(offers(AppPart.Shells) to false, offers(AppPart.Move) to true, offers() to true)) {
            screen({ CompositionLocalProvider(LocalOffers provides offers) { shows(details)() } }) { onAllNodesWithText("Shells").assertCountEquals(if (isThere) 1 else 0) }
        }
    }

    /** The tab that was chosen is kept, and the next Fonso can be on a computer that doesn't offer the commands. */
    @Test
    fun `without the commands of its computer a Fonso has no tab for them, and its work is shown`() {
        var fonso by mutableStateOf(FonsoId("moss") to ComputerKey("home-pc"))
        screen({ CompositionLocalProvider(LocalOffers provides offers(AppPart.Shells)) { shows(details, fonso = fonso.first, on = fonso.second)() } }) {
            opens("Shells")()
            onNodeWithText("Measure the lower loop again").assertDoesNotExist()
            fonso = juniper to ComputerKey("studio")
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Shells").assertDoesNotExist()
            onNodeWithText("Measure the lower loop again").assertExists()
        }
    }

    @Test
    fun `open and closed asks lead to their pages`() {
        val heard = ArrayList<Any>()
        screen(shows(details, heard = heard)) {
            opens("Asks")()
            onNodeWithText("Is a wider sign", substring = true).performTouchInput { click() }
            onNodeWithText("Which path should we recommend?").performTouchInput { click() }
            assertEquals(listOf<Any>(ToDetails.Question(QuestionId("q1")), ToDetails.Question(QuestionId("c1"))), heard)
        }
    }

    /** It comes by itself once, and when that has brought nothing it's a button. */
    @Test
    fun `older work is asked for when its place is in sight, and not again and again`() {
        val heard = ArrayList<Any>()
        val more = details.copy(work = works.take(3), facts = facts.copy(work = facts.work.copy(list = list.copy(older = Older.More))))
        screen(shows(more, heard = heard)) {
            assertEquals(listOf<Any>(OnDetails.Older(Tab.Work)), heard)
            onNodeWithText("Show older work").performTouchInput { click() }
            assertEquals(2, heard.size)
        }
    }

    // ---- Shells ----

    private fun shell(id: String, title: String?, command: String, how: Ran, who: Who = Who.Fonso, place: Place = Place.Computer, ended: Long? = null) =
        ShellRow(id, title, command, who, place, how, now - 14 * minute, ended)

    private val rows = listOf(
        shell("s1", "Build the handout", "typst compile handout.typ --font-path fonts", Ran.Running(now - 72_000)),
        shell("s2", "Check every picture’s size", "magick identify -format '%f %wx%h' maps/*.png", Ran.Quiet(now - 6 * minute), Who.Worker("w3", null)),
        shell("s3", "Test the ferry times", "cargo test -p tides --release", Ran.Waiting, Who.Worker("w1", null), Place.BuildServer(Phase.Queued)),
        shell("s4", "Check the page size", "pdfinfo -box handout.pdf", Ran.Exit(0), ended = now - minute),
        shell("s5", "Send the draft to the printer’s folder", "rsync -a handout.pdf print:/in/", Ran.Exit(23), ended = now - minute),
        shell("s6", null, "python3 -m http.server 8080", Ran.StoppedByYou, ended = now - minute),
    )
    private val commands = Commands("juniper", ComputerId(1), Choice.WithWorkers, ListState.Current, false, 3, rows, null)
    private val shells = ShellsPage(studio, commands, null, null, null)
    private val names = listOf("lookout", "lower-loop", "ramp", "upper-path-01", "upper-path-02", "upper-path-03", "upper-path-04", "upper-path-05", "upper-path-06")
    private val lines = names.mapIndexed { at, it -> StepLine(at + 1L, "maps/$it.png 2480x1754", 0, What.Plain) }
    private val open = ShellPage(
        rows[1], "magick identify -format '%f %wx%h' maps/*.png", false, ShellOutput(Text(TextId.Output, 1, 1, 9, 270, null), false, 0), false, StopButton.Offered, null,
    )

    private fun with(shell: ShellPage, of: List<StepLine> = lines) = shells.copy(shell = shell, lines = Lines(Part.End, StepLines(of, false, false)))

    @Test
    fun shells() {
        looks("111-shells", Display.all, opens("Shells"), shows(details, shells))
        looks("114-shells-none", before = opens("Shells"), content = shows(details, shells.copy(list = commands.copy(rows = emptyList(), runs = 0, choice = Choice.Own))))
        looks("114-shells-silent", before = opens("Shells"), content = shows(details, shells.copy(list = commands.copy(isSilent = true, state = ListState.Older, rows = rows.take(2), cut = 500))))
        looks("114-shells-failed", before = opens("Shells"), content = shows(details, shells.copy(list = commands.copy(state = ListState.Failed, rows = emptyList(), runs = null))))
        looks("114-shells-not-offered", before = opens("Shells"), content = shows(details, shells.copy(list = commands.copy(state = ListState.NotOffered, rows = emptyList(), runs = null))))
        looks("114-shells-not-yet", before = opens("Shells"), content = shows(details))
    }

    @Test
    fun oneShell() {
        val opensIt = opens("Shells")
        looks("112-shell", Display.all, opensIt, shows(details, with(open)))
        val stopped = open.copy(row = rows[1].copy(how = Ran.StoppedByYou, ended = now), stop = StopButton.Nothing)
        looks("113-shell-stopped", before = opensIt, content = shows(details, with(stopped)))
        looks("112-shell-stopping", before = opensIt, content = shows(details, with(open.copy(stop = StopButton.Stopping))))
        looks("112-shell-not-confirmed", before = opensIt, content = shows(details, with(open.copy(said = StopSaid.NotConfirmed))))
        looks("112-shell-only-looks", before = opensIt, content = shows(details, with(open.copy(stop = StopButton.OnlyLooks, output = null, hasNoOutput = true), emptyList())))
        looks("112-shell-silent", before = opensIt, content = shows(details, with(open.copy(stop = StopButton.Silent, output = null), emptyList())))
        val odd = listOf(StepLine(1, "", 0, What.Withheld), StepLine(2, "", 0, What.Lost(2_048)), StepLine(3, "a very long line ".repeat(9), 5_000, What.Plain))
        looks("112-shell-odd-lines", before = opensIt, content = shows(details, with(open.copy(isCommandCut = true, output = open.output?.copy(earlier = 90_000)), odd)))
    }

    @Test
    fun `a command is stopped by holding and not by a tap`() {
        val heard = ArrayList<Any>()
        screen(shows(details, with(open), heard)) {
            opens("Shells")()
            mainClock.advanceTimeBy(1_000)
            heard.clear()
            onNodeWithText("Hold to stop").performTouchInput { click() }
            assertEquals(emptyList<Any>(), heard)
            onNodeWithText("Hold to stop").performTouchInput { down(center) }
            mainClock.advanceTimeBy(1_700)
            onNodeWithText("Hold to stop").performTouchInput { up() }
            assertEquals(listOf<Any>(OnShells.Stop), heard)
        }
    }

    @Test
    fun `each row of the shells opens its command, and whose they are is chosen`() {
        val heard = ArrayList<Any>()
        screen(shows(details, shells, heard)) {
            opens("Shells")()
            onNodeWithText("Build the handout").performTouchInput { click() }
            onNodeWithText("This Fonso").performTouchInput { click() }
            assertEquals(listOf<Any>(OnShells.Open("s1"), OnShells.Choose(Choice.Own)), heard)
        }
    }

    @Test
    fun `whoever comes for a command sees it, also when another tab was in front, and can leave that tab again`() {
        var wants by mutableStateOf(false)
        screen({ shows(details, with(open), wantsShells = wants)() }) {
            onNodeWithText("Hold to stop").assertDoesNotExist()
            wants = true
            waitForIdle()
            onNodeWithText("Hold to stop").assertExists()
        }
        screen({ shows(details, shells, wantsShells = wants)() }) {
            onNodeWithText("Build the handout").assertExists()
            wants = false
            waitForIdle()
            opens("Asks")()
            onNodeWithText("Build the handout").assertDoesNotExist()
        }
    }
}
