@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.features.HireOf
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.ProposalNow
import io.cortexkit.alfonso.bridge.hiring.Offers
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview
import io.cortexkit.alfonso.bridge.hiring.Reason
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class HiringTapsTest : ScreenTest() {
    @Test
    fun `a hire from before opens its own page, and what is pressed there is about that hire`() {
        val heard = ArrayList<OnHiring>()
        val lost = pending.copy(said = Said.Lost, offers = Offers(true, false, null), rests = true, name = "Tide-tables")
        var hires by mutableStateOf(listOf(HireOf("hire-of-tide-tables", studioName, lost)))
        screen({ HiringWork(form, 19, hires, emptyList(), { heard += it }, {}, {}, true) }) {
            onNodeWithText("Tide-tables").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            draw()
            draw()
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf(OnHiring.SeenOf("hire-of-tide-tables"), OnHiring.TryAgainOf("hire-of-tide-tables")), heard)
            // The phone has forgotten it. Its page still says how it has ended, and can't send it any more.
            hires = emptyList()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Try again").assertDoesNotExist()
            onNodeWithText("Close").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Hire Harbour-letters").assertExists()
        }
    }

    @Test
    fun `the form opens each choice and sends the option tapped there`() {
        val taps = listOf(
            Triple("Kind", "SWE head", OnHiring.Persona("swe-head")),
            Triple("Model", "Claude Opus 5.6", OnHiring.Model("anthropic", "opus")),
        )
        for ((entry, option, input) in taps) {
            val heard = ArrayList<OnHiring>()
            screen({ Shown(form) { heard += it } }) {
                onNodeWithText(entry).performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                // The form below has the same words at the end of its row.
                onAllNodesWithText(option).onLast().performTouchInput { click() }
                assertEquals(listOf(input), heard)
            }
        }
    }

    @Test
    fun `what the persona is made of opens only where the app has a page for it`() {
        var opened = 0
        val known = form.copy(form = form.form.copy(preview = PersonaPreview("swe-head", null)))
        for (opens in listOf<(() -> Unit)?>({ opened++ }, null)) {
            screen({ HiringForm(known, 19, emptyList(), emptyList(), {}, {}, opensPersona = opens) }) {
                onNodeWithText("Kind").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                onNodeWithText("Made of").performTouchInput { click() }
            }
            assertEquals(1, opened)
        }
    }

    @Test
    fun `the reporting choice can be closed without changing the form`() {
        val heard = ArrayList<OnHiring>()
        screen({ Shown(form.at(workspace)) { heard += it } }) {
            onNodeWithText("Reports to").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            // The form has a cross, too, below the sheet.
            onAllNodesWithContentDescription("Close").onLast().performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("You").assertExists()
            assertEquals(emptyList<OnHiring>(), heard)
        }
    }

    @Test
    fun `back from a name refusal keeps the name beside its explanation`() {
        val refusal = pending.copy(said = Said.Reason(Reason("name_conflict", true)), offers = Offers(false, true, null), rests = true)
        var current by mutableStateOf(form.copy(form = form.form.copy(hire = refusal)))
        val heard = ArrayList<OnHiring>()
        screen({
            HiringWork(current, 19, emptyList(), emptyList(), {
                heard += it
                if (it == OnHiring.Back) current = form
            }, {}, {}, true)
        }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Back").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Another Fonso in this workspace already has that name.").assertExists()
            assertEquals(listOf(OnHiring.Back), heard.filterNot { it == OnHiring.Seen })
        }
    }

    @Test
    fun `closing a running hire or a proposal does not send an action`() {
        val heard = ArrayList<Any>()
        screen({ HiringResult(pending, studioName, { heard += it }, {}, { heard += "close" }) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Close").performTouchInput { click() }
        }
        screen({ HiringProposal(ProposalNow.NotAHire) { heard += "back" } }) {
            onNodeWithContentDescription("Back").performTouchInput { click() }
        }
        assertEquals(listOf("close", "back"), heard)
    }

    @Test
    fun `closing the form asks only about what the person has changed`() {
        val heard = ArrayList<Any>()
        var current by mutableStateOf(form)
        screen({ HiringWork(current, 19, emptyList(), emptyList(), { heard += it }, {}, { heard += "close" }, true) }) {
            fun close() {
                onNodeWithContentDescription("Close").performTouchInput { click() }
                mainClock.advanceTimeBy(600)
            }
            fun tap(words: String) {
                onNodeWithText(words).performTouchInput { click() }
                mainClock.advanceTimeBy(600)
            }
            close()
            assertEquals(listOf<Any>("close"), heard)
            heard.clear()

            // Another place brings another name, and that's nobody's work.
            current = form.copy(form = form.form.copy(name = form.form.name.copy(number = 6, text = Words("Moss-2"))))
            waitForIdle()
            close()
            assertEquals(listOf<Any>("close"), heard.filterNot { it is OnHiring.Typed })
            heard.clear()

            onNode(hasSetTextAction() and hasText("Moss-2")).performTextReplacement("Tidal-letters")
            close()
            tap("Keep editing")
            onNodeWithText("Tidal-letters").assertExists()
            assertEquals(emptyList<Any>(), heard.filterNot { it is OnHiring.Typed })
            onNode(hasSetTextAction() and hasText("Tidal-letters")).performTextReplacement("Moss-2")
            close()
            assertEquals(listOf<Any>("close"), heard.filterNot { it is OnHiring.Typed })
            heard.clear()

            tap("Another look")
            close()
            onNodeWithText("Discard your changes?").assertExists()
            assertEquals(listOf<Any>(OnHiring.Another), heard)
            tap("Discard")
            assertEquals(listOf<Any>(OnHiring.Another, "close"), heard)
        }
    }
}
