@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.hiring.AtWork
import io.cortexkit.alfonso.bridge.hiring.CannotHire
import io.cortexkit.alfonso.bridge.hiring.Change
import io.cortexkit.alfonso.bridge.hiring.Ended
import io.cortexkit.alfonso.bridge.hiring.Exists
import io.cortexkit.alfonso.bridge.hiring.Named
import io.cortexkit.alfonso.bridge.hiring.PartKind
import io.cortexkit.alfonso.bridge.hiring.PersonaShown
import io.cortexkit.alfonso.bridge.hiring.ProposalPage
import io.cortexkit.alfonso.bridge.hiring.Proposed
import io.cortexkit.alfonso.bridge.hiring.ToHire
import io.cortexkit.alfonso.bridge.hiring.ToRetire
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.bridge.hiring.Written
import io.cortexkit.alfonso.bridge.question.AnsweredBy
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Attachment
import io.cortexkit.alfonso.bridge.question.AttachmentKind
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.Opens
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.QuestionText
import io.cortexkit.alfonso.bridge.question.Settled
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.bridge.words.Align
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.TableRow
import io.cortexkit.alfonso.bridge.words.Written as WrittenWords
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class ProposalTest : ScreenTest() {
    private val file = Attachment("persona-sign-writer.md", AttachmentKind.File, "text/markdown", 2_000, null, Opens.Inline(0), reviewNews = null)
    private val hire = ToHire(
        "Harbour-signs", null, Named("p", "Harbour walk"), isWorkspace = false, Named("j", "Juniper"), "/Users/mila/harbour-walk/signs",
        Words("The signs along the walk: their texts in three languages, their sizes, and the printer’s questions."),
        PersonaShown.Written(Written("Sign writer", null, null, emptyList(), listOf(0))), listOf(Change(PartKind.Capability, "Code search", false, null), Change(PartKind.Capability, "Web search", true, null)), 0,
        Named("broca", "Model Runner"), Named("opus", "Claude Opus 5.6"), Allowed.Yes,
    )
    private val retire = ToRetire("Harbour-signs", asker("Harbour-signs"), AtWork(hire.purpose, "Harbour walk", false, "Juniper", isBusy = null), canRetire = true, isReading = false)

    /** Why somebody is needed, with everything that a Fonso can write: a list, a link, and a table that is too long for the page. */
    private val laidOut = WrittenWords(
        listOf(
            Block.Paragraph(StyledText("The signs need three languages, and the printer asks every day.", emptyList())),
            Block.Table(listOf(Align.Unset, Align.Unset), listOf("Sign", "Languages").map { StyledText(it, emptyList()) }, listOf(TableRow(listOf("Harbour", "3").map { StyledText(it, emptyList()) }), TableRow(listOf("Upper path", "2").map { StyledText(it, emptyList()) })), of = 40),
            Block.Code("text", StyledText("text en ar tr\nsize 40 cm", emptyList()), of = 90),
        ).mapIndexed { at, block -> Numbered(at.toLong(), block) },
        null,
    )

    private fun Page.because(reason: WrittenWords) = copy(proposal = proposal?.copy(reason = reason))

    private fun Page.forAda() = toAda(answering).let { ada -> copy(who = ada.who, recipient = ada.recipient, back = null, note = null, can = ada.can) }

    @Test
    fun `the reason is laid out`() = looks("hire-reason", listOf(Display.Light, Display.Dark, Display.Large, Display.Small), before = { to("Hire Harbour-signs") }) { Shown(proposes(Proposed.Hire(hire)).because(laidOut)) }

    @Test
    fun `a long table and a long piece of code of the reason open as a whole`() {
        val heard = ArrayList<Any>()
        screen({ Shown(proposes(Proposed.Hire(hire)).because(laidOut), goes = { heard += it }) }, Display.Long) {
            fun all(node: SemanticsNode): List<CustomAccessibilityAction> = node.config.getOrNull(SemanticsActions.CustomActions).orEmpty() + node.children.flatMap(::all)
            val found = all(onRoot(useUnmergedTree = true).fetchSemanticsNode()).filter { it.label.startsWith("Show all") }
            runOnUiThread { found.forEach { it.action() } }
            waitForIdle()
        }
        assertEquals(listOf(1L, 2L).map { ToQuestion.Whole(version = 7, QuestionText.Why, it, emptyList()) }, heard)
    }

    @Test
    fun `a proposal that went to another Fonso`() = looks("hire-for-another", listOf(Display.Light, Display.Small), before = { to("Birch’s reason") }) {
        Shown(proposes(Proposed.Hire(hire)).forAda())
    }

    @Test
    fun `another Fonso has declined it`() = looks("hire-another-declined", before = { to("Ada answered") }) {
        val answered = State.Settled(Settled.Answered(AnsweredBy.AnotherFonso, null, isDelivered = true))
        Shown(proposes(Proposed.Hire(hire), Ended.Declined(Words("The printer still asks."))).forAda().copy(state = answered))
    }

    /** The file of the persona and "Close" are still there: they only show something. */
    @Test
    fun `nobody hires or retires for another Fonso`() {
        for (proposed in listOf(Proposed.Hire(hire), Proposed.Retire(retire))) screen({ Shown(proposes(proposed).forAda()) }, Display.Long) {
            for (words in listOf("Hire Harbour-signs", "Hold to retire Harbour-signs", "Change first…", "Decline…")) onNodeWithText(words).assertDoesNotExist()
            onNodeWithText("Birch asked Ada, not you. Ada answers it.").assertExists()
            onNodeWithText("persona-sign-writer.md").assertExists()
        }
    }

    private fun proposes(proposed: Proposed, ended: Ended? = null): Page {
        val reason = if (proposed is Proposed.Hire) "The signs need three languages and a printer who asks every day. That takes the time I need for the handout." else "All signs are up, and the printer has no more questions."
        val answering = if (ended == null) Answering.Proposal(field(), replyLimit = 2_000, replyIsTooLong = false) else null
        return page(answering).copy(
            about = about().copy(context = null, askedAt = null, attachments = listOf(file)), computer = page().computer?.copy(name = "studio"),
            proposal = ProposalPage(proposed, written(reason), ended, canDecline = true), can = page().can.copy(send = Allowed.Yes),
        )
    }

    @Composable
    private fun Shown(page: Page, does: (OnQuestion) -> Unit = {}, goes: (ToQuestion) -> Unit = {}) = QuestionScreen(page, 1, emptyList(), BluePhotos, does, goes)

    private fun AndroidComposeUiTest<*>.to(words: String) {
        onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words))
        waitForIdle()
    }

    private fun AndroidComposeUiTest<*>.press(words: String) {
        onNodeWithText(words).performTouchInput { click() }
        waitForIdle()
    }

    @Test
    fun `a hire`() = looks("hire", Display.all) { Shown(proposes(Proposed.Hire(hire))) }

    @Test
    fun `further down`() = looks("hire-further", before = { to("Decline…") }) { Shown(proposes(Proposed.Hire(hire))) }

    @Test
    fun `not everything of it can be shown`() = looks("hire-hidden", before = { to("Decline…") }) {
        Shown(proposes(Proposed.Hire(hire.copy(persona = PersonaShown.Known(Named("x", null), "2.1"), changes = emptyList(), hidden = 2, canHire = Allowed.No(CannotHire.NotAllShown)))))
    }

    @Test
    fun `its names are still being read`() = looks("hire-reading", before = { to("Decline…") }) { Shown(proposes(Proposed.Hire(hire.copy(canHire = Allowed.No(CannotHire.StillReading))))) }

    @Test
    fun `the Fonso to be retired is still being read`() = looks("retire-reading") {
        Shown(proposes(Proposed.Retire(retire.copy(fonso = null, atWork = AtWork(null, null, false, null, isBusy = null), canRetire = false, isReading = true))))
    }

    @Test
    fun `nobody hires or retires before everything was read`() {
        val heard = ArrayList<Any>()
        screen({ Shown(proposes(Proposed.Hire(hire.copy(canHire = Allowed.No(CannotHire.StillReading)))), { heard += it }) }) {
            to("Decline…")
            press("Hire Harbour-signs")
        }
        screen({ Shown(proposes(Proposed.Retire(retire.copy(canRetire = false, isReading = true))), { heard += it }) }) {
            to("Hold to retire Harbour-signs")
            onNodeWithText("Hold to retire Harbour-signs").performTouchInput { down(center) }
            mainClock.advanceTimeBy(1_700)
            onNodeWithText("Hold to retire Harbour-signs").performTouchInput { up() }
        }
        assertEquals(emptyList<Any>(), heard)
    }

    @Test
    fun `a retirement`() = looks("retire") { Shown(proposes(Proposed.Retire(retire))) }

    @Test
    fun `the reason for a no`() = looks("hire-no", before = { to("Decline…"); press("Decline…") }) { Shown(proposes(Proposed.Hire(hire))) }

    /** How long it may be is the computer's rule, so the number in the sentence is the one that the core gives. */
    @Test
    fun `a reason that is too long can't go`() {
        val heard = ArrayList<Any>()
        val long = proposes(Proposed.Hire(hire)).copy(answering = Answering.Proposal(field("The printer still asks."), replyLimit = 20, replyIsTooLong = true))
        looks("hire-no-too-long", before = { to("Decline…"); press("Decline…") }) { Shown(long) }
        screen({ Shown(long, { heard += it }) }) {
            to("Decline…")
            press("Decline…")
            mainClock.advanceTimeBy(1_000)
            // Below the field, and in the field itself for TalkBack.
            assertEquals(2, onAllNodesWithText("Shorten this to 20 characters or fewer.").fetchSemanticsNodes().size)
            // The first one is the title of the sheet.
            onAllNodesWithText("Decline")[1].performTouchInput { click() }
        }
        assertEquals(emptyList<Any>(), heard.filterIsInstance<OnQuestion.Decline>())
    }

    @Test
    fun `the hire is under way`() = looks("hire-under-way") { Shown(proposes(Proposed.Hire(hire), Ended.UnderWay)) }

    @Test
    fun `the hire has stopped halfway`() = looks("hire-stopped") { Shown(proposes(Proposed.Hire(hire), Ended.Stopped("start_failed", FonsoId("h") to Exists.WithoutAChat))) }

    @Test
    fun `it was declined`() = looks("hire-declined", before = { to("Your reason") }) {
        val answered = State.Settled(Settled.Answered(AnsweredBy.Here, null, isDelivered = true))
        Shown(proposes(Proposed.Hire(hire), Ended.Declined(Words("The printer still asks."))).copy(state = answered, back = null, note = null))
    }

    @Test
    fun `each button gives its order with the page that was seen`() {
        val heard = ArrayList<Any>()
        screen({ Shown(proposes(Proposed.Hire(hire)), { heard += it }, { heard += it }) }) {
            to("persona-sign-writer.md")
            press("persona-sign-writer.md")
            to("Decline…")
            press("Hire Harbour-signs")
            press("Change first…")
            press("Decline…")
            onNode(hasSetTextAction()).performTextInput("Not now.")
            waitForIdle()
            onNode(hasText("Decline") and androidx.compose.ui.test.hasClickAction()).performTouchInput { click() }
        }
        val question = QuestionId("a")
        assertEquals(listOf(ToQuestion.Opens(question, file), OnQuestion.Approve(7), ToQuestion.ChangeFirst(question), OnQuestion.Typed(Field.Reply, 1, "Not now."), OnQuestion.Decline(7)), heard)
    }

    @Test
    fun `nobody retires a Fonso with one tap`() {
        val heard = ArrayList<Any>()
        screen({ Shown(proposes(Proposed.Retire(retire)), { heard += it }, { heard += it }) }) {
            to("Hold to retire Harbour-signs")
            press("Hold to retire Harbour-signs")
            assertEquals(emptyList<Any>(), heard)
            onNodeWithText("Hold to retire Harbour-signs").performTouchInput { down(center) }
            mainClock.advanceTimeBy(1_700)
            onNodeWithText("Hold to retire Harbour-signs").performTouchInput { up() }
            assertEquals(listOf<Any>(OnQuestion.Approve(7)), heard)
        }
    }
}
