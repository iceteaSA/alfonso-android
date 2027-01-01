package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.performTextInput
import io.cortexkit.alfonso.bridge.ApprovalPage
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.pageOfRecordedCard
import io.cortexkit.alfonso.words.Means
import java.io.File
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

/** A tap must never reach another card than the one that the person sees. */
@OptIn(ExperimentalTestApi::class)
class OneApprovalTest : AllowingTest() {
    /** Two cards that only differ in what they ask: their buttons have the same ids and the same words, and stand in the same places. */
    private fun card(id: String, asks: String): ApprovalPage = checkNotNull(
        pageOfRecordedCard(
            """{"elicitationId": "$id", "kind": "consent", "state": "pending", "title": "$asks", "prompt": "Juniper wants to read it.", "facts": [], "scope": {},
                "createdAtMs": ${now - 60_000}, "expiresAtMs": ${now + 600_000}, "default": "no", "onExpiry": "deny", "lateExecution": "execute", "materialDamage": false,
                "urgency": "normal", "requesterLabel": "reserved:cerebellum", "requesterName": "Browser and Computer Use", "target": {"kind": "browser", "label": "Browser"},
                "subject": {"agentId": "agent_juniper", "headAgentId": "agent_juniper", "label": "Juniper"},
                "options": [{"id": "once", "label": "Allow once", "effect": "grant"}, {"id": "no", "label": "Not now", "effect": "decline"}]}""",
            "fed-computer:${"1".repeat(32)}", now, steady, language = "en",
        ),
    )

    private val tides = card("el_tides", "Open the tide table?")
    private val prices = card("el_prices", "Open the printer’s prices?")

    private var opened by mutableStateOf(tides.opened)
    private var newest by mutableStateOf<ApprovalPage?>(null)
    private val heard = ArrayList<Any>()

    private fun shown(does: AndroidComposeUiTest<*>.() -> Unit) = screen({
        OneApproval(opened, newest, Means.Fingerprint, { null }, { number, what -> heard += number to what }, { heard += it })
    }) { does() }

    private fun AndroidComposeUiTest<*>.allows() {
        onNodeWithText("Allow once").performTouchInput { click() }
        waitForIdle()
    }

    @Test
    fun `the card before is never drawn in the place of the one that was opened`() {
        assertNotEquals(tides.opened, prices.opened)
        shown {
            onNodeWithText("Allow once").assertDoesNotExist()
            newest = tides
            waitForIdle()
            onNodeWithText("Open the tide table?").assertExists()
            // The next one is opened, and the core still has the one before.
            opened = prices.opened
            waitForIdle()
            onNodeWithText("Open the tide table?").assertDoesNotExist()
            onNodeWithText("Allow once").assertDoesNotExist()
            // The page waits, and the way out is there.
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf<Any>(ToApproval.Close), heard)
            heard.clear()
            newest = prices
            waitForIdle()
            onNodeWithText("Open the printer’s prices?").assertExists()
            allows()
            assertEquals(listOf(once(prices)), heard)
        }
    }

    /** On a slow phone the core can have the next card before the screen has drawn anything in between. */
    @Test
    fun `a finger that went down on one card is never lifted on the next one`() {
        newest = tides
        shown {
            waitForIdle()
            val at = onNodeWithText("Allow once").fetchSemanticsNode().boundsInRoot
            onRoot().performTouchInput { down(at.center) }
            opened = prices.opened
            newest = prices
            waitForIdle()
            onNodeWithText("Open the printer’s prices?").assertExists()
            assertEquals("the button stands where the other one stood", at, onNodeWithText("Allow once").fetchSemanticsNode().boundsInRoot)
            onRoot().performTouchInput { up() }
            waitForIdle()
            assertEquals(emptyList<Any>(), heard)
            allows()
            assertEquals("the next tap counts for the card that is seen", listOf(once(prices)), heard)
        }
    }

    @Test
    fun `a card that lies below another one stays as it was, and takes no tap until the core has it again`() {
        newest = tides
        shown {
            waitForIdle()
            for (other in listOf(prices, null)) {
                newest = other
                waitForIdle()
                onNodeWithText("Open the tide table?").assertExists()
                allows()
                assertEquals(emptyList<Any>(), heard)
            }
            newest = tides
            waitForIdle()
            allows()
            assertEquals(listOf(once(tides)), heard)
        }
    }

    @Test
    fun `a cached card does not keep its editor`() {
        val recording = System.getProperty("alfonso.cards").split(File.pathSeparator).asSequence()
            .map { File(it, "sealed-text-v1.2/phone-card-reply.json") }.first { it.isFile }
        val raw = JSONObject(recording.readText()).getJSONObject("result")
        val card = checkNotNull(pageOfRecordedCard(raw.toString(), "fed-computer:${"1".repeat(32)}", raw.getLong("createdAtMs") + 1_000, steady, language = "en"))
        opened = card.opened
        newest = card
        shown {
            onNode(hasSetTextAction()).performTextInput("invented value")
            newest = null
            waitForIdle()
            onNode(hasSetTextAction()).assertDoesNotExist()
            newest = card
            waitForIdle()
            onNodeWithText("Type it here").assertExists()
        }
    }

    private fun once(page: ApprovalPage): Any = page.number to OnApproval.Tap(io.cortexkit.alfonso.bridge.approval.Tap(page.page.version, page.page.choices, "once"))
}
