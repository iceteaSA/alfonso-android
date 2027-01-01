package io.cortexkit.alfonso.step

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.display.Changes
import io.cortexkit.alfonso.bridge.display.Copies
import io.cortexkit.alfonso.bridge.display.How
import io.cortexkit.alfonso.bridge.display.InFile
import io.cortexkit.alfonso.bridge.display.LineKind
import io.cortexkit.alfonso.bridge.display.Lines
import io.cortexkit.alfonso.bridge.display.Matches
import io.cortexkit.alfonso.bridge.display.NumberedLine
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.display.Output
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Source
import io.cortexkit.alfonso.bridge.display.SourceKind
import io.cortexkit.alfonso.bridge.display.Spot
import io.cortexkit.alfonso.bridge.documents.Picture
import io.cortexkit.alfonso.bridge.documents.PictureKey
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.StepWords
import io.cortexkit.alfonso.written.LineGround

// Changes, files, what a search has found and what a command has printed all come down to the same on the page of a tool's maker: some words, and below them
// cards with lines of code. The functions here turn each of those parts into such words and cards, and draw nothing.

/** One line of code. @property marks what of it is marked, from one letter up to another. @property spot where a tap on it opens the file of its card. */
@Immutable
internal data class CodeLine(val text: String, val old: Long? = null, val new: Long? = null, val ground: LineGround = LineGround.None, val marks: List<Pair<Long, Long>> = emptyList(), val spot: Spot? = null)

/** A piece of such a part. */
@Immutable
internal sealed interface Chunk {
    /** The file that the next cards are about. @property added and [removed] so many lines are new, and so many went. Null when it wasn't changed. */
    data class AFile(val path: String, val about: List<Sentence>, val added: Long? = null, val removed: Long? = null) : Chunk {
        private val cut = path.indexOfLast { it == '/' || it == '\\' }
        val name get() = path.substring(cut + 1)
        val folder get() = if (cut < 0) "" else path.substring(0, cut)
    }

    /** Some small words. */
    data class Small(val words: Line, val isWrong: Boolean = false) : Chunk

    /**
     * A card with some of the lines, by their numbers in [Code.lines] counted from one. The [title] stands in it above them, and a tap on it opens something.
     *
     * @property file set when the lines are from a file. Then the title is its name, and a button beside it opens it.
     */
    data class ACard(val title: String, val detail: String, val opens: Opens?, val lines: LongRange, val file: InFile? = null) : Chunk
}

/** @property columns how many numbers stand before each line. */
@Immutable
internal data class Code(val columns: Int, val lines: List<CodeLine>, val chunks: List<Chunk>) {
    val highest = lines.maxOfOrNull { maxOf(it.old ?: 0, it.new ?: 0) } ?: 0
}

private class Making(private val columns: Int) {
    private val lines = ArrayList<CodeLine>()
    private val chunks = ArrayList<Chunk>()

    fun file(path: String, about: List<Sentence> = emptyList(), added: Long? = null, removed: Long? = null) {
        if (path.isNotEmpty() || about.isNotEmpty() || (added ?: 0) + (removed ?: 0) > 0) chunks += Chunk.AFile(path, about, added, removed)
    }

    fun small(words: Sentence?, isWrong: Boolean = false) {
        if (words != null) chunks += Chunk.Small(Line.Ours(words), isWrong)
    }

    fun own(words: String) {
        if (words.isNotBlank()) chunks += Chunk.Small(Line.Own(words))
    }

    fun card(new: List<CodeLine>, title: String = "", detail: String = "", opens: Opens? = null, file: InFile? = null) {
        if (new.isEmpty() && title.isEmpty()) return
        val from = lines.size + 1L
        lines += new
        chunks += Chunk.ACard(title, detail, opens, from..lines.size, file)
    }

    fun made() = Code(columns, lines, chunks)
}

/** The lines of this part. Null for one that has none. */
internal fun codeOf(shows: Shows): Code? = when (shows) {
    is Shows.Changes -> of(shows.changes)
    is Shows.Lines -> of(shows.lines)
    is Shows.Matches -> of(shows.matches)
    is Shows.Output -> of(shows.output)
    is Shows.Source -> of(shows.source)
    else -> null
}

private fun of(changes: Changes): Code = Making(columns = 2).apply {
    for (file in changes.files) {
        val about = listOfNotNull(
            if (file.how == How.Moved && file.was.isNotEmpty()) StepWords.movedFrom(file.was) else null, if (file.how == How.Deleted) StepWords.fileDeleted() else null,
        )
        file(file.path, about, file.added, file.removed)
        for (place in file.places) {
            own(place.title)
            card(place.lines.map { CodeLine(it.text, it.old, it.new, groundOf(it.kind), it.marks) })
        }
    }
    small(StepWords.moreLines(changes.leftOut))
}.made()

private fun groundOf(kind: LineKind) = when (kind) {
    LineKind.Same, LineKind.Plain -> LineGround.None
    LineKind.New -> LineGround.New
    LineKind.Gone -> LineGround.Gone
}

private fun of(lines: Lines): Code = Making(if (lines.lines.any { it.number != null }) 1 else 0).apply {
    val (first, last) = lines.lines.firstOrNull()?.number to lines.lines.lastOrNull()?.number
    file(lines.path, listOfNotNull(if (first != null && last != null && !lines.sparse) StepWords.range(first, last, lines.total) else null))
    if (lines.lines.isEmpty()) small(StepWords.noLines())
    // Lines that don't follow each other in the file don't look as if they did.
    for (some in lines.lines.together()) card(some.map(::numbered))
    small(StepWords.moreLines(lines.leftOut))
}.made()

private fun List<NumberedLine>.together(): List<List<NumberedLine>> {
    val all = ArrayList<ArrayList<NumberedLine>>()
    for (line in this) {
        val before = all.lastOrNull()?.last()?.number
        val goesOn = all.isNotEmpty() && (before == null || line.number == null || line.number == before + 1)
        if (goesOn) all.last() += line else all += arrayListOf(line)
    }
    return all
}

private fun numbered(line: NumberedLine) = CodeLine(line.text, new = line.number, marks = line.marks, spot = line.spot)

private fun of(matches: Matches): Code = Making(if (matches.groups.any { group -> group.lines.any { it.number != null } }) 1 else 0).apply {
    for (group in matches.groups) card(group.lines.map(::numbered), group.title, group.detail, group.opens, group.file)
    small(StepWords.showing(matches.shown, matches.total))
    small(StepWords.moreLines(matches.leftOut))
}.made()

private fun of(output: Output): Code = Making(columns = 0).apply {
    if (output.streams.isEmpty()) return@apply small(StepWords.nothingHeld())
    small(StepWords.printed(output.lines, output.exit, output.runs))
    for (stream in output.streams) {
        if (stream.errors) small(StepWords.errors(), isWrong = true)
        card(linesOf(stream.start))
        val end = stream.end ?: continue
        small(StepWords.omitted(stream.missingLines, stream.missingBytes))
        card(linesOf(end))
    }
}.made()

/** Null for words, which aren't lines of code. */
private fun of(source: Source): Code? = when (val kind = source.kind) {
    SourceKind.Plain, SourceKind.Markdown, SourceKind.Inline -> null
    is SourceKind.Code, is SourceKind.File -> Making(columns = 0).apply {
        if (kind is SourceKind.File) file(kind.path)
        card(linesOf(source.text))
        small(StepWords.moreLines(source.leftOut))
    }.made()
}

/** The break at the end of the last line begins no other one. */
private fun linesOf(text: String): List<CodeLine> = if (text.isEmpty()) emptyList() else text.removeSuffix("\n").lines().map { CodeLine(it) }

/** So many lines are seen of a long text, until somebody wants all of it. */
internal const val FOLDED = 8

/** So many letters. A paragraph is one line here, however long it is. */
private const val FOLDED_LETTERS = 600

/** The beginning of a long text. Null when all of it is short enough. */
internal fun beginning(text: String): String? {
    val lines = text.lineSequence().take(FOLDED + 1).toList()
    val some = if (lines.size > FOLDED) lines.take(FOLDED).joinToString("\n") else text
    if (some.length <= FOLDED_LETTERS) return if (some.length < text.length) some.trimEnd() + "…" else null
    // Not between the two halves of one sign.
    val end = if (some[FOLDED_LETTERS - 1].isHighSurrogate()) FOLDED_LETTERS - 1 else FOLDED_LETTERS
    return some.substring(0, end).trimEnd() + "…"
}

/** The parts of the page as the tree that they are. */
@Immutable
internal class Tree(val parts: List<io.cortexkit.alfonso.bridge.display.Part>) {
    val roots: List<Int> = parts.indices.filter { parts[it].inside == null }
    private val inside = parts.indices.filter { parts[it].inside != null }.groupBy { parts[it].inside!!.toInt() }

    fun of(at: Int): List<Int> = inside[at].orEmpty()

    /** The places of the pictures that no part shows. The core has the same key for the same picture, and each stands there once. */
    fun doesNotName(pictures: List<Picture>): List<Int> {
        val seen = parts.mapNotNullTo(HashSet<Any>()) { (it.shows as? Shows.Picture)?.name }
        return pictures.indices.filter { at -> seen.add(pictures[at].key.let { (it as? PictureKey.Checksum)?.text ?: it }) }
    }

    /** What the "Copy" of this caption takes, even when the words are folded. */
    fun copiedBy(at: Int): CopyFrom? = when (val copies = (parts[at].shows as? Shows.Caption)?.copies) {
        null -> null
        is Copies.Text -> copies.text.takeIf(String::isNotEmpty)?.let(CopyFrom::Text)
        Copies.Below -> (parts.getOrNull(at + 1)?.shows as? Shows.Source)?.source?.let { source ->
            source.written?.let(CopyFrom::Written) ?: source.text.takeIf(String::isNotEmpty)?.let(CopyFrom::Text)
        }
    }
}

internal sealed interface CopyFrom {
    data class Text(val words: String) : CopyFrom
    data class Written(val words: io.cortexkit.alfonso.bridge.words.Written) : CopyFrom
}
