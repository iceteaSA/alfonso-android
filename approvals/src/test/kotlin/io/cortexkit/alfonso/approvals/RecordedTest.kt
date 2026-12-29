package io.cortexkit.alfonso.approvals

import io.cortexkit.alfonso.bridge.ApprovalPage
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
import io.cortexkit.alfonso.words.Means
import java.io.File
import java.lang.reflect.Modifier
import java.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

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
        for ((card, its) in cards.zip(found)) {
            wrong += its.wrong.map { "${card.name}: $it" }
            val seen = plain(its.says)
            wrong += wordsOf(mustStandThere(card.shown)).filter { plain(it.second) !in seen }.map { (member, words) -> "${card.name}: $member isn't on the page: ${words.take(80)}" }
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
    private fun mustStandThere(page: Page): Page {
        // The ids of `spending` only find a name, and this phone knows none.
        val what = page.what?.copy(spending = null)?.let {
            when {
                it.kind == Kind.SandboxEscape -> it.copy(title = null, prompt = null)
                // The typed media question speaks for the request; the transport target isn't an additional fact.
                it.media != null -> it.copy(target = null)
                // What a lasting yes would cover. Where no yes lasts, it says nothing.
                it.tool?.covers != null && page.options.count(Offer::allows) < 2 -> it.copy(tool = it.tool!!.copy(covers = null))
                else -> it
            }
        }
        // The app says of a command outside the sandbox what it means, and never in the words of who asks. What the computer has put into
        // words has its raw values behind "Exact values".
        val signed = page.signed?.let { signed ->
            val facts = signed.facts
            if (facts !is Facts.Settings) return@let signed
            val inWords = signed.changes.filter { it.words != null }.map { it.change.toInt() }.toSet()
            signed.copy(facts = Facts.Settings(facts.settings.copy(changes = facts.settings.changes.filterIndexed { at, _ -> at !in inWords })))
        }
        return page.copy(what = what, signed = signed)
    }

    private fun pageOf(card: JSONObject): ApprovalPage? {
        val made = card.optLong("createdAtMs").takeIf { it > 0 } ?: now
        val ends = card.optLong("expiresAtMs").takeIf { it > 0 } ?: Long.MAX_VALUE
        return pageOfRecordedCard(card.toString(), vaultOf(card) ?: "fed-computer:${"1".repeat(32)}", minOf(made + 60_000, ends - 1_000), steady)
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
            listOf("asking_member_id", "member_id", "computer").firstNotNullOfOrNull { says?.optString(it)?.takeIf(String::isNotEmpty) } ?: vaultOf(one)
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
            // The page names the computer in words, by the phone's own name for it.
            "approval.VaultPlace.id", "signed.Vault.id", "signed.Vault.name", "signed.Reach\$OnlyVault.vault", "signed.RunsOn\$Member.computer", "signed.VaultAccess.vault", "signed.Use.askedFrom",
            // Digests, ids and versions that are signed and say nothing to a person.
            "signed.Settings.planDigest", "signed.Settings.baseRevision", "signed.Permission.issuer", "signed.Permission.replaces", "signed.Permission.records", "signed.Permission.request",
            "signed.Ability.id", "signed.Ability.digest", "signed.Automation.codeHash", "signed.Automation.installId", "signed.VaultAccess.changeDigest", "signed.Asker.chat", "signed.Asker.chatOwner",
            "signed.Wants\$Secret.secretVersion", "signed.Wants\$Sudo.secretVersion", "signed.Wants\$Ssh.key", "signed.Wants\$Ssh.keyVersion", "signed.InstallWants\$Secret.secretVersion",
            "signed.InstallWants\$SavedKey.id", "signed.InstallWants\$SavedKey.keyVersion", "signed.InstallWants\$Connection.reference", "signed.File.scopeId", "signed.Rule.host", "signed.Rule.pathPrefix",
        )
    }
}
