package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import io.cortexkit.alfonso.bridge.ApprovalPage
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.approval.Kind
import io.cortexkit.alfonso.bridge.approval.OnlyDecline
import io.cortexkit.alfonso.bridge.pageOfRecordedCard
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.ticklist.Mark
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.json.JSONArray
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
        name: String, vararg picks: Pair<String, Boolean>, language: String = "en", change: (JSONObject) -> Unit = {},
    ): ApprovalPage {
        val source = checkNotNull(System.getProperty("alfonso.cards")).split(File.pathSeparator).asSequence().map { File(it, name) }.first { it.isFile }
        val raw = JSONObject(source.readText()).getJSONObject("result").also(change)
        return checkNotNull(pageOfRecordedCard(raw.toString(), "fed-computer:${"1".repeat(32)}", raw.getLong("createdAtMs") + 1_000, steady,
            picks.map { (item, on) -> Triple("mail", item, on) }, language = language))
    }

    @Composable
    private fun Draw(card: ApprovalPage, input: (OnApproval) -> Unit = {}) =
        ApprovalScreen(card.page, card.text, card.face, Means.Fingerprint, { null }, input, {}, card.words)

    @Composable
    private fun RecordedPicture(name: String, vararg picks: Pair<String, Boolean>, change: (JSONObject) -> Unit = {}) =
        Draw(pictureCard { recorded(name, *picks, language = it, change = change) })

    @Test fun recoveryTransfer() {
        val giver = "fed-computer:9a1b770246dc582398a10d395abc782d"
        fun page(file: String, case: String, vault: String = giver, language: String = "en"): ApprovalPage {
            val name = "vault-recovery-transfer-served-v1/$file.json"
            val source = checkNotNull(System.getProperty("alfonso.cards")).split(File.pathSeparator).map { File(it, name) }
                .firstOrNull { it.isFile } ?: error("Missing recovery recording: $name")
            val cases = JSONObject(source.readText()).getJSONArray("cases")
            val raw = (0 until cases.length()).map { cases.getJSONObject(it) }.single { it.getString("case") == case }
                .getJSONObject("reply").getJSONObject("result")
            return checkNotNull(pageOfRecordedCard(raw.toString(), vault, raw.getLong("createdAtMs") + 1_000, steady, language = language))
        }
        val ordinary = page("phone-wins", "phone-get")
        val same = page("local-wins", "get-pending-with-both-full-fingerprints")
        val wrong = page("phone-wins", "phone-get", "fed-computer:${"2".repeat(32)}")
        for (card in listOf(ordinary, same, wrong)) {
            assertEquals(Kind.RecoveryTransfer, card.page.what?.kind)
            assertTrue(card.page.options.isEmpty())
            assertEquals(null, card.page.signed?.yes)
        }
        if (pictureLanguage.isEmpty()) {
            val examples = listOf("different" to ordinary, "same" to same, "other" to wrong)
            val spoken = lookAt(examples, { "transfer-${it.first}" }, Display.Long) { Draw(it.second) }.map {
                assertTrue(it.wrong.toString(), it.wrong.isEmpty())
                it.says.replace(Regex("[\u200B\u2060\u2068\u2069]"), "")
            }
            for (line in spoken.take(2)) {
                assertTrue(line, "Give the recovery key of Café Oak" in line)
                assertTrue(line, "including keys in it that are kept on one computer only" in line)
                assertTrue(line, "doesn’t take the key back" in line)
            }
            assertTrue(spoken[0], "Café Oak (…5abc782d)" in spoken[0] && "Lake Desk 🦆 (…747a14d6)" in spoken[0])
            assertTrue(spoken[1], "Café Oak (9a1b770246dc582398a10d395abc782d)" in spoken[1] && "Café Oak (cc397b399340c1ac6b296d735abc782d)" in spoken[1])
            assertTrue(spoken[2], listOf("Café Oak", "Lake Desk", "5abc782d", "747a14d6").none { it in spoken[2] })
        }
        val recordings = listOf(
            Triple("recovery-transfer", "phone-wins", "phone-get"),
            Triple("recovery-transfer-same-name", "local-wins", "get-pending-with-both-full-fingerprints"),
        )
        for ((name, file, case) in recordings) {
            looks(name, Display.all + Display.LargeDark) { Draw(pictureCard { page(file, case, language = it) }) }
            // Read-only pages have no Allow button to scroll to the final warning for us.
            looks("$name-end", listOf(Display.Large, Display.LargeDark, Display.Small), before = {
                val warning = hasText("doesn’t take the key back", substring = true)
                onNode(hasScrollToIndexAction()).performScrollToNode(warning)
                waitForIdle()
                onNode(warning).assertIsDisplayed()
            }) { Draw(pictureCard { page(file, case, language = it) }) }
        }
    }

    @Test fun anUnrecognizedRequesterCanOnlyBeDeclined() {
        val roots = System.getProperty("alfonso.cards")!!.split(File.pathSeparator)
        val examples = roots.map { File(it, "secret-program-input-v1") }.single { it.isDirectory }
        val raw = JSONObject(File(examples, "routes.json").readText()).getJSONObject("paired-phone")
            .getJSONObject("get").getJSONObject("reply").getJSONObject("result")
        val refused = JSONArray(File(examples, "refusals.json").readText())
        val foreign = (0 until refused.length()).map { refused.getJSONObject(it) }.single { it.getString("case") == "other-kind-of-asker" }
        val items = foreign.getJSONObject("filing").getJSONObject("params").getJSONObject("secret_use").getJSONArray("items")
        raw.getJSONObject("secretUse").put("items", items)
        val card = checkNotNull(pageOfRecordedCard(raw.toString(), VAULT, raw.getLong("createdAtMs") + 1_000, steady, language = "en"))
        assertEquals(null, card.page.signed?.yes)
        assertEquals(null, card.words.signed?.yes)
        screen({ Draw(card) }, Display.Long) {
            draw()
            onNodeWithText("Decline").assertIsDisplayed()
            onNodeWithText("Allow", substring = true).assertDoesNotExist()
        }
    }

    @Test fun recordedProgramInput() {
        val roots = System.getProperty("alfonso.cards")!!.split(File.pathSeparator)
        val examples = roots.map { File(it, "secret-program-input-v1") }.single { it.isDirectory }
        val phone = JSONObject(File(examples, "routes.json").readText()).getJSONObject("paired-phone")
        val rows = JSONArray(File(examples, "statements.json").readText())
        assertEquals(3, rows.length())
        val served = phone.getJSONObject("get").getJSONObject("reply").getJSONObject("result")
        fun read(raw: JSONObject, vault: String = VAULT) = checkNotNull(
            pageOfRecordedCard(raw.toString(), vault, raw.getLong("createdAtMs") + 1_000, steady),
        )
        val wrongComputer = read(served, "fed-computer:${"2".repeat(32)}")
        assertEquals(null, wrongComputer.page.signed?.yes)
        assertEquals(null, wrongComputer.words.signed?.yes)
        val pages = (0 until rows.length()).map { index ->
            val row = rows.getJSONObject(index)
            val raw = JSONObject(served.toString())
            raw.getJSONObject("secretUse").getJSONArray("items").getJSONObject(0).put("statement_b64url", row.getString("b64url"))
            val card = read(raw)
            val signed = checkNotNull(card.page.signed)
            assertEquals(listOf(Lasts.Once), signed.lengths.map { it.lasts })
            assertEquals(Lasts.Once, signed.yes?.choice?.lasts)
            assertNotNull(card.words.signed?.yes)
            assertNotNull(card.words.signed?.requests?.single()?.program)
            row to card
        }
        val shown = lookAt(pages, { it.first.getString("case") }, Display.Long) { Draw(it.second) }
        assertEquals(rows.length(), shown.size)
        for ((example, layout) in pages.zip(shown)) {
            assertTrue(layout.wrong.toString(), layout.wrong.isEmpty())
            val words = layout.says.replace(Regex("[\u200B\u2060\u2068\u2069]"), "")
            val statement = example.first.getJSONObject("statement")
            val run = statement.getJSONObject("run")
            val arguments = example.first.getJSONArray("argumentLines")
            assertTrue(words, "Cedar" !in words && "agent-A" in words)
            assertTrue(words, "gets the password named “restic-repo”" in words && "CortexKit can’t check" in words)
            assertTrue(words, run.getString("sha256") !in words)
            val facts = buildList {
                add(run.getString("path"))
                if (run.has("file")) add(run.getString("file"))
                add(if (arguments.length() == 0) "Arguments: none" else "Arguments")
                for (i in 0 until arguments.length()) add(arguments.getString(i))
                add("Folder")
                add(statement.getString("workdir"))
                add("Computer")
                add("studio")
                add(statement.getString("purpose"))
                add(statement.getString("expects"))
            }
            var start = 0
            for (fact in facts) {
                val at = words.indexOf(fact, start)
                assertTrue("Missing or out of order: $fact\n$words", at >= start)
                start = at + fact.length
            }
        }
    }

    @Test fun recordedCommandNote() {
        val samples = JSONObject(checkNotNull(javaClass.getResourceAsStream("/command-note.json")).bufferedReader().use { it.readText() })
        val routes = listOf("phone-get", "note-without-words-phone-get")
        for (route in routes) {
            val raw = samples.getJSONObject(route).getJSONObject("reply").getJSONObject("result")
            val command = raw.getJSONObject("sandboxEscape")
            val page = checkNotNull(pageOfRecordedCard(raw.toString(), "fed-computer:${"1".repeat(32)}", raw.getLong("createdAtMs") + 1_000, steady))
            val found = lookAt(listOf(page), { route }, Display.Light) { Draw(it) }.single()
            val words = found.says
            val start = words.indexOf(command.getString("command"))
            val note = words.indexOf(raw.getString("commandNote"))
            val end = words.indexOf(command.getString("cwd"))
            assertTrue(words, start >= 0 && start < note && note < end)
            assertTrue(found.wrong.toString(), found.wrong.isEmpty())
            assertEquals(listOf("run_once", "decline"), page.page.options.map { it.id })
        }
    }

    @Test fun `video with a reserve`() {
        val card = recorded("$media/default-ask-phone-get-reply.json")
        assertNotNull(card.words.media?.cost)
        looks("approval-media-reserve", displays) { RecordedPicture("$media/default-ask-phone-get-reply.json") }
    }

    @Test fun `video with an allowance and a limit crossed`() {
        val card = recorded("$media/allowance-exhausted-phone-get-reply.json")
        assertEquals(3, card.words.media?.crossed?.size)
        looks("approval-media-exceeds", displays) { RecordedPicture("$media/allowance-exhausted-phone-get-reply.json") }
    }

    @Test fun `the words about crossed limits keep clear of the edge`() {
        val card = recorded("$media/allowance-exhausted-phone-get-reply.json")
        screen({ Draw(card) }, Display.Long) {
            val words = onNodeWithText("This request exceeds", substring = true).fetchSemanticsNode().boundsInRoot
            assertTrue("they begin at ${words.left / Display.PIXELS} dp", words.left >= 16 * Display.PIXELS)
        }
    }

    @Test fun `media request that cannot be read`() {
        val removeCurrency: (JSONObject) -> Unit = { it.getJSONObject("scope").getJSONObject("media").remove("currency") }
        val card = recorded("$media/default-ask-phone-get-reply.json", change = removeCurrency)
        assertEquals(OnlyDecline.NotReadable, card.page.onlyDecline)
        assertEquals(null, card.page.what?.media)
        assertEquals(listOf("deny"), card.page.options.map { it.id })
        looks("approval-media-unreadable", displays) { RecordedPicture("$media/default-ask-phone-get-reply.json", change = removeCurrency) }
    }

    /** An invented card in the form in which the service hands it out: a Fonso deletes an event that has guests. */
    private fun deletesAnEvent(language: String): ApprovalPage {
        val card = """{
            "elicitationId": "el_1", "kind": "consent", "state": "pending", "createdAtMs": 10000, "expiresAtMs": 610000, "expiresInMs": 600000,
            "argsDigest": "sha256:${"a".repeat(64)}", "default": "deny", "onExpiry": "deny", "lateExecution": "notify_only", "materialDamage": true, "urgency": "high",
            "requesterLabel": "reserved:cerebellum", "requesterName": "Browser and Computer Use", "scope": {"operation": "events.delete"},
            "subject": {"agentId": "agent-cedar", "headAgentId": "agent-cedar", "label": "Cedar"},
            "title": "Delete an event", "prompt": "Delete this event?", "target": {"kind": "app", "label": "Calendar"},
            "options": [{"effect": "grant", "id": "once", "label": "Allow once", "once": true}, {"effect": "decline", "id": "deny", "label": "Don't allow"}],
            "transientPreview": {"bytes": 129, "complete": true, "label": "Change"},
            "words": {
                "title": {"code": "change_item", "values": {"change": "events.delete"}}, "prompt": {"code": "ask_to_change_item", "values": {"change": "events.delete"}},
                "target": {"label": "as_written"}, "options": {"once": {"label": {"code": "allow_once"}}, "deny": {"label": {"code": "dont_allow"}}},
                "preview_notes": [{"code": "invitees_may_be_notified"}, {"code": "change_cannot_be_undone", "values": {"item": "event"}}],
                "transient_preview": {"label": {"code": "change"}}
            }
        }"""
        return checkNotNull(pageOfRecordedCard(card, "fed-computer:${"1".repeat(32)}", 11_000, steady, language = language))
    }

    @Test fun `what protects somebody stands above a text that stays English`() {
        // The text itself says it in English, so there is nothing to add for somebody who reads English.
        assertEquals(emptyList<Any>(), deletesAnEvent("en").words.toRead?.notes)
        assertEquals(2, deletesAnEvent("tr").words.toRead?.notes?.size)
        looks("approval-deletes-an-event", displays) { Draw(pictureCard(::deletesAnEvent)) }
    }

    @Test fun `an automation decision`() {
        val card = recorded("flow-decision-phone-v1/decision-reenable-phone-get.json")
        assertEquals(Kind.FlowDecision, card.page.what?.kind)
        assertEquals(listOf("reenable", "keep"), card.page.options.map { it.id })
        looks("approval-flow-decision", displays) { RecordedPicture("flow-decision-phone-v1/decision-reenable-phone-get.json") }
    }

    @Test fun `mail accounts start closed`() {
        looks("approval-mail-accounts-closed", displays) { RecordedPicture(mail) }
    }

    @Test fun `a whole account and its inherited ticks`() = picks("whole", listOf("s1" to true), listOf(Mark.On, Mark.Through, Mark.Through, Mark.Off))

    @Test fun `a mailbox taken out of its account`() = picks("without-inbox", listOf("s1" to true, "s2" to false), listOf(Mark.Partly, Mark.Off, Mark.On, Mark.Off))

    @Test fun `Junk ticked beside its whole account`() = picks("with-junk", listOf("s1" to true, "s4" to true), listOf(Mark.On, Mark.Through, Mark.Through, Mark.On))

    private fun picks(name: String, picks: List<Pair<String, Boolean>>, marks: List<Mark>) {
        val card = recorded(mail, *picks.toTypedArray())
        assertEquals(marks, card.page.sections.single().rows.take(4).map { it.mark })
        looks("approval-mail-accounts-$name", displays, before = { onNodeWithText("iCloud").performClick() }) { RecordedPicture(mail, *picks.toTypedArray()) }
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
