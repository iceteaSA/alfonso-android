package io.cortexkit.alfonso.documents

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnNotes
import io.cortexkit.alfonso.bridge.OpenVersion
import io.cortexkit.alfonso.bridge.VersionIs
import io.cortexkit.alfonso.bridge.VersionShows
import io.cortexkit.alfonso.bridge.notes.Copy
import io.cortexkit.alfonso.bridge.notes.LineRow
import io.cortexkit.alfonso.bridge.notes.RowIs
import io.cortexkit.alfonso.bridge.notes.Version
import io.cortexkit.alfonso.bridge.notes.VersionNote
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.InStrip
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.NoteCard
import io.cortexkit.alfonso.ui.NoteNumber
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.SheetTop
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Strip
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.NoteWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.then
import io.cortexkit.alfonso.written.BrokenLine
import io.cortexkit.alfonso.written.LineGround
import io.cortexkit.alfonso.written.SourceLine
import io.cortexkit.alfonso.written.SourceLines

/** "Now", and each version that notes were written on. It's only there when there is more than one. */
@Composable
internal fun Versions(notes: Notes, onOpen: (Long) -> Unit) = Box(Modifier.padding(bottom = 4.dp)) {
    val earlier = notes.versions.map { InStrip(nameOf(it), isOn = false, isKept = it.copy is Copy.Stored) }
    Strip(listOf(InStrip(say(R.string.version_now), isOn = true)) + earlier) { if (it > 0) onOpen(notes.versions[it - 1].number) }
}

@Composable
private fun nameOf(version: Version?): Words {
    if (version == null) return say(R.string.version_earlier)
    val clock = clock()
    return timed { now -> NoteWords.version(version, now, clock) } ?: say(R.string.version_earlier)
}

/** The rows of a version that have come so far, by their places. A line that is gone and one that is new can have the same number, so that names none of them. */
@Stable
private class VersionRows {
    private val rows = HashMap<Long, LineRow>()
    val lines = SourceLines()
    var last by mutableLongStateOf(0L)
        private set

    fun put(state: VersionIs.Rows) {
        val new = state.window.rows.mapIndexedNotNull { at, row ->
            val place = state.window.first + at
            if (rows.put(place, row) === row) return@mapIndexedNotNull null
            last = maxOf(last, numberOf(row) ?: 0)
            if (row.`is` is RowIs.Folded) null else place to SourceLine(row.text, missing = row.missing)
        }
        lines.put(new)
    }

    operator fun get(place: Long): LineRow? = rows[place]
    fun firstMissing(from: Long, to: Long) = (from..to).firstOrNull { it !in rows }

    private val asked = HashSet<Long>()

    /** Many rows look ahead at the same time and find the same gap. Only the first of them asks for it. */
    fun isFirstToAsk(missing: Long) = asked.add(missing)

    /** The place of a line of the version, for "Show where this was". */
    fun placeOf(line: Long): Long? = rows.entries.firstOrNull { (_, row) -> (row.`is` as? RowIs.Line)?.number == line || (row.`is` as? RowIs.Same)?.old == line }?.key
}

private fun numberOf(row: LineRow): Long? = when (val its = row.`is`) {
    is RowIs.Line -> its.number
    is RowIs.Same -> its.new
    is RowIs.Gone -> its.number
    is RowIs.New -> its.number
    is RowIs.Folded -> null
}

/** So many rows beyond those that are made are asked for. */
private const val AHEAD = 40L

/** An earlier version, as it was or with what has changed since. */
@Composable
internal fun VersionSheet(notes: Notes, sheet: OpenSheet.AVersion, noting: Noting, around: AroundPaper, does: (OnNotes) -> Unit) {
    val open = notes.open?.takeIf { it.version.number == sheet.number }
    val version = open?.version ?: notes.versions.firstOrNull { it.number == sheet.number }
    val title = nameOf(version)
    val state = open?.takeIf { it.shows == sheet.shows }?.state ?: VersionIs.Coming
    val rows = remember(sheet.number, sheet.shows, (state as? VersionIs.Rows)?.count) { VersionRows() }
    if (state is VersionIs.Rows) remember(rows, state) { rows.apply { put(state) } }
    // It opens at the line only once that has come, and stays where the hand moves it afterwards.
    val line = sheet.line
    val at = if (line == null || state !is VersionIs.Rows) null else remember(rows, state) { rows.placeOf(line) }
    val place = rememberPage(listOf(sheet.number, sheet.shows.name, at != null).toString(), at?.let { maxOf(0, it.toInt() - 3) } ?: 0)
    ListSheet(
        noting::closes, title, {}, place, top = { SheetTop(title, { Button44(say(R.string.page_close), noting::closes) }) },
        above = if (state is VersionIs.Cannot) null else ({
            Box(Modifier.padding(top = 6.dp, bottom = 4.dp)) {
                Chips(VersionShows.entries.map { say(NoteWords.shows(it)) }, setOf(sheet.shows.ordinal), { noting.opens(sheet.copy(shows = VersionShows.entries[it], line = null)) })
            }
        }),
    ) {
        val words = NoteWords.version(state, around.computer)
        if (words != null) item("state") {
            Column(Modifier.fillMaxWidth().padding(horizontal = 32.dp, vertical = 40.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                if (state == VersionIs.Coming) Wheel(24.dp) else Paragraph(say(words), isCentered = true)
                if (state is VersionIs.Cannot && state.canPass) SmallButton(say(R.string.try_again), { noting.opens(sheet) })
            }
        }
        if (state is VersionIs.Rows) items(state.count.toInt(), { "row $it" }, "row") { at ->
            val asks by rememberUpdatedState(does)
            // Before somebody is at the end of what has come. Each row that is made looks a little ahead, and the core gives two hundred at a time.
            val missing = rows.firstMissing(maxOf(0, at - AHEAD), minOf(state.count - 1, at + AHEAD))
            if (missing != null) LaunchedEffect(missing) { if (rows.isFirstToAsk(missing)) asks(OnNotes.VersionRows(missing)) }
            OneRow(rows, at.toLong(), state.notes, notes, noting)
        }
        val its = when (state) {
            is VersionIs.Rows -> state.notes
            is VersionIs.TooLong -> state.notes
            is VersionIs.Cannot -> version?.notes.orEmpty()
            VersionIs.Coming, VersionIs.Unchanged -> emptyList()
        }
        // What has changed since is about the text. The notes stand below the text that they were written on.
        if (its.isNotEmpty() && (sheet.shows == VersionShows.AsItWas || state !is VersionIs.Rows)) {
            section(say(R.string.notes_on_version))
            its.forEachIndexed { at, note -> item("note ${note.note.text}", "note") { OnVersion(at + 1, note, notes, around, noting) } }
        }
    }
}

@Composable
private fun OneRow(rows: VersionRows, at: Long, its: List<VersionNote>, notes: Notes, noting: Noting) {
    // Read, so that the row is made again when its line comes.
    rows.lines.came
    val row = rows[at]
    if (row == null) {
        Box(Modifier.padding(vertical = 11.dp))
        return
    }
    val folded = NoteWords.folded(row.`is`)
    if (folded != null) {
        Box(Modifier.padding(vertical = 4.dp).fillMaxWidth().background(colors.reply).padding(start = 59.dp, top = 4.dp, bottom = 4.dp)) { Paragraph(say(folded), Letters.Meta, Tone.Soft) }
        return
    }
    val ground = when (row.`is`) {
        is RowIs.New -> LineGround.New
        is RowIs.Gone -> LineGround.Gone
        else -> if (row.isNoted) LineGround.Noted else LineGround.None
    }
    val number = row.notes.firstOrNull()?.toInt()
    val note = number?.let { its.getOrNull(it - 1) }?.let { notes.rowOf(it.note) }
    BrokenLine(rows.lines, at, numberOf(row) ?: 0, rows.last, ground, if (number == null || note == null) null else ({
        NoteNumber(number, false, say(NoteWords.numbered(number).then(NoteWords.kind(note.kind))), { noting.opens(OpenSheet.ANote(note.key)) })
    }))
}

@Composable
private fun OnVersion(number: Int, one: VersionNote, notes: Notes, around: AroundPaper, noting: Noting) {
    val note = notes.rowOf(one.note) ?: return
    NoteCard(
        number, false, say(NoteWords.kind(note.kind)), note.text.ifBlank { null }?.let { own(it) } ?: NoteWords.wording(note)?.let { say(it) }, quoteOf(note),
        say(NoteWords.inList(note, around.computer)), if (note.ownMark == null && note.mark.state == io.cortexkit.alfonso.bridge.notes.State.Open) Tone.Amber else Tone.Soft,
        { noting.opens(OpenSheet.ANote(note.key)) }, place = say(NoteWords.where(one.place)),
    )
}
