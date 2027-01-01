// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.display.Below as BelowOfDisplay
import io.cortexkit.alfonso.bridge.display.CallFile as CallFileOfDisplay
import io.cortexkit.alfonso.bridge.display.ChangedLine as ChangedLineOfDisplay
import io.cortexkit.alfonso.bridge.display.ChangedPlace as ChangedPlaceOfDisplay
import io.cortexkit.alfonso.bridge.display.Changes as ChangesOfDisplay
import io.cortexkit.alfonso.bridge.display.Column as ColumnOfDisplay
import io.cortexkit.alfonso.bridge.display.Copies as CopiesOfDisplay
import io.cortexkit.alfonso.bridge.display.Fact as FactOfDisplay
import io.cortexkit.alfonso.bridge.display.FileChange as FileChangeOfDisplay
import io.cortexkit.alfonso.bridge.display.Form as FormOfDisplay
import io.cortexkit.alfonso.bridge.display.Group as GroupOfDisplay
import io.cortexkit.alfonso.bridge.display.Header as HeaderOfDisplay
import io.cortexkit.alfonso.bridge.display.InFile as InFileOfDisplay
import io.cortexkit.alfonso.bridge.display.Item as ItemOfDisplay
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
import io.cortexkit.alfonso.bridge.display.RowCard as RowCardOfDisplay
import io.cortexkit.alfonso.bridge.display.RowEnd as RowEndOfDisplay
import io.cortexkit.alfonso.bridge.display.Shows as ShowsOfDisplay
import io.cortexkit.alfonso.bridge.display.Source as SourceOfDisplay
import io.cortexkit.alfonso.bridge.display.SourceKind as SourceKindOfDisplay
import io.cortexkit.alfonso.bridge.display.Spot as SpotOfDisplay
import io.cortexkit.alfonso.bridge.display.State as StateOfDisplay
import io.cortexkit.alfonso.bridge.display.StateRow as StateRowOfDisplay
import io.cortexkit.alfonso.bridge.display.Stream as StreamOfDisplay
import io.cortexkit.alfonso.bridge.display.Table as TableOfDisplay
import io.cortexkit.alfonso.bridge.display.Text as TextOfDisplay
import io.cortexkit.alfonso.bridge.display.Width as WidthOfDisplay
import io.cortexkit.alfonso.bridge.display.Words as WordsOfDisplay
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
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32

/** Each function puts one value into the buffer and returns its place there. */
internal class DisplayDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inDisplayForm(from: FormOfDisplay): Int {
        val below = inDisplayBelow(from.below)
        FlatInDisplayForm.startInDisplayForm(to)
        FlatInDisplayForm.addBelow(to, below)
        return FlatInDisplayForm.endInDisplayForm(to)
    }

    fun inDisplayBelow(from: BelowOfDisplay): Int = when (from) {
        BelowOfDisplay.Nothing -> {
            FlatInDisplayBelow.startInDisplayBelow(to)
            FlatInDisplayBelow.addVariant(to, FlatInDisplayBelowVariant.Nothing)
            FlatInDisplayBelow.endInDisplayBelow(to)
        }
        is BelowOfDisplay.Lines -> {
            FlatInDisplayBelow.startInDisplayBelow(to)
            FlatInDisplayBelow.addVariant(to, FlatInDisplayBelowVariant.Lines)
            FlatInDisplayBelow.addCount(to, from.count)
            FlatInDisplayBelow.endInDisplayBelow(to)
        }
        is BelowOfDisplay.Code -> {
            FlatInDisplayBelow.startInDisplayBelow(to)
            FlatInDisplayBelow.addVariant(to, FlatInDisplayBelowVariant.Code)
            FlatInDisplayBelow.addLines(to, from.lines)
            FlatInDisplayBelow.endInDisplayBelow(to)
        }
    }

    fun inDisplayRowCard(from: RowCardOfDisplay): Int {
        val title = text(from.title)
        val detail = text(from.detail)
        val end = from.end?.let { inDisplayRowEnd(it) } ?: 0
        val below = from.below?.let { places(it, evenIfEmpty = true) { inDisplayPart(it) } } ?: 0
        FlatInDisplayRowCard.startInDisplayRowCard(to)
        FlatInDisplayRowCard.addSign(to, from.sign.ordinal)
        FlatInDisplayRowCard.addTitle(to, title)
        FlatInDisplayRowCard.addDetail(to, detail)
        FlatInDisplayRowCard.addCutMiddle(to, from.cutMiddle)
        FlatInDisplayRowCard.addFailed(to, from.failed)
        FlatInDisplayRowCard.addEnd(to, end)
        FlatInDisplayRowCard.addBelow(to, below)
        return FlatInDisplayRowCard.endInDisplayRowCard(to)
    }

    fun inDisplayRowEnd(from: RowEndOfDisplay): Int {
        val width = inDisplayWidth(from.width)
        val parts = places(from.parts) { inDisplayPart(it) }
        FlatInDisplayRowEnd.startInDisplayRowEnd(to)
        FlatInDisplayRowEnd.addWidth(to, width)
        FlatInDisplayRowEnd.addParts(to, parts)
        return FlatInDisplayRowEnd.endInDisplayRowEnd(to)
    }

    fun inDisplayWidth(from: WidthOfDisplay): Int = when (from) {
        WidthOfDisplay.Whole -> {
            FlatInDisplayWidth.startInDisplayWidth(to)
            FlatInDisplayWidth.addVariant(to, FlatInDisplayWidthVariant.Whole)
            FlatInDisplayWidth.endInDisplayWidth(to)
        }
        WidthOfDisplay.Own -> {
            FlatInDisplayWidth.startInDisplayWidth(to)
            FlatInDisplayWidth.addVariant(to, FlatInDisplayWidthVariant.Own)
            FlatInDisplayWidth.endInDisplayWidth(to)
        }
        is WidthOfDisplay.Digits -> {
            FlatInDisplayWidth.startInDisplayWidth(to)
            FlatInDisplayWidth.addVariant(to, FlatInDisplayWidthVariant.Digits)
            FlatInDisplayWidth.addCount(to, from.count)
            FlatInDisplayWidth.endInDisplayWidth(to)
        }
        WidthOfDisplay.Share -> {
            FlatInDisplayWidth.startInDisplayWidth(to)
            FlatInDisplayWidth.addVariant(to, FlatInDisplayWidthVariant.Share)
            FlatInDisplayWidth.endInDisplayWidth(to)
        }
    }

    fun inDisplayPart(from: PartOfDisplay): Int {
        val width = inDisplayWidth(from.width)
        val shows = inDisplayShows(from.shows)
        FlatInDisplayPart.startInDisplayPart(to)
        from.inside?.let { present { FlatInDisplayPart.addInside(to, it) } }
        FlatInDisplayPart.addWidth(to, width)
        FlatInDisplayPart.addShows(to, shows)
        return FlatInDisplayPart.endInDisplayPart(to)
    }

    fun inDisplayShows(from: ShowsOfDisplay): Int = when (from) {
        is ShowsOfDisplay.Slot -> {
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Slot)
            FlatInDisplayShows.addLines(to, from.lines)
            FlatInDisplayShows.addCode(to, from.code)
            FlatInDisplayShows.addHolds(to, from.holds.ordinal)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Group -> {
            val group = inDisplayGroup(from.group)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Group)
            FlatInDisplayShows.addGroup(to, group)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Header -> {
            val header = inDisplayHeader(from.header)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Header)
            FlatInDisplayShows.addHeader(to, header)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Caption -> {
            val label = text(from.label)
            val facts = places(from.facts) { text(it) }
            val copies = from.copies?.let { inDisplayCopies(it) } ?: 0
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Caption)
            FlatInDisplayShows.addLabel(to, label)
            FlatInDisplayShows.addFacts(to, facts)
            FlatInDisplayShows.addCopies(to, copies)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Title -> {
            val title = text(from.title)
            val detail = text(from.detail)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Title)
            FlatInDisplayShows.addTitle(to, title)
            FlatInDisplayShows.addDetail(to, detail)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Callout -> {
            val title = text(from.title)
            val text = text(from.text)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Callout)
            FlatInDisplayShows.addTone(to, from.tone.ordinal)
            FlatInDisplayShows.addTitle(to, title)
            FlatInDisplayShows.addText(to, text)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Text -> {
            val textText = inDisplayText(from.text)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Text)
            FlatInDisplayShows.addTextText(to, textText)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Words -> {
            val words = inDisplayWords(from.words)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Words)
            FlatInDisplayShows.addWords(to, words)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        ShowsOfDisplay.Quote -> {
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Quote)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        ShowsOfDisplay.Bullets -> {
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Bullets)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Bullet -> {
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Bullet)
            from.number?.let { present { FlatInDisplayShows.addNumber(to, it) } }
            from.done?.let { present { FlatInDisplayShows.addDone(to, it) } }
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Badge -> {
            val text = text(from.text)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Badge)
            FlatInDisplayShows.addText(to, text)
            FlatInDisplayShows.addTone(to, from.tone.ordinal)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Code -> {
            val text = text(from.text)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Code)
            FlatInDisplayShows.addText(to, text)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Stat -> {
            val label = text(from.label)
            val value = text(from.value)
            val caption = text(from.caption)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Stat)
            FlatInDisplayShows.addLabel(to, label)
            FlatInDisplayShows.addValue(to, value)
            FlatInDisplayShows.addCaption(to, caption)
            FlatInDisplayShows.addTone(to, from.tone.ordinal)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Progress -> {
            val label = text(from.label)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Progress)
            from.value?.let { present { FlatInDisplayShows.addProgressValue(to, it) } }
            FlatInDisplayShows.addLabel(to, label)
            FlatInDisplayShows.addTone(to, from.tone.ordinal)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        ShowsOfDisplay.Divider -> {
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Divider)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Fonso -> {
            val id = text(from.id)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Fonso)
            FlatInDisplayShows.addId(to, id)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Model -> {
            val id = text(from.id)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Model)
            FlatInDisplayShows.addId(to, id)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Elapsed -> {
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Elapsed)
            FlatInDisplayShows.addBegan(to, from.began)
            from.ended?.let { present { FlatInDisplayShows.addEnded(to, it) } }
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Table -> {
            val table = inDisplayTable(from.table)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Table)
            FlatInDisplayShows.addTable(to, table)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Items -> {
            val items = places(from.items) { inDisplayItem(it) }
            val empty = text(from.empty)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Items)
            FlatInDisplayShows.addItems(to, items)
            FlatInDisplayShows.addLeftOut(to, from.leftOut)
            FlatInDisplayShows.addEmpty(to, empty)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Source -> {
            val source = inDisplaySource(from.source)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Source)
            FlatInDisplayShows.addSource(to, source)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Changes -> {
            val changes = inDisplayChanges(from.changes)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Changes)
            FlatInDisplayShows.addChanges(to, changes)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Lines -> {
            val linesLines = inDisplayLines(from.lines)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Lines)
            FlatInDisplayShows.addLinesLines(to, linesLines)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Matches -> {
            val matches = inDisplayMatches(from.matches)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Matches)
            FlatInDisplayShows.addMatches(to, matches)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Output -> {
            val output = inDisplayOutput(from.output)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Output)
            FlatInDisplayShows.addOutput(to, output)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Printing -> {
            val task = from.task?.let { text(it) } ?: 0
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Printing)
            FlatInDisplayShows.addTask(to, task)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Picture -> {
            val name = text(from.name)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Picture)
            FlatInDisplayShows.addName(to, name)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Opens -> {
            val opens = inDisplayOpens(from.opens)
            val label = text(from.label)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Opens)
            FlatInDisplayShows.addOpens(to, opens)
            FlatInDisplayShows.addLabel(to, label)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Facts -> {
            val factsFacts = places(from.facts) { inDisplayFact(it) }
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Facts)
            FlatInDisplayShows.addFactsFacts(to, factsFacts)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.State -> {
            val state = inDisplayState(from.state)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.State)
            FlatInDisplayShows.addState(to, state)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Hint -> {
            val text = text(from.text)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Hint)
            FlatInDisplayShows.addText(to, text)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Rows -> {
            val rows = places(from.rows) { inDisplayStateRow(it) }
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Rows)
            FlatInDisplayShows.addRows(to, rows)
            FlatInDisplayShows.addLeftOut(to, from.leftOut)
            FlatInDisplayShows.endInDisplayShows(to)
        }
        is ShowsOfDisplay.Parties -> {
            val itsFrom = text(from.from)
            val itsTo = places(from.to) { text(it) }
            val room = text(from.room)
            val note = text(from.note)
            FlatInDisplayShows.startInDisplayShows(to)
            FlatInDisplayShows.addVariant(to, FlatInDisplayShowsVariant.Parties)
            FlatInDisplayShows.addFrom(to, itsFrom)
            FlatInDisplayShows.addTo(to, itsTo)
            FlatInDisplayShows.addRoom(to, room)
            FlatInDisplayShows.addNote(to, note)
            FlatInDisplayShows.endInDisplayShows(to)
        }
    }

    fun inDisplayGroup(from: GroupOfDisplay): Int {
        FlatInDisplayGroup.startInDisplayGroup(to)
        FlatInDisplayGroup.addCard(to, from.card)
        FlatInDisplayGroup.addBeside(to, from.beside)
        FlatInDisplayGroup.addGap(to, from.gap.ordinal)
        FlatInDisplayGroup.addAlign(to, from.align.ordinal)
        FlatInDisplayGroup.addJustify(to, from.justify.ordinal)
        FlatInDisplayGroup.addWraps(to, from.wraps)
        return FlatInDisplayGroup.endInDisplayGroup(to)
    }

    fun inDisplayHeader(from: HeaderOfDisplay): Int {
        val title = text(from.title)
        val detail = text(from.detail)
        FlatInDisplayHeader.startInDisplayHeader(to)
        FlatInDisplayHeader.addSign(to, from.sign.ordinal)
        FlatInDisplayHeader.addTitle(to, title)
        FlatInDisplayHeader.addDetail(to, detail)
        FlatInDisplayHeader.addCutMiddle(to, from.cutMiddle)
        FlatInDisplayHeader.addFailed(to, from.failed)
        return FlatInDisplayHeader.endInDisplayHeader(to)
    }

    fun inDisplayCopies(from: CopiesOfDisplay): Int = when (from) {
        CopiesOfDisplay.Below -> {
            FlatInDisplayCopies.startInDisplayCopies(to)
            FlatInDisplayCopies.addVariant(to, FlatInDisplayCopiesVariant.Below)
            FlatInDisplayCopies.endInDisplayCopies(to)
        }
        is CopiesOfDisplay.Text -> {
            val text = text(from.text)
            FlatInDisplayCopies.startInDisplayCopies(to)
            FlatInDisplayCopies.addVariant(to, FlatInDisplayCopiesVariant.Text)
            FlatInDisplayCopies.addText(to, text)
            FlatInDisplayCopies.endInDisplayCopies(to)
        }
    }

    fun inDisplayText(from: TextOfDisplay): Int {
        val source = inDisplaySource(from.source)
        FlatInDisplayText.startInDisplayText(to)
        FlatInDisplayText.addSource(to, source)
        FlatInDisplayText.addFont(to, from.font.ordinal)
        FlatInDisplayText.addSize(to, from.size.ordinal)
        FlatInDisplayText.addTone(to, from.tone.ordinal)
        from.mostLines?.let { present { FlatInDisplayText.addMostLines(to, it) } }
        return FlatInDisplayText.endInDisplayText(to)
    }

    fun inDisplaySource(from: SourceOfDisplay): Int {
        val text = text(from.text)
        val written = from.written?.let { all.words.inWordsWritten(it) } ?: 0
        val kind = inDisplaySourceKind(from.kind)
        FlatInDisplaySource.startInDisplaySource(to)
        FlatInDisplaySource.addText(to, text)
        FlatInDisplaySource.addWritten(to, written)
        FlatInDisplaySource.addKind(to, kind)
        FlatInDisplaySource.addFolds(to, from.folds)
        FlatInDisplaySource.addLeftOut(to, from.leftOut)
        return FlatInDisplaySource.endInDisplaySource(to)
    }

    fun inDisplaySourceKind(from: SourceKindOfDisplay): Int = when (from) {
        SourceKindOfDisplay.Plain -> {
            FlatInDisplaySourceKind.startInDisplaySourceKind(to)
            FlatInDisplaySourceKind.addVariant(to, FlatInDisplaySourceKindVariant.Plain)
            FlatInDisplaySourceKind.endInDisplaySourceKind(to)
        }
        SourceKindOfDisplay.Markdown -> {
            FlatInDisplaySourceKind.startInDisplaySourceKind(to)
            FlatInDisplaySourceKind.addVariant(to, FlatInDisplaySourceKindVariant.Markdown)
            FlatInDisplaySourceKind.endInDisplaySourceKind(to)
        }
        SourceKindOfDisplay.Inline -> {
            FlatInDisplaySourceKind.startInDisplaySourceKind(to)
            FlatInDisplaySourceKind.addVariant(to, FlatInDisplaySourceKindVariant.Inline)
            FlatInDisplaySourceKind.endInDisplaySourceKind(to)
        }
        is SourceKindOfDisplay.Code -> {
            val language = from.language?.let { text(it) } ?: 0
            FlatInDisplaySourceKind.startInDisplaySourceKind(to)
            FlatInDisplaySourceKind.addVariant(to, FlatInDisplaySourceKindVariant.Code)
            FlatInDisplaySourceKind.addLanguage(to, language)
            FlatInDisplaySourceKind.endInDisplaySourceKind(to)
        }
        is SourceKindOfDisplay.File -> {
            val path = text(from.path)
            FlatInDisplaySourceKind.startInDisplaySourceKind(to)
            FlatInDisplaySourceKind.addVariant(to, FlatInDisplaySourceKindVariant.File)
            FlatInDisplaySourceKind.addPath(to, path)
            FlatInDisplaySourceKind.endInDisplaySourceKind(to)
        }
    }

    fun inDisplayWords(from: WordsOfDisplay): Int {
        val pieces = places(from.pieces) { inDisplayPiece(it) }
        FlatInDisplayWords.startInDisplayWords(to)
        from.heading?.let { present { FlatInDisplayWords.addHeading(to, it) } }
        FlatInDisplayWords.addPieces(to, pieces)
        return FlatInDisplayWords.endInDisplayWords(to)
    }

    fun inDisplayPiece(from: PieceOfDisplay): Int = when (from) {
        is PieceOfDisplay.Words -> {
            val text = text(from.text)
            val look = inDisplayLook(from.look)
            FlatInDisplayPiece.startInDisplayPiece(to)
            FlatInDisplayPiece.addVariant(to, FlatInDisplayPieceVariant.Words)
            FlatInDisplayPiece.addText(to, text)
            FlatInDisplayPiece.addLook(to, look)
            FlatInDisplayPiece.endInDisplayPiece(to)
        }
        is PieceOfDisplay.Badge -> {
            val text = text(from.text)
            FlatInDisplayPiece.startInDisplayPiece(to)
            FlatInDisplayPiece.addVariant(to, FlatInDisplayPieceVariant.Badge)
            FlatInDisplayPiece.addText(to, text)
            FlatInDisplayPiece.addTone(to, from.tone.ordinal)
            FlatInDisplayPiece.endInDisplayPiece(to)
        }
        is PieceOfDisplay.Fonso -> {
            val id = text(from.id)
            FlatInDisplayPiece.startInDisplayPiece(to)
            FlatInDisplayPiece.addVariant(to, FlatInDisplayPieceVariant.Fonso)
            FlatInDisplayPiece.addId(to, id)
            FlatInDisplayPiece.endInDisplayPiece(to)
        }
        is PieceOfDisplay.Model -> {
            val id = text(from.id)
            FlatInDisplayPiece.startInDisplayPiece(to)
            FlatInDisplayPiece.addVariant(to, FlatInDisplayPieceVariant.Model)
            FlatInDisplayPiece.addId(to, id)
            FlatInDisplayPiece.endInDisplayPiece(to)
        }
        is PieceOfDisplay.Elapsed -> {
            FlatInDisplayPiece.startInDisplayPiece(to)
            FlatInDisplayPiece.addVariant(to, FlatInDisplayPieceVariant.Elapsed)
            FlatInDisplayPiece.addBegan(to, from.began)
            from.ended?.let { present { FlatInDisplayPiece.addEnded(to, it) } }
            FlatInDisplayPiece.endInDisplayPiece(to)
        }
        is PieceOfDisplay.Opens -> {
            val opens = inDisplayOpens(from.opens)
            val label = text(from.label)
            FlatInDisplayPiece.startInDisplayPiece(to)
            FlatInDisplayPiece.addVariant(to, FlatInDisplayPieceVariant.Opens)
            FlatInDisplayPiece.addOpens(to, opens)
            FlatInDisplayPiece.addLabel(to, label)
            FlatInDisplayPiece.endInDisplayPiece(to)
        }
    }

    fun inDisplayLook(from: LookOfDisplay): Int {
        FlatInDisplayLook.startInDisplayLook(to)
        FlatInDisplayLook.addBold(to, from.bold)
        FlatInDisplayLook.addSlanted(to, from.slanted)
        FlatInDisplayLook.addStruck(to, from.struck)
        FlatInDisplayLook.addCode(to, from.code)
        FlatInDisplayLook.addTone(to, from.tone.ordinal)
        return FlatInDisplayLook.endInDisplayLook(to)
    }

    fun inDisplayOpens(from: OpensOfDisplay): Int = when (from) {
        is OpensOfDisplay.Question -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Question)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.Artifact -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Artifact)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.Work -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Work)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.Fonso -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Fonso)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.Shell -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Shell)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.File -> {
            val file = inDisplayCallFile(from.file)
            val spot = from.spot?.let { inDisplaySpot(it) } ?: 0
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.File)
            FlatInDisplayOpens.addFile(to, file)
            FlatInDisplayOpens.addSpot(to, spot)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
    }

    fun inDisplayCallFile(from: CallFileOfDisplay): Int {
        val path = text(from.path)
        val computer = text(from.computer)
        val name = text(from.name)
        val folder = text(from.folder)
        FlatInDisplayCallFile.startInDisplayCallFile(to)
        FlatInDisplayCallFile.addPath(to, path)
        FlatInDisplayCallFile.addComputer(to, computer)
        FlatInDisplayCallFile.addName(to, name)
        FlatInDisplayCallFile.addFolder(to, folder)
        return FlatInDisplayCallFile.endInDisplayCallFile(to)
    }

    fun inDisplaySpot(from: SpotOfDisplay): Int {
        val found = from.found?.let { text(it) } ?: 0
        FlatInDisplaySpot.startInDisplaySpot(to)
        FlatInDisplaySpot.addLine(to, from.line)
        FlatInDisplaySpot.addFound(to, found)
        return FlatInDisplaySpot.endInDisplaySpot(to)
    }

    fun inDisplayTable(from: TableOfDisplay): Int {
        val columns = places(from.columns) { inDisplayColumn(it) }
        val rows = places(from.rows) { all.bytes.cardRow(it) }
        FlatInDisplayTable.startInDisplayTable(to)
        FlatInDisplayTable.addColumns(to, columns)
        FlatInDisplayTable.addRows(to, rows)
        FlatInDisplayTable.addLeftOut(to, from.leftOut)
        return FlatInDisplayTable.endInDisplayTable(to)
    }

    fun inDisplayColumn(from: ColumnOfDisplay): Int {
        val label = text(from.label)
        FlatInDisplayColumn.startInDisplayColumn(to)
        FlatInDisplayColumn.addLabel(to, label)
        FlatInDisplayColumn.addNumbers(to, from.numbers)
        return FlatInDisplayColumn.endInDisplayColumn(to)
    }

    fun inDisplayItem(from: ItemOfDisplay): Int {
        val title = text(from.title)
        val detail = text(from.detail)
        val end = text(from.end)
        FlatInDisplayItem.startInDisplayItem(to)
        FlatInDisplayItem.addTitle(to, title)
        FlatInDisplayItem.addDetail(to, detail)
        FlatInDisplayItem.addEnd(to, end)
        from.tone?.let { present { FlatInDisplayItem.addTone(to, it.ordinal) } }
        return FlatInDisplayItem.endInDisplayItem(to)
    }

    fun inDisplayChanges(from: ChangesOfDisplay): Int {
        val files = places(from.files) { inDisplayFileChange(it) }
        FlatInDisplayChanges.startInDisplayChanges(to)
        FlatInDisplayChanges.addFiles(to, files)
        FlatInDisplayChanges.addLeftOut(to, from.leftOut)
        return FlatInDisplayChanges.endInDisplayChanges(to)
    }

    fun inDisplayFileChange(from: FileChangeOfDisplay): Int {
        val path = text(from.path)
        val was = text(from.was)
        val places = places(from.places) { inDisplayChangedPlace(it) }
        FlatInDisplayFileChange.startInDisplayFileChange(to)
        FlatInDisplayFileChange.addPath(to, path)
        FlatInDisplayFileChange.addWas(to, was)
        FlatInDisplayFileChange.addHow(to, from.how.ordinal)
        FlatInDisplayFileChange.addAdded(to, from.added)
        FlatInDisplayFileChange.addRemoved(to, from.removed)
        FlatInDisplayFileChange.addPlaces(to, places)
        return FlatInDisplayFileChange.endInDisplayFileChange(to)
    }

    fun inDisplayChangedPlace(from: ChangedPlaceOfDisplay): Int {
        val title = text(from.title)
        val lines = places(from.lines) { inDisplayChangedLine(it) }
        FlatInDisplayChangedPlace.startInDisplayChangedPlace(to)
        FlatInDisplayChangedPlace.addTitle(to, title)
        FlatInDisplayChangedPlace.addLines(to, lines)
        return FlatInDisplayChangedPlace.endInDisplayChangedPlace(to)
    }

    fun inDisplayChangedLine(from: ChangedLineOfDisplay): Int {
        val text = text(from.text)
        val marks = places(from.marks) { pairOfU32AndU32(it) }
        FlatInDisplayChangedLine.startInDisplayChangedLine(to)
        FlatInDisplayChangedLine.addKind(to, from.kind.ordinal)
        from.old?.let { present { FlatInDisplayChangedLine.addOld(to, it) } }
        from.new?.let { present { FlatInDisplayChangedLine.addNewIt(to, it) } }
        FlatInDisplayChangedLine.addText(to, text)
        FlatInDisplayChangedLine.addMarks(to, marks)
        return FlatInDisplayChangedLine.endInDisplayChangedLine(to)
    }

    fun inDisplayLines(from: LinesOfDisplay): Int {
        val path = text(from.path)
        val lines = places(from.lines) { inDisplayNumberedLine(it) }
        FlatInDisplayLines.startInDisplayLines(to)
        FlatInDisplayLines.addPath(to, path)
        FlatInDisplayLines.addLines(to, lines)
        FlatInDisplayLines.addSparse(to, from.sparse)
        from.total?.let { present { FlatInDisplayLines.addTotal(to, it) } }
        FlatInDisplayLines.addLeftOut(to, from.leftOut)
        return FlatInDisplayLines.endInDisplayLines(to)
    }

    fun inDisplayNumberedLine(from: NumberedLineOfDisplay): Int {
        val text = text(from.text)
        val marks = places(from.marks) { pairOfU32AndU32(it) }
        val spot = from.spot?.let { inDisplaySpot(it) } ?: 0
        FlatInDisplayNumberedLine.startInDisplayNumberedLine(to)
        from.number?.let { present { FlatInDisplayNumberedLine.addNumber(to, it) } }
        FlatInDisplayNumberedLine.addText(to, text)
        FlatInDisplayNumberedLine.addMarks(to, marks)
        FlatInDisplayNumberedLine.addSpot(to, spot)
        return FlatInDisplayNumberedLine.endInDisplayNumberedLine(to)
    }

    fun inDisplayMatches(from: MatchesOfDisplay): Int {
        val groups = places(from.groups) { inDisplayMatchGroup(it) }
        FlatInDisplayMatches.startInDisplayMatches(to)
        FlatInDisplayMatches.addGroups(to, groups)
        from.shown?.let { present { FlatInDisplayMatches.addShown(to, it) } }
        from.total?.let { present { FlatInDisplayMatches.addTotal(to, it) } }
        FlatInDisplayMatches.addLeftOut(to, from.leftOut)
        return FlatInDisplayMatches.endInDisplayMatches(to)
    }

    fun inDisplayMatchGroup(from: MatchGroupOfDisplay): Int {
        val title = text(from.title)
        val detail = text(from.detail)
        val opens = from.opens?.let { inDisplayOpens(it) } ?: 0
        val file = from.file?.let { inDisplayInFile(it) } ?: 0
        val lines = places(from.lines) { inDisplayNumberedLine(it) }
        FlatInDisplayMatchGroup.startInDisplayMatchGroup(to)
        FlatInDisplayMatchGroup.addTitle(to, title)
        FlatInDisplayMatchGroup.addDetail(to, detail)
        FlatInDisplayMatchGroup.addOpens(to, opens)
        FlatInDisplayMatchGroup.addFile(to, file)
        FlatInDisplayMatchGroup.addLines(to, lines)
        return FlatInDisplayMatchGroup.endInDisplayMatchGroup(to)
    }

    fun inDisplayInFile(from: InFileOfDisplay): Int {
        val folder = text(from.folder)
        FlatInDisplayInFile.startInDisplayInFile(to)
        FlatInDisplayInFile.addFolder(to, folder)
        FlatInDisplayInFile.addLines(to, from.lines)
        return FlatInDisplayInFile.endInDisplayInFile(to)
    }

    fun inDisplayOutput(from: OutputOfDisplay): Int {
        val streams = places(from.streams) { inDisplayStream(it) }
        FlatInDisplayOutput.startInDisplayOutput(to)
        FlatInDisplayOutput.addStreams(to, streams)
        from.lines?.let { present { FlatInDisplayOutput.addLines(to, it) } }
        from.bytes?.let { present { FlatInDisplayOutput.addBytes(to, it) } }
        from.exit?.let { present { FlatInDisplayOutput.addExit(to, it) } }
        FlatInDisplayOutput.addRuns(to, from.runs)
        return FlatInDisplayOutput.endInDisplayOutput(to)
    }

    fun inDisplayStream(from: StreamOfDisplay): Int {
        val start = text(from.start)
        val end = from.end?.let { text(it) } ?: 0
        FlatInDisplayStream.startInDisplayStream(to)
        FlatInDisplayStream.addErrors(to, from.errors)
        FlatInDisplayStream.addStart(to, start)
        FlatInDisplayStream.addEnd(to, end)
        from.missingLines?.let { present { FlatInDisplayStream.addMissingLines(to, it) } }
        from.missingBytes?.let { present { FlatInDisplayStream.addMissingBytes(to, it) } }
        return FlatInDisplayStream.endInDisplayStream(to)
    }

    fun inDisplayFact(from: FactOfDisplay): Int {
        val label = text(from.label)
        val text = text(from.text)
        val detail = text(from.detail)
        FlatInDisplayFact.startInDisplayFact(to)
        FlatInDisplayFact.addLabel(to, label)
        FlatInDisplayFact.addText(to, text)
        FlatInDisplayFact.addDetail(to, detail)
        return FlatInDisplayFact.endInDisplayFact(to)
    }

    fun inDisplayState(from: StateOfDisplay): Int {
        val text = text(from.text)
        FlatInDisplayState.startInDisplayState(to)
        FlatInDisplayState.addKind(to, from.kind.ordinal)
        FlatInDisplayState.addText(to, text)
        FlatInDisplayState.addDelivery(to, from.delivery)
        return FlatInDisplayState.endInDisplayState(to)
    }

    fun inDisplayStateRow(from: StateRowOfDisplay): Int {
        val label = text(from.label)
        val detail = text(from.detail)
        val state = from.state?.let { inDisplayState(it) } ?: 0
        val opens = from.opens?.let { inDisplayOpens(it) } ?: 0
        FlatInDisplayStateRow.startInDisplayStateRow(to)
        FlatInDisplayStateRow.addLabel(to, label)
        FlatInDisplayStateRow.addDetail(to, detail)
        FlatInDisplayStateRow.addState(to, state)
        FlatInDisplayStateRow.addOpens(to, opens)
        FlatInDisplayStateRow.addIsFile(to, from.isFile)
        return FlatInDisplayStateRow.endInDisplayStateRow(to)
    }

    fun inDisplayPageCard(from: PageCardOfDisplay): Int {
        val parts = places(from.parts) { inDisplayPart(it) }
        FlatInDisplayPageCard.startInDisplayPageCard(to)
        FlatInDisplayPageCard.addParts(to, parts)
        return FlatInDisplayPageCard.endInDisplayPageCard(to)
    }

    private fun pairOfU32AndU32(from: Pair<Long, Long>): Int {
        FlatPairOfU32AndU32.startPairOfU32AndU32(to)
        FlatPairOfU32AndU32.addFirst(to, from.first)
        FlatPairOfU32AndU32.addSecond(to, from.second)
        return FlatPairOfU32AndU32.endPairOfU32AndU32(to)
    }
}
