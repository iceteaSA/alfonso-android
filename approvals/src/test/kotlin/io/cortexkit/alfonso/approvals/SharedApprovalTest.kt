package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import io.cortexkit.alfonso.bridge.ApprovalPage
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.approval.Kind
import io.cortexkit.alfonso.bridge.approval.OnlyDecline
import io.cortexkit.alfonso.bridge.pageOfRecordedCard
import io.cortexkit.alfonso.bridge.ticklist.Mark
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class SharedApprovalTest : AllowingTest() {
    private val media = "consent-requester-astrocyte-media-v1.3"
    private val mail = "consent-card-picks-v3/account-and-junk-phone-get-reply.json"
    private val displays = listOf(Display.Light, Display.Dark, Display.Large, Display.LargeDark)

    private fun recorded(
        name: String, vararg picks: Pair<String, Boolean>, change: (JSONObject) -> Unit = {},
    ): ApprovalPage {
        val source = checkNotNull(System.getProperty("alfonso.cards")).split(File.pathSeparator).asSequence().map { File(it, name) }.first { it.isFile }
        val raw = JSONObject(source.readText()).getJSONObject("result").also(change)
        return checkNotNull(pageOfRecordedCard(raw.toString(), "fed-computer:${"1".repeat(32)}", raw.getLong("createdAtMs") + 1_000, steady,
            picks.map { (item, on) -> Triple("mail", item, on) }))
    }

    @Composable
    private fun Draw(card: ApprovalPage, input: (OnApproval) -> Unit = {}) =
        ApprovalScreen(card.page, card.text, card.face, Means.Fingerprint, { null }, input, {}, card.words)

    @Test fun `video with a reserve`() {
        val card = recorded("$media/default-ask-phone-get-reply.json")
        assertNotNull(card.words.media?.cost)
        looks("approval-media-reserve", displays) { Draw(card) }
    }

    @Test fun `video with an allowance and a limit crossed`() {
        val card = recorded("$media/allowance-exhausted-phone-get-reply.json")
        assertEquals(3, card.words.media?.crossed?.size)
        looks("approval-media-exceeds", displays) { Draw(card) }
    }

    @Test fun `the words about crossed limits keep clear of the edge`() {
        val card = recorded("$media/allowance-exhausted-phone-get-reply.json")
        screen({ Draw(card) }, Display.Long) {
            val words = onNodeWithText("This request exceeds", substring = true).fetchSemanticsNode().boundsInRoot
            assertTrue("they begin at ${words.left / Display.PIXELS} dp", words.left >= 16 * Display.PIXELS)
        }
    }

    @Test fun `media request that cannot be read`() {
        val card = recorded("$media/default-ask-phone-get-reply.json") {
            it.getJSONObject("scope").getJSONObject("media").remove("currency")
        }
        assertEquals(OnlyDecline.NotReadable, card.page.onlyDecline)
        assertEquals(null, card.page.what?.media)
        assertEquals(listOf("deny"), card.page.options.map { it.id })
        looks("approval-media-unreadable", displays) { Draw(card) }
    }

    @Test fun `an automation decision`() {
        val card = recorded("flow-decision-phone-v1/decision-reenable-phone-get.json")
        assertEquals(Kind.FlowDecision, card.page.what?.kind)
        assertEquals(listOf("reenable", "keep"), card.page.options.map { it.id })
        looks("approval-flow-decision", displays) { Draw(card) }
    }

    @Test fun `mail accounts start closed`() {
        val card = recorded(mail)
        looks("approval-mail-accounts-closed", displays) { Draw(card) }
    }

    @Test fun `a whole account and its inherited ticks`() = picks("whole", listOf("s1" to true), listOf(Mark.On, Mark.Through, Mark.Through, Mark.Off))

    @Test fun `a mailbox taken out of its account`() = picks("without-inbox", listOf("s1" to true, "s2" to false), listOf(Mark.Partly, Mark.Off, Mark.On, Mark.Off))

    @Test fun `Junk ticked beside its whole account`() = picks("with-junk", listOf("s1" to true, "s4" to true), listOf(Mark.On, Mark.Through, Mark.Through, Mark.On))

    private fun picks(name: String, picks: List<Pair<String, Boolean>>, marks: List<Mark>) {
        val card = recorded(mail, *picks.toTypedArray())
        assertEquals(marks, card.page.sections.single().rows.take(4).map { it.mark })
        looks("approval-mail-accounts-$name", displays, before = { onNodeWithText("iCloud").performClick() }) { Draw(card) }
    }

    @Test fun `the two account actions are separate and only opening survives recreation`() {
        val first = recorded(mail, "s1" to true)
        var card by mutableStateOf(first)
        val input = mutableListOf<OnApproval>()
        restoringScreen({ Draw(card, input::add) }, Display.Long) { restore ->
            val row = onNodeWithText("iCloud")
            assertEquals("Show mailboxes", row.fetchSemanticsNode().config[SemanticsActions.OnClick].label)
            row.performClick()
            assertEquals("Hide mailboxes", row.fetchSemanticsNode().config[SemanticsActions.OnClick].label)
            assertEquals(emptyList<OnApproval>(), input)
            restore()
            onNodeWithText("Inbox").assertIsOn().performClick()
            assertEquals(listOf(OnApproval.Pick(first.page.version, "mail", "s2", false)), input)
            onNodeWithContentDescription("iCloud").assertIsOn().performClick()
            assertEquals(listOf(OnApproval.Pick(first.page.version, "mail", "s2", false), OnApproval.Pick(first.page.version, "mail", "s1", false)), input)
            card = recorded("flow-decision-phone-v1/decision-reenable-phone-get.json")
            waitForIdle()
            card = first
            row.assertExists()
            onNodeWithText("Inbox").assertDoesNotExist()
        }
    }
}
