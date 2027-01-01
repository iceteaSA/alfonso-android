@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.RemovalOffer
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** The line on the page of a computer with which it's removed from the account. */
class RemovingTest : ScreenTest() {
    private fun line(words: String) = Sentence(Language.English, listOf(Piece.Words(words)))
    private val laptop = PairedRow(homeKey, ComputerName("Anna’s laptop", null), Reach.Silent(now - 72 * HOUR, SilentReason.NoAnswer), 2, Proof.Accepted, alerts = true)
    private val offer = RemovalOffer(
        homeKey, line("Did you lose it, sell it or give it away? Then remove it from your account, too. That ends its connection to your other devices."),
        line("Remove from your account…"), open = 41,
    )
    private val without = BesideComputer(listOf("Cedar", "Mae"), fingerprint = null, program = null)
    private val beside = without.copy(removal = offer)

    @Test
    fun `the end of the page with the line and without it`() {
        fun looksAtEnd(name: String, beside: BesideComputer, last: String, on: List<Display>) =
            looks(name, on, before = { onNode(hasScrollToNodeAction()).performScrollToNode(hasText(last)) }) { ComputerScreen(laptop, beside, {}, {}) }
        looksAtEnd("29-computer-removable", beside, "Remove from your account…", Display.all)
        looksAtEnd("29-computer-not-removable", without, "Remove from this phone", listOf(Display.Light))
    }

    @Test
    fun `the line sends its number once, and a computer without an offer has none`() {
        val heard = ArrayList<Any>()
        screen({ ComputerScreen(laptop, beside, { heard += it }, {}) }) {
            inSight("Remove from your account…").performTouchInput { doubleClick() }
            waitForIdle()
            assertEquals(listOf<Any>(OnComputer.RemoveFromAccount(41)), heard)
        }
        screen({ ComputerScreen(laptop, without, {}, {}) }) {
            inSight("Remove from this phone")
            onNodeWithText("Remove from your account…").assertDoesNotExist()
            onNodeWithText("Did you lose it", substring = true).assertDoesNotExist()
        }
    }

    @Test
    fun `the core hears once for each time that somebody comes to the page, whether or not it has the line`() {
        var its by mutableStateOf(without)
        val heard = ArrayList<Any>()
        fun times(count: Int) = assertEquals(List(count) { OnComputer.SeesRemoval }, heard)
        screen({ ComputerScreen(laptop, its, { heard += it }, {}) }) {
            times(0)
            its = without.copy(isInFront = true)
            waitForIdle()
            times(1)
            its = beside.copy(isInFront = true)
            waitForIdle()
            its = its.copy(fonsos = emptyList())
            waitForIdle()
            times(1)
            // Another page lay over it.
            its = its.copy(isInFront = false)
            waitForIdle()
            its = its.copy(isInFront = true)
            waitForIdle()
            times(2)
        }
    }
}
