@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.fonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.performScrollToKey
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.PersonaSource
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.features.JourneyPage
import io.cortexkit.alfonso.bridge.journey.ServiceSaid
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.features.NameOfModel
import io.cortexkit.alfonso.bridge.features.OnJourney
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.journey.Busy
import io.cortexkit.alfonso.bridge.journey.Card
import io.cortexkit.alfonso.bridge.journey.CardState
import io.cortexkit.alfonso.bridge.journey.Costs
import io.cortexkit.alfonso.bridge.journey.List as Computers
import io.cortexkit.alfonso.bridge.journey.Loss
import io.cortexkit.alfonso.bridge.journey.Lost
import io.cortexkit.alfonso.bridge.journey.Mark
import io.cortexkit.alfonso.bridge.journey.OutOfReach
import io.cortexkit.alfonso.bridge.journey.Page
import io.cortexkit.alfonso.bridge.journey.Picked
import io.cortexkit.alfonso.bridge.journey.Refusal
import io.cortexkit.alfonso.bridge.journey.Row
import io.cortexkit.alfonso.bridge.journey.Says
import io.cortexkit.alfonso.bridge.journey.Sheet
import io.cortexkit.alfonso.bridge.journey.Stamp
import io.cortexkit.alfonso.bridge.journey.Start
import io.cortexkit.alfonso.bridge.journey.StartState
import io.cortexkit.alfonso.bridge.journey.Step
import io.cortexkit.alfonso.bridge.journey.StepIs
import io.cortexkit.alfonso.bridge.journey.StepNote
import io.cortexkit.alfonso.bridge.journey.Stop
import io.cortexkit.alfonso.bridge.journey.StopFailed
import io.cortexkit.alfonso.bridge.journey.StopRefusal
import io.cortexkit.alfonso.bridge.journey.Stuck
import io.cortexkit.alfonso.bridge.journey.Target
import io.cortexkit.alfonso.bridge.journey.WhyStopped
import io.cortexkit.alfonso.bridge.makeup.Summary
import io.cortexkit.alfonso.bridge.setup.Harness
import io.cortexkit.alfonso.bridge.setup.Known
import io.cortexkit.alfonso.bridge.setup.Model
import io.cortexkit.alfonso.bridge.setup.Page as SetupTabs
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.bridge.setup.QuietRow
import io.cortexkit.alfonso.bridge.setup.SetupTab
import io.cortexkit.alfonso.bridge.setup.Team
import io.cortexkit.alfonso.bridge.setup.Until
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** A Fonso goes to another computer: the row, the sheet with the computers, and the card with the steps. */
class JourneyTest : ScreenTest() {
    private val juniper = FonsoId("juniper")
    private val studio = ComputerName("studio", null)
    private val homePc = ComputerName("home-pc", null)
    private val quiet = listOf(QuietKind.DoNotDisturb, QuietKind.Sleep).map { QuietRow(it, null, listOf(Until.OneHour), canEnd = false, isSending = false, news = null) }
    private val tab = SetupTab(
        PersonaInfo("SWE head", PersonaSource.BuiltIn), Harness("opencode2", "OpenCode", io.cortexkit.alfonso.bridge.programs.Program.OpenCode), Model("anthropic", "claude-opus-5-6", null, null), null, true, Known.Yes, null, null, quiet, null, null,
    )
    private val setup = SetupPage(
        Place.Setup, "Juniper", Face("juniper.png", Rgb(0x4f9c8a)), studio, false,
        SetupTabs(juniper, ComputerKey("studio"), Known.Yes, now, isCurrent = true, team = Team(null, null, null, null, emptyList(), null, emptyList()), setup = tab), emptyList(),
        listOf(NameOfModel("anthropic/claude-opus-5-6", "Claude Opus 5.6")), modelsTrouble = null, refused = emptyList(),
        stoppedExplanation = null,
    )
    private val rest = Page(juniper, Row(canOpen = true), null, null, null, null)

    private fun shows(page: Page, heard: MutableList<Any> = ArrayList(), canMoveHarness: Boolean = page.card == null, explanation: Trouble? = null): @Composable () -> Unit = {
        val its = setup.its
        BehindChatScreen(
            setup.copy(its = its?.copy(setup = its.setup.copy(canMove = canMoveHarness))), Summary(24, 3, 2), null, JourneyPage("Juniper", page, explanation), { heard += it }, {}, { heard += it }, { heard += it },
        )
    }

    private val free = Costs(false, null, emptyList())
    private val away = free.copy(isNotConnected = true)
    private val stranger = free.copy(outOfReach = OutOfReach.NotPaired)
    private val targets = listOf(
        Target("m-laptop", ComputerName("laptop", null), Says.CanTake(true), free), Target("m-home", homePc, Says.NotConnected(now - 3 * 3_600_000L), away),
        Target("m-workshop", ComputerName("workshop", null), Says.CannotReadMemory, free),
    )

    private fun sheet(at: Int, targets: List<Target> = this.targets, canStart: Boolean = true) = Sheet(studio, Computers.Are(targets), Picked(targets[at].member, Stamp(11), canStart))
    private fun starts(state: StartState) = Start(studio, homePc, state)

    @Test
    fun row() {
        looks("260-row", Display.all, content = shows(rest))
        looks("260-row-rests", content = shows(rest.copy(row = Row(canOpen = false))))
        looks("260-row-under-way", content = shows(rest.copy(start = starts(StartState.Underway))))
        looks("260-row-in-doubt", content = shows(rest.copy(start = starts(StartState.InDoubt))))
        looks("260-row-refused", content = shows(rest.copy(start = starts(StartState.Refused(Refusal.Busy(Busy.Writing))))))
        looks("260-row-refused-otherwise", content = shows(rest.copy(start = starts(StartState.Refused(Refusal.Other("export_failed: no space left"))))))
        looks("260-row-gone", content = shows(rest.copy(row = null, start = starts(StartState.Refused(Refusal.MovedAway)))))
    }

    @Test
    fun choosing() {
        looks("261-away", Display.all, content = shows(rest.copy(sheet = sheet(1))))
        val strangers = targets.mapIndexed { at, it -> if (at == 0) it.copy(says = Says.CanTake(false), costs = stranger) else it }
        looks("262-stranger", content = shows(rest.copy(sheet = sheet(0, strangers))))
        val odd = listOf(
            Target("m-1", null, Says.CanTake(null), Costs(true, OutOfReach.TooOld(Older.TheOther), listOf("wernicke", "astrocyte"))), Target("m-2", homePc, Says.CannotRead("occipital"), free),
            Target("m-3", ComputerName("attic", null), Says.DoesntRun("wernicke"), free), Target("m-4", ComputerName("cellar", null), Says.CannotTakeIt, free),
        )
        looks("262-every-cost", content = shows(rest.copy(sheet = sheet(0, odd))))
        looks("261-starts", content = shows(rest.copy(sheet = sheet(1, canStart = false), start = starts(StartState.Underway))))
        looks("261-in-doubt", content = shows(rest.copy(sheet = sheet(1, canStart = false), start = starts(StartState.InDoubt))))
        looks("261-refused", content = shows(rest.copy(sheet = sheet(1), start = starts(StartState.Refused(Refusal.NoProjectFolder("Harbour walk"))))))
        looks("261-silent", content = shows(rest.copy(sheet = sheet(1, canStart = false))))
        looks("261-reading", content = shows(rest.copy(sheet = Sheet(studio, Computers.Reading, null))))
        looks("261-no-other", content = shows(rest.copy(sheet = Sheet(studio, Computers.NoOther, null))))
        looks("261-not-confirmed", content = shows(rest.copy(sheet = Sheet(studio, Computers.NotConfirmed, null))))
        looks("261-failed", content = shows(rest.copy(sheet = Sheet(studio, Computers.Failed, null))))
    }

    private fun steps(at: Int, mark: Mark, note: StepNote? = null) =
        StepIs.entries.mapIndexed { place, what -> Step(what, if (place < at) Mark.Done else if (place == at) mark else Mark.None, note.takeIf { place == at }) }

    private fun card(state: CardState) = rest.copy(row = null, card = Card("cut_1", studio, homePc, state))

    @Test fun `the stopped move keeps where the Fonso stays and says why`() {
        val german = System.getProperty("alfonso.language") == "de"
        fun line(words: String) = Sentence(if (german) Language.German else Language.English, listOf(Piece.Words(words)))
        val help = if (german) "Bitte den Fonso dieser Aufgabe, sie später noch einmal zu starten." else "Ask its Fonso to start it again later."
        val why = Trouble(
            says = line(if (german) "Für diese Aufgabe war kein Modell verfügbar." else "No model was available for this task."),
            short = null, help = line(help),
            doubt = null, reason = null, command = null, link = null, quotes = emptyList(), step = null, canTryAgain = false,
            code = null, details = null, computer = "studio",
        )
        val stopped = CardState.Stopped(WhyStopped.ByService("prefrontal", ServiceSaid.Refused), "Word Guard isn't installed on the other computer.")
        val shown = shows(card(stopped), explanation = why)
        looks("263-cause-stop-no_model_available", content = shown)
        looks("263-cause-stop-no_model_available", listOf(Display.Large), before = {
            onNode(hasScrollToKeyAction()).performScrollToKey("computer move")
        }, content = shown)
    }

    @Test
    fun moving() {
        looks("263-waits", Display.all, content = shows(card(CardState.Moves(steps(2, Mark.Waits, StepNote.NotConnected), null, Stop.Offered))))
        looks("263-runs", content = shows(card(CardState.Moves(steps(0, Mark.Runs), null, Stop.Offered))))
        looks("263-stopping", content = shows(card(CardState.Moves(steps(1, Mark.Waits, StepNote.GetsReady("magic-context")), null, Stop.Underway))))
        val tooLate = card(CardState.Moves(steps(3, Mark.Runs), null, Stop.TooLate))
        looks("263-too-late", content = shows(tooLate.copy(stop = StopFailed(studio, StopRefusal.Declined))))
        looks("263-stuck", content = shows(card(CardState.Moves(steps(3, Mark.Failed), Stuck.CouldntTakeOver("magic-context"), Stop.Nothing))))
        looks("263-nobody-knows", content = shows(card(CardState.Moves(emptyList(), null, Stop.Nothing))))
        looks("263-stop-is-stuck", content = shows(card(CardState.StopIsStuck("magic-context"))))
        looks("263-moved", content = shows(card(CardState.Moved(isPaired = null, emptyList(), emptyList()))))
        looks("263-moved-not-paired", Display.all, content = shows(card(CardState.Moved(isPaired = false, listOf(Loss("wernicke", Lost.StayedBehind)), emptyList()))))
        looks("263-moved-with-losses", content = shows(card(CardState.Moved(isPaired = null, listOf(Loss("wernicke", Lost.StayedBehind), Loss("magic-context", Lost.NotCarried(3))), listOf("three notes had no owner")))))
        looks("263-stopped", content = shows(card(CardState.Stopped(WhyStopped.ByPerson, null))))
    }

    @Test
    fun `each thing to press says what it is`() {
        val heard = ArrayList<Any>()
        screen(shows(rest, heard)) { onNodeWithText("Move to another computer…").performTouchInput { click() } }
        screen(shows(rest.copy(sheet = sheet(1)), heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("laptop").performTouchInput { click() }
            onNodeWithText("workshop").performTouchInput { click() }
            onNodeWithText("Move to home-pc").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
        }
        screen(shows(card(CardState.Moves(steps(2, Mark.Runs), null, Stop.Offered)), heard)) { onNodeWithText("Stop the move").performTouchInput { click() } }
        assertEquals(listOf<Any>(OnJourney.OpenSheet, OnJourney.Pick("m-laptop"), OnJourney.Start(Stamp(11)), OnJourney.CloseSheet, OnJourney.Stop("cut_1")), heard)
    }

    @Test
    fun `a computer is only to be added when it's certain that this phone isn't paired with it`() {
        for ((isPaired, asks) in listOf(false to 1, true to 0, null to 0)) {
            val heard = ArrayList<Any>()
            screen(shows(card(CardState.Moved(isPaired, emptyList(), emptyList())), heard)) {
                onAllNodesWithText("This phone isn’t paired with home-pc.").assertCountEquals(asks)
                onAllNodesWithText("Add a computer").assertCountEquals(asks)
                if (asks > 0) onNodeWithText("Add a computer").performTouchInput { click() }
                assertEquals(if (asks > 0) listOf<Any>(ToBehind.AddComputer) else emptyList(), heard)
            }
        }
    }

    @Test
    fun `nothing can be sent twice while a start is on its way`() {
        val heard = ArrayList<Any>()
        for (state in listOf(StartState.Underway, StartState.InDoubt)) screen(shows(rest.copy(sheet = sheet(1, canStart = false), start = starts(state)), heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Move to home-pc").performTouchInput { click() }
            onNodeWithText("laptop").performTouchInput { click() }
        }
        assertEquals(emptyList<Any>(), heard)
    }

    @Test
    fun `where the costs lie further down, the button leads to them before it moves anything`() {
        val heard = ArrayList<Any>()
        val long = targets.map { if (it.member == "m-home") it.copy(costs = Costs(true, OutOfReach.NotPaired, List(9) { at -> listOf("wernicke", "astrocyte", "occipital", "magic-context", "aft", "broca", "cingulate", "plexus", "striatum")[at] })) else it } +
            List(9) { Target("m-$it", ComputerName("computer $it", null), Says.CanTake(true), free) }
        var picked by mutableStateOf(1)
        screen({ shows(rest.copy(sheet = sheet(picked, long).let { it.copy(picked = it.picked?.copy(stamp = Stamp(picked.toLong()))) }), heard)() }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Move to home-pc").assertDoesNotExist()
            var presses = 0
            while (onAllNodesWithText("Scroll down to move").fetchSemanticsNodes().isNotEmpty() && presses++ < 12) {
                onNodeWithText("Scroll down to move").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
            }
            assertTrue(presses > 0)
            assertEquals(emptyList<Any>(), heard)
            onNodeWithText("Move to home-pc").performTouchInput { click() }
            assertEquals(listOf<Any>(OnJourney.Start(Stamp(1))), heard)
            // This one costs nothing, so there's nothing that somebody would have to see first.
            picked = 0
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Move to laptop").assertExists()
        }
    }

    /** The one with the longest words keeps its room, so the finger finds the next computer where it was. */
    @Test
    fun `the computers stay where they are when another one is chosen`() {
        var picked by mutableStateOf(0)
        screen({ shows(rest.copy(sheet = sheet(picked)))() }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("isn’t connected. Until", substring = true).assertDoesNotExist()
            val before = onNodeWithText("workshop").getUnclippedBoundsInRoot()
            picked = 1
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("isn’t connected. Until", substring = true).assertExists()
            assertEquals(before, onNodeWithText("workshop").getUnclippedBoundsInRoot())
            assertTrue(before.top.value > 0)
        }
    }
}
