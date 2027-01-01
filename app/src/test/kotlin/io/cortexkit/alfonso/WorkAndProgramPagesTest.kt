package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OpenChat
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.OpenTranscript
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.Aim
import io.cortexkit.alfonso.bridge.chat.Own
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.features.OnPrograms
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.RefusedMessage
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.causes.MessageStanding
import io.cortexkit.alfonso.bridge.chat.ProgramCard
import io.cortexkit.alfonso.bridge.programs.CardId
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Shown
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.navigation.Where
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** How the frame in app/ opens a work's transcript and a program's sheet over the page that asked for it. */
class WorkAndProgramPagesTest {
    private val juniper = FonsoId("agent_juniper")

    /** Records each command that OpenPages sends, with the number its `Sends` gave back for it. */
    private inner class Recorder(refused: List<RefusedMessage> = emptyList()) {
        val calls = ArrayList<Pair<Kind, Long>>()
        private var next = 0L
        val pages = OpenPages(
            { kind -> val id = ++next; calls += kind to id; id },
            { its -> Kind.Open(OpenPage.Chat(OpenChat(its.fonso, Aim.Usual))) },
            { p, f, s -> needsAtHome(p, f, s) }, { d -> needs(d) }, { a -> needsInBell(a) },
        ) { need -> if (need.about == ProgramsOfChat(juniper)) programsOfChat(juniper, refused).open else need.open }

        fun go(
            above: List<Destination> = emptyList(), pane: Pane = Pane.Chat, sheet: Sheet? = null, program: ProgramPlace? = null, fonso: FonsoId? = juniper,
        ): List<Pair<Kind, Long>> {
            calls.clear()
            pages.follows(Where(pane = pane, above = above, sheet = sheet, program = program), fonso)
            return calls.toList()
        }
    }

    @Test
    fun `a transcript opens on the core's chat page, comes back after a step that covered it, and back reopens the Fonso's chat`() {
        val r = Recorder()
        r.go()
        val work = OpenTranscript(ComputerKey("studio"), "opencode2", "ses_work", "Harbour map", juniper)
        val opened = r.go(listOf(Destination.WorkTranscript(work))).map { it.first }
        assertTrue(Kind.Open(OpenPage.Transcript(work)) in opened)
        assertEquals(OpenPage.Transcript(work), opened.mapNotNull { (it as? Kind.Open)?.page }.lastOrNull())

        // A step covers the transcript, as it covers a chat.
        r.go(listOf(Destination.WorkTranscript(work), Destination.Step(juniper, 4, "call_1")))
        val afterStep = r.go(listOf(Destination.WorkTranscript(work))).map { it.first }
        assertTrue("the transcript is opened again when the step closes", Kind.Open(OpenPage.Transcript(work)) in afterStep)

        // Back to the chat: only Show(View.Chat) would leave the transcript on it, so the chat itself is opened again.
        val backToChat = r.go(emptyList()).map { it.first }
        assertTrue(Kind.Open(OpenPage.Chat(OpenChat(juniper, Aim.Usual))) in backToChat)
    }

    @Test
    fun `a program sheet opens the programs feature on top of a form without closing the form, and closing it leaves the form as it was`() {
        val r = Recorder()
        val hiring = Destination.Hiring()
        val start = r.go(listOf(hiring), pane = Pane.Board, fonso = null)
        val hiringOpening = start.first { (kind, _) -> kind is Kind.Feature && (kind.what as? OnFeature.Open)?.page is Open.Hiring }.second

        val program = ProgramPlace(ComputerKey("studio"), Program.OpenCode)
        val withSheet = r.go(listOf(hiring), pane = Pane.Board, program = program, fonso = null)
        val kinds = withSheet.map { it.first }
        val programsOpenPair = withSheet.first { (kind, _) -> kind is Kind.Feature && (kind.what as? OnFeature.Open)?.page is Open.Programs }
        val programsOpening = programsOpenPair.second
        val programsOpen = (programsOpenPair.first as Kind.Feature).what as OnFeature.Open
        assertEquals(program.computer to program.program, (programsOpen.page as Open.Programs).openPrograms.sheet)

        // The form's feature was neither closed nor opened anew, and the sheet's feature is the one on top.
        assertTrue(kinds.none { it is Kind.Feature && it.what is OnFeature.Close })
        assertTrue(Kind.Feature(OnFeature.OnTop(programsOpening)) in kinds)

        val closed = r.go(listOf(hiring), pane = Pane.Board, program = null, fonso = null).map { it.first }
        assertTrue(Kind.Feature(OnFeature.Close(programsOpening)) in closed)
        assertTrue(Kind.Feature(OnFeature.OnTop(hiringOpening)) in closed)
        assertTrue(Kind.Feature(OnFeature.Close(hiringOpening)) !in closed)
        assertTrue(closed.none { it is Kind.Feature && (it.what as? OnFeature.Open)?.page is Open.Hiring })
    }

    @Test
    fun `a program sheet over the creature's panel doesn't touch the chat page in the core`() {
        val r = Recorder()
        r.go(sheet = Sheet.Creature)
        val program = ProgramPlace(ComputerKey("studio"), Program.ClaudeCode)
        val opened = r.go(pane = Pane.Chat, sheet = Sheet.Creature, program = program).map { it.first }
        assertTrue(opened.none { it is Kind.Open || it is Kind.Show })
        val closed = r.go(pane = Pane.Chat, sheet = Sheet.Creature, program = null).map { it.first }
        assertTrue(closed.none { it is Kind.Open || it is Kind.Show })
    }

    @Test
    fun `chat and sign-in program sheets leave their program page open underneath`() {
        val places = listOf(
            Pane.Chat to emptyList(),
            Pane.Board to listOf(Destination.SignIns()),
            Pane.Board to listOf(Destination.FoundInChat(juniper, "m1")),
        )
        for ((pane, stack) in places) {
            val r = Recorder()
            val need = if (stack.lastOrNull() is Destination.SignIns) programsOfSignIns else programsOfChat(juniper)
            r.go(stack, pane)
            val opening = r.pages.openingOf(need)
            assertTrue(opening != null)
            val opened = r.go(stack, pane, program = ProgramPlace(ComputerKey("studio"), Program.ClaudeCode)).map { it.first }
            assertEquals(opening, r.pages.openingOf(need))
            assertEquals(opening, r.pages.programsOver?.let(r.pages::openingOf))
            assertTrue(Kind.Feature(OnFeature.OnTop(opening)) in opened)
            val closed = r.go(stack, pane).map { it.first }
            assertEquals(opening, r.pages.openingOf(need))
            assertTrue(Kind.Feature(OnFeature.Close(checkNotNull(opening))) !in closed)
        }
    }

    @Test
    fun `opening refusals are not sent twice, but later refusals and gone cards are reported`() {
        val first = RefusedMessage(CardId("m1"), ComputerKey("studio"), Program.ClaudeCode, "claude-code", false)
        val second = RefusedMessage(CardId("m2"), ComputerKey("cedar"), Program.OpenCode, "opencode2", true)
        val r = Recorder(listOf(first))
        val opened = r.go().mapNotNull { ((it.first as? Kind.Feature)?.what as? OnFeature.Open)?.page as? Open.Programs }.single().openPrograms
        assertEquals(listOf(first), opened.refused)
        assertEquals(emptyList<Shown>(), opened.inSight)
        val states = ProgramRefusals(opened.refused)
        assertEquals(listOf(OnPrograms.Refused(second)), states.updates(listOf(ProgramRefusal(first, 1), ProgramRefusal(second, 2))))
        assertEquals(listOf(OnPrograms.CardGone(first.card), OnPrograms.Refused(second)), states.updates(listOf(ProgramRefusal(second, 3))))
        assertEquals(listOf(OnPrograms.CardGone(second.card)), states.updates(emptyList()))
    }

    @Test
    fun `only program refusals with a known refusing chat become install cards`() {
        val cedar = ComputerKey("cedar")
        fun message(id: String, card: ProgramCard?) = Row(id, "en", null, Above.Apart, null, false, Says.Own(Own(
            id = MessageId(id), text = "Please check the map.", quote = null, files = emptyList(), standing = MessageStanding(MessageLook.Stopped, null, emptyList(), "runner_refused"),
            helpOn = cedar, programCard = card, takingBack = null, showsState = true, accountWait = null, showsWaitStrip = false, showsWaitSummary = false,
            takeBackFirst = false, finishEdit = false, editFirst = false, warnTwoCopies = false, offersModels = false, time = "14:05",
        )))
        val rows = listOf(
            message("m1", ProgramCard(cedar, null, "opencode2", false, 1)),
            message("m2", ProgramCard(cedar, Program.ClaudeCode, "opencode2", true, 1)),
            message("m3", null),
            message("m4", null),
        )
        assertEquals(listOf(RefusedMessage(CardId("m1"), cedar, null, "opencode2", false), RefusedMessage(CardId("m2"), cedar, Program.ClaudeCode, "opencode2", true)),
            rows.programRefusals().map { it.message })
    }

    @Test
    fun `a covered chat names none of its open cards`() {
        val sight = ProgramCardSight()
        val first = CardId("m1")
        val second = CardId("m2")
        assertTrue(sight.list(isCovered = false).isEmpty())
        sight.sees(first, true)
        sight.sees(second, true)
        assertEquals(listOf(Shown.Card(first), Shown.Card(second)), sight.list(isCovered = false))
        assertTrue(sight.list(isCovered = true).isEmpty())
        sight.sees(first, false)
        assertEquals(listOf(Shown.Card(second)), sight.list(isCovered = false))
    }
}
