package io.cortexkit.alfonso.step

import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.StepNews
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.DetailState
import io.cortexkit.alfonso.bridge.chat.Field
import io.cortexkit.alfonso.bridge.chat.File
import io.cortexkit.alfonso.bridge.chat.FileKey
import io.cortexkit.alfonso.bridge.chat.FileOpens
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.NamedFonso
import io.cortexkit.alfonso.bridge.chat.Origin
import io.cortexkit.alfonso.bridge.chat.Printing
import io.cortexkit.alfonso.bridge.chat.Remark
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.StepPage
import io.cortexkit.alfonso.bridge.chat.Tone
import io.cortexkit.alfonso.bridge.chat.Whole
import io.cortexkit.alfonso.bridge.display.ChangedLine
import io.cortexkit.alfonso.bridge.display.ChangedPlace
import io.cortexkit.alfonso.bridge.display.Changes
import io.cortexkit.alfonso.bridge.display.Fact
import io.cortexkit.alfonso.bridge.display.FileChange
import io.cortexkit.alfonso.bridge.display.Font
import io.cortexkit.alfonso.bridge.display.Gap
import io.cortexkit.alfonso.bridge.display.Group
import io.cortexkit.alfonso.bridge.display.Holds
import io.cortexkit.alfonso.bridge.display.How
import io.cortexkit.alfonso.bridge.display.Item
import io.cortexkit.alfonso.bridge.display.LineKind
import io.cortexkit.alfonso.bridge.display.Look
import io.cortexkit.alfonso.bridge.display.MatchGroup
import io.cortexkit.alfonso.bridge.display.Matches
import io.cortexkit.alfonso.bridge.display.NumberedLine
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.display.Output
import io.cortexkit.alfonso.bridge.display.PageCard
import io.cortexkit.alfonso.bridge.display.Part
import io.cortexkit.alfonso.bridge.display.Piece
import io.cortexkit.alfonso.bridge.display.Place
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Size
import io.cortexkit.alfonso.bridge.display.Source
import io.cortexkit.alfonso.bridge.display.SourceKind
import io.cortexkit.alfonso.bridge.display.State
import io.cortexkit.alfonso.bridge.display.StateKind
import io.cortexkit.alfonso.bridge.display.StateRow
import io.cortexkit.alfonso.bridge.display.Stream
import io.cortexkit.alfonso.bridge.display.Text as TextOfMaker
import io.cortexkit.alfonso.bridge.display.Tone as MakersTone
import io.cortexkit.alfonso.bridge.display.Width
import io.cortexkit.alfonso.bridge.display.Words
import io.cortexkit.alfonso.bridge.documents.Picture
import io.cortexkit.alfonso.bridge.documents.PictureKey
import io.cortexkit.alfonso.bridge.shells.End
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.TextId
import io.cortexkit.alfonso.bridge.shells.What

/** Steps in all the states that the types know, each named as its picture. */
internal object States {
    private val ask = First.Command(Samples.command.text, "~/harbour-walk", null)
    private fun output(its: Samples.Its, from: Origin = Origin.Stored, hasFailed: Boolean = false, earlier: Long = 0) = Printing(its.text, from, earlier, hasFailed, 0)
    private fun row(state: CallState = CallState.Over, failed: Boolean = false, took: String = "3.2 s") = Samples.row("Check the page size", "pdfinfo", state, took, failed = failed)

    private val short = Samples.text(2, TextId.Output, "Page size: 420 x 595 pts (A5)")
    private val error = Samples.text(2, TextId.Output, "Page size: 595 x 842 pts (A4)", "Error: expected 420 x 595")
    private val holes = Samples.text(
        2, TextId.Output,
        listOf(
            StepLine(1, "Reading 14 pages", 0, What.Plain), StepLine(2, "", 0, What.Withheld), StepLine(3, "Page 2 is fine", 0, What.Plain), StepLine(4, "", 0, What.Lost(4_200)),
            StepLine(5, "One very long line of which the end", 81_000, What.Plain), StepLine(6, "", 0, What.Plain), StepLine(7, "Done", 0, What.Plain),
        ),
    )

    val finished = Samples.shown(Samples.step(row(), ask, output(short), end = End(0, null, "exited", null)), Samples.command, short)
    val failed = Samples.shown(Samples.step(row(failed = true), ask, output(error, hasFailed = true), end = End(1, null, "exited", null)), Samples.command, error)
    val stopped = Samples.shown(Samples.step(row(CallState.Ended(Remark("Stopped", Tone.Quiet)), took = ""), ask, whole = Whole.NotStored), Samples.command)
    val behind = Samples.shown(Samples.step(row(CallState.RunsBehind, took = ""), ask, output(holes, Origin.Running, earlier = 96_000), Whole.Here), Samples.command, holes)
    /** It runs, and nothing that it was given can be read yet. */
    val unwritten = Samples.shown(Samples.step(Samples.row("berth_book", state = CallState.Runs, sign = Sign.Wrench), First.Nothing, whole = Whole.NotStored))

    /** The page of the tool is still being made. */
    val comes = Samples.shown(Samples.step(Samples.row("Read a room", took = "0.4 s", sign = Sign.Wrench), First.Nothing, page = StepPage.Comes))

    val silent = Samples.shown(Samples.step(row(CallState.Runs, took = ""), ask, whole = Whole.NotStored), Samples.command)
    val screen = Samples.shown(Samples.step(row(CallState.Runs, took = ""), ask, output(error, Origin.Screen), Whole.NotStored), Samples.command, error)
    val reading = Samples.shown(Samples.step(row(), ask, whole = Whole.Reading, size = 48_300), Samples.command)
    val unread = Samples.shown(Samples.step(row(), ask, whole = Whole.Failed, size = 48_300, isShortened = true), Samples.command)

    val read = Samples.shown(
        Samples.step(Samples.row("walk.py", "~/harbour-walk", took = "12 ms", sign = Sign.FileText), First.Read("~/harbour-walk/walk.py", 18L to 35L), output(error)), error,
    )

    private val query = Samples.text(5, TextId.Field(0), "@page")
    private val path = Samples.text(6, TextId.Field(1), "print/")
    val fields = Samples.shown(Samples.step(Samples.row("“@page”", "in print", took = "40 ms", sign = Sign.Search), First.Fields(listOf(Field("Pattern", query.text), Field("Path", path.text))), output(short)), query, path, short)

    private val raw = Samples.text(4, TextId.Arguments, "{\"berth\": 12,", " \"tide\": \"high\"}")
    val unknown = Samples.shown(Samples.step(Samples.row("berth_book", took = "0.4 s", sign = Sign.Wrench), First.Arguments(raw.text), null, isShortened = true, place = 1L to 14L), raw)

    private val plan = File("harbour-plan.pdf", "application/pdf", 1_200_000, null, null, null, null, FileOpens(FileKey.Checksum("a plan"), "harbour-plan.pdf", "application/pdf"))
    val files = Samples.shown(
        Samples.step(Samples.row("Draw the harbour", took = "6 m 02 s", sign = Sign.Wrench), First.Nothing, place = null).copy(files = listOf(plan, plan.copy(name = "notes.txt", bytes = null, opens = null))),
    )

    // ---- Pages of tools' makers ----

    private fun part(shows: Shows, inside: Long? = null, width: Width = Width.Whole) = Part(inside, width, shows)
    private fun card(row: io.cortexkit.alfonso.bridge.chat.Call, detail: DetailState, whole: Whole, vararg parts: Part): ShownStep {
        val step = Samples.step(row, ask, output(short), whole, page = StepPage.Card(PageCard(parts.toList())), detail = detail).copy(fonsos = listOf(NamedFonso("tally", "Tally")))
        return ShownStep("1 1", StepNews(1, true, step, emptyList(), listOf(FonsoId("tally") to Face("tally.png", null)), emptyList(), null, CopyIs.None)) { emptyList() }
    }

    val search = card(
        Samples.row("“@page”", "in print", took = "40 ms", sign = Sign.Search), DetailState.None, Whole.Here,
        part(Shows.Hint("In harbour-walk/print · 3 matches in 2 files")),
        part(
            Shows.Matches(
                Matches(
                    listOf(
                        MatchGroup("handout.css", "", null, null, listOf(NumberedLine(4, "@page {", listOf(0L to 5L), null), NumberedLine(31, "@page :first {", listOf(0L to 5L), null))),
                        MatchGroup("poster.css", "", null, null, listOf(NumberedLine(2, "@page { size: A2; }", listOf(0L to 5L), null))),
                    ),
                    3, 3, 0,
                ),
            ),
        ),
    )

    private fun given(name: String) = Picture(PictureKey.Checksum(name), 960L to 720L, 212_000, false)
    private fun reads(vararg pictures: String, parts: Array<Part>) =
        card(Samples.row("harbour-map.png", "~/harbour-walk/print", took = "12 ms", sign = Sign.FileText), DetailState.None, Whole.Here, *parts).let { shown ->
            val step = shown.step.copy(pictures = pictures.map(::given))
            ShownStep(shown.opening, shown.news.copy(step = step)) { emptyList() }
        }

    private val saysPicture = part(Shows.Output(Output(listOf(Stream(false, "Read image attachment (image/png, 960×720, 212 KB)", null, null, null)), 1, null, null, false)))

    /** A tool has read a picture, and its page names it nowhere. */
    val picture = reads("a map", parts = arrayOf(part(Shows.Hint("In harbour-walk/print")), saysPicture))

    /** Of two pictures the page shows one itself, and the other one has come twice. */
    val pictures = reads("a map", "a photo", "a map", parts = arrayOf(part(Shows.Picture("a photo")), saysPicture))

    private fun line(inside: Long) = part(Shows.Group(Group(false, true, Gap.Usual, Place.Center, Place.Spread, false)), inside)
    private fun strong(text: String, inside: Long, tone: MakersTone = MakersTone.Plain) = part(Shows.Text(TextOfMaker(Source(text, written = null, SourceKind.Plain, false, 0), Font.Body, Size.Usual, tone, null)), inside, Width.Own)

    /** The page of a worker's job. */
    val job = card(
        Samples.row("Reviewing the walking times", took = "6 m 00 s", sign = Sign.People), DetailState.None, Whole.Here,
        part(Shows.Group(Group(true, false, Gap.Small, Place.Start, Place.Start, false))),
        line(0), strong("State", 1, MakersTone.Quiet), part(Shows.Badge("Delivered", MakersTone.Good), 1, Width.Own), part(Shows.Divider, 0),
        line(0), strong("By", 5, MakersTone.Quiet), part(Shows.Fonso("tally"), 5, Width.Own), part(Shows.Divider, 0),
        line(0), strong("Model", 9, MakersTone.Quiet), strong("Sonnet 5.6 · Anthropic", 9), part(Shows.Divider, 0),
        line(0), strong("Changed", 13, MakersTone.Quiet), strong("2 files, +18 −6", 13),
        part(Shows.Words(Words(null, listOf(words("All times agree with the survey. One was wrong: the lower loop takes 25 minutes, not 20."))))),
        part(Shows.Opens(Opens.Work("a job"), "Open the work")),
    )

    private fun words(text: String, tone: MakersTone = MakersTone.Plain, bold: Boolean = false, code: Boolean = false) = Piece.Words(text, Look(bold, false, false, code, tone))

    /** Every part once that the two approved pages don't have. */
    val parts = card(
        Samples.row("Every part of a card", sign = Sign.Wrench), DetailState.Reading, Whole.Here,
        part(Shows.Title("Tide table", "for December")),
        part(Shows.Callout(MakersTone.Careful, "Two values are missing", "The gauge was off on Tuesday.")),
        part(Shows.Facts(listOf(Fact("Station", "Old harbour", ""), Fact("Gauge", "North quay", "gauge-0042")))),
        part(Shows.State(State(StateKind.Accepted, "Accepted", true))),
        part(Shows.Rows(listOf(StateRow("Read the gauge", "every ten minutes", State(StateKind.Ended, "Done", false), null, false), StateRow("Ask the harbour office", "", State(StateKind.Failed, "Failed", false), Opens.Question("a question"), false)), 3)),
        part(Shows.Items(listOf(Item("Monday", "2 tides", "4.1 m", MakersTone.Good), Item("Tuesday", "", "4.3 m", MakersTone.Bad)), 12, "")),
        part(Shows.Parties("tally", listOf("tally"), "Harbour", "about the tide table")),
        part(Shows.Progress(62, "Reading the table", MakersTone.Good)),
        part(Shows.Stat("tides", "56", "in four weeks", MakersTone.Plain)),
        part(Shows.Slot(2, true, Holds.Comes)), part(Shows.Slot(1, false, Holds.NotKept)), part(Shows.Slot(1, false, Holds.Parts)),
        part(Shows.Bullets), part(Shows.Bullet(null, true), 12), part(Shows.Words(Words(null, listOf(words("Read "), words("tides.csv", code = true), words(" twice", bold = true)))), 13),
        part(Shows.Source(Source((1..20).joinToString("\n") { "Line $it of a long text" }, written = null, SourceKind.Plain, true, 0))),
        part(
            Shows.Changes(
                Changes(
                    listOf(
                        FileChange(
                            "print/handout.css", "", How.Changed, 1, 1,
                            listOf(ChangedPlace("", listOf(ChangedLine(LineKind.Same, 3, 3, "@page {", emptyList()), ChangedLine(LineKind.Gone, 4, null, "  size: A4;", listOf(8L to 10L)), ChangedLine(LineKind.New, null, 4, "  size: A5;", listOf(8L to 10L))))),
                        ),
                        FileChange("print/poster.css", "print/a2.css", How.Moved, 0, 0, emptyList()),
                    ),
                    40,
                ),
            ),
        ),
        part(Shows.Output(Output(listOf(Stream(false, "first\nsecond", "last", 120, 4_000), Stream(true, "no such file", null, null, null)), 124, null, 1, false))),
    )

    val all = linkedMapOf(
        "finished" to finished, "failed" to failed, "stopped" to stopped, "behind" to behind, "silent" to silent, "screen" to screen, "reading" to reading, "unread" to unread, "unwritten" to unwritten, "read" to read, "fields" to fields,
        "unknown" to unknown, "files" to files,
    )
}
