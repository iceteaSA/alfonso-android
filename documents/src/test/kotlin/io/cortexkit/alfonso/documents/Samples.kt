package io.cortexkit.alfonso.documents

import io.cortexkit.alfonso.ui.RoundMicrophone
import io.cortexkit.alfonso.ui.SpeaksInto
import io.cortexkit.alfonso.ui.SpokenField
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.Touches
import io.cortexkit.alfonso.ui.own
import androidx.compose.runtime.Composable
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.drawable.BitmapDrawable
import android.os.ParcelFileDescriptor
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.DocumentNews
import io.cortexkit.alfonso.bridge.DocumentText
import io.cortexkit.alfonso.bridge.NoteRow
import io.cortexkit.alfonso.bridge.NotesAbout
import io.cortexkit.alfonso.bridge.NotesNews
import io.cortexkit.alfonso.bridge.Offers
import io.cortexkit.alfonso.bridge.OpenVersion
import io.cortexkit.alfonso.bridge.OpenedNotes
import io.cortexkit.alfonso.bridge.Part
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.TextIs
import io.cortexkit.alfonso.bridge.TextRows
import io.cortexkit.alfonso.bridge.TextStands
import io.cortexkit.alfonso.bridge.documents.Kind
import io.cortexkit.alfonso.bridge.documents.Line
import io.cortexkit.alfonso.bridge.documents.Marked
import io.cortexkit.alfonso.bridge.documents.Page
import io.cortexkit.alfonso.bridge.documents.Piece
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.documents.Window
import io.cortexkit.alfonso.bridge.notes.AnswerRow
import io.cortexkit.alfonso.bridge.notes.Author
import io.cortexkit.alfonso.bridge.notes.Bar
import io.cortexkit.alfonso.bridge.notes.Copy
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.notes.Earlier
import io.cortexkit.alfonso.bridge.notes.Kept
import io.cortexkit.alfonso.bridge.notes.Kind as NoteKind
import io.cortexkit.alfonso.bridge.notes.Mark
import io.cortexkit.alfonso.bridge.notes.NoteKey
import io.cortexkit.alfonso.bridge.notes.Place
import io.cortexkit.alfonso.bridge.notes.Row
import io.cortexkit.alfonso.bridge.notes.Spot
import io.cortexkit.alfonso.bridge.notes.Stands
import io.cortexkit.alfonso.bridge.notes.State as NoteState
import io.cortexkit.alfonso.bridge.notes.Takes
import io.cortexkit.alfonso.bridge.notes.Version
import io.cortexkit.alfonso.bridge.words.Align
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Ink
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText

// The invented world of the approved pictures.

internal val home = ComputerKey("home")
internal val around = AroundPaper(ComputerName("home-pc", null), "Juniper")

internal fun offers(name: String, mime: String = "text/plain", mayBeOpened: Boolean = true) = Offers(name, mime, mayBeOpened)

internal fun page(name: String?, state: State, size: Long? = 637, loaded: Long = 0, newer: Boolean = false, small: Stored? = null) =
    Page(name, home, size, loaded, small, state, newer, sourceIsGone = false, web = null)

/** The same document after its file has gone from the computer. */
internal fun Paper.withoutSource() = copy(news = news.copy(page = news.page.copy(sourceIsGone = true)))

internal fun ready(kind: Kind, line: Long? = null, growing: Boolean = false, file: Stored = Stored.Folder("a")) = State.Ready(file, kind, line, growing)

internal fun paper(page: Page, offers: Offers? = page.name?.let { offers(it) }, text: DocumentText? = null, copy: CopyIs = CopyIs.None, rows: List<TextRows> = emptyList()) =
    Paper("1 7", DocumentNews(7, true, page, null, offers, copy, text, null), rows, emptyList())

internal fun said(text: String) = StyledText(text, emptyList())
private fun item(text: String) = ListItem(null, listOf(Block.Paragraph(said(text))))

private const val UPPER = "The upper path follows the cliff garden"
internal const val RAIL = "The rail is on the harbour side"
internal const val STONE = "The stone lookout looks back over the masts"
internal const val BICYCLES = "Bicycles must be walked through the boatyard arch."
private const val RAMP = "A ramp of 8 m with a rail leads down to the landing stage, wide enough for prams and wheelchairs. $RAIL."

/** Each block is one text, but for the list: its two items are the texts 0 and 1 of block 3. */
internal fun handout(upper: String = "$UPPER above the harbour."): List<Block> = listOf(
    Block.Heading(1, said("Harbour Walk")),
    Block.Paragraph(said("A gentle loop round the old harbour, with boats and sea air.")),
    Block.Heading(2, said("Two ways round")),
    Block.List(null, listOf(item("The lower quay path runs beside the water."), item(upper))),
    Block.Heading(2, said("Ramp and rail")),
    Block.Paragraph(said(RAMP)),
    Block.Heading(2, said("Lookout and opening hours")),
    Block.Paragraph(said("$STONE towards the headland. The gate opens from 8:00 to 20:00 from April to October, and from 9:00 to 16:30 in winter.")),
)

internal fun markdown(blocks: List<Block> = handout(), newer: Boolean = false, growing: Boolean = false) = paper(
    page("handout.md", ready(Kind.Markdown, growing = growing), newer = newer), text = DocumentText(3, TextStands.Blocks(blocks.size.toLong()), emptyList(), emptyList()),
    rows = listOf(TextRows.Blocks(0, blocks)),
)

/** The lines of picture 51, with their colors as the core gives them. */
internal val code: List<Pair<String, List<Styled>>> = run {
    fun ink(ink: Ink, from: Int, until: Int) = Styled(Span(from.toLong(), until.toLong()), Style.Ink(ink))
    listOf(
        "import math" to listOf(ink(Ink.Keyword, 0, 6)),
        "from tides import high_water" to listOf(ink(Ink.Keyword, 0, 4), ink(Ink.Keyword, 11, 17)),
        "" to emptyList(),
        "# Metres of quay that stay dry at high water." to listOf(ink(Ink.Comment, 0, 45)),
        "DRY_QUAY = 412.5" to listOf(ink(Ink.Number, 11, 16)),
        "" to emptyList(),
        "def dry_until(day, quay=DRY_QUAY):" to listOf(ink(Ink.Keyword, 0, 3), ink(Ink.Function, 4, 13)),
        "\thigh = high_water(day, station=\"old-harbour\")" to listOf(ink(Ink.Function, 8, 18), ink(Ink.String, 32, 45)),
        "\treturn high - math.floor(quay / 100)" to listOf(ink(Ink.Keyword, 1, 7), ink(Ink.Function, 20, 25)),
        "" to emptyList(),
        "print(dry_until(\"2026-12-23\"))" to listOf(ink(Ink.Function, 0, 5), ink(Ink.String, 16, 28)),
    )
}

/** @param first the number of the first line that has come. */
internal fun lines(
    name: String, texts: List<String>, count: Long = texts.size.toLong(), first: Long = 1, section: Part = Part(1, count + 1), line: Long? = null, kind: Kind = Kind.Text, size: Long = 2_048,
    inks: List<io.cortexkit.alfonso.bridge.TextColors.Lines> = emptyList(), missing: Long = 0,
): Paper {
    val window = Window(texts.mapIndexed { at, one -> Line(first + at, one, if (at == 0) missing else 0, Part(0, 0)) }, first > 1, first + texts.size <= count)
    return paper(
        page(name, ready(kind, line), size), text = DocumentText(3, TextStands.Lines(count, section, line, false), emptyList(), emptyList()), rows = listOf(TextRows.Lines(window)),
    ).copy(inks = inks)
}

internal fun script(line: Long? = null) = lines(
    "tide_table.py", code.map { it.first }, line = line,
    inks = listOf(io.cortexkit.alfonso.bridge.TextColors.Lines(1, code.map { io.cortexkit.alfonso.bridge.LineColors(it.second) })),
)

// ---- Notes ----

internal fun key(name: String) = NoteKey(name)
internal val open = Mark(NoteState.Open, null, null, null)
internal const val AT = 1_798_032_000_000L

internal fun note(
    name: String, kind: NoteKind, text: String, quote: String?, stands: Stands = Stands.Sent, place: Spot = Spot.At(Place(1, 1)), answers: List<AnswerRow> = emptyList(), wording: String? = null,
    isNew: Boolean = false, mark: Mark = open, author: Author = Author.Person,
) = Row(
    key(name), kind, author, stands, place, quote, text, wording, 0, AT.takeIf { stands == Stands.Sent }, answers, mark, null, null, false, isNew, false,
    canAnswer = stands == Stands.Sent, canMark = stands == Stands.Sent, before = null,
)

internal fun answer(text: String, at: Long = AT + 360_000, isNew: Boolean = false) = AnswerRow(null, Author.Fonso(null), Stands.Sent, text, 0, at, null, isNew)

private fun tint(block: Long, text: Long, from: Int, words: String) = listOf(Marked(Piece(block, text), Span(from.toLong(), (from + words.length).toLong())))

internal val upperNote = NoteRow(note("one", NoteKind.Comment, "Say that the upper path has no steps.", UPPER, Stands.Draft), tint(3, 1, 0, UPPER))
internal val railNote = NoteRow(
    note(
        "two", NoteKind.Comment, "Is the rail on the right side?", RAIL,
        answers = listOf(answer("Walking down towards the water it is on your left: the harbour side is the left side of the ramp.")),
    ),
    tint(5, 0, RAMP.indexOf(RAIL), RAIL),
)
internal val stoneNote = NoteRow(note("three", NoteKind.Change, "Name what you can see from it.", STONE), tint(7, 0, 0, STONE))
internal val goneNote = NoteRow(note("four", NoteKind.Comment, "Visitors asked if they can cycle through here.", BICYCLES, place = Spot.NotInThisVersion), emptyList())
internal val none = Count(0, 0, 0)

internal fun bar(rows: List<NoteRow>, toSend: Count = Count(rows.count { it.row.stands == Stands.Draft }.toLong(), 0, 0)) = Bar(
    rows.size.toLong(), rows.count { it.row.stands == Stands.Sent && it.row.mark.state == NoteState.Open }.toLong(), rows.sumOf { row -> row.row.answers.count { it.isNew } }.toLong(), none, toSend, none,
    null, null, false,
)

internal val about = NotesAbout(TextIs.Shown("v2"), Takes.Notes, Earlier.Known, Kept.Yes, null, null, null, null)

internal fun notes(
    rows: List<NoteRow> = listOf(upperNote, railNote, stoneNote, goneNote), bar: Bar = bar(rows), about: NotesAbout = io.cortexkit.alfonso.documents.about, versions: List<Version> = emptyList(),
    open: OpenVersion? = null, opened: OpenedNotes = OpenedNotes.Looking,
) = Notes("1 8", NotesNews(8, true, opened, about, bar, null, emptyList(), null), rows, versions, open)

internal val kept = Copy.Stored("art_1", "00", 600)

/** Two earlier versions, of which the computer has kept only the newer one. */
internal val versions = listOf(Version(2, "v1", AT, kept, emptyList()), Version(1, "v0", 1_797_959_760_000L, Copy.TooLarge, emptyList()))

// ---- Files ----

/** Files that are there at once, or not. */
internal class SampleFiles(private val picture: PaperFiles.Drawn = PaperFiles.Drawn.Gone) : PaperFiles {
    val gone = ArrayList<Stored>()

    override fun open(file: Stored): ParcelFileDescriptor? = null
    override fun picture(file: Stored, most: Int) = picture
    override fun video(): PaperFiles.Bytes? = null
    override fun isGone(file: Stored) {
        gone += file
    }
}

/** A harbour of three colors. */
internal fun harbour(width: Int = 800, height: Int = 600) = PaperFiles.Drawn.Here(
    BitmapDrawable(null, Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888).also {
        val canvas = Canvas(it)
        val paint = Paint()
        paint.color = 0xffcfe3ec.toInt()
        canvas.drawRect(0f, 0f, width.toFloat(), height * 0.5f, paint)
        paint.color = 0xff3b7ea6.toInt()
        canvas.drawRect(0f, height * 0.5f, width.toFloat(), height.toFloat(), paint)
        paint.color = 0xffc4632f.toInt()
        canvas.drawRect(width * 0.3f, height * 0.42f, width * 0.6f, height * 0.6f, paint)
    }),
)

internal fun table() = paper(
    page("table.txt", ready(Kind.Text, file = Stored.Memory), 1_200),
    text = DocumentText(3, TextStands.Table(listOf(Align.Unset, Align.Right), listOf(said("Day"), said("High water")), 40), emptyList(), emptyList()),
    rows = listOf(TextRows.Table(0, List(40) { io.cortexkit.alfonso.bridge.words.TableRow(listOf(said("${it + 1} December"), said("${6 + it % 12}:${10 + it}"))) })),
)

internal fun webSource() = lines("harbour-map.html", listOf("<!doctype html>", "<title>Harbour map</title>", "<h1>Harbour Walk</h1>")).let {
    val web = io.cortexkit.alfonso.bridge.documents.Web(io.cortexkit.alfonso.bridge.documents.Form.Page, io.cortexkit.alfonso.bridge.documents.WebState.NotAsked)
    it.copy(news = it.news.copy(page = it.news.page.copy(web = web)))
}

/** Until everything is measured, which other threads do. A page that is looked at before has nothing to show. */
@OptIn(androidx.compose.ui.test.ExperimentalTestApi::class)
internal fun androidx.compose.ui.test.AndroidComposeUiTest<androidx.activity.ComponentActivity>.comes(words: String? = null) {
    if (words != null) waitUntil(timeoutMillis = 10_000) { onAllNodes(androidx.compose.ui.test.hasText(words, substring = true)).fetchSemanticsNodes().isNotEmpty() }
    repeat(5) {
        Thread.sleep(100)
        waitForIdle()
    }
}

internal const val TITLE = "Harbour Walk"

/**
 * A button at every field that the page asks for, and nothing behind it.
 *
 * @property waiting for these something was said that isn't text yet.
 */
internal class Microphones<F>(private val waiting: Set<F> = emptySet()) : SpokenFields<F> {
    val asked = LinkedHashSet<F>()

    override fun waits(field: F) = field in waiting

    @Composable
    override fun into(field: F): SpeaksInto {
        asked += field
        return OneMicrophone
    }
}

private object OneMicrophone : SpeaksInto {
    override val stands = false
    override val hasButton = true
    override fun takesLetters(number: Long) = true

    @Composable
    override fun Instead() = Unit

    @Composable
    override fun Button(field: SpokenField, isFree: Boolean) {
        if (isFree) RoundMicrophone(own("Dictate text in this field"), {}, NoTouches)
    }

    @Composable
    override fun Below() = Unit
}

private object NoTouches : Touches {
    override fun down(width: Int, height: Int, at: Long) = Unit
    override fun move(x: Float, y: Float, at: Long) = Unit
    override fun up(x: Float, y: Float, at: Long) = Unit
    override fun takenAway(at: Long) = Unit
}
