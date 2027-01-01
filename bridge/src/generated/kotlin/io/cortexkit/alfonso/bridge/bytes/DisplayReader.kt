// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.display.Below as BelowOfDisplay
import io.cortexkit.alfonso.bridge.display.CallFile as CallFileOfDisplay
import io.cortexkit.alfonso.bridge.display.ChangedLine as ChangedLineOfDisplay
import io.cortexkit.alfonso.bridge.display.ChangedPlace as ChangedPlaceOfDisplay
import io.cortexkit.alfonso.bridge.display.Changes as ChangesOfDisplay
import io.cortexkit.alfonso.bridge.display.Column as ColumnOfDisplay
import io.cortexkit.alfonso.bridge.display.Copies as CopiesOfDisplay
import io.cortexkit.alfonso.bridge.display.Fact as FactOfDisplay
import io.cortexkit.alfonso.bridge.display.FileChange as FileChangeOfDisplay
import io.cortexkit.alfonso.bridge.display.Font as FontOfDisplay
import io.cortexkit.alfonso.bridge.display.Form as FormOfDisplay
import io.cortexkit.alfonso.bridge.display.Gap as GapOfDisplay
import io.cortexkit.alfonso.bridge.display.Group as GroupOfDisplay
import io.cortexkit.alfonso.bridge.display.Header as HeaderOfDisplay
import io.cortexkit.alfonso.bridge.display.Holds as HoldsOfDisplay
import io.cortexkit.alfonso.bridge.display.How as HowOfDisplay
import io.cortexkit.alfonso.bridge.display.InFile as InFileOfDisplay
import io.cortexkit.alfonso.bridge.display.Item as ItemOfDisplay
import io.cortexkit.alfonso.bridge.display.LineKind as LineKindOfDisplay
import io.cortexkit.alfonso.bridge.display.Lines as LinesOfDisplay
import io.cortexkit.alfonso.bridge.display.Look as LookOfDisplay
import io.cortexkit.alfonso.bridge.display.MatchGroup as MatchGroupOfDisplay
import io.cortexkit.alfonso.bridge.display.Matches as MatchesOfDisplay
import io.cortexkit.alfonso.bridge.display.NumberedLine as NumberedLineOfDisplay
import io.cortexkit.alfonso.bridge.display.Opens as OpensOfDisplay
import io.cortexkit.alfonso.bridge.display.Output as OutputOfDisplay
import io.cortexkit.alfonso.bridge.display.PageCard as PageCardOfDisplay
import io.cortexkit.alfonso.bridge.display.Part as PartOfDisplay
import io.cortexkit.alfonso.bridge.display.Piece as PieceOfDisplay
import io.cortexkit.alfonso.bridge.display.Place as PlaceOfDisplay
import io.cortexkit.alfonso.bridge.display.RowCard as RowCardOfDisplay
import io.cortexkit.alfonso.bridge.display.RowEnd as RowEndOfDisplay
import io.cortexkit.alfonso.bridge.display.Shows as ShowsOfDisplay
import io.cortexkit.alfonso.bridge.display.Size as SizeOfDisplay
import io.cortexkit.alfonso.bridge.display.Source as SourceOfDisplay
import io.cortexkit.alfonso.bridge.display.SourceKind as SourceKindOfDisplay
import io.cortexkit.alfonso.bridge.display.Spot as SpotOfDisplay
import io.cortexkit.alfonso.bridge.display.State as StateOfDisplay
import io.cortexkit.alfonso.bridge.display.StateKind as StateKindOfDisplay
import io.cortexkit.alfonso.bridge.display.StateRow as StateRowOfDisplay
import io.cortexkit.alfonso.bridge.display.Stream as StreamOfDisplay
import io.cortexkit.alfonso.bridge.display.Table as TableOfDisplay
import io.cortexkit.alfonso.bridge.display.Text as TextOfDisplay
import io.cortexkit.alfonso.bridge.display.Tone as ToneOfDisplay
import io.cortexkit.alfonso.bridge.display.ToolSign as ToolSignOfDisplay
import io.cortexkit.alfonso.bridge.display.Width as WidthOfDisplay
import io.cortexkit.alfonso.bridge.display.Words as WordsOfDisplay
import io.cortexkit.alfonso.bridge.flat.CardRow as FlatCardRow
import io.cortexkit.alfonso.bridge.flat.InDisplayBelow as FlatInDisplayBelow
import io.cortexkit.alfonso.bridge.flat.InDisplayBelowVariant as FlatInDisplayBelowVariant
import io.cortexkit.alfonso.bridge.flat.InDisplayCallFile as FlatInDisplayCallFile
import io.cortexkit.alfonso.bridge.flat.InDisplayChangedLine as FlatInDisplayChangedLine
import io.cortexkit.alfonso.bridge.flat.InDisplayChangedPlace as FlatInDisplayChangedPlace
import io.cortexkit.alfonso.bridge.flat.InDisplayChanges as FlatInDisplayChanges
import io.cortexkit.alfonso.bridge.flat.InDisplayColumn as FlatInDisplayColumn
import io.cortexkit.alfonso.bridge.flat.InDisplayCopies as FlatInDisplayCopies
import io.cortexkit.alfonso.bridge.flat.InDisplayCopiesVariant as FlatInDisplayCopiesVariant
import io.cortexkit.alfonso.bridge.flat.InDisplayFact as FlatInDisplayFact
import io.cortexkit.alfonso.bridge.flat.InDisplayFileChange as FlatInDisplayFileChange
import io.cortexkit.alfonso.bridge.flat.InDisplayForm as FlatInDisplayForm
import io.cortexkit.alfonso.bridge.flat.InDisplayGroup as FlatInDisplayGroup
import io.cortexkit.alfonso.bridge.flat.InDisplayHeader as FlatInDisplayHeader
import io.cortexkit.alfonso.bridge.flat.InDisplayInFile as FlatInDisplayInFile
import io.cortexkit.alfonso.bridge.flat.InDisplayItem as FlatInDisplayItem
import io.cortexkit.alfonso.bridge.flat.InDisplayLines as FlatInDisplayLines
import io.cortexkit.alfonso.bridge.flat.InDisplayLook as FlatInDisplayLook
import io.cortexkit.alfonso.bridge.flat.InDisplayMatchGroup as FlatInDisplayMatchGroup
import io.cortexkit.alfonso.bridge.flat.InDisplayMatches as FlatInDisplayMatches
import io.cortexkit.alfonso.bridge.flat.InDisplayNumberedLine as FlatInDisplayNumberedLine
import io.cortexkit.alfonso.bridge.flat.InDisplayOpens as FlatInDisplayOpens
import io.cortexkit.alfonso.bridge.flat.InDisplayOpensVariant as FlatInDisplayOpensVariant
import io.cortexkit.alfonso.bridge.flat.InDisplayOutput as FlatInDisplayOutput
import io.cortexkit.alfonso.bridge.flat.InDisplayPageCard as FlatInDisplayPageCard
import io.cortexkit.alfonso.bridge.flat.InDisplayPart as FlatInDisplayPart
import io.cortexkit.alfonso.bridge.flat.InDisplayPiece as FlatInDisplayPiece
import io.cortexkit.alfonso.bridge.flat.InDisplayPieceVariant as FlatInDisplayPieceVariant
import io.cortexkit.alfonso.bridge.flat.InDisplayRowCard as FlatInDisplayRowCard
import io.cortexkit.alfonso.bridge.flat.InDisplayRowEnd as FlatInDisplayRowEnd
import io.cortexkit.alfonso.bridge.flat.InDisplayShows as FlatInDisplayShows
import io.cortexkit.alfonso.bridge.flat.InDisplayShowsVariant as FlatInDisplayShowsVariant
import io.cortexkit.alfonso.bridge.flat.InDisplaySource as FlatInDisplaySource
import io.cortexkit.alfonso.bridge.flat.InDisplaySourceKind as FlatInDisplaySourceKind
import io.cortexkit.alfonso.bridge.flat.InDisplaySourceKindVariant as FlatInDisplaySourceKindVariant
import io.cortexkit.alfonso.bridge.flat.InDisplaySpot as FlatInDisplaySpot
import io.cortexkit.alfonso.bridge.flat.InDisplayState as FlatInDisplayState
import io.cortexkit.alfonso.bridge.flat.InDisplayStateRow as FlatInDisplayStateRow
import io.cortexkit.alfonso.bridge.flat.InDisplayStream as FlatInDisplayStream
import io.cortexkit.alfonso.bridge.flat.InDisplayTable as FlatInDisplayTable
import io.cortexkit.alfonso.bridge.flat.InDisplayText as FlatInDisplayText
import io.cortexkit.alfonso.bridge.flat.InDisplayWidth as FlatInDisplayWidth
import io.cortexkit.alfonso.bridge.flat.InDisplayWidthVariant as FlatInDisplayWidthVariant
import io.cortexkit.alfonso.bridge.flat.InDisplayWords as FlatInDisplayWords
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DisplayReader(private val all: DownReader) {
    private val inDisplayChangedLineMarks = FlatPairOfU32AndU32()
    private val inDisplayChangedPlaceLines = FlatInDisplayChangedLine()
    private val inDisplayChangesFiles = FlatInDisplayFileChange()
    private val inDisplayFileChangePlaces = FlatInDisplayChangedPlace()
    private val inDisplayFormBelow = FlatInDisplayBelow()
    private val inDisplayLinesLines = FlatInDisplayNumberedLine()
    private val inDisplayMatchGroupFile = FlatInDisplayInFile()
    private val inDisplayMatchGroupLines = FlatInDisplayNumberedLine()
    private val inDisplayMatchGroupOpens = FlatInDisplayOpens()
    private val inDisplayMatchesGroups = FlatInDisplayMatchGroup()
    private val inDisplayNumberedLineMarks = FlatPairOfU32AndU32()
    private val inDisplayNumberedLineSpot = FlatInDisplaySpot()
    private val inDisplayOpensFileFile = FlatInDisplayCallFile()
    private val inDisplayOpensFileSpot = FlatInDisplaySpot()
    private val inDisplayOutputStreams = FlatInDisplayStream()
    private val inDisplayPageCardParts = FlatInDisplayPart()
    private val inDisplayPartShows = FlatInDisplayShows()
    private val inDisplayPartWidth = FlatInDisplayWidth()
    private val inDisplayPieceOpensOpens = FlatInDisplayOpens()
    private val inDisplayPieceWordsLook = FlatInDisplayLook()
    private val inDisplayRowCardBelow = FlatInDisplayPart()
    private val inDisplayRowCardEnd = FlatInDisplayRowEnd()
    private val inDisplayRowEndParts = FlatInDisplayPart()
    private val inDisplayRowEndWidth = FlatInDisplayWidth()
    private val inDisplayShowsCaptionCopies = FlatInDisplayCopies()
    private val inDisplayShowsChangesChanges = FlatInDisplayChanges()
    private val inDisplayShowsFactsFactsFacts = FlatInDisplayFact()
    private val inDisplayShowsGroupGroup = FlatInDisplayGroup()
    private val inDisplayShowsHeaderHeader = FlatInDisplayHeader()
    private val inDisplayShowsItemsItems = FlatInDisplayItem()
    private val inDisplayShowsLinesLinesLines = FlatInDisplayLines()
    private val inDisplayShowsMatchesMatches = FlatInDisplayMatches()
    private val inDisplayShowsOpensOpens = FlatInDisplayOpens()
    private val inDisplayShowsOutputOutput = FlatInDisplayOutput()
    private val inDisplayShowsRowsRows = FlatInDisplayStateRow()
    private val inDisplayShowsSourceSource = FlatInDisplaySource()
    private val inDisplayShowsStateState = FlatInDisplayState()
    private val inDisplayShowsTableTable = FlatInDisplayTable()
    private val inDisplayShowsTextTextText = FlatInDisplayText()
    private val inDisplayShowsWordsWords = FlatInDisplayWords()
    private val inDisplaySourceKind = FlatInDisplaySourceKind()
    private val inDisplaySourceWritten = FlatInWordsWritten()
    private val inDisplayStateRowOpens = FlatInDisplayOpens()
    private val inDisplayStateRowState = FlatInDisplayState()
    private val inDisplayTableColumns = FlatInDisplayColumn()
    private val inDisplayTableRows = FlatCardRow()
    private val inDisplayTextSource = FlatInDisplaySource()
    private val inDisplayWordsPieces = FlatInDisplayPiece()

    fun inDisplayForm(from: FlatInDisplayForm): FormOfDisplay = FormOfDisplay(
        below = inDisplayBelow(from.below(inDisplayFormBelow)),
    )

    fun inDisplayBelow(from: FlatInDisplayBelow): BelowOfDisplay = when (val variant = from.variant()) {
        FlatInDisplayBelowVariant.Nothing -> BelowOfDisplay.Nothing
        FlatInDisplayBelowVariant.Lines -> BelowOfDisplay.Lines(count = from.count())
        FlatInDisplayBelowVariant.Code -> BelowOfDisplay.Code(lines = from.lines())
        else -> throw BadBytes("BelowOfDisplay $variant")
    }

    fun inDisplayRowCard(from: FlatInDisplayRowCard): RowCardOfDisplay = RowCardOfDisplay(
        sign = inDisplayToolSign(from.sign()),
        title = from.title(),
        detail = from.detail(),
        cutMiddle = from.cutMiddle(),
        failed = from.failed(),
        end = from.end(inDisplayRowCardEnd)?.let { inDisplayRowEnd(it) },
        below = if (from.belowVector() == null) null else list(from.belowLength()) { inDisplayPart(from.below(inDisplayRowCardBelow, it)) },
    )

    fun inDisplayToolSign(number: Int): ToolSignOfDisplay = ToolSignOfDisplay.entries[number]

    fun inDisplayRowEnd(from: FlatInDisplayRowEnd): RowEndOfDisplay = RowEndOfDisplay(
        width = inDisplayWidth(from.width(inDisplayRowEndWidth)),
        parts = list(from.partsLength()) { inDisplayPart(from.parts(inDisplayRowEndParts, it)) },
    )

    fun inDisplayWidth(from: FlatInDisplayWidth): WidthOfDisplay = when (val variant = from.variant()) {
        FlatInDisplayWidthVariant.Whole -> WidthOfDisplay.Whole
        FlatInDisplayWidthVariant.Own -> WidthOfDisplay.Own
        FlatInDisplayWidthVariant.Digits -> WidthOfDisplay.Digits(count = from.count())
        FlatInDisplayWidthVariant.Share -> WidthOfDisplay.Share
        else -> throw BadBytes("WidthOfDisplay $variant")
    }

    fun inDisplayPart(from: FlatInDisplayPart): PartOfDisplay = PartOfDisplay(
        inside = if (from.hasInside()) from.inside() else null,
        width = inDisplayWidth(from.width(inDisplayPartWidth)),
        shows = inDisplayShows(from.shows(inDisplayPartShows)),
    )

    fun inDisplayShows(from: FlatInDisplayShows): ShowsOfDisplay = when (val variant = from.variant()) {
        FlatInDisplayShowsVariant.Slot -> ShowsOfDisplay.Slot(
            lines = from.lines(),
            code = from.code(),
            holds = inDisplayHolds(from.holds()),
        )
        FlatInDisplayShowsVariant.Group -> ShowsOfDisplay.Group(group = inDisplayGroup(from.group(inDisplayShowsGroupGroup)))
        FlatInDisplayShowsVariant.Header -> ShowsOfDisplay.Header(header = inDisplayHeader(from.header(inDisplayShowsHeaderHeader)))
        FlatInDisplayShowsVariant.Caption -> ShowsOfDisplay.Caption(
            label = from.label(),
            facts = list(from.factsLength()) { from.facts(it) },
            copies = from.copies(inDisplayShowsCaptionCopies)?.let { inDisplayCopies(it) },
        )
        FlatInDisplayShowsVariant.Title -> ShowsOfDisplay.Title(title = from.title(), detail = from.detail())
        FlatInDisplayShowsVariant.Callout -> ShowsOfDisplay.Callout(
            tone = inDisplayTone(from.tone()),
            title = from.title(),
            text = from.text(),
        )
        FlatInDisplayShowsVariant.Text -> ShowsOfDisplay.Text(text = inDisplayText(from.textText(inDisplayShowsTextTextText)))
        FlatInDisplayShowsVariant.Words -> ShowsOfDisplay.Words(words = inDisplayWords(from.words(inDisplayShowsWordsWords)))
        FlatInDisplayShowsVariant.Quote -> ShowsOfDisplay.Quote
        FlatInDisplayShowsVariant.Bullets -> ShowsOfDisplay.Bullets
        FlatInDisplayShowsVariant.Bullet -> ShowsOfDisplay.Bullet(
            number = if (from.hasNumber()) from.number() else null,
            done = if (from.hasDone()) from.done() else null,
        )
        FlatInDisplayShowsVariant.Badge -> ShowsOfDisplay.Badge(text = from.text(), tone = inDisplayTone(from.tone()))
        FlatInDisplayShowsVariant.Code -> ShowsOfDisplay.Code(text = from.text())
        FlatInDisplayShowsVariant.Stat -> ShowsOfDisplay.Stat(
            label = from.label(),
            value = from.value(),
            caption = from.caption(),
            tone = inDisplayTone(from.tone()),
        )
        FlatInDisplayShowsVariant.Progress -> ShowsOfDisplay.Progress(
            value = if (from.hasProgressValue()) from.progressValue() else null,
            label = from.label(),
            tone = inDisplayTone(from.tone()),
        )
        FlatInDisplayShowsVariant.Divider -> ShowsOfDisplay.Divider
        FlatInDisplayShowsVariant.Fonso -> ShowsOfDisplay.Fonso(id = from.id())
        FlatInDisplayShowsVariant.Model -> ShowsOfDisplay.Model(id = from.id())
        FlatInDisplayShowsVariant.Elapsed -> ShowsOfDisplay.Elapsed(
            began = from.began(),
            ended = if (from.hasEnded()) from.ended() else null,
        )
        FlatInDisplayShowsVariant.Table -> ShowsOfDisplay.Table(table = inDisplayTable(from.table(inDisplayShowsTableTable)))
        FlatInDisplayShowsVariant.Items -> ShowsOfDisplay.Items(
            items = list(from.itemsLength()) { inDisplayItem(from.items(inDisplayShowsItemsItems, it)) },
            leftOut = from.leftOut(),
            empty = from.empty(),
        )
        FlatInDisplayShowsVariant.Source -> ShowsOfDisplay.Source(source = inDisplaySource(from.source(inDisplayShowsSourceSource)))
        FlatInDisplayShowsVariant.Changes -> ShowsOfDisplay.Changes(
            changes = inDisplayChanges(from.changes(inDisplayShowsChangesChanges)),
        )
        FlatInDisplayShowsVariant.Lines -> ShowsOfDisplay.Lines(
            lines = inDisplayLines(from.linesLines(inDisplayShowsLinesLinesLines)),
        )
        FlatInDisplayShowsVariant.Matches -> ShowsOfDisplay.Matches(
            matches = inDisplayMatches(from.matches(inDisplayShowsMatchesMatches)),
        )
        FlatInDisplayShowsVariant.Output -> ShowsOfDisplay.Output(output = inDisplayOutput(from.output(inDisplayShowsOutputOutput)))
        FlatInDisplayShowsVariant.Printing -> ShowsOfDisplay.Printing(task = from.task())
        FlatInDisplayShowsVariant.Picture -> ShowsOfDisplay.Picture(name = from.name())
        FlatInDisplayShowsVariant.Opens -> ShowsOfDisplay.Opens(
            opens = inDisplayOpens(from.opens(inDisplayShowsOpensOpens)),
            label = from.label(),
        )
        FlatInDisplayShowsVariant.Facts -> ShowsOfDisplay.Facts(
            facts = list(from.factsFactsLength()) { inDisplayFact(from.factsFacts(inDisplayShowsFactsFactsFacts, it)) },
        )
        FlatInDisplayShowsVariant.State -> ShowsOfDisplay.State(state = inDisplayState(from.state(inDisplayShowsStateState)))
        FlatInDisplayShowsVariant.Hint -> ShowsOfDisplay.Hint(text = from.text())
        FlatInDisplayShowsVariant.Rows -> ShowsOfDisplay.Rows(
            rows = list(from.rowsLength()) { inDisplayStateRow(from.rows(inDisplayShowsRowsRows, it)) },
            leftOut = from.leftOut(),
        )
        FlatInDisplayShowsVariant.Parties -> ShowsOfDisplay.Parties(
            from = from.from(),
            to = list(from.toLength()) { from.to(it) },
            room = from.room(),
            note = from.note(),
        )
        else -> throw BadBytes("ShowsOfDisplay $variant")
    }

    fun inDisplayHolds(number: Int): HoldsOfDisplay = HoldsOfDisplay.entries[number]

    fun inDisplayGroup(from: FlatInDisplayGroup): GroupOfDisplay = GroupOfDisplay(
        card = from.card(),
        beside = from.beside(),
        gap = inDisplayGap(from.gap()),
        align = inDisplayPlace(from.align()),
        justify = inDisplayPlace(from.justify()),
        wraps = from.wraps(),
    )

    fun inDisplayGap(number: Int): GapOfDisplay = GapOfDisplay.entries[number]

    fun inDisplayPlace(number: Int): PlaceOfDisplay = PlaceOfDisplay.entries[number]

    fun inDisplayHeader(from: FlatInDisplayHeader): HeaderOfDisplay = HeaderOfDisplay(
        sign = inDisplayToolSign(from.sign()),
        title = from.title(),
        detail = from.detail(),
        cutMiddle = from.cutMiddle(),
        failed = from.failed(),
    )

    fun inDisplayCopies(from: FlatInDisplayCopies): CopiesOfDisplay = when (val variant = from.variant()) {
        FlatInDisplayCopiesVariant.Below -> CopiesOfDisplay.Below
        FlatInDisplayCopiesVariant.Text -> CopiesOfDisplay.Text(text = from.text())
        else -> throw BadBytes("CopiesOfDisplay $variant")
    }

    fun inDisplayTone(number: Int): ToneOfDisplay = ToneOfDisplay.entries[number]

    fun inDisplayText(from: FlatInDisplayText): TextOfDisplay = TextOfDisplay(
        source = inDisplaySource(from.source(inDisplayTextSource)),
        font = inDisplayFont(from.font()),
        size = inDisplaySize(from.size()),
        tone = inDisplayTone(from.tone()),
        mostLines = if (from.hasMostLines()) from.mostLines() else null,
    )

    fun inDisplaySource(from: FlatInDisplaySource): SourceOfDisplay = SourceOfDisplay(
        text = from.text(),
        written = from.written(inDisplaySourceWritten)?.let { all.words.inWordsWritten(it) },
        kind = inDisplaySourceKind(from.kind(inDisplaySourceKind)),
        folds = from.folds(),
        leftOut = from.leftOut(),
    )

    fun inDisplaySourceKind(from: FlatInDisplaySourceKind): SourceKindOfDisplay = when (val variant = from.variant()) {
        FlatInDisplaySourceKindVariant.Plain -> SourceKindOfDisplay.Plain
        FlatInDisplaySourceKindVariant.Markdown -> SourceKindOfDisplay.Markdown
        FlatInDisplaySourceKindVariant.Inline -> SourceKindOfDisplay.Inline
        FlatInDisplaySourceKindVariant.Code -> SourceKindOfDisplay.Code(language = from.language())
        FlatInDisplaySourceKindVariant.File -> SourceKindOfDisplay.File(path = from.path())
        else -> throw BadBytes("SourceKindOfDisplay $variant")
    }

    fun inDisplayFont(number: Int): FontOfDisplay = FontOfDisplay.entries[number]

    fun inDisplaySize(number: Int): SizeOfDisplay = SizeOfDisplay.entries[number]

    fun inDisplayWords(from: FlatInDisplayWords): WordsOfDisplay = WordsOfDisplay(
        heading = if (from.hasHeading()) from.heading() else null,
        pieces = list(from.piecesLength()) { inDisplayPiece(from.pieces(inDisplayWordsPieces, it)) },
    )

    fun inDisplayPiece(from: FlatInDisplayPiece): PieceOfDisplay = when (val variant = from.variant()) {
        FlatInDisplayPieceVariant.Words -> PieceOfDisplay.Words(
            text = from.text(),
            look = inDisplayLook(from.look(inDisplayPieceWordsLook)),
        )
        FlatInDisplayPieceVariant.Badge -> PieceOfDisplay.Badge(text = from.text(), tone = inDisplayTone(from.tone()))
        FlatInDisplayPieceVariant.Fonso -> PieceOfDisplay.Fonso(id = from.id())
        FlatInDisplayPieceVariant.Model -> PieceOfDisplay.Model(id = from.id())
        FlatInDisplayPieceVariant.Elapsed -> PieceOfDisplay.Elapsed(
            began = from.began(),
            ended = if (from.hasEnded()) from.ended() else null,
        )
        FlatInDisplayPieceVariant.Opens -> PieceOfDisplay.Opens(
            opens = inDisplayOpens(from.opens(inDisplayPieceOpensOpens)),
            label = from.label(),
        )
        else -> throw BadBytes("PieceOfDisplay $variant")
    }

    fun inDisplayLook(from: FlatInDisplayLook): LookOfDisplay = LookOfDisplay(
        bold = from.bold(),
        slanted = from.slanted(),
        struck = from.struck(),
        code = from.code(),
        tone = inDisplayTone(from.tone()),
    )

    fun inDisplayOpens(from: FlatInDisplayOpens): OpensOfDisplay = when (val variant = from.variant()) {
        FlatInDisplayOpensVariant.Question -> OpensOfDisplay.Question(id = from.id())
        FlatInDisplayOpensVariant.Artifact -> OpensOfDisplay.Artifact(id = from.id())
        FlatInDisplayOpensVariant.Work -> OpensOfDisplay.Work(id = from.id())
        FlatInDisplayOpensVariant.Fonso -> OpensOfDisplay.Fonso(id = from.id())
        FlatInDisplayOpensVariant.Shell -> OpensOfDisplay.Shell(id = from.id())
        FlatInDisplayOpensVariant.File -> OpensOfDisplay.File(
            file = inDisplayCallFile(from.file(inDisplayOpensFileFile)),
            spot = from.spot(inDisplayOpensFileSpot)?.let { inDisplaySpot(it) },
        )
        else -> throw BadBytes("OpensOfDisplay $variant")
    }

    fun inDisplayCallFile(from: FlatInDisplayCallFile): CallFileOfDisplay = CallFileOfDisplay(
        path = from.path(),
        computer = from.computer(),
        name = from.name(),
        folder = from.folder(),
    )

    fun inDisplaySpot(from: FlatInDisplaySpot): SpotOfDisplay = SpotOfDisplay(
        line = from.line(),
        found = from.found(),
    )

    fun inDisplayTable(from: FlatInDisplayTable): TableOfDisplay = TableOfDisplay(
        columns = list(from.columnsLength()) { inDisplayColumn(from.columns(inDisplayTableColumns, it)) },
        rows = list(from.rowsLength()) { all.bytes.cardRow(from.rows(inDisplayTableRows, it)) },
        leftOut = from.leftOut(),
    )

    fun inDisplayColumn(from: FlatInDisplayColumn): ColumnOfDisplay = ColumnOfDisplay(
        label = from.label(),
        numbers = from.numbers(),
    )

    fun inDisplayItem(from: FlatInDisplayItem): ItemOfDisplay = ItemOfDisplay(
        title = from.title(),
        detail = from.detail(),
        end = from.end(),
        tone = if (from.hasTone()) inDisplayTone(from.tone()) else null,
    )

    fun inDisplayChanges(from: FlatInDisplayChanges): ChangesOfDisplay = ChangesOfDisplay(
        files = list(from.filesLength()) { inDisplayFileChange(from.files(inDisplayChangesFiles, it)) },
        leftOut = from.leftOut(),
    )

    fun inDisplayFileChange(from: FlatInDisplayFileChange): FileChangeOfDisplay = FileChangeOfDisplay(
        path = from.path(),
        was = from.was(),
        how = inDisplayHow(from.how()),
        added = from.added(),
        removed = from.removed(),
        places = list(from.placesLength()) { inDisplayChangedPlace(from.places(inDisplayFileChangePlaces, it)) },
    )

    fun inDisplayHow(number: Int): HowOfDisplay = HowOfDisplay.entries[number]

    fun inDisplayChangedPlace(from: FlatInDisplayChangedPlace): ChangedPlaceOfDisplay = ChangedPlaceOfDisplay(
        title = from.title(),
        lines = list(from.linesLength()) { inDisplayChangedLine(from.lines(inDisplayChangedPlaceLines, it)) },
    )

    fun inDisplayChangedLine(from: FlatInDisplayChangedLine): ChangedLineOfDisplay = ChangedLineOfDisplay(
        kind = inDisplayLineKind(from.kind()),
        old = if (from.hasOld()) from.old() else null,
        new = if (from.hasNewIt()) from.newIt() else null,
        text = from.text(),
        marks = list(from.marksLength()) { pairOfU32AndU32(from.marks(inDisplayChangedLineMarks, it)) },
    )

    fun inDisplayLineKind(number: Int): LineKindOfDisplay = LineKindOfDisplay.entries[number]

    fun inDisplayLines(from: FlatInDisplayLines): LinesOfDisplay = LinesOfDisplay(
        path = from.path(),
        lines = list(from.linesLength()) { inDisplayNumberedLine(from.lines(inDisplayLinesLines, it)) },
        sparse = from.sparse(),
        total = if (from.hasTotal()) from.total() else null,
        leftOut = from.leftOut(),
    )

    fun inDisplayNumberedLine(from: FlatInDisplayNumberedLine): NumberedLineOfDisplay = NumberedLineOfDisplay(
        number = if (from.hasNumber()) from.number() else null,
        text = from.text(),
        marks = list(from.marksLength()) { pairOfU32AndU32(from.marks(inDisplayNumberedLineMarks, it)) },
        spot = from.spot(inDisplayNumberedLineSpot)?.let { inDisplaySpot(it) },
    )

    fun inDisplayMatches(from: FlatInDisplayMatches): MatchesOfDisplay = MatchesOfDisplay(
        groups = list(from.groupsLength()) { inDisplayMatchGroup(from.groups(inDisplayMatchesGroups, it)) },
        shown = if (from.hasShown()) from.shown() else null,
        total = if (from.hasTotal()) from.total() else null,
        leftOut = from.leftOut(),
    )

    fun inDisplayMatchGroup(from: FlatInDisplayMatchGroup): MatchGroupOfDisplay = MatchGroupOfDisplay(
        title = from.title(),
        detail = from.detail(),
        opens = from.opens(inDisplayMatchGroupOpens)?.let { inDisplayOpens(it) },
        file = from.file(inDisplayMatchGroupFile)?.let { inDisplayInFile(it) },
        lines = list(from.linesLength()) { inDisplayNumberedLine(from.lines(inDisplayMatchGroupLines, it)) },
    )

    fun inDisplayInFile(from: FlatInDisplayInFile): InFileOfDisplay = InFileOfDisplay(
        folder = from.folder(),
        lines = from.lines(),
    )

    fun inDisplayOutput(from: FlatInDisplayOutput): OutputOfDisplay = OutputOfDisplay(
        streams = list(from.streamsLength()) { inDisplayStream(from.streams(inDisplayOutputStreams, it)) },
        lines = if (from.hasLines()) from.lines() else null,
        bytes = if (from.hasBytes()) from.bytes() else null,
        exit = if (from.hasExit()) from.exit() else null,
        runs = from.runs(),
    )

    fun inDisplayStream(from: FlatInDisplayStream): StreamOfDisplay = StreamOfDisplay(
        errors = from.errors(),
        start = from.start(),
        end = from.end(),
        missingLines = if (from.hasMissingLines()) from.missingLines() else null,
        missingBytes = if (from.hasMissingBytes()) from.missingBytes() else null,
    )

    fun inDisplayFact(from: FlatInDisplayFact): FactOfDisplay = FactOfDisplay(
        label = from.label(),
        text = from.text(),
        detail = from.detail(),
    )

    fun inDisplayState(from: FlatInDisplayState): StateOfDisplay = StateOfDisplay(
        kind = inDisplayStateKind(from.kind()),
        text = from.text(),
        delivery = from.delivery(),
    )

    fun inDisplayStateKind(number: Int): StateKindOfDisplay = StateKindOfDisplay.entries[number]

    fun inDisplayStateRow(from: FlatInDisplayStateRow): StateRowOfDisplay = StateRowOfDisplay(
        label = from.label(),
        detail = from.detail(),
        state = from.state(inDisplayStateRowState)?.let { inDisplayState(it) },
        opens = from.opens(inDisplayStateRowOpens)?.let { inDisplayOpens(it) },
        isFile = from.isFile(),
    )

    fun inDisplayPageCard(from: FlatInDisplayPageCard): PageCardOfDisplay = PageCardOfDisplay(
        parts = list(from.partsLength()) { inDisplayPart(from.parts(inDisplayPageCardParts, it)) },
    )

    private fun pairOfU32AndU32(from: FlatPairOfU32AndU32) = Pair(from.first(), from.second())
}
