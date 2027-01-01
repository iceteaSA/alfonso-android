package io.cortexkit.alfonso.mail

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.approvalstanding.Note as Standing
import io.cortexkit.alfonso.bridge.approvalwords.Device
import io.cortexkit.alfonso.bridge.approvalwords.Heading
import io.cortexkit.alfonso.bridge.mail.AssignedRow
import io.cortexkit.alfonso.bridge.mail.Button
import io.cortexkit.alfonso.bridge.mail.Content
import io.cortexkit.alfonso.bridge.mail.List as Assigned
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.bridge.mail.Pick
import io.cortexkit.alfonso.bridge.mail.PickRow
import io.cortexkit.alfonso.bridge.mail.Rule as RuleNow
import io.cortexkit.alfonso.bridge.mail.SideEffect
import io.cortexkit.alfonso.bridge.mail.Unassign
import io.cortexkit.alfonso.bridge.mailrules.AssignedWords
import io.cortexkit.alfonso.bridge.mailrules.Assignment
import io.cortexkit.alfonso.bridge.mailrules.Computer
import io.cortexkit.alfonso.bridge.mailrules.Field
import io.cortexkit.alfonso.bridge.mailrules.FieldWords
import io.cortexkit.alfonso.bridge.mailrules.Fonso
import io.cortexkit.alfonso.bridge.mailrules.FromField
import io.cortexkit.alfonso.bridge.mailrules.Invalid
import io.cortexkit.alfonso.bridge.mailrules.Issue
import io.cortexkit.alfonso.bridge.mailrules.Limit
import io.cortexkit.alfonso.bridge.mailrules.Line
import io.cortexkit.alfonso.bridge.mailrules.ListWords
import io.cortexkit.alfonso.bridge.mailrules.Mailbox
import io.cortexkit.alfonso.bridge.mailrules.NotCounted
import io.cortexkit.alfonso.bridge.mailrules.Note
import io.cortexkit.alfonso.bridge.mailrules.PageWords
import io.cortexkit.alfonso.bridge.mailrules.PickRowWords
import io.cortexkit.alfonso.bridge.mailrules.PickWords
import io.cortexkit.alfonso.bridge.mailrules.Press
import io.cortexkit.alfonso.bridge.mailrules.Private
import io.cortexkit.alfonso.bridge.mailrules.Reading
import io.cortexkit.alfonso.bridge.mailrules.Refusal
import io.cortexkit.alfonso.bridge.mailrules.Revision
import io.cortexkit.alfonso.bridge.mailrules.Row
import io.cortexkit.alfonso.bridge.mailrules.RowWords
import io.cortexkit.alfonso.bridge.mailrules.Rule
import io.cortexkit.alfonso.bridge.mailrules.RuleWords
import io.cortexkit.alfonso.bridge.mailrules.Source
import io.cortexkit.alfonso.bridge.mailrules.SubjectField
import io.cortexkit.alfonso.bridge.mailrules.Tone
import io.cortexkit.alfonso.bridge.mailrules.UnassignWords
import io.cortexkit.alfonso.bridge.mailrules.WhyNot
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * Pages of Mail as the core sends them. The files in `resources/mail` are copies of those with which the shared rules check their words
 * (`crates/mail-page/tests/pages`, `english.txt` and `turkish.txt`), so the pictures show the real sentences and need no core. All names and addresses in
 * them are invented.
 *
 * In those files `-` begins a row and `>` ends one that can be opened. Square brackets are around a button, round ones around one that can't be pressed, and
 * `✓` stands for the sign of the check. `|` begins a box, `!` a warning and `*` something in bold.
 */
internal object InventedMail {
    private val languages = mapOf("en" to Language.English, "tr" to Language.Turkish)
    private val read = languages.keys.associateWith { language ->
        checkNotNull(javaClass.getResource("/mail/$language.txt")).readText().trim().split("\n\n").associate { block ->
            val lines = block.lines()
            lines.first() to lines.drop(1).map { it.removePrefix("    ") }
        }
    }

    /** What isn't in the files, because only TalkBack says it. */
    private val spoken = mapOf(
        "en" to listOf("Remove this rule, ", "Remove %s", "Add an address", "Verify it’s you", "Mail", "%d addresses"),
        "tr" to listOf("Bu kuralı kaldır, ", "%s adresini kaldır", "Adres ekle", "Kimliğini doğrula", "E-posta", "%d adres"),
    )

    val states = read.getValue("en").keys - "what counts"
    val inTurkish = read.getValue("tr").keys - "what counts"

    private val mira = Fonso("agent_mira", Private("Mira"))
    private val cedar = Fonso("agent_cedar", Private("Cedar"))
    private val birch = Computer("b".repeat(32), Private("Birch"), null, here = false)
    private val limit = Limit(active = true, revision = "1", waiting = emptyList())
    private val nobody = Rule(emptyList(), null)

    fun isThere(state: String, language: String) = state in read.getValue(language)

    /**
     * @param number of the first button. Each next one has the next number, in the order in which they stand in the file.
     * @param swaps what is written in the place of something else, such as a long address.
     */
    fun page(state: String, language: String = "en", number: Long = 1, swaps: Map<String, String> = emptyMap(), effect: Pair<Long, SideEffect>? = null): MailContent {
        fun linesOf(language: String) = read.getValue(language).getValue(state).map { line -> swaps.entries.fold(line) { all, (from, to) -> all.replace(from, to) } }
        val made = Made(state, linesOf(language), linesOf("en"), language, number)
        val english = linesOf("en")
        val (page, words) = when {
            english.first().startsWith("Unassign") -> made.unassign()
            english.first() == "Assign an address" -> made.pick()
            english.first() == "Mail" && english.none { it.startsWith("Receiving") } -> made.list()
            else -> made.rule()
        }
        val count = (page as? Content.List)?.list?.rows?.size?.toLong() ?: 1L
        return MailContent(Row(isShown = true, count), rowWords(count, language), page, words, effect)
    }

    fun rowWords(count: Long, language: String = "en"): RowWords {
        val (label, value) = spoken.getValue(language).drop(4)
        return RowWords(Sentence(languages.getValue(language), listOf(Piece.Words(label))), Sentence(languages.getValue(language), listOf(Piece.Words(value.format(count)))))
    }

    fun help(language: String = "en") = SideEffect.Help(read.getValue(language).getValue("what counts").map { Sentence(languages.getValue(language), listOf(Piece.Words(it))) })

    /** A short list with both marks: one address is fine, and the computer of the other one doesn't answer. */
    fun approvedList(): MailContent {
        val (fine, away) = page("the list") to page("the list, and the computer that looks doesn't answer", number = 11)
        val (list, other) = (fine.page as Content.List).list to (away.page as Content.List).list
        val (words, otherWords) = (fine.words as PageWords.List).listWords to (away.words as PageWords.List).listWords
        return fine.copy(
            page = Content.List(list.copy(rows = listOf(list.rows!![0], other.rows!![1]))),
            words = PageWords.List(words.copy(rows = listOf(words.rows[0], otherWords.rows[1]))),
        )
    }

    /** A short list to pick from, put together from rows of the files: some can be taken, and some say why not. */
    fun approvedPick(): MailContent {
        val whole = page("the list to pick from")
        val (pick, words) = (whole.page as Content.Pick).pick to (whole.words as PageWords.Pick).pickWords
        val rows = pick.rows.zip(words.rows)
        val first = rows[0]
        fun named(address: String) = first.copy(
            first.first.copy(key = 90, mailbox = first.first.mailbox.copy(address = Private(address))), first.second.copy(address = address(address, "en")),
        )
        val shown = listOf(first, rows[2], rows[4], named("orders@example.com"), rows.single { (row) -> row.mailbox.address.text.startsWith("repairs") }, rows.last())
        val away = (page("the list to pick from, and a computer doesn't answer").words as PageWords.Pick).pickWords
        return whole.copy(
            page = Content.Pick(pick.copy(rows = shown.map { it.first })), words = PageWords.Pick(words.copy(rows = shown.map { it.second }, below = away.below, addThere = null)),
        )
    }

    private fun address(text: String, language: String) = Sentence(languages.getValue(language), listOf(Piece.Name(text, Of.Address, null)))

    private val presses = mapOf(
        "Assign an address…" to Press.AssignAddress, "Assign" to Press.Assign, "Limit access and assign" to Press.LimitAndAssign, "Move to Mira" to Press.Move,
        "Save" to Press.Save, "Unassign…" to Press.AskUnassign, "Unassign" to Press.Unassign, "Cancel" to Press.Cancel, "Sign in…" to Press.SignIn,
        "Connect Gmail again…" to Press.ConnectGmail, "Open Gmail" to Press.OpenGmail, "I’ve checked" to Press.Checked, "Connect a mail account…" to Press.ConnectAccount,
        "What counts?" to Press.WhatCounts, "Check again" to Press.CheckAgain, "Try again" to Press.TryAgain,
    )

    /** One page that is read line by line. The English lines say what each button is for, because they have the same order in every language. */
    private class Made(val state: String, val lines: List<String>, val english: List<String>, val language: String, number: Long) {
        private var next = number
        private val isApple = state.contains("Apple Mail")

        private fun say(text: String) = Sentence(languages.getValue(language), listOf(Piece.Words(text)))
        private fun button(press: Press, works: Boolean = true, waits: Boolean = false, checks: Boolean = false) = Button(next++, press, works, waits, checks)

        private fun isButton(line: String) = line.trim().let { it.startsWith("[") && it.endsWith("]") || it.startsWith("(") && it.endsWith(")") }

        private fun named(line: String) = line.trim().drop(1).dropLast(1).removeSuffix(" …").removeSuffix(" ✓")

        /** The button in the line with this place, and its words. */
        private fun buttonAt(at: Int): Pair<Button, Sentence> {
            val line = lines[at].trim()
            return button(presses.getValue(named(english[at])), line.startsWith("["), line.endsWith(" …)"), "✓" in line) to say(named(line))
        }

        private fun lineOf(text: String) = when {
            text.startsWith("!! ") -> Line(say(text.drop(3)), Tone.Stopped)
            text.startsWith("! ") -> Line(say(text.drop(2)), Tone.Warning)
            else -> Line(say(text), Tone.Quiet)
        }

        private fun mailbox(address: String, source: Source) = Mailbox(Private(address), source, birch)
        private fun sourceOf(address: String) = if (isApple || address.startsWith("repairs")) Source.AppleMail else Source.Gmail

        fun list(): Pair<Content, PageWords> {
            val starts = lines.indices.filter { lines[it].startsWith("- ") }
            val rows = starts.mapIndexed { nth, at ->
                val inside = (at + 1..lines.lastIndex).takeWhile { lines[it].startsWith("  ") }
                val address = lines[at].removePrefix("- ").removeSuffix(" >")
                val actions = inside.filter { isButton(lines[it]) }.map(::buttonAt)
                val open = button(Press.Open, works = lines[at].endsWith(" >"))
                AssignedRow(Assignment(Revision("assignment $nth", "1"), mailbox(address, sourceOf(address)), nobody, null, false, null), open, actions.map { it.first }) to
                    AssignedWords(address(address, language), inside.filterNot { isButton(lines[it]) }.map { lineOf(lines[it].trim()) }, actions.map { it.second })
            }
            val first = starts.firstOrNull() ?: lines.size
            val above = lines.subList(1, first).filterNot(::isButton).toMutableList()
            val told = if (rows.isEmpty()) null else above.removeFirst()
            val box = above.firstOrNull { it.startsWith("! ") }?.also { above -= it }?.drop(2)
            val isChanging = state.startsWith("the change is under way")
            val note = if (isChanging) above.removeFirst() else null
            val isEmpty = state == "nothing assigned" || isChanging
            val empty = if (isEmpty) above.removeFirst() else null
            val reading = above.singleOrNull()
            val full = if (rows.isEmpty()) null else lines.drop(first).singleOrNull { !it.startsWith("- ") && !it.startsWith("  ") && !isButton(it) }
            val buttons = lines.indices.filter { !lines[it].startsWith("  ") && isButton(lines[it]) }.map(::buttonAt)
            val tries = buttons.find { it.first.press == Press.TryAgain }
            val assign = buttons.last()
            val how = when {
                reading == null -> Reading.Current
                rows.isNotEmpty() -> Reading.Since(0)
                tries != null -> Reading.Failed
                else -> Reading.Now
            }
            return Content.List(
                Assigned(mira, how, limit, if (reading != null && rows.isEmpty()) null else rows.map { it.first }, if (note == null) null else Note.Changing, full?.let { 32L }, null, tries?.first, assign.first),
            ) to PageWords.List(
                ListWords(
                    say(lines[0]), told?.let(::say), box?.let(::say), reading?.let(::say), note?.let(::say), full?.let(::say), rows.map { it.second }, empty?.let(::say), null, tries?.second, assign.second,
                ),
            )
        }

        fun pick(): Pair<Content, PageWords> {
            val search = lines[1].substringAfter("search: ")
            val isSearching = state == "nothing matches"
            val rows = lines.indices.filter { lines[it].startsWith("- ") }.map { at ->
                val line = lines.getOrNull(at + 1)?.takeIf { it.startsWith("  ") }?.trim()
                val reason = english.getOrNull(at + 1)?.takeIf { it.startsWith("  ") }.orEmpty()
                val address = lines[at].removePrefix("- ").removeSuffix(" >")
                val isOfMail = listOf("from Gmail", "in Mail on", "Mail is closed", "Office", "Orders").any { it in reason } || address.startsWith("repairs")
                val canBeTaken = lines[at].endsWith(" >")
                PickRow(
                    next++, mailbox(address, if (isOfMail) Source.AppleMail else Source.Gmail), null, if ("gets its mail" in reason) cedar else null, if (canBeTaken) null else WhyNot.Has,
                ) to PickRowWords(address(address, language), line?.let(::say))
            }
            val others = lines.drop(2).filterNot { it.startsWith("- ") || it.startsWith("  ") }
            val at = others.indexOfFirst(::isButton)
            val connect = buttonAt(lines.indexOf(others[at]))
            val above = others.take(at)
            return Content.Pick(
                Pick(
                    mira, Private(if (isSearching) search else ""), rows.map { it.first }, hasAny = true, isReading = state.endsWith("is being read"), isHomeUnknown = false, emptyList(), emptyList(), emptyList(),
                    emptyList(), emptyList(), connect.first, birch,
                ),
            ) to PageWords.Pick(
                PickWords(
                    say(lines[0]), say(if (isSearching) "Search addresses" else search), rows.map { it.second }, if (isSearching) say(above.single()) else null, if (isSearching) emptyList() else above.map(::say),
                    connect.second, others.getOrNull(at + 1)?.let(::say),
                ),
            )
        }

        private val hasNote = listOf("refused", "the answer got lost", "nobody could say", "the computer can't", "another computer can't", "the address ").any(state::startsWith)

        fun rule(): Pair<Content, PageWords> {
            val (ruleWords, spokenAddress, hint, verify) = spoken.getValue(language)
            val heading = lines.indexOfFirst { it.endsWith("]") && !it.startsWith("[") }
            val above = lines.subList(2, heading)
            val isUncounted = state.startsWith("a yes of this phone")
            val warned = above.filter { it.startsWith("! ") }.map { it.drop(2) }
            val boxes = above.filter { it.startsWith("| ") }.map { it.drop(2) }
            val strong = boxes.indexOfFirst { it.startsWith("*") }
            val moves = boxes.firstOrNull()?.takeIf { strong != 0 }
            val isNew = english[0].startsWith("Assign to")
            val whatCounts = button(Press.WhatCounts)

            val fields = (heading + 1..lines.lastIndex).filter { Regex("^(From|Subject contains): ").containsMatchIn(english[it]) }
            fun issueBelow(at: Int) = lines.getOrNull(at + 1)?.takeIf { it.startsWith("  ! ") }?.drop(4)
            fun wordsOf(at: Int) = lines[at].substringBefore(": ").let { FieldWords(say(it), issueBelow(at)?.let(::say), say(ruleWords + it)) }
            val from = fields.find { english[it].startsWith("From: ") }
            val subject = fields.find { english[it].startsWith("Subject contains: ") }
            val chips = from?.let { Regex("\\((\\S+) x\\)").findAll(lines[it]).map { one -> one.groupValues[1] }.toList() }.orEmpty()
            val typed = from?.takeIf { chips.isEmpty() }?.let { lines[it].substringAfter(": ") }.orEmpty()
            val add = (heading + 1..lines.lastIndex).find { english[it].startsWith("[Add a rule") }
            val missing = listOfNotNull(Field.From.takeIf { from == null }, Field.Subject.takeIf { subject == null })
            val parts = add?.let { named(lines[it]).split(": ", limit = 2) }

            val last = listOfNotNull(heading, from, subject, add).max().let { if (issueBelow(it) == null) it else it + 1 }
            val rest = (last + 1..lines.lastIndex).toList()
            val texts = rest.filterNot { isButton(lines[it]) }.map { lines[it] }
            val note = texts.last().takeIf { hasNote }
            val buttons = rest.filter { isButton(lines[it]) }.map(::buttonAt)
            val again = buttons.find { it.first.press == Press.CheckAgain }
            val unassign = buttons.find { it.first.press == Press.AskUnassign }
            val main = (buttons - setOfNotNull(again, unassign)).singleOrNull()
            val address = lines[1]
            val issue = Issue.Invalid(Invalid.From)
            return Content.Rule(
                RuleNow(
                    mira, mailbox(address, sourceOf(address)), if (isNew) null else Revision("assignment 0", "1"), isNew,
                    if (isUncounted) NotCounted(Standing.entries.first(), birch, Device.entries.first()) else null, if (moves == null) null else cedar, null,
                    boxes = if (state == "a new address") 7 else null, null, limit, emptyList(), edits = main?.first?.waits != true && !state.startsWith("the answer") && !state.startsWith("nobody could"),
                    from?.let { FromField(chips.map(::Private), Private(typed), issueBelow(it)?.let { issue }) },
                    subject?.let { SubjectField(Private(lines[it].substringAfter(": ")), issueBelow(it)?.let { issue }) },
                    missing, nobody, null, emptyList(), false,
                    when {
                        note == null -> null
                        state == "the answer got lost" -> Note.Uncertain
                        again != null -> Note.ResultUnknown
                        else -> Note.Refused(Refusal.Unreachable(birch))
                    },
                    again?.first, whatCounts, main?.first, unassign?.first,
                ),
            ) to PageWords.Rule(
                RuleWords(
                    say(lines[0]), address(address, language), if (isUncounted) Heading(say(warned[0]), say(warned[1]), null) else null,
                    if (isUncounted) emptyList() else above.filterNot { it.startsWith("| ") }.map(::lineOf), emptyList(), moves?.let(::say),
                    if (strong < 0) null else say(boxes[strong].trim('*')) to say(boxes[strong + 1]),
                    say(lines[heading].substringBefore(" [")), say(lines[heading].substringAfter(" [").dropLast(1)), from?.let(::wordsOf), say(hint), chips.map { say(spokenAddress.format(it)) }, subject?.let(::wordsOf),
                    parts?.let { say(it[0]) }, parts?.get(1)?.split(" / ")?.map(::say).orEmpty(), say(texts.first()), texts.drop(1).filter { it != note }.map(::say), note?.let(::say), again?.second, main?.second,
                    if (state == "a new address") say(SCROLL) else null,
                    if (main?.first?.checks == true) say(verify) else null, unassign?.second,
                ),
            )
        }

        fun unassign(): Pair<Content, PageWords> {
            val buttons = lines.indices.filter { isButton(lines[it]) }.map(::buttonAt)
            val (yes, no) = buttons
            return Content.Unassign(Unassign(mira, mailbox("billing@example.com", Source.Gmail), null, null, null, null, yes.first, no.first)) to
                PageWords.Unassign(UnassignWords(say(lines[0]), lines.drop(1).filterNot(::isButton).map(::say), null, null, null, yes.second, no.second))
        }
    }

    val computer = ComputerKey("birch")

    /** Stands on the button while the end of the boxes lies below the edge. */
    const val SCROLL = "Scroll down to assign"
}
