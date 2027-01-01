package io.cortexkit.alfonso.documents

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.OnNotes
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.Selected
import io.cortexkit.alfonso.bridge.TextColors
import io.cortexkit.alfonso.bridge.TextRows
import io.cortexkit.alfonso.bridge.TextStands
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.notes.NoteKey
import io.cortexkit.alfonso.bridge.notes.Writes
import io.cortexkit.alfonso.bridge.notes.Field as InNote
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.ReadingPage
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.written.FileList
import io.cortexkit.alfonso.written.OnWords
import io.cortexkit.alfonso.written.Sides
import io.cortexkit.alfonso.written.SourceLine
import io.cortexkit.alfonso.written.SourceLines
import io.cortexkit.alfonso.written.WordsOnPage
import io.cortexkit.alfonso.written.WrittenWords
import io.cortexkit.alfonso.written.linesIn
import io.cortexkit.alfonso.written.rememberFilePlace
import io.cortexkit.alfonso.written.rememberLaid
import io.cortexkit.alfonso.written.rememberWordsOnPage
import io.cortexkit.alfonso.written.writtenWords
import kotlinx.coroutines.flow.first

/** What stands below the name of the document and doesn't scroll. The source of a page of the web takes notes like any other text, so it can have both. */
private fun strip(vararg parts: (@Composable () -> Unit)?): (@Composable () -> Unit)? {
    val there = parts.filterNotNull()
    return if (there.isEmpty()) null else ({ Column { there.forEach { it() } } })
}

/** A text: Markdown in blocks, and everything else line by line, with the notes on it. */
@Composable
internal fun TextPage(
    paper: Paper, isChange: Boolean, notes: Notes?, around: AroundPaper, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit, speaks: SpokenFields<InNote>?,
) {
    val page = paper.news.page
    val text = paper.news.text
    val handing = rememberHanding(paper, does, goes)
    val noting = rememberNoting(notes, does)
    val shared = paper.news.offers != null && !around.isOfCall
    ReadingPage(
        showing(paper, around), { goes(ToPaper.Close) }, wayBack(around), isBack = around.isOfCall,
        actions = if (!shared) null else ({
            // "Show all" of a chat: a text and no file, so it can be copied.
            if ((page.state as? State.Ready)?.file == Stored.Memory) RoundButton(Sign.Copy, say(R.string.copy), { does(OnPaper.Document(OnDocument.CopyText)) })
            if (page.web != null) MoreButton(paper, handing) else RoundButton(Sign.Share, say(R.string.written_share), handing::share, handing.press(Handing.Wanted.Share))
        }),
        strip = strip(if ((text?.`is` as? TextStands.Lines)?.hasChanged == true) ({ HasChanged() }) else null, formsOf(page, around, goes), if (notes == null || notes.versions.isEmpty()) null else ({ Versions(notes) { noting.opens(OpenSheet.AVersion(it)) } })),
        floats = if (notes != null && notes.isWorthABar()) ({ NotesBar(notes, around, does) { noting.opens(OpenSheet.All) } }) else null,
    ) { room ->
        val ask: (OnDocument) -> Unit = { does(OnPaper.Document(it)) }
        val tints = rememberTints(notes)
        val on = rememberWordsOnPage(bar = rememberMarkBar(noting, notes?.canBegin() == true), tints = tints, onTint = { noting.opens(OpenSheet.ANote(it as NoteKey)) })
        val beside: @Composable (Any) -> Unit = { NumberBeside(notes, it as NoteKey, noting) }
        val whole = if (notes == null || !notes.canBegin()) null else ({ noting.begins(Writes.Comment, Selected.Whole) })
        when (val stands = text?.`is`) {
            null, TextStands.Coming -> ComesLate(page)
            is TextStands.Lines -> if (stands.count == 0L) Nothing() else {
                // Another text has other lines, for example a newer version. The place stays, because it's the same document for the person.
                ForText(paper, text.number) { Lines(paper, stands, text.number, isChange, on, beside, room, around, does, ask, whole) }
            }
            is TextStands.Blocks -> if (stands.count == 0L) Nothing() else ForText(paper, text.number) { Blocks(paper, stands.count, text.number, on, beside, room, around, does, goes, ask, whole) }
            is TextStands.Table -> if (stands.count == 0L && stands.head.isEmpty()) Nothing() else ForText(paper, text.number) { LongTable(paper, stands, text.number, room, ask, goes) }
        }
    }
    if (notes != null) NoteSheets(notes, noting, around, does, speaks)
}

@Composable
private fun ForText(paper: Paper, text: Long, content: @Composable () -> Unit) = androidx.compose.runtime.key(paper.opening, text) { content() }

@Composable
private fun Nothing() = InTheMiddle { Empty(say(R.string.document_empty), Sign.File) }

/** The rows of a text by their numbers. What has come before stays what it is, so only the pieces that are new or have got colors are looked at. */
@Stable
private class Taken {
    private var rows: List<TextRows> = emptyList()
    private var inks = 0

    fun rows(now: List<TextRows>, does: (TextRows) -> Unit) {
        now.forEachIndexed { at, piece -> if (rows.getOrNull(at) !== piece) does(piece) }
        rows = now
    }

    fun inks(now: List<TextColors.Lines>, does: (TextColors.Lines) -> Unit) {
        now.drop(inks).forEach(does)
        inks = now.size
    }
}

/** So many lines stand above the one that a link has named. */
private const val ABOVE_NAMED = 3

@Composable
private fun Lines(
    paper: Paper, stands: TextStands.Lines, number: Long, isChange: Boolean, on: WordsOnPage, beside: @Composable (Any) -> Unit, room: PaddingValues, around: AroundPaper,
    does: (OnPaper) -> Unit, ask: (OnDocument) -> Unit, whole: (() -> Unit)?,
) {
    if (!around.isOfCall) return Lines(paper, stands, number, isChange, on, beside, room, around, does, ask, whole, ABOVE_NAMED)
    // Somebody who comes from a call wants to see what the line belongs to, so it stands a third below the top.
    BoxWithConstraints(Modifier.fillMaxSize()) { Lines(paper, stands, number, isChange, on, beside, room, around, does, ask, whole, linesIn(maxHeight / 3)) }
}

/** @param above so many lines stand above the one that is named. */
@Composable
private fun Lines(
    paper: Paper, stands: TextStands.Lines, number: Long, isChange: Boolean, on: WordsOnPage, beside: @Composable (Any) -> Unit, room: PaddingValues, around: AroundPaper,
    does: (OnPaper) -> Unit, ask: (OnDocument) -> Unit, whole: (() -> Unit)?, above: Int,
) {
    val lines = remember { SourceLines() }
    val taken = remember { Taken() }
    // While the page is made, and not after it: the lines have to be there when the list asks for them.
    remember(paper.rows, paper.inks) {
        val colors = HashMap<Long, List<io.cortexkit.alfonso.bridge.words.Styled>>()
        taken.inks(paper.inks) { piece -> piece.lines.forEachIndexed { at, one -> colors[piece.first + at] = one.styles } }
        val new = ArrayList<Pair<Long, SourceLine>>()
        taken.rows(paper.rows) { piece -> (piece as? TextRows.Lines)?.window?.lines?.forEach { new += it.number to SourceLine(it.text, colors.remove(it.number).orEmpty(), it.missing) } }
        lines.apply {
            put(new)
            color(colors.toList())
        }
    }
    val section = stands.section.from..<stands.section.until
    val hasAbove = section.first > 1
    val hasBelow = section.last < stands.count
    val notices = hasNotices(paper, around)
    val head = (if (notices) 1 else 0) + if (hasAbove) 1 else 0
    val place = rememberFilePlace(paper.opening, stands.line?.let { (it - section.first).toInt() - above + head } ?: 0)
    GlidesIn(notices, place::isAtBeginning) { place.glidesToBeginning() }
    FileList(
        lines, section, place, room, { ask(OnDocument.Rows(number, RowsFrom.At(it))) }, stands.line, isChange, on, beside, head, staysNamed = around.isOfCall,
        above = {
            if (notices) item("notices", "notices") { Notices(paper.news.page, around, does) }
            if (hasAbove) item("above", "more") { More(R.string.document_above) { ask(OnDocument.MoreAbove(number)) } }
        },
        below = {
            if (hasBelow) item("below", "more") { More(R.string.document_below) { ask(OnDocument.MoreBelow(number)) } }
            whole?.let { item("whole", "more") { More(R.string.note_on_whole, it) } }
        },
    )
}

@Composable
private fun More(words: Int, onPress: () -> Unit) = Box(Modifier.fillMaxWidth().padding(vertical = 10.dp), Alignment.Center) { SmallButton(say(words), onPress) }

private fun hasNotices(paper: Paper, around: AroundPaper): Boolean =
    paper.news.page.newer || paper.news.page.sourceIsGone || io.cortexkit.alfonso.words.DocumentWords.state(paper.news.page, around.computer) != null

/** The numbers of the notes stand in the room at the start. */
private val sides = Sides(start = 30.dp, end = 20.dp, isBesideAtStart = true)

/** The next blocks are asked for when so many rows of the list are left below the screen. */
private const val AHEAD = 40

@Composable
private fun Blocks(
    paper: Paper, count: Long, number: Long, on: WordsOnPage, beside: @Composable (Any) -> Unit, room: PaddingValues, around: AroundPaper, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit,
    ask: (OnDocument) -> Unit, whole: (() -> Unit)?,
) = BoxWithConstraints(Modifier.fillMaxSize()) {
    // They come from the first one on, two hundred at a time, so what is there has no gap. The numbers are those by which the notes name them.
    val blocks = remember(paper.rows) { paper.rows.filterIsInstance<TextRows.Blocks>().sortedBy { it.first }.flatMap { piece -> piece.blocks.mapIndexed { at, one -> Numbered(piece.first + at, one) } } }
    val words = remember(blocks) { Written(blocks, null) }
    val laid = rememberLaid(words, maxWidth - sides.start - sides.end, edge = sides.end) ?: return@BoxWithConstraints ComesLate(paper.news.page)
    val list = rememberLazyListState()
    val asks by rememberUpdatedState(ask)
    if (blocks.size < count) LaunchedEffect(blocks.size) {
        // Not before the last ones are measured: until then the end of the list is an earlier one.
        snapshotFlow { list.layoutInfo.run { laid.words === words && (visibleItemsInfo.lastOrNull()?.index ?: 0) > totalItemsCount - AHEAD } }.first { it }
        asks(OnDocument.Rows(number, RowsFrom.At(blocks.size.toLong())))
    }
    val opens: (OnWords) -> Unit = remember(goes) { opensInPaper(goes) }
    val notices = hasNotices(paper, around)
    val hadNotices = remember { notices }
    GlidesIn(notices, { !list.canScrollBackward }) { if (!list.isScrollInProgress) list.animateScrollToItem(0) }
    LazyColumn(Modifier.fillMaxSize(), list, room) {
        if (notices) item("notices", "notices") { Notices(paper.news.page, around, does) }
        // It stays when something comes above it, because the list holds the text still by the first piece in sight.
        if (!notices || !hadNotices) item("top", "top") { Spacer(Modifier.height(14.dp)) }
        writtenWords("text", laid, on, sides, beside, opens)
        if (blocks.size >= count) whole?.let { item("whole", "more") { More(R.string.note_on_whole, it) } }
    }
}

/**
 * What comes above the text while somebody reads it moves nothing: the list keeps the first piece in sight where it is. Only at the very beginning nobody
 * would see it that way, so there it glides in.
 */
@Composable
private fun GlidesIn(isThere: Boolean, isAtBeginning: () -> Boolean, glides: suspend () -> Unit) {
    var was by remember { mutableStateOf(isThere) }
    if (!isThere) {
        SideEffect { was = false }
        return
    }
    if (was) return
    // Asked before the list is measured with the new piece.
    val begins = remember { Snapshot.withoutReadObservation(isAtBeginning) }
    LaunchedEffect(Unit) {
        try {
            withFrameNanos {}
            if (begins) glides()
        } finally {
            was = true
        }
    }
}

private fun opensInPaper(goes: (ToPaper) -> Unit): (OnWords) -> Unit = { what ->
    if (what is OnWords.Opens) (what.target as? Target.Web)?.let { goes(ToPaper.Web(it)) }
}

/** One long table, from "Show all" in a chat. It's one block of words, so that its columns are equally wide from its first row to its last. */
@Composable
private fun LongTable(paper: Paper, stands: TextStands.Table, number: Long, room: PaddingValues, ask: (OnDocument) -> Unit, goes: (ToPaper) -> Unit) {
    val rows = remember(paper.rows) { paper.rows.filterIsInstance<TextRows.Table>().sortedBy { it.first }.flatMap { it.rows } }
    val table = remember(rows, stands) { Written(listOf(Numbered(0, Block.Table(stands.columns, stands.head, rows, null))), null) }
    val list = rememberLazyListState()
    val asks by rememberUpdatedState(ask)
    if (rows.size < stands.count) LaunchedEffect(rows.size) {
        // Two screens before the end of what has come.
        snapshotFlow { list.layoutInfo.run { (visibleItemsInfo.lastOrNull()?.let { it.offset + it.size } ?: 0) < viewportEndOffset + 2 * viewportSize.height } }.first { it }
        asks(OnDocument.Rows(number, RowsFrom.At(rows.size.toLong())))
    }
    val opens = remember(goes) { opensInPaper(goes) }
    LazyColumn(Modifier.fillMaxSize(), list, room) {
        item("table") { Box(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 14.dp)) { WrittenWords(table, does = opens) } }
    }
}
