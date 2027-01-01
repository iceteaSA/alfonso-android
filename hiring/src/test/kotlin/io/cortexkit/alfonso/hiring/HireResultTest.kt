@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.ProposalNow
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.CannotHire
import io.cortexkit.alfonso.bridge.hiring.Ended
import io.cortexkit.alfonso.bridge.hiring.Exists
import io.cortexkit.alfonso.bridge.hiring.HirePage
import io.cortexkit.alfonso.bridge.hiring.Mark
import io.cortexkit.alfonso.bridge.hiring.Named
import io.cortexkit.alfonso.bridge.hiring.Offers
import io.cortexkit.alfonso.bridge.hiring.Reason
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class HireResultTest : ScreenTest() {
    private val none = Offers(false, false, null)
    private val letters = FonsoId("harbour-letters")
    private val making = HirePage(
        "Harbour-letters", Named("broca", "Model Runner"), Named("opus", "Claude Opus 5.6"), Named("juniper", "Juniper"),
        listOf(Mark.Runs, Mark.Waits, Mark.Waits, Mark.Waits), Said.ClosingIsFine, null, false, none, false,
    )
    private val failed = making.copy(
        steps = listOf(Mark.Done, Mark.Done, Mark.Failed, Mark.Waits), said = Said.Reason(Reason("runner_unsupported", false)),
        exists = Exists.WithoutAChat, offers = none.copy(tryAgain = true), rests = true,
    )
    private val done = making.copy(steps = List(4) { Mark.Done }, said = null, offers = none.copy(open = letters), rests = true)
    private val refused = making.copy(steps = null, said = Said.Reason(Reason("name_conflict", true)), offers = none.copy(back = true), rests = true)

    @Test
    fun progressAndResults() {
        looks("136-making", Display.all) { HiringResult(making, studioName, {}, {}, {}) }
        looks("137-step-failed") { HiringResult(failed, studioName, {}, {}, {}) }
        looks("137-done") { HiringResult(done, studioName, {}, {}, {}) }
        looks("137-refused") { HiringResult(refused, studioName, {}, {}, {}, backToForm = {}) }
        looks("137-waiting-for-computer") { HiringResult(making.copy(waitsForComputer = true), studioName, {}, {}, {}) }
        for ((key, said) in listOf("lost" to Said.Lost, "unreadable" to Said.Unreadable, "full" to Said.NotStored(true), "not-stored" to Said.NotStored(false))) {
            looks("137-$key") { HiringResult(failed.copy(steps = null, exists = null, said = said), studioName, {}, {}, {}) }
        }
        for (exists in Exists.entries.filter { it != Exists.WithoutAChat }) {
            looks("137-exists-${exists.name}") { HiringResult(failed.copy(exists = exists), studioName, {}, {}, {}) }
        }
    }

    @Test
    fun waitingForTheProposedForm() {
        looks("134-proposal-reading", Display.all) { HiringProposal(ProposalNow.Reading(ReadNow.NotYet)) {} }
        for (read in listOf(ReadNow.NotRead, ReadNow.NotOffered, ReadNow.Away)) {
            looks("134-proposal-${read.name}") { HiringProposal(ProposalNow.Reading(read)) {} }
        }
        for (why in CannotHire.entries) looks("134-proposal-cannot-${why.name}") { HiringProposal(ProposalNow.Cannot(why)) {} }
        looks("134-proposal-closed") { HiringProposal(ProposalNow.Over(Ended.Closed)) {} }
        looks("134-proposal-newer") { HiringProposal(ProposalNow.NotAHire) {} }
    }

    @Test
    fun `retry goes to the same hire and seen waits until the result is drawn`() {
        val heard = ArrayList<OnHiring>()
        screen({ HiringResult(failed, studioName, { heard += it }, {}, {}) }) {
            mainClock.advanceTimeBy(1_000)
            assertEquals(emptyList<OnHiring>(), heard)
            draw()
            draw()
            assertEquals(listOf(OnHiring.Seen), heard)
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf(OnHiring.Seen, OnHiring.TryAgain), heard)
        }
    }

    @Test
    fun `open goes to the Fonso supplied by the result`() {
        val opened = ArrayList<FonsoId>()
        screen({ HiringResult(done, studioName, {}, { opened += it }, {}) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Open Harbour-letters").performTouchInput { click() }
            assertEquals(listOf(letters), opened)
        }
    }

    @Test
    fun `a step speaks its state without printing it below the title`() {
        screen({ HiringResult(failed, studioName, {}, {}, {}) }) {
            mainClock.advanceTimeBy(1_000)
            onNode(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Failed")).assertExists()
            onNodeWithText("Failed").assertDoesNotExist()
            onNodeWithText("Model Runner can’t run Claude Opus 5.6 for this account right now.").assertExists()
        }
    }
}
