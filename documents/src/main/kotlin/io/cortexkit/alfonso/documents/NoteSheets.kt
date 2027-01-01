package io.cortexkit.alfonso.documents

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnNotes
import io.cortexkit.alfonso.bridge.notes.AnswerRow
import io.cortexkit.alfonso.bridge.notes.Author
import io.cortexkit.alfonso.bridge.notes.Bar
import io.cortexkit.alfonso.bridge.notes.Draft
import io.cortexkit.alfonso.bridge.notes.DraftId
import io.cortexkit.alfonso.bridge.notes.Earlier
import io.cortexkit.alfonso.bridge.notes.Field as InNote
import io.cortexkit.alfonso.bridge.notes.Kind
import io.cortexkit.alfonso.bridge.notes.Marks
import io.cortexkit.alfonso.bridge.notes.Problem
import io.cortexkit.alfonso.bridge.notes.Row as Note
import io.cortexkit.alfonso.bridge.notes.Spot
import io.cortexkit.alfonso.bridge.notes.Stands
import io.cortexkit.alfonso.bridge.notes.State
import io.cortexkit.alfonso.bridge.notes.Way
import io.cortexkit.alfonso.bridge.notes.Writes
import io.cortexkit.alfonso.ui.AnswerField
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.FloatingBar
import io.cortexkit.alfonso.ui.FromCore
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MarkedLine
import io.cortexkit.alfonso.ui.Note as SmallWords
import io.cortexkit.alfonso.ui.NoteCard
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Quoted
import io.cortexkit.alfonso.ui.SaidCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.SheetTop
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.NoteWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

// ---- The bar over the document ----

/** Without a note, and with nothing to say about them, the document has the whole page. */
internal fun Notes.isWorthABar(): Boolean {
    val bar = news.bar
    return bar.notes > 0 || bar.way != null || bar.notSent != null || !bar.toSend.isNothing || !bar.unfinished.isNothing || news.about.earlier == Earlier.Failed
}

private val io.cortexkit.alfonso.bridge.notes.Count.isNothing get() = notes + answers + marks == 0L

@Composable
internal fun NotesBar(notes: Notes, around: AroundPaper, does: (OnPaper) -> Unit, onOpen: () -> Unit) {
    val bar = notes.news.bar
    fun note(what: OnNotes): () -> Unit = { does(OnPaper.Notes(what)) }
    // What becomes of what was sent goes before everything that is only good to know.
    val second = NoteWords.sending(bar, around.fonso, around.computer) ?: NoteWords.about(notes.news.about, around.computer, around.isLastCopy) ?: NoteWords.unfinished(bar)
    val way = bar.way
    val end: (@Composable () -> Unit)? = when {
        way is Way.Waits -> ({
            val what = if (way.end == io.cortexkit.alfonso.bridge.notes.WayOut.TakeBack) OnNotes.TakeBack(way.number) else OnNotes.Delete(way.number)
            SmallButton(say(NoteWords.wayOut(way)), note(what), look = if (what is OnNotes.Delete) ButtonLook.DangerPlain else ButtonLook.Plain)
        })
        way is Way.NotChecked || !bar.canBeSent() && notes.news.about.earlier == Earlier.Failed -> ({ SmallButton(say(R.string.try_again), note(OnNotes.TryNow)) })
        bar.canBeSent() -> ({ SmallButton(say(NoteWords.send(around.fonso)), note(OnNotes.Send), look = ButtonLook.Amber) })
        else -> null
    }
    FloatingBar(
        Sign.Quote, say(NoteWords.bar(bar)), onOpen, say(R.string.notes_title), second?.let { say(it) },
        if (bar.notSent != null) Tone.Brick else Tone.Ink, end,
    )
}

private fun Bar.canBeSent() = !toSend.isNothing

// ---- What lies over the document ----

@Composable
internal fun NoteSheets(notes: Notes, noting: Noting, around: AroundPaper, does: (OnPaper) -> Unit, speaks: SpokenFields<InNote>?) {
    val note: (OnNotes) -> Unit = { does(OnPaper.Notes(it)) }
    when (val sheet = noting.sheet) {
        null -> Unit
        OpenSheet.All -> AllNotes(notes, noting, around)
        is OpenSheet.ANote -> key(sheet.key) {
            val row = notes.rowOf(sheet.key)
            when {
                // It has gone meanwhile: discarded on another device, or the document is about another review.
                row == null -> LaunchedEffect(Unit) { noting.closes() }
                row.stands == Stands.Draft -> WriteSheet(notes, row, noting, around, note, speaks)
                else -> NoteSheet(notes, row, noting, around, note, speaks)
            }
        }
        is OpenSheet.AVersion -> VersionSheet(notes, sheet, noting, around, note)
    }
}

@Composable
private fun AllNotes(notes: Notes, noting: Noting, around: AroundPaper) {
    val all = notes.notes.map { it.row }.withIndex()
    val (gone, placed) = all.partition { it.value.place == Spot.NotInThisVersion }
    val (sent, unsent) = placed.partition { it.value.stands == Stands.Sent }
    val title = say(R.string.notes_title)
    ListSheet(noting::closes, title, {}, top = { SheetTop(title, end = { Button44(say(R.string.done), noting::closes, look = ButtonLook.Dark) }) }) {
        fun group(words: Sentence, rows: List<IndexedValue<Note>>) {
            if (rows.isEmpty()) return
            section(say(words), rows.size.toLong())
            for ((at, row) in rows) item("note ${row.key.text}", "note") { InList(at + 1, row, around) { noting.opens(OpenSheet.ANote(row.key)) } }
        }
        group(NoteWords.notSentYet(), unsent)
        group(NoteWords.sentTo(around.fonso), sent)
        group(NoteWords.spot(Spot.NotInThisVersion)!!, gone)
    }
}

@Composable
private fun InList(number: Int, row: Note, around: AroundPaper, onPress: () -> Unit) {
    val tone = when {
        row.problem != null -> Tone.Brick
        row.isDraft -> Tone.Soft
        row.ownMark == null && row.mark.state == State.Open -> Tone.Amber
        else -> Tone.Soft
    }
    NoteCard(
        number, row.isDraft, say(NoteWords.kind(row.kind)), wordsOf(row)?.let { own(it) } ?: NoteWords.wording(row)?.let { say(it) }, quoteOf(row), say(NoteWords.inList(row, around.computer)),
        tone, onPress, row.isNew,
    )
}

private fun wordsOf(row: Note) = row.text.ifBlank { null }

/** In a list the first lines of a passage are enough. */
private const val QUOTE = 160

@Composable
internal fun quoteOf(row: Note, isWhole: Boolean = false) = row.quote?.let { quote ->
    val flat = if (isWhole) quote else quote.replace('\n', ' ')
    own(if (isWhole || flat.length <= QUOTE) flat else flat.take(QUOTE - 1).trimEnd() + "…")
} ?: say(NoteWords.spot(Spot.Whole)!!)

// ---- Writing a note ----

private val kinds = listOf(Writes.Comment to Kind.Comment, Writes.Question to Kind.Question, Writes.Change to Kind.Change)

@Composable
private fun WriteSheet(notes: Notes, row: Note, noting: Noting, around: AroundPaper, does: (OnNotes) -> Unit, speaks: SpokenFields<InNote>?) {
    val title = say(R.string.note_title)
    // Everything that is typed is with the core already, so nothing asks before the sheet closes.
    Sheet(noting::closes, title, top = {
        SheetTop(
            title,
            { Button44(say(R.string.note_discard), { does(OnNotes.Discard(Draft.Note(row.key))); noting.closes() }, look = ButtonLook.DangerPlain) },
            { Button44(say(R.string.done), noting::closes, look = ButtonLook.Dark) },
        )
    }) {
        Quoted(quoteOf(row, isWhole = true))
        // The whole document has no words that could be written anew.
        val offered = if (row.quote == null) kinds.dropLast(1) else kinds
        Box(Modifier.padding(bottom = 6.dp)) {
            Chips(offered.map { say(NoteWords.kind(it.second)) }, setOf(offered.indexOfFirst { it.second == row.kind }), { does(OnNotes.Kind(row.key, offered[it].first)) })
        }
        val opening = openingOf(notes)
        val problem = row.problem?.let { say(NoteWords.problem(it, around.computer)) }
        val wording = row.wording
        if (wording != null) {
            Field(
                say(R.string.note_new_wording), FromCore(opening, row.edition, wording), { text, edition -> does(OnNotes.Typed(InNote.Wording(row.key), edition, text)) },
                note = say(R.string.note_wording_hint), wrong = problem.takeIf { (row.problem as? Problem.TooLong)?.what == io.cortexkit.alfonso.bridge.notes.TooLong.Wording },
                isLong = true, isFirst = true, speaks = speaks?.into(InNote.Wording(row.key)),
            )
        }
        val isWhy = wording != null
        // For a suggestion the words are the reason. They are one field of the core, whatever the kind is, so changing it loses none.
        key(isWhy) {
            Field(
                say(if (isWhy) R.string.note_why else R.string.note_title), FromCore(opening, row.edition, row.text), { text, edition -> does(OnNotes.Typed(InNote.Words(row.key), edition, text)) },
                hint = if (isWhy) null else say(if (row.kind == Kind.Question) R.string.note_hint_question else R.string.note_hint),
                wrong = problem.takeIf { !isWhy || (row.problem as? Problem.TooLong)?.what != io.cortexkit.alfonso.bridge.notes.TooLong.Wording }, isLong = true, isLabelSeen = isWhy, isFirst = !isWhy,
                speaks = speaks?.into(InNote.Words(row.key)),
            )
        }
        NoteWords.kept(notes.news.about.kept)?.let { SmallWords(say(it)) }
    }
}

/** The fields compare their text with the core's by the opening of the page. */
private fun openingOf(notes: Notes): Long = notes.news.number

// ---- A note that was sent, with its answers ----

@Composable
private fun NoteSheet(notes: Notes, row: Note, noting: Noting, around: AroundPaper, does: (OnNotes) -> Unit, speaks: SpokenFields<InNote>?) {
    // Said again when something new comes while it's open.
    LaunchedEffect(row.key, row.isNew) { if (row.isNew) does(OnNotes.Saw(row.key)) }
    val title = say(NoteWords.kind(row.kind))
    val isOpen = (row.ownMark?.state ?: row.mark.state) == State.Open
    val answering = rememberSaveable(row.key.text, saver = Answering.Saver) { Answering(row.freeAnswer(null), false) }
    Sheet(noting::closes, title, top = {
        SheetTop(
            title, { Button44(say(R.string.page_close), noting::closes) },
            if (!row.canMark) null else ({
                Button44(say(if (isOpen) R.string.note_mark_done else R.string.note_reopen), { does(OnNotes.Mark(row.key, if (isOpen) Marks.Done else Marks.Open)) }, look = ButtonLook.Dark)
            }),
        )
    }) {
        Quoted(quoteOf(row, isWhole = true))
        val own = row.ownMark
        MarkedLine(
            say(NoteWords.status(row)), if (own == null && row.mark.state == State.Open) Tone.Amber else Tone.Soft,
            if (own?.stands != Stands.Draft) null else ({ TextLink(say(R.string.note_undo), { does(OnNotes.Discard(Draft.Mark(row.key))) }) }),
        )
        own?.problem?.let { Wrong(it, around) }
        row.mark.reason?.let { reason -> Box(Modifier.padding(start = 20.dp, end = 20.dp, bottom = 10.dp)) { Paragraph(own(reason)) } }
        row.before?.let { before ->
            Row(Modifier.padding(start = 20.dp)) {
                TextLink(say(R.string.note_show_where), { noting.opens(OpenSheet.AVersion(before.number, line = before.lines?.first)) })
            }
        }
        SaidCard(row.author == Author.Person, authorOf(NoteWords.author(row, around.fonso), row.at)) {
            if (row.text.isNotBlank()) Paragraph(own(row.text), Letters.Body)
            NoteWords.wording(row)?.let { Paragraph(say(it), Letters.Second, Tone.Ink) }
        }
        for (answer in row.answers) {
            // The words that stand in the field aren't said twice.
            if (answer.draft != null && answer.draft?.text == answering.draft) continue
            // It has no words yet, and there's nothing to read. The field takes it when it's free again.
            if (answer.isBlankDraft()) continue
            SaidCard(answer.author == Author.Person, authorOf(NoteWords.author(answer, around.fonso), answer.at)) {
                Paragraph(own(answer.text), Letters.Body)
                answer.problem?.let { Paragraph(say(NoteWords.problem(it, around.computer)), Letters.Small, Tone.Brick) }
                val draft = answer.draft
                if (draft != null && answer.stands == Stands.Draft) InLine {
                    TextLink(say(R.string.offer_edit), { answering.edits(draft) }, tone = Tone.Ink)
                    TextLink(say(R.string.delete), { does(OnNotes.Discard(Draft.Answer(draft))) }, tone = Tone.Brick)
                }
            }
        }
        if (row.canAnswer) {
            val written = row.answers.firstOrNull { it.draft?.text == answering.draft }
            key(answering.draft) { Answer(notes, row, written, answering, does, speaks) }
            SmallWords(say(NoteWords.goesAlong(around.fonso)))
        }
    }
}

@Composable
private fun Wrong(problem: Problem, around: AroundPaper) = Box(Modifier.padding(start = 20.dp, end = 20.dp, bottom = 10.dp)) {
    Paragraph(say(NoteWords.problem(problem, around.computer)), Letters.Small, Tone.Brick)
}

@Composable
private fun authorOf(who: Sentence, at: Long?): io.cortexkit.alfonso.ui.Words {
    val clock = clock()
    return timed { now -> NoteWords.author(who, at, now, clock) } ?: say(who)
}

/**
 * Which answer stands in the field. Each one is a draft of its own from its first letter on, and "+" only means that the field is free for the next.
 *
 * @property isEditing it stood below the others before, and was taken back into the field.
 */
@androidx.compose.runtime.Stable
private class Answering(draft: String, isEditing: Boolean) {
    var draft by mutableStateOf(draft)
        private set
    var isEditing by mutableStateOf(isEditing)
        private set

    fun edits(which: DraftId) {
        draft = which.text
        isEditing = true
    }

    fun next(free: String) {
        draft = free
        isEditing = false
    }

    companion object {
        val Saver = androidx.compose.runtime.saveable.listSaver<Answering, Any>({ listOf(it.draft, it.isEditing) }, { Answering(it[0] as String, it[1] as Boolean) })
    }
}

private fun AnswerRow.isBlankDraft() = draft != null && stands == Stands.Draft && text.isBlank()

/**
 * The draft for the next answer. One without words is only there because something was said for it that isn't text yet, so the person finds that again.
 *
 * @param without the one that is just being left.
 */
private fun Note.freeAnswer(without: String?): String = (answers.firstOrNull { it.isBlankDraft() && it.draft?.text != without }?.draft ?: newId()).text

@Composable
private fun Answer(notes: Notes, row: Note, written: AnswerRow?, answering: Answering, does: (OnNotes) -> Unit, speaks: SpokenFields<InNote>?) {
    val id = DraftId(answering.draft)
    var hasBegun by rememberSaveable { mutableStateOf(written != null) }
    // The core knows only a field that is there, and only such a one can say whether somebody can speak into it. So the draft is begun before its first
    // word. Without any it's never written down or sent, and it goes with the sheet. Another core doesn't know it any more, and is told anew.
    if (speaks != null) LaunchedEffect(notes.opening) {
        if (written == null) does(OnNotes.Answer(id, row.key))
        hasBegun = true
    }
    AnswerField(
        say(R.string.note_answer), FromCore(openingOf(notes), written?.edition ?: 0, written?.text.orEmpty()),
        { text, edition ->
            if (!hasBegun && text.isNotBlank()) {
                hasBegun = true
                does(OnNotes.Answer(id, row.key))
            }
            if (hasBegun || written != null) does(OnNotes.Typed(InNote.Answer(id), edition, text))
        },
        say(R.string.note_add_answer), { answering.next(row.freeAnswer(answering.draft)) }, Press.Yes, answering.isEditing, speaks?.into(InNote.Answer(id)),
    )
}
