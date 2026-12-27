package io.cortexkit.alfonso.writing

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FieldFacts
import io.cortexkit.alfonso.bridge.FieldWords
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.InField
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnCommands
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.Post
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.SentWords
import io.cortexkit.alfonso.bridge.ToFonso
import io.cortexkit.alfonso.bridge.changes.Stop
import io.cortexkit.alfonso.bridge.changes.Tap
import io.cortexkit.alfonso.bridge.chat.Stops
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.files.Limits
import io.cortexkit.alfonso.exchange.Added
import io.cortexkit.alfonso.ui.quoting

/** What is said above the field until the person takes it away or does the next thing. */
sealed interface Remark {
    /** What the person wanted wasn't done, for this reason. */
    data class Ended(val end: End) : Remark

    /** Of a picture that moves only the first one is there. */
    data object OnlyFirstPicture : Remark

    /** The person has said no to the camera for good. */
    data object CameraOff : Remark

    /** No app on this phone can do what was wanted: take a photo, or choose a file. */
    data object NoApp : Remark

    /** The phone couldn't make the file into which the camera app writes its photo. */
    data object CameraFileNotMade : Remark
}

/** The words were too many. It goes with the next letter, because the core counts them anew then. */
internal val Remark.isTooLong get() = ((this as? Remark.Ended)?.end as? End.Refused)?.why.let { it == Refused.TooLong || it is Refused.MessageTooLong }

/**
 * What somebody is writing to one Fonso or one room, for as long as the app lives.
 *
 * **While the field is on the screen, its words belong to it.** The core has them, too, as a draft: half a second after the last letter, and at
 * once when the person leaves. The other way round the core puts words in: those that were spoken, and those of a message that was taken
 * back. Then its draft has a higher edition, and this fetches it and joins both, see [woven]. Nothing ever takes the place of words that
 * somebody has typed.
 *
 * It outlives the screen, which Android makes anew whenever it likes, and each field has its own. So neither a turned phone nor another
 * Fonso can bring words into the wrong place. All of it belongs to the main thread, but for [words].
 */
@Stable
class Writing internal constructor(val field: Field, private val core: ToCore, private val later: Later, private val timeOfDay: () -> Long) {
    /** The words, as Compose's field has them. */
    val text = TextFieldState()

    /** Where the Fonso or the room is now. Every command about the field names it. */
    @Volatile var computer: ComputerKey? = null

    /** The files that the core has beside the words, in their order. */
    var files by mutableStateOf(emptyList<File>())
        private set

    /** What the chat takes in one message, by the core. Null while nobody knows it. */
    var takes by mutableStateOf<Limits?>(null)
        private set

    /** Why the files couldn't be sent together. */
    var trouble by mutableStateOf<End?>(null)
        private set
    var remark by mutableStateOf<Remark?>(null)
        private set

    /** A message is with the core, and it hasn't said yet whether it's stored. Until then no other one is sent. */
    var isSending by mutableStateOf(false)
        private set

    /** The reply that is being stopped. */
    var stopping by mutableStateOf<String?>(null)
        private set

    /** The draft has come from the core. Before that the person can write already. */
    private var hasCome = false

    /** The words with which the core and this began together, of the edition [edition]. */
    private var base = ""
    private var edition = 0L

    /** What was given to the core last, so that the same isn't given twice. */
    private var told: Told? = null

    private data class Told(val text: String, val edition: Long, val cursor: Long?, val answers: Long? = null, val isUrgent: Boolean = false)

    /** Rises with each saving. The answer to an older one says nothing any more. */
    private var savings = 0L

    /** For a room: the number of the post that the words answer. The page of the room says what is known of it. */
    var answers by mutableStateOf<Long?>(null)
        private set

    /** For a room: the switch "Urgent" is on. */
    var isUrgent by mutableStateOf(false)
        private set

    /** Rises whenever the person changes one of these two. A draft that was asked for before that says nothing of them. */
    private var choices = 0L

    /**
     * One saving is with the core. The next one waits for its answer, because otherwise nobody would know which of the two the core has. Only an
     * empty field doesn't wait, see [typed].
     */
    private var isSaving = false
    private var savesAgain = false
    private var callOff: (() -> Unit)? = null
    private var isReading = false
    private var readsAgain = false
    private var isWriting = false

    /** What was sent and has no answer yet: the words, the files, and for a room what the post answers and whether it's urgent. */
    private class Under(val words: String, val files: List<File>, val answers: Long?, val isUrgent: Boolean, val savings: Long, var number: Long?)

    private var under: Under? = null

    /** The phone has left its account, and nothing of this may be said any more. */
    private var isOver = false

    /** The last text that [typed] has seen. The same object means that nothing is new. */
    private var seen: CharSequence = text.text

    /** What the last process has left of this field. It counts until the draft is here. */
    @Volatile private var before: FieldWords? = null

    /** The messages of the last process whose end isn't known. The core does those again that are in [again]. */
    private var again: Set<Long> = emptySet()

    // ---- For the next process ----

    /** When the words last became others, by the core's time of day. */
    @Volatile private var typedAt = 0L

    /** Replaced as a whole, because [words] reads them on another thread. */
    @Volatile private var noted = Noted(0, null, false, emptyList())

    /** @property mayHaveDraft the core has words of this field, or they are on their way to it. An empty field has to be noted then, too. */
    private class Noted(val edition: Long, val saved: CharSequence?, val mayHaveDraft: Boolean, val sent: List<SentWords>)

    /**
     * What has to outlast the end of the process. On any thread, also while the main one hangs.
     *
     * The words of a message that the core hasn't answered are still among them. So after an end in the middle they are either sent or back
     * in the field.
     */
    fun words(): FieldWords? {
        val computer = computer ?: return null
        val noted = noted
        val now = text.text.toString()
        // It isn't in the field yet.
        val old = before
        if (old != null) return if (now.isEmpty()) old else old.copy(text = joined(old.text, Woven(now, 0)).text, at = typedAt)
        val isSaved = noted.saved?.contentEquals(now) == true && (now.isNotEmpty() || !noted.mayHaveDraft)
        if (now.isEmpty() && noted.sent.isEmpty() && !noted.mayHaveDraft) return null
        // When the main thread hangs, the last letters are in the field already and [typed] hasn't heard of them.
        return FieldWords(computer, field, now, if (isSaved) typedAt else timeOfDay(), noted.edition, isSaved, noted.sent)
    }

    private fun notes(sent: List<SentWords> = noted.sent) {
        noted = Noted(edition, if (hasCome) base else null, base.isNotEmpty() || !told?.text.isNullOrEmpty(), sent)
    }

    // ---- The field ----

    /**
     * The field comes on the screen, or comes back.
     *
     * @param before what the last process has left of it, once.
     * @param again the commands of that process that the core does now. It says the end of each with [lastEnd].
     */
    fun opens(before: FieldWords? = null, again: Set<Long> = emptySet()) {
        if (before != null && !hasCome) {
            this.before = before
            this.again = again
            computer = computer ?: before.computer
            typedAt = before.at
            notes(before.sent)
        }
        read()
    }

    /** What became of a message that the last process had sent. */
    internal fun lastEnd(command: Long, end: End) {
        val sent = noted.sent.find { it.command == command } ?: return
        if (under != null && under?.number == command) return
        notes(noted.sent - sent)
        if (end != End.Done) comesBack(sent.text)
    }

    /** Words that were sent and haven't left. Until the draft is here they wait for it. */
    private fun comesBack(words: String) {
        if (!hasCome) {
            back += words
            return
        }
        put(joined(words, Woven(text.text.toString(), text.selection.end)))
        save()
    }

    private val back = ArrayList<String>()

    /** The field goes from the screen, or the app goes into the back. */
    fun leaves() = save()

    /** Whether the person is in the field, with a cursor. */
    fun writes(isWriting: Boolean) {
        this.isWriting = isWriting
        if (!isWriting) save()
    }

    /** To be said after each change of [text]. It looks by itself whether there was any. */
    fun typed() {
        val now = text.text
        if (now === seen) return
        val isNew = !now.contentEquals(seen)
        seen = now
        if (!isNew) return
        typedAt = timeOfDay()
        if (remark?.isTooLong == true) remark = null
        tellsOfSlash()
        // At once: when the core hangs, the next process does the earlier saving again, and the deleted words would be back.
        if (now.isEmpty() && isSaving) {
            save()
            return
        }
        callOff?.invoke()
        callOff = later.after(AFTER_LAST_LETTER) { if (isSaving) savesAgain = true else save() }
    }

    /** Gives the core the words as they are now, without waiting for the answer to the last saving. */
    fun save() {
        callOff?.invoke()
        callOff = null
        savesAgain = false
        // Until the draft is here nobody knows over which words these were written. It comes in a moment, and then they are saved.
        if (!hasCome || isOver) return
        val now = Told(text.text.toString(), edition, if (isWriting) text.selection.end.toLong() else null, answers, isUrgent)
        val last = told
        if (last != null && last.copy(cursor = now.cursor) == now && (now.cursor == null || now.cursor == last.cursor)) return
        told = now
        notes()
        val saving = ++savings
        isSaving = true
        core.give(Kind.Draft(field, now.text, now.edition, now.cursor, now.answers, now.isUrgent), computer) { end ->
            // The bridge also ends one as done when a newer one takes its place, although the core has never seen it.
            if (saving != savings) return@give
            isSaving = false
            if (end == End.Done) {
                base = now.text
                notes()
            } else {
                // They are still in the field, and the next letter tries it again.
                told = null
                notes()
                if (end == CHANGED) read()
            }
            if (savesAgain) save()
        }
    }

    /** What the core says of the field. A higher edition than ours means that it has changed the words. */
    fun hears(facts: FieldFacts) {
        if (facts.edition > edition || !hasCome) read()
    }

    private fun read() {
        if (isOver) return
        if (isReading) {
            readsAgain = true
            return
        }
        isReading = true
        val before = choices
        core.give(Kind.ReadDraft(field), computer) { end ->
            isReading = false
            if (end is End.Draft) has(end.draft, knowsChoices = before == choices)
            else if (!hasCome) later.after(AFTER_A_FAILURE, ::read)
            if (readsAgain) {
                readsAgain = false
                read()
            }
        }
    }

    private fun has(draft: InField, knowsChoices: Boolean) {
        // While a message is on its way, the storage can still say what it had before.
        val known = files.map { it.id }
        // In the order in which they stand here: the core puts a new one at the end, also one that has taken the place of another.
        filesAre(
            draft.files.filter { file -> under?.files.orEmpty().none { it.id == file.id } }.sortedBy { file -> known.indexOf(file.id).let { if (it < 0) known.size else it } },
        )
        takes = draft.takes
        if (under == null && knowsChoices) {
            answers = draft.answers
            isUrgent = draft.urgent
        }
        trouble = draft.trouble?.let { End.Refused(Refused.Files(it)) }
        val mine = Woven(text.text.toString(), text.selection.end)
        if (!hasCome) {
            hasCome = true
            val left = left(draft)
            edition = draft.edition
            base = draft.text
            told = Told(draft.text, edition, null, draft.answers, draft.urgent)
            val whole = joined(left ?: draft.text, mine)
            val cursor = draft.cursor
            put(if (mine.text.isEmpty() && left == null && cursor != null) Woven(whole.text, cursor.toInt()) else whole)
            for (sent in noted.sent.filter { it.command == null || it.command !in again }) {
                notes(noted.sent - sent)
                // Whoever has stored the message has ended the draft in the same step. So with a draft it's either there or on its way.
                if (draft.at == null && !sent.isSaved) back += sent.text
            }
            for (words in back.asReversed()) put(joined(words, Woven(text.text.toString(), text.selection.end)))
            back.clear()
            before = null
        } else if (draft.edition > edition) {
            val all = woven(base, mine, draft.text, draft.cursor?.toInt())
            edition = draft.edition
            base = draft.text
            told = Told(draft.text, edition, null, draft.answers, draft.urgent)
            put(all)
        }
        notes()
        if (text.text.contentEquals(base) && (knowsChoices || under != null)) return
        save()
    }

    /** What the last process has left and what is newer than this draft. */
    private fun left(draft: InField): String? {
        val old = before ?: return null
        // The core has changed the words since, so these were written over others.
        if (old.edition != null && old.edition!! < draft.edition) return null
        val at = draft.at
        // They were a draft, and there's none any more: they were sent, or taken away.
        if (at == null) return old.text.takeUnless { old.isSaved || it.isEmpty() }
        // The field is also empty while its words are being sent, and then nobody has deleted anything.
        val isDeletion = old.text.isEmpty() && old.edition != null && !old.isSaved && old.sent.isEmpty()
        return old.text.takeIf { old.at > at && (it.isNotEmpty() || isDeletion) }
    }

    /** Changes the words without the keyboard. Whatever it's just composing is finished by it, and stays. */
    private fun put(new: Woven) {
        if (!text.text.contentEquals(new.text)) {
            text.edit {
                replace(0, length, new.text)
                placeCursorBeforeCharAt(new.cursor.coerceIn(0, length))
            }
            typedAt = timeOfDay()
        }
        seen = text.text
    }

    // ---- Sending ----

    /** Something is there that can be sent. Read by the button at the end of the field. */
    val hasSomething get() = files.isNotEmpty() || text.text.isNotBlank()

    /**
     * Sends what stands in the field. The field is empty at once, so a second tap finds nothing to send, and the next letters begin the next
     * message. When the core refuses it, the words come back in front of what was typed meanwhile.
     */
    fun send() {
        if (isSending || isOver || !hasCome || !hasSomething) return
        val words = text.text.toString()
        remark = null
        val new = Under(words, files, answers, isUrgent, savings, null)
        under = new
        isSending = true
        // Before the field is emptied, so that at no moment the words are in neither of the two.
        val others = noted.sent
        notes(others + SentWords(null, words, isSaved = base == words))
        text.edit { replace(0, length, "") }
        seen = text.text
        typedAt = timeOfDay()
        callOff?.invoke()
        callOff = null
        filesAre(emptyList())
        answers = null
        isUrgent = false
        val chosen = ++choices
        val kind = when (field) {
            is Field.Fonso -> Kind.Send(ToFonso(field.fonso, words, edition, new.files.map { it.id }))
            is Field.Room -> Kind.Post(Post(field.room, words, edition, new.isUrgent, new.answers))
        }
        new.number = core.give(kind, computer) { end -> isAnswered(new, end, chosen) }
        if (under === new) notes(others + SentWords(new.number, words, isSaved = base == words))
    }

    private fun isAnswered(one: Under, end: End, chosen: Long) {
        if (isOver) return
        under = null
        isSending = false
        if (end == End.Done) {
            // The draft has ended with it, unless newer words were saved since.
            if (one.savings == savings) {
                base = ""
                told = Told("", edition, null)
            }
            notes(noted.sent.dropLast(1))
            if (text.text.isNotEmpty()) save()
            // Files that were added meanwhile belong to the next message.
            if (one.files.isNotEmpty()) read()
            return
        }
        filesAre(one.files + files.filter { new -> one.files.none { it.id == new.id } })
        // Unless the person has chosen anew for the next post.
        if (chosen == choices) {
            answers = one.answers
            isUrgent = one.isUrgent
        }
        put(joined(one.words, Woven(text.text.toString(), text.selection.end)))
        notes(noted.sent.dropLast(1))
        // The core has put words in meanwhile. The person sees both, and sends again.
        if (end == CHANGED) return read()
        remark = Remark.Ended(end)
        save()
    }

    // ---- Quotes ----

    /** Rises whenever words have come from elsewhere on which the person wants to write on. The field then takes the cursor and brings up the keyboard. */
    var asks by mutableIntStateOf(0)
        private set

    /**
     * Puts these words of a reply at the end of the field as a quote, with an empty line below it for the answer. The same words twice in one
     * message are only one quote.
     */
    fun quotes(passage: String) {
        asks++
        val new = quoting(text.text, passage) ?: return
        text.edit {
            replace(new.from, length, new.rest)
            placeCursorBeforeCharAt(length)
        }
        typed()
    }

    // ---- In a room ----

    /** These words answer the post with this number from now on, or none. The core says what stands above the field only once it has this. */
    fun answer(post: Long?) {
        if (post == answers) return
        answers = post
        choices++
        save()
    }

    internal fun turnsUrgent(isOn: Boolean) {
        if (isOn == isUrgent) return
        isUrgent = isOn
        choices++
        save()
    }

    // ---- Files ----

    private fun filesAre(new: List<File>) {
        if (files == new) return
        files = new
        // No command takes files.
        tellsOfSlash()
    }

    /** What `exchange/` says of the files that were picked for this field. It gives back those that the field has taken over. */
    internal fun added(all: List<Added>): List<Long> {
        val new = all.mapNotNull { one -> (one.state as? Added.State.There)?.let { one.number to it } }
        if (new.isEmpty()) return emptyList()
        val all = files.toMutableList()
        for ((_, one) in new) {
            val place = all.indexOfFirst { it.id == one.instead }
            if (place >= 0) all[place] = one.file else if (all.none { it.id == one.file.id }) all += one.file
        }
        filesAre(all)
        if (new.any { it.second.onlyFirstPicture }) remark = Remark.OnlyFirstPicture
        // The core says whether all of them can go together.
        read()
        return new.map { it.first }
    }

    fun takesOut(file: File) {
        filesAre(files.filterNot { it.id == file.id })
        core.give(Kind.RemoveFile(FileField.Draft(field), file.id), computer) { read() }
    }

    /** The person has read it. */
    fun hasRead() {
        remark = null
    }

    internal fun hasReadTrouble() {
        trouble = null
    }

    /** Puts a whole name in the place of what was typed of it, and a space behind it unless one is there. */
    internal fun mentions(typing: Typing, name: String) {
        val now = text.text
        if (typing.to > now.length || now.substring(typing.from, typing.to) != "@" + typing.letters) return
        text.edit {
            val hasSpace = typing.to < length && charAt(typing.to).isWhitespace()
            replace(typing.from, typing.to, if (hasSpace) "@$name" else "@$name ")
            placeCursorBeforeCharAt((typing.from + name.length + 2).coerceAtMost(length))
        }
        typed()
        // Whom the words address now, the core says after that.
        save()
    }

    internal fun remarks(remark: Remark) {
        this.remark = remark
    }

    // ---- Commands with "/" ----

    private var chat: Long? = null

    /** The core has heard that the text begins with "/". */
    private var isSlash = false
    private var emptied = 0L

    /** The letters that stood in the field when a command was picked. Whatever is typed after that stays. */
    private var picked: String? = null

    /** So the number of the open chat's page is now. Null for a room, and while no chat is there. */
    internal fun chatIs(number: Long?) {
        if (number == chat) return
        chat = number
        isSlash = false
        emptied = 0
        picked = null
        tellsOfSlash()
    }

    private fun tellsOfSlash() {
        val number = chat ?: return
        val begins = text.text.startsWith('/')
        if (!begins && !isSlash) return
        isSlash = begins
        does(number, OnCommands.Field(text.text.toString(), hasMore = files.isNotEmpty()))
    }

    internal fun does(number: Long, what: OnCommands) {
        if (number == chat && what is OnCommands.Pick) picked = text.text.toString().takeIf { it.startsWith('/') }
        core.give(Kind.OnPage(number, PageInput.Commands(what)), null) {}
    }

    /** So often a command has taken the place of the words. */
    internal fun emptied(number: Long, count: Long) {
        if (number != chat || count <= emptied) return
        emptied = count
        // Only the letters with which the command was looked for.
        val letters = picked
        picked = null
        if (letters == null || !text.text.contentEquals(letters)) return
        text.edit { replace(0, length, "") }
        seen = text.text
        isSlash = false
        save()
    }

    // ---- Stopping ----

    /** Stops this reply and no other one. */
    fun stop(what: Stops) {
        if (isOver || stopping == what.run) return
        stopping = what.run
        remark = null
        core.give(Kind.Tap(Tap.Stop(Stop(what.harness, what.session, what.run))), computer) { end ->
            if (stopping != what.run) return@give
            stopping = null
            if (end != End.Done) remark = Remark.Ended(end)
        }
    }

    internal fun isOver() {
        isOver = true
        callOff?.invoke()
        callOff = null
    }

    companion object {
        /** So long after the last letter the words go to the core. */
        internal const val AFTER_LAST_LETTER = 500L
        private const val AFTER_A_FAILURE = 1_000L

        internal val TOO_LONG = Remark.Ended(End.Refused(Refused.TooLong))
        private val CHANGED = End.Refused(Refused.Changed)
    }
}
