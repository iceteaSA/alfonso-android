package io.cortexkit.alfonso.approvals

import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import io.cortexkit.alfonso.bridge.ApprovalSentenceSlot
import io.cortexkit.alfonso.bridge.ApprovalPage
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.approval.ChoicesVersion
import io.cortexkit.alfonso.bridge.approval.FieldState
import io.cortexkit.alfonso.bridge.approval.Fonso
import io.cortexkit.alfonso.bridge.approval.Kind
import io.cortexkit.alfonso.bridge.approval.Offer
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.TextIs
import io.cortexkit.alfonso.bridge.approval.Version
import io.cortexkit.alfonso.bridge.pageOfRecordedCard
import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.bridge.signed.Named
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.Texts
import io.cortexkit.alfonso.words.applicationSentence
import io.cortexkit.alfonso.words.textsOf
import java.io.File
import java.lang.reflect.Modifier
import java.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/**
 * Every card that a computer was ever recorded with, on the page as it's drawn, made by the rules of the app. So a new kind of card can't come
 * without a look: whoever records one sees here what the page makes of it, and what it leaves out.
 *
 * What TalkBack says of all of them lies in one file. The pictures are only written beside those of the run, because there are hundreds of them.
 */
class RecordedTest : AllowingTest() {
    private class Card(val name: String, val page: ApprovalPage) {
        /** As it's drawn. */
        var shown = page.page
    }

    @Test
    fun `recorded decisions in the phone language`() {
        assumeTrue("These pictures are for language runs", pictureLanguage.isNotEmpty())
        // The indices select replies from the fixture in the same order as recorded.txt, which lists what each card says.
        val examples = listOf(
            Triple("outside-command-once", "phone-ordinary-cards-v1.7/sandbox-escape.json", 0),
            Triple("outside-command-lasting", "phone-ordinary-cards-v1.7/sandbox-escape.json", 3),
            Triple("read-before-sending-email", "gmail-send-card-served-v2/always-allow-phone-answer-unverified.json", 0),
            Triple("saved-password-website", "grant-hour-v1/login-card-in-its-last-hour.json", 2),
            Triple("saved-password-program", "secret-program-input-v1/routes.json", 2),
            Triple("plugin-more-access", "vault-access-cards-served-v1/grant-with-computer-get-reply.json", 0),
            Triple("approve-settings-change", "config-plan-filed-v1/service-settings-with-decline-does.json", 6),
            Triple("approval-key-waiting", "config-plan-filed-v1/service-settings-with-decline-does.json", 6),
            Triple("spend-over-limit", "consent-requester-astrocyte-run-v1/over-phone-get-reply.json", 0),
        )
        val roots = System.getProperty("alfonso.cards").split(File.pathSeparator)
        for ((name, file, index) in examples) {
            val recording = roots.map { File(it, file) }.single { it.isFile }
            val raw = cardsIn(recording)[index]
            val display = when (name) {
                "read-before-sending-email" -> Display.Small
                "outside-command-lasting", "saved-password-program", "saved-password-website" -> Display.DeskPortrait
                else -> Display.Light
            }
            looks(name, listOf(display), before = { draw() }) {
                val card = pictureCard { checkNotNull(pageOf(raw, language = it, keyWaiting = name == "approval-key-waiting")) }
                ApprovalScreen(card.page, card.text, card.face, Means.Fingerprint, { null }, {}, {}, card.words)
            }
        }
    }

    @Test
    fun `every recorded card has a look, with every word of its page`() {
        val folders = System.getProperty("alfonso.cards")!!.split(File.pathSeparator).map(::File)
        val all = folders.flatMap { folder ->
            folder.walkTopDown().filter { it.extension == "json" }.sorted().toList().flatMap { file ->
                val name = "${folder.parentFile!!.name} ${file.relativeTo(folder).path.removeSuffix(".json").replace('/', ' ')}"
                cardsIn(file).mapIndexedNotNull { at, card -> pageOf(card)?.let { Card("$name $at", it) } }
            }
        }
        assertTrue("only ${all.size} cards were found", all.size > 800)
        // Many differ only in what no page shows, such as their id.
        val cards = all.distinctBy { it.page.page.copy(id = "", version = Version(0), choices = ChoicesVersion(0)) to it.page.text?.paragraphs }
            .map { card -> Card(card.name, card.page).also { it.shown = asRead(card.page.page) } }
        val found = lookAt(cards, { it.name.replace(' ', '_') }) { ApprovalScreen(it.shown, it.page.text, it.page.face, Means.Fingerprint, { null }, {}, {}, it.page.words) }
        val wrong = ArrayList<String>()
        val texts = textsOf(RuntimeEnvironment.getApplication().resources)
        for ((card, its) in cards.zip(found)) {
            wrong += its.wrong.map { "${card.name}: $it" }
            val seen = plain(its.says)
            wrong += wordsOf(mustStandThere(card, its.says, texts)).filter { plain(it.second) !in seen }.map { (member, words) -> "${card.name}: $member isn't on the page: ${words.take(80)}" }
        }
        // Only what is said, and not where it stands: the display of this test is much longer than a phone's, so the places say nothing.
        val says = cards.zip(found).joinToString("\n") { (card, its) ->
            "== ${card.name}\n" + its.says.lines().filterNot { it.startsWith("    ") }.joinToString("\n") { it.replace(PLACE, "") }
        }
        val differs = differs("recorded", says)
        assertEquals("", (wrong + listOfNotNull(differs)).joinToString("\n"))
    }

    /** With a text that has to be read first the yes only comes once it was, so the page is looked at as it is then. */
    private fun asRead(page: Page): Page {
        val text = page.text ?: return page
        val here = text.`is` as? TextIs.Here ?: return page
        val fieldFits = page.what?.field?.state.let { it == null || it == FieldState.Ready }
        return page.copy(text = text.copy(`is` = here.copy(wasRead = true)), options = page.options.map { it.copy(isReady = !it.allows || fieldFits) })
    }

    /** Without what the page says in another way on purpose. */
    private fun mustStandThere(card: Card, says: String, texts: Texts): Page {
        val page = card.shown
        val words = card.page.words
        val tool = page.what?.tool?.let { tool ->
            val pattern = tool.covers?.takeUnless {
                page.options.count(Offer::allows) < 2 || saysTheSameFolder(card, it.text, says, texts)
            }
            val paths = tool.paths.filterNot { it.text !in words.leftOut.paths && saysTheSamePath(it.text, tool.home, says) }
            // These fields guide the wording and the home shorthand; they don't stand on the page on their own.
            tool.copy(operation = null, suggestedIs = null, home = null, covers = pattern, paths = paths)
        }
        // The ids of `spending` only find a name, and this phone knows none.
        val what = page.what?.copy(spending = null, tool = tool)?.let {
            when {
                it.kind == Kind.SandboxEscape -> it.copy(title = null, prompt = null)
                // The typed media question speaks for the request; the transport target isn't an additional fact.
                it.media != null -> it.copy(target = null)
                // Behind closed rows: `ClosedRowsTest` opens them.
                it.source != null -> it.copy(source = null, facts = if (it.comparison != null || it.capabilities.isNotEmpty()) emptyList() else it.facts)
                else -> it
            }
        }
        // The app says of a command outside the sandbox what it means, and never in the words of who asks. What the computer has put into
        // words has its raw values behind "Exact values".
        val signed = page.signed?.let { it.copy(saysItself = it.saysItself?.copy(source = null)) }?.let { signed ->
            val facts = signed.facts
            if (facts !is Facts.Settings) return@let signed
            val inWords = signed.changes.filter { it.words != null }.map { it.change.toInt() }.toSet()
            signed.copy(facts = Facts.Settings(facts.settings.copy(changes = facts.settings.changes.filterIndexed { at, _ -> at !in inWords })))
        }
        // The folder picker describes the offered folders instead of showing the original labels of those buttons.
        val options = page.options.filterIndexed { at, _ -> words.options.getOrNull(at)?.inFolderChoice != true }
        return page.copy(what = what, signed = signed, options = options, folderChoice = null)
    }

    private fun saysTheSameFolder(card: Card, pattern: String, says: String, texts: Texts): Boolean {
        val folder = when {
            // The top of a drive or of a computer keeps its last sign.
            pattern == "/**" || pattern.endsWith(":\\**") -> pattern.dropLast(2)
            pattern.endsWith("/**") || pattern.endsWith("\\**") -> pattern.dropLast(3)
            else -> return false
        }
        val group = card.page.words.folderChoice
        if (group != null) {
            val selected = card.shown.folderChoice?.chosen ?: return false
            val covers = plain(texts.write(group.covers.applicationSentence()))
            return selected.id == group.option && selected.folder == folder && says.lineSequence().any {
                plain(it).startsWith("text“$covers”,issaidwhenitchanges")
            }
        }
        // Without a picker the Always allow button can name everything in the same folder, including its home shorthand.
        return namesOf(folder, card.shown.what?.tool?.home).any { path ->
            says.lineSequence().any { it.startsWith("button ") && "everythingin${plain(path)}”" in plain(it) }
        }
    }

    private fun saysTheSamePath(path: String, home: String?, says: String): Boolean {
        val words = plain(says)
        if (namesOf(path, home).any { plain(it) in words }) return true
        // A filename in the question and its whole parent in a fact can name the file without repeating the full path.
        val split = path.lastIndexOfAny(charArrayOf('/', '\\'))
        if (split <= 0 || split == path.lastIndex) return false
        return plain(path.substring(split + 1)) in words && namesOf(path.substring(0, split), home).any { parent ->
            val name = plain(parent)
            says.lineSequence().any {
                val line = plain(it)
                "$name”" in line || line.startsWith("text“$name,folder")
            }
        }
    }

    private fun namesOf(path: String, home: String?): List<String> {
        val relative = home?.let(path::removePrefix)?.takeIf { it != path && (it.isEmpty() || it.startsWith('/') || it.startsWith('\\')) }
        return listOfNotNull(path, relative?.let { "~$it" })
    }

    /** The English name is what is signed. A name that the shared words don't know stands there itself, and never nothing. */
    @Test
    fun `what a signed permission allows stands in the person's language`() {
        assumeTrue("It chooses its own language", pictureLanguage.isEmpty())
        val source = System.getProperty("alfonso.cards")!!.split(File.pathSeparator).map { File(it, "grant-hour-v1/login-card-in-its-last-hour.json") }.first { it.isFile }
        val raw = JSONObject(source.readText()).getJSONObject("paired-phone").getJSONObject("get").getJSONObject("reply").getJSONObject("result")
        val card = checkNotNull(pageOf(raw, language = "tr"))
        val signed = checkNotNull(card.words.signed)
        val unknown = signed.copy(permissions = signed.permissions.map { one ->
            one.copy(rows = one.rows.map { row -> row.copy(abilities = row.abilities.map { ApprovalSentenceSlot(null) }) })
        })
        val (turkish, english) = "Bu giriş bilgisiyle oturum açmak" to "Sign in with this login"
        for ((words, there, gone) in listOf(Triple(card.words, turkish, english), Triple(card.words.copy(signed = unknown), english, turkish))) {
            screen({ ApprovalScreen(card.page, card.text, card.face, Means.Fingerprint, { null }, {}, {}, words) }, Display.Long, language = "tr-") {
                draw()
                onNodeWithText(there, substring = true).assertExists()
                onNodeWithText(gone, substring = true).assertDoesNotExist()
            }
        }
    }

    @Test
    fun selectedHourOnPairedPhone() {
        assumeTrue("This test presses and checks the English duration choices", pictureLanguage.isEmpty())
        val duration = "For an hour after you allow it"
        val cards = listOf("key-card", "login-card-in-its-last-hour").map { file ->
            val path = "grant-hour-v1/$file.json"
            val source = System.getProperty("alfonso.cards")!!.split(File.pathSeparator).map { File(it, path) }.first { it.isFile }
            val raw = JSONObject(source.readText()).getJSONObject("paired-phone").getJSONObject("get").getJSONObject("reply").getJSONObject("result")
            val first = checkNotNull(pageOf(raw))
            val input = mutableListOf<OnApproval>()
            screen({ ApprovalScreen(first.page, first.text, first.face, Means.Fingerprint, { null }, { input += it }, {}, first.words) }, Display.Long) {
                draw()
                onNodeWithText(duration).performClick()
                waitForIdle()
            }
            val id = "grant:" + raw.getJSONObject("grant").getJSONObject("hour").getString("grant_id")
            val tap = input.single() as OnApproval.Length
            assertEquals(OnApproval.Length(first.page.version, id), tap)
            val chosen = checkNotNull(pageOf(raw, id))
            assertEquals(id, chosen.page.signed?.length)
            Card(file, chosen)
        }
        val pages = lookAt(cards, { it.name }) { ApprovalScreen(it.shown, it.page.text, it.page.face, Means.Fingerprint, { null }, {}, {}, it.page.words) }
        assertEquals(2, pages.size)
        for ((card, page) in cards.zip(pages)) {
            val says = page.says
            assertTrue(page.wrong.toString(), page.wrong.isEmpty())
            assertTrue(says, "“$duration”, chosen" in says)
            assertTrue(says, "“Once”, not chosen" in says)
            assertTrue(says, "agent-A, Cedar" in says)
            assertTrue(says, "On Study computer · 22222222" in says)
            assertTrue(says, "Covers only this Fonso, not its workers." in says)
            assertTrue(says, "button “Allow, with your fingerprint" in says)
            // The request can expire before an hour passes. That deadline is not the duration of a grant.
            if (card.name.startsWith("login-")) assertTrue(says, "Expires in 30 min" in says)
        }
    }

    private fun pageOf(card: JSONObject, length: String? = null, language: String = "en", keyWaiting: Boolean = false): ApprovalPage? {
        val made = card.optLong("createdAtMs").takeIf { it > 0 } ?: now
        val ends = card.optLong("expiresAtMs").takeIf { it > 0 } ?: Long.MAX_VALUE
        return pageOfRecordedCard(
            card.toString(), vaultOf(card) ?: "fed-computer:${"1".repeat(32)}", minOf(made + 60_000, ends - 1_000), steady,
            length = length, folderChoice = true, language = language, keyWaiting = keyWaiting,
        )
    }

    private fun cardsIn(file: File): List<JSONObject> {
        val text = file.readText().trim()
        val whole: Any = if (text.startsWith("[")) JSONArray(text) else if (text.startsWith("{")) JSONObject(text) else return emptyList()
        return buildList { collect(whole, this) }
    }

    private fun collect(value: Any?, into: MutableList<JSONObject>) {
        when (value) {
            is JSONObject -> if (value.has("elicitationId") && value.has("kind") && value.has("options")) into += value else for (key in value.keys()) collect(value.get(key), into)
            is JSONArray -> for (at in 0 until value.length()) collect(value.get(at), into)
        }
    }

    /** The vault of the computer that a card comes from, by its first statement: the samples come from several. */
    private fun vaultOf(value: Any?): String? = when (value) {
        is JSONObject -> value.keys().asSequence().firstNotNullOfOrNull { key ->
            val one = value.get(key)
            val says = if (key.endsWith("statement_b64url") && one is String) runCatching { JSONObject(String(Base64.getUrlDecoder().decode(one))) }.getOrNull() else null
            says?.optJSONObject("sender")?.optString("computer")?.takeIf(String::isNotEmpty)
                ?: listOf("asking_member_id", "member_id", "computer").firstNotNullOfOrNull { says?.optString(it)?.takeIf(String::isNotEmpty) } ?: vaultOf(one)
        }
        is JSONArray -> (0 until value.length()).firstNotNullOfOrNull { vaultOf(value.get(it)) }
        else -> null
    }

    /** Every text of a page with the member that has it, but for those of [NOT_FOR_PEOPLE]. */
    private fun wordsOf(value: Any?, member: String = "page"): List<Pair<String, String>> = when (value) {
        null -> emptyList()
        // The lines of a text stand there one by one.
        is String -> value.split('\n').filter { plain(it).isNotEmpty() }.map { member to it }
        is List<*> -> value.flatMap { wordsOf(it, member) }
        is Pair<*, *> -> wordsOf(value.first, member) + wordsOf(value.second, member)
        is Enum<*> -> emptyList()
        // The text must name known people; an unnamed thing's raw id isn't a name.
        is Named -> listOfNotNull(value.name).map { "signed.Named" to it }
        is Computer -> listOfNotNull(value.name, value.shortId.takeIf { value.needsId }).map { "signed.Computer" to it }
        is Fonso -> listOfNotNull(value.name, value.id.takeIf { value.needsId || value.name == null }).map { "approval.Fonso" to it }
        is io.cortexkit.alfonso.bridge.approval.Choosing -> wordsOf(value.section.label) + value.section.options.filter { it.within == null }.flatMap { thing ->
            wordsOf(thing.title) + wordsOf(thing.detail)
        }
        is io.cortexkit.alfonso.bridge.approval.Media -> wordsOf(value.output) + wordsOf(value.model)
        else -> if (!value.javaClass.name.startsWith("io.cortexkit.alfonso.bridge")) emptyList() else {
            value.javaClass.declaredFields.filterNot { Modifier.isStatic(it.modifiers) }.flatMap { field ->
                field.isAccessible = true
                val name = "${value.javaClass.name.substringAfter("bridge.")}.${field.name}"
                if (name in NOT_FOR_PEOPLE) emptyList() else wordsOf(field.get(value), name)
            }
        }
    }

    private fun plain(text: String) = text.replace(" / ", " ").replace(Regex("[\\s\u200B\u2060\u2068\u2069]+"), "").lowercase()

    private companion object {
        val PLACE = Regex(" {2}-?[\\d.]+,-?[\\d.]+ [\\d.]+x[\\d.]+$")

        /** The members with a text that no page shows. Whoever adds a member with words sees it here, and either shows it or says why not. */
        val NOT_FOR_PEOPLE = setOf(
            // What a tap gives back, and what finds something.
            "approval.Page.id", "approval.Offer.id", "approval.Thing.id", "approval.Section.key", "approval.Switch.id", "approval.Yes.things", "approval.Signed.length",
            "approval.At\$Card.path",
            "approval.Target.id", "signed.Choice.id", "signed.Choice.grantId", "signed.Request.id", "signed.InstallRequest.id", "signed.InstallPermission.requestId",
            "signed.VaultAccess.requestId", "signed.Install.vault",
            // Codes for which there is a sentence or a sign.
            "approval.Target.kind", "approval.Kind\$Other.word", "approval.Outcome\$NotDone.reason", "approval.Command.level", "approval.Source.language", "signed.Destination\$Key.location",
            "signed.OnlyNo\$Contradiction.about", "signed.OnlyNo\$Unreadable.part", "signed.OnlyNo\$UnknownWord.member", "signed.Settings.unverified", "signed.Wants\$Sudo.user", "signed.ModuleStart.moduleId",
            "signed.ModuleEffect.moduleId", "signed.RollbackProgram.moduleId", "signed.Policy\$Declaration.moduleId", "signed.Policy\$ReviewedProgram.moduleId", "signed.Policy\$LayerFile.moduleId",
            "signed.Policy\$LayerFile.layer", "signed.File.moduleId",
            // The service's own sentence for developers, in English. The lines above it say the same in the person's language.
            "signed.ModuleEffect.explanation",
            // The page names the computer in words, by the phone's own name for it.
            "approval.VaultPlace.id", "signed.Vault.id", "signed.Vault.name", "signed.Reach\$OnlyVault.vault", "signed.RunsOn\$Member.computer", "signed.VaultAccess.vault", "signed.Use.askedFrom",
            // Digests, ids and versions that are signed and say nothing to a person.
            "signed.RecoveryTransfer.statementSha256", "signed.TransferEnd\$AllowedByDevice.envelopeSha256",
            "signed.TransferEnd\$AllowedAtComputer.envelopeSha256", "signed.TransferEnd\$AllowedByDevice.device",
            "signed.Settings.planDigest", "signed.Settings.baseRevision", "signed.Permission.issuer", "signed.Permission.replaces", "signed.Permission.records", "signed.Permission.request",
            "signed.Ability.id", "signed.Ability.digest", "signed.Automation.codeHash", "signed.Automation.installId", "signed.VaultAccess.changeDigest", "signed.Asker.chat", "signed.Asker.chatOwner",
            "signed.Wants\$Secret.secretVersion", "signed.Wants\$Sudo.secretVersion", "signed.Wants\$Program.secretVersion", "signed.Wants\$Ssh.key", "signed.Wants\$Ssh.keyVersion", "signed.InstallWants\$Secret.secretVersion",
            "signed.InstallWants\$SavedKey.id", "signed.InstallWants\$SavedKey.keyVersion", "signed.InstallWants\$Connection.reference", "signed.File.scopeId", "signed.Rule.host", "signed.Rule.pathPrefix",
        )
    }
}
