package io.cortexkit.alfonso.step

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.display.Column as ColumnOfTable
import io.cortexkit.alfonso.bridge.display.Fact
import io.cortexkit.alfonso.bridge.display.Font
import io.cortexkit.alfonso.bridge.display.Gap
import io.cortexkit.alfonso.bridge.display.Group
import io.cortexkit.alfonso.bridge.display.Header
import io.cortexkit.alfonso.bridge.display.Holds
import io.cortexkit.alfonso.bridge.display.Item
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.display.Piece
import io.cortexkit.alfonso.bridge.display.Place
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Size
import io.cortexkit.alfonso.bridge.display.State
import io.cortexkit.alfonso.bridge.display.StateKind
import io.cortexkit.alfonso.bridge.display.StateRow
import io.cortexkit.alfonso.bridge.display.Table
import io.cortexkit.alfonso.bridge.display.Tone as MakersTone
import io.cortexkit.alfonso.bridge.display.ToolSign
import io.cortexkit.alfonso.bridge.display.Width
import io.cortexkit.alfonso.bridge.display.Words as MakersWords
import io.cortexkit.alfonso.bridge.documents.PictureKey
import io.cortexkit.alfonso.bridge.words.Align
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Named as NamedInWords
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.TableRow
import io.cortexkit.alfonso.bridge.words.Tone as WrittenTone
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.ui.Badge
import io.cortexkit.alfonso.ui.CardPiece
import io.cortexkit.alfonso.ui.Dot
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Ground
import io.cortexkit.alfonso.ui.Hairline
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Meter
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.SectionAction
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.StepWords
import io.cortexkit.alfonso.written.OpensWhat
import io.cortexkit.alfonso.written.PeopleOf
import io.cortexkit.alfonso.written.WordsLook
import io.cortexkit.alfonso.written.WrittenWords
import io.cortexkit.alfonso.written.plainWords
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * One part of a maker's page with all that is in it.
 *
 * @param isInside it stands in a card, or has its room at the sides already.
 */
@Composable
internal fun OfMakerPart(of: OfMaker, at: Int, isInside: Boolean) {
    val inner = of.tree.of(at)
    when (val shows = of.tree.parts[at].shows) {
        is Shows.Slot -> Slot(of, shows, inner)
        is Shows.Group -> if (shows.group.card) CardPiece(isFirst = true, isLast = true, Ground.Plain, isInside) {
            Box(Modifier.padding(horizontal = 14.dp, vertical = 11.dp)) { Grouped(of, shows.group, inner) }
        } else Grouped(of, shows.group, inner)
        is Shows.Header -> OfHeader(of, shows.header, inner)
        is Shows.Title -> Below(Gap.Tiny) {
            Paragraph(own(shows.title), Letters.Title)
            if (shows.detail.isNotEmpty()) Paragraph(own(shows.detail), Letters.Small)
        }
        is Shows.Callout -> CardPiece(isFirst = true, isLast = true, Ground.Code, isInside = true) {
            Box(Modifier.padding(horizontal = 14.dp, vertical = 11.dp)) {
                Below(Gap.Small) {
                    val tone = if (shows.tone == MakersTone.Bad && of.unanswered) MakersTone.Quiet else shows.tone
                    if (shows.title.isNotEmpty()) Paragraph(own(shows.title), Letters.RowName, tone.shown())
                    if (shows.text.isNotEmpty()) Paragraph(own(shows.text), Letters.Second, Tone.Ink)
                    All(of, inner)
                }
            }
        }
        is Shows.Text -> OfText(of, shows.text)
        is Shows.Words, Shows.Quote, Shows.Bullets, is Shows.Bullet -> OfWords(of, at)
        is Shows.Badge -> Badge(own(shows.text), shows.tone.shown())
        is Shows.Code -> Paragraph(own(shows.text), Letters.Code)
        is Shows.Stat -> Below(Gap.Tiny) {
            Paragraph(own(shows.value), Letters.Large, shows.tone.shown())
            Paragraph(own(shows.label), Letters.Small)
            if (shows.caption.isNotEmpty()) Paragraph(own(shows.caption), Letters.Small, Tone.Faint)
        }
        is Shows.Progress -> Below(Gap.Small) {
            if (shows.label.isNotEmpty()) Paragraph(own(shows.label), Letters.Small)
            val value = shows.value
            if (value == null) Wheel() else Meter(value.coerceIn(0, 100) / 100f, shows.tone.shown(quiet = Tone.Moss).let { if (it == Tone.Ink) Tone.Moss else it })
        }
        Shows.Divider -> Hairline()
        is Shows.Fonso -> OfFonso(of, shows.id)
        is Shows.Model -> Paragraph(own(shows.id), Letters.Second, Tone.Ink)
        is Shows.Elapsed -> elapsed(shows.began, shows.ended)?.let { Paragraph(it, Letters.Small) }
        is Shows.Table -> OfTable(of, shows.table)
        is Shows.Items -> OfItems(of, shows)
        is Shows.Source -> OfSource(of, shows)
        is Shows.Changes, is Shows.Lines, is Shows.Matches, is Shows.Output -> codeOf(shows)?.let { CodeInside(of, "$at", it) }
        is Shows.Printing -> OfPrinting(of, inner)
        is Shows.Picture -> OfPicture(of, shows.name)
        is Shows.Opens -> of.opens(shows.opens)?.let { WayRow(shows.label, it, isInside = true) }
        is Shows.Facts -> CardPiece(isFirst = true, isLast = true, Ground.Plain, isInside = true) {
            for (nth in shows.facts.indices) RowOfPart(of, shows, nth)
        }
        is Shows.State -> OfState(shows.state, isQuiet = of.unanswered)
        is Shows.Hint -> Paragraph(own(shows.text), Letters.Small)
        is Shows.Caption -> OfCaption(of, shows, of.tree.copiedBy(at))
        is Shows.Rows -> Column {
            if (shows.rows.isNotEmpty()) CardPiece(isFirst = true, isLast = true, Ground.Plain, isInside = true) { for (nth in shows.rows.indices) RowOfPart(of, shows, nth) }
            StepWords.more(shows.leftOut)?.let { Paragraph(say(it), Letters.Small) }
        }
        is Shows.Parties -> Below(Gap.Small) {
            OfFonso(of, shows.from)
            if (shows.room.isNotEmpty()) Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                SignOf(Sign.Room, 18.dp, Tone.Soft)
                // Some tools write the sign into the name, and it would stand there twice.
                Paragraph(own(shows.room.removePrefix("#")).saidAs(own(shows.room)), Letters.RowName)
            }
            for (one in shows.to) Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                SignOf(Sign.Arrow, 16.dp, Tone.Soft)
                OfFonso(of, one)
            }
            if (shows.note.isNotEmpty()) Paragraph(own(shows.note), Letters.Small)
        }
    }
}

@Composable
private fun All(of: OfMaker, parts: List<Int>) {
    for (at in parts) OfMakerPart(of, at, isInside = true)
}

private val Gap.room: Dp get() = when (this) {
    Gap.None -> 0.dp
    Gap.Tiny -> 2.dp
    Gap.Small -> 6.dp
    Gap.Usual -> 10.dp
    Gap.Large -> 18.dp
}

@Composable
private fun Below(gap: Gap, content: @Composable () -> Unit) = Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(gap.room)) { content() }

/** Two things at the two ends of a line. The second goes below the first when both don't fit. */
@Composable
private fun InTwo(words: @Composable () -> Unit, end: @Composable () -> Unit) = FlowRow(
    Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 10.dp), Arrangement.SpaceBetween, Arrangement.spacedBy(2.dp), itemVerticalAlignment = Alignment.CenterVertically,
) {
    Box(Modifier.padding(end = 12.dp)) { words() }
    end()
}

@Composable
private fun Grouped(of: OfMaker, group: Group, inner: List<Int>) {
    val gap = group.gap.room
    if (!group.beside) return Column(
        Modifier.fillMaxWidth(), Arrangement.spacedBy(gap),
        when (group.align) {
            Place.Start, Place.Spread -> Alignment.Start
            Place.Center -> Alignment.CenterHorizontally
            Place.End -> Alignment.End
        },
    ) { All(of, inner) }
    val across = when (group.align) {
        Place.Start -> Alignment.Top
        Place.Center, Place.Spread -> Alignment.CenterVertically
        Place.End -> Alignment.Bottom
    }
    val along = when (group.justify) {
        Place.Start -> Arrangement.spacedBy(gap)
        Place.Center -> Arrangement.spacedBy(gap, Alignment.CenterHorizontally)
        Place.End -> Arrangement.spacedBy(gap, Alignment.End)
        Place.Spread -> Arrangement.SpaceBetween
    }
    // With large letters nothing fits beside each other for long, so there they always go on in the next line.
    if (group.wraps || LocalDensity.current.fontScale > LARGE) return FlowRow(Modifier.fillMaxWidth(), along, Arrangement.spacedBy(gap), itemVerticalAlignment = across) { All(of, inner) }
    val digit = with(LocalDensity.current) { DIGIT.toDp() }
    Row(Modifier.fillMaxWidth(), along, across) {
        for (at in inner) when (val width = of.tree.parts[at].width) {
            Width.Whole, Width.Share -> Box(Modifier.weight(1f)) { OfMakerPart(of, at, isInside = true) }
            // It never pushes the others out: a word that is longer than the line breaks.
            Width.Own -> Box(Modifier.weight(1f, fill = false)) { OfMakerPart(of, at, isInside = true) }
            is Width.Digits -> Box(Modifier.width(digit * width.count.toInt())) { OfMakerPart(of, at, isInside = true) }
        }
    }
}

private const val LARGE = 1.5f

/** How wide a digit of the ordinary text is. */
private val DIGIT = 8.6.sp

/** A box that is always equally high, so that nothing moves when its content comes. */
@Composable
private fun Slot(of: OfMaker, slot: Shows.Slot, inner: List<Int>) {
    val line = with(LocalDensity.current) { (if (slot.code) 19.sp else 22.sp).toDp() }
    val inside = Modifier.fillMaxWidth().height(line * slot.lines.toInt().coerceIn(1, 3)).clipToBounds()
    val content = @Composable {
        Box(inside) {
            when (slot.holds) {
                Holds.Parts -> Column { All(of, inner) }
                Holds.Comes -> Wheel()
                Holds.NotKept -> Paragraph(say(R.string.card_unavailable), Letters.Small)
            }
        }
    }
    // Without parts it's an empty box that can be seen: there is something, and it couldn't be read.
    if (slot.code || slot.holds == Holds.Parts && inner.isEmpty()) CardPiece(isFirst = true, isLast = true, Ground.Code, isInside = true) { Box(Modifier.padding(horizontal = 12.dp, vertical = 8.dp)) { content() } }
    else content()
}

@Composable
private fun OfHeader(of: OfMaker, header: Header, inner: List<Int>) = Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(9.dp), Alignment.CenterVertically) {
    SignOf(header.sign.shown(), 18.dp, if (header.failed) Tone.Brick else Tone.Soft)
    Column(Modifier.weight(1f)) {
        Paragraph(own(header.title), Letters.RowName)
        if (header.detail.isNotEmpty()) Paragraph(own(header.detail), Letters.Small)
    }
    All(of, inner)
}

private fun ToolSign.shown(): Sign = when (this) {
    ToolSign.Edit -> Sign.Pen
    ToolSign.Terminal -> Sign.Terminal
    ToolSign.File -> Sign.File
    ToolSign.Search -> Sign.Search
    ToolSign.Message, ToolSign.Question -> Sign.Bubble
    ToolSign.Room -> Sign.Room
    ToolSign.Globe -> Sign.Globe
    ToolSign.Window -> Sign.Computer
    ToolSign.Fonso, ToolSign.Worker -> Sign.Person
    ToolSign.Task, ToolSign.Stamp -> Sign.Good
    ToolSign.Tool -> Sign.Tool
    ToolSign.Checklist -> Sign.Ticks
    ToolSign.Reader -> Sign.Book
    ToolSign.Memory -> Sign.Brain
}

@Composable
private fun OfText(of: OfMaker, its: io.cortexkit.alfonso.bridge.display.Text) {
    val letters = when {
        its.font == Font.Mono -> Letters.Code
        its.font == Font.Serif -> Letters.Voice
        its.size == Size.Small -> Letters.Small
        its.size == Size.Large -> Letters.Large
        else -> Letters.Body
    }
    // The maker's limit counts lines of its text. A line that breaks here isn't cut in its middle.
    val most = its.mostLines
    val written = its.source.written
    // Finished words have letters of their own. Where the maker wants other ones, or only the first lines, the same words stand there without their marks.
    if (written != null && letters == Letters.Body && its.tone == MakersTone.Plain && most == null) return Finished(of, written)
    val words = remember(its) {
        val all = written?.let(::plainWords) ?: its.source.text
        if (most == null) all else all.lines().let { if (it.size > most) it.take(most.toInt()).joinToString("\n") + "…" else all }
    }
    Paragraph(own(words), letters, its.tone.shown())
}

/** A text of which only the beginning is seen until somebody wants all of it, or some words. */
@Composable
private fun OfSource(of: OfMaker, shows: Shows.Source) {
    val source = shows.source
    val short = remember(source) { if (source.folds) beginning(source.text) else null }
    var isOpen by rememberSaveable(source.text.hashCode()) { mutableStateOf(false) }
    val code = source.kind.let { it is io.cortexkit.alfonso.bridge.display.SourceKind.Code || it is io.cortexkit.alfonso.bridge.display.SourceKind.File }
    val words = if (short == null || isOpen) source.text else short
    Column {
        if (code) CardPiece(isFirst = true, isLast = true, Ground.Code, isInside = true) { Box(Modifier.padding(horizontal = 12.dp, vertical = 9.dp)) { Paragraph(own(words), Letters.Code) } }
        else if (source.written != null) {
            // The beginning is plain, because it can end in the middle of a list or a table.
            if (short == null || isOpen) Finished(of, source.written!!) else Paragraph(own(beginning(plainWords(source.written!!)) ?: words), Letters.Body)
        } else Paragraph(own(words), Letters.Body)
        if (short != null && !isOpen) TextLink(say(R.string.history_show_all), { isOpen = true })
        StepWords.moreLines(source.leftOut)?.let { Paragraph(say(it), Letters.Small) }
    }
}

/** Words that the core has finished, inside of a card. */
@Composable
private fun Finished(of: OfMaker, words: Written) = WrittenWords(words, WordsLook.Body, OpensWhat.WebOnly, remember(of) { PeopleOf { of.face(it) } }, does = remember(of) { tapsIn(of) })

/** Lines of code inside of a card. Their number is small there, or only their beginning is shown. */
@Composable
private fun CodeInside(of: OfMaker, about: String, code: Code) {
    val made = rememberCode("inside $about", code)
    var isOpen by rememberSaveable(about) { mutableStateOf(false) }
    val until = if (isOpen) Long.MAX_VALUE else MOST_INSIDE
    Column(Modifier.fillMaxWidth()) {
        for (chunk in code.chunks) when (chunk) {
            is Chunk.AFile -> OfFile(chunk)
            is Chunk.Small -> Paragraph(say(chunk.words), Letters.Small)
            is Chunk.ACard -> {
                if (chunk.title.isNotEmpty()) OfGroup(chunk, of.opens(chunk.opens))
                for (number in chunk.lines.first..minOf(chunk.lines.last, until)) {
                    CodeLineOf(made, number, isFirst = number == chunk.lines.first, isLast = number == minOf(chunk.lines.last, until), Ground.Code, isInside = true,
                        onTap = remember(of, chunk, number) { of.opensAt(code.lines[(number - 1).toInt()], chunk) })
                }
            }
        }
        if (code.lines.size > until) TextLink(say(R.string.history_show_all), { isOpen = true })
    }
}

/** So many lines of code are made at once at most. */
private const val MOST_INSIDE = 60L

/** What the command prints, among other parts: its newest lines. The page behind "Details" has all of them. */
@Composable
private fun OfPrinting(of: OfMaker, inner: List<Int>) {
    val output = of.step.step.output?.takeIf { it.from != io.cortexkit.alfonso.bridge.chat.Origin.Stored } ?: return All(of, inner)
    val lines = of.step.linesOf(output.text)
    val words = remember(lines, output.text.whole) { output.text.whole ?: lines.takeLast(NEWEST).joinToString("\n") { it.text } }
    CardPiece(isFirst = true, isLast = true, Ground.Code, isInside = true) {
        Box(Modifier.padding(horizontal = 12.dp, vertical = 9.dp)) { if (words.isEmpty()) Paragraph(say(StepWords.noOutput(of.step.step)), Letters.Small) else Paragraph(own(words), Letters.Code) }
    }
}

private const val NEWEST = 12

@Composable
private fun OfPicture(of: OfMaker, name: String) {
    val at = of.step.step.pictures.indexOfFirst { (it.key as? PictureKey.Checksum)?.text == name }
    val shows = of.step.news.pictures.getOrNull(at)
    if (at < 0) Paragraph(say(R.string.card_no_picture), Letters.Small)
    else APicture(shows, of.around) { shows?.let { of.goes(ToStep.Document(OpenDocument.Named(it.opens))) } }
}

/** Somebody by their name. A Fonso has its picture before it. Somebody else, such as a program that has written, comes from the core as a name alone. */
@Composable
private fun OfFonso(of: OfMaker, id: String) = Row(horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically) {
    val isFonso = of.step.step.fonsos.any { it.id == id }
    if (isFonso) Face(of.face(id) ?: FaceOf(null), FaceSize.Line)
    Paragraph(own(of.nameOf(id, text(say(R.string.fonso)))), Letters.RowName)
}

/** @param unnamed for a Fonso whose name nobody knows. An id says nothing to a person. */
private fun OfMaker.nameOf(id: String, unnamed: String): String {
    val fonso = step.step.fonsos.find { it.id == id } ?: return id
    return fonso.name ?: unnamed
}

internal fun OfMaker.face(id: String): FaceOf? = step.news.faces.find { (fonso, _) -> fonso.text == id }?.second?.shown()

/** What the next parts are, as above the output on the app's own page. */
@Composable
private fun OfCaption(of: OfMaker, shows: Shows.Caption, copied: CopyFrom?) {
    val label = own(shows.label)
    val facts = shows.facts.takeIf { it.isNotEmpty() }?.let { own(it.joinToString(" · ")) }
    val copy = say(R.string.copy)
    val scope = rememberCoroutineScope()
    // A page can have several of them, and TalkBack says of each what it takes.
    Section(label, figure = facts, action = copied?.let { from -> SectionAction(copy.saidAs(dotted(listOf(copy, label)))) {
        when (from) {
            is CopyFrom.Text -> of.goes(ToStep.Copies(from.words))
            is CopyFrom.Written -> scope.launch {
                // A report may be long even when only its beginning is drawn.
                val plain = withContext(Dispatchers.Default) { plainWords(from.words) }
                if (plain.isNotEmpty()) of.goes(ToStep.Copies(plain))
            }
        }
    } })
}

@Composable
private fun elapsed(began: Long, ended: Long?): Words? = if (ended != null) say(StepWords.lasted(began, ended)) else timed { now -> StepWords.lasts(began, now) }

/** How high a line of small words is. */
private val LINE = 18.sp

/** @param isQuiet the call did not return an error because it did not answer. */
@Composable
private fun OfState(state: State, isQuiet: Boolean) = Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
    val done = if (state.delivery) Sign.Box else Sign.Good
    val (sign, tone) = when (state.kind) {
        StateKind.Runs -> Sign.Clock to Tone.Link
        StateKind.Ended -> done to Tone.Soft
        StateKind.Accepted -> done to Tone.Moss
        StateKind.Failed -> if (isQuiet) null to Tone.Soft else Sign.Bad to Tone.Brick
        StateKind.Info -> null to Tone.Soft
    }
    // Beside the first line, because a call can say with several of them why it has failed.
    if (sign != null) Box(Modifier.height(with(LocalDensity.current) { LINE.toDp() }), Alignment.Center) { SignOf(sign, 16.dp, tone) }
    Paragraph(own(state.text), Letters.Small, tone)
}

@Composable
private fun OfItems(of: OfMaker, shows: Shows.Items) {
    if (shows.items.isEmpty()) return Paragraph(own(shows.empty), Letters.Small)
    Column {
        CardPiece(isFirst = true, isLast = true, Ground.Plain, isInside = true) { for (nth in shows.items.indices) RowOfPart(of, shows, nth) }
        StepWords.more(shows.leftOut)?.let { Paragraph(say(it), Letters.Small) }
    }
}

/** One row of a part that is a card with rows. Such a card can have thousands of them, so on the page itself each is a piece of its own. */
@Composable
internal fun RowOfPart(of: OfMaker, shows: Shows, nth: Int) {
    if (nth > 0) Box(Modifier.padding(horizontal = 14.dp)) { Hairline() }
    when (shows) {
        is Shows.Facts -> OfFact(shows.facts[nth])
        is Shows.Items -> OfItem(shows.items[nth])
        is Shows.Rows -> OfRow(of, shows.rows[nth])
        else -> Unit
    }
}

/** The name and the fact at the two ends of a line, or all below each other from the same edge when they don't fit. */
@Composable
private fun OfFact(fact: Fact) = Layout(
    {
        Box { Paragraph(own(fact.label), Letters.Second) }
        Box { Paragraph(written(fact.text), Letters.RowName) }
        if (fact.detail.isNotEmpty()) Box { Paragraph(exact(fact.detail), Letters.Code, Tone.Soft) }
    },
    Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 10.dp),
) { parts, constraints ->
    val loose = constraints.copy(minWidth = 0, minHeight = 0)
    val gap = 12.dp.roundToPx()
    val wanted = parts.first().maxIntrinsicWidth(constraints.maxHeight) + gap + parts.drop(1).maxOf { it.maxIntrinsicWidth(constraints.maxHeight) }
    val fits = wanted <= constraints.maxWidth
    val (label, its) = parts.map { it.measure(loose) }.let { it.first() to it.drop(1) }
    val high = its.sumOf { it.height }
    val above = if (fits) 0 else label.height + 2.dp.roundToPx()
    val height = if (fits) maxOf(label.height, high) else above + high
    layout(constraints.maxWidth, height) {
        label.placeRelative(0, if (fits) (height - label.height) / 2 else 0)
        var y = if (fits) (height - high) / 2 else above
        for (one in its) {
            one.placeRelative(if (fits) constraints.maxWidth - one.width else 0, y)
            y += one.height
        }
    }
}

@Composable
private fun OfItem(item: Item) = InTwo({
    Row(horizontalArrangement = Arrangement.spacedBy(9.dp), verticalAlignment = Alignment.CenterVertically) {
        item.tone?.let { Dot(it.dot()) }
        Column {
            Paragraph(own(item.title), Letters.RowName)
            if (item.detail.isNotEmpty()) Paragraph(own(item.detail), Letters.Small)
        }
    }
}) { if (item.end.isNotEmpty()) Paragraph(own(item.end), Letters.Small) }

/** How it stands is at the end of the first line, so that a post of many lines below it has the whole width. */
@Composable
private fun OfRow(of: OfMaker, row: StateRow) {
    val onTap = of.opens(row.opens)
    // A file is opened by its button. Something in it is a row that leads to its place.
    if (row.isFile) return AFile(exact(row.label), row.detail.takeIf { it.isNotEmpty() }?.let(::exact), onTap)
    if (row.opens.let { it is Opens.File && it.spot == null }) return AFile(written(row.label), row.detail.takeIf { it.isNotEmpty() }?.let(::written), onTap)
    io.cortexkit.alfonso.ui.Row(
        written(row.label), row.detail.takeIf { it.isNotEmpty() }?.let(::written), end = if (onTap == null) null else io.cortexkit.alfonso.ui.End.Arrow, onTap = onTap, titleLetters = Letters.RowName,
        corner = row.state?.let { own(it.text) }, cornerTone = row.state?.kind.shown(),
    )
}

/** A path or an id breaks at its own signs, and words between them. */
private fun written(text: String): Words = if (text.none(Char::isWhitespace)) exact(text) else own(text)

private fun MakersTone.dot(): Stands = when (this) {
    MakersTone.Plain, MakersTone.Quiet -> Stands.Idle
    MakersTone.Info, MakersTone.Good -> Stands.Well
    MakersTone.Careful -> Stands.Waits
    MakersTone.Bad -> Stands.Wrong
}

private fun StateKind?.shown() = when (this) {
    StateKind.Runs -> Tone.Link
    StateKind.Accepted -> Tone.Moss
    StateKind.Failed -> Tone.Brick
    StateKind.Ended, StateKind.Info, null -> Tone.Soft
}

// ---- Words ----

/** Paragraphs, lists and quotes of the maker's own words. They are the same blocks as in what a Fonso writes, so they are drawn by the same part. */
@Composable
private fun OfWords(of: OfMaker, at: Int) {
    // How long something takes changes by itself, and a finished paragraph can't. So it's the one of the moment at which it was made.
    val times = HashMap<Pair<Long, Long?>, String>()
    for (piece in of.tree.piecesOf(at)) if (piece is Piece.Elapsed) elapsed(piece.began, piece.ended)?.let { times[piece.began to piece.ended] = text(it) }
    val unnamed = text(say(R.string.fonso))
    val written = remember(of.tree, of.step.step.fonsos, at, times.toMap(), unnamed) {
        of.tree.blockOf(at, { of.nameOf(it, unnamed) }) { times[it.began to it.ended].orEmpty() }?.let { Written(listOf(Numbered(0, it)), null) }
    }
    val people = remember(of) { PeopleOf { of.face(it) } }
    Column {
        if (written != null) WrittenWords(written, WordsLook.Body, NoLinks, people) {} else Below(Gap.Small) { All(of, of.tree.of(at)) }
        // What leads somewhere stands below the paragraph, because there's no link to a thing of the app among words.
        for (piece in of.tree.piecesOf(at)) if (piece is Piece.Opens) of.opens(piece.opens)?.let { TextLink(own(piece.label), it) }
    }
}

/** No address in a maker's page opens anything. */
private val NoLinks = OpensWhat { false }

private fun Tree.piecesOf(at: Int): List<Piece> = (parts[at].shows as? Shows.Words)?.words?.pieces.orEmpty() + of(at).flatMap(::piecesOf)

/** Null for one with something in it that isn't words. Then its parts stand below each other. */
private fun Tree.blockOf(at: Int, name: (String) -> String, time: (Piece.Elapsed) -> String): Block? {
    fun all(parts: List<Int>): List<Block>? = parts.map { blockOf(it, name, time) ?: return null }
    return when (val shows = parts[at].shows) {
        is Shows.Words -> shows.words.block(name, time)
        is Shows.Text -> Block.Paragraph(StyledText(shows.text.source.text, emptyList()))
        Shows.Quote -> all(of(at))?.let(Block::Quote)
        Shows.Bullets -> {
            val bullets = of(at).map { it to (parts[it].shows as? Shows.Bullet ?: return null) }
            Block.List(bullets.firstOrNull()?.second?.number, bullets.map { (place, bullet) -> ListItem(bullet.done, all(of(place)) ?: return null) })
        }
        else -> null
    }
}

private fun MakersWords.block(name: (String) -> String, time: (Piece.Elapsed) -> String): Block {
    val words = pieces.written(name, time)
    val level = heading
    return if (level == null) Block.Paragraph(words) else Block.Heading(level, words)
}

private fun List<Piece>.written(name: (String) -> String, time: (Piece.Elapsed) -> String): StyledText {
    val text = StringBuilder()
    val styles = ArrayList<Styled>()
    fun put(words: String, vararg looks: Style?) {
        val span = Span(text.length.toLong(), (text.length + words.length).toLong())
        text.append(words)
        if (words.isNotEmpty()) for (look in looks) if (look != null) styles += Styled(span, look)
    }
    for (piece in this) when (piece) {
        is Piece.Words -> piece.look.run {
            put(
                piece.text, Style.Strong.takeIf { bold }, Style.Emphasis.takeIf { slanted }, Style.Strikethrough.takeIf { struck }, Style.Code.takeIf { code },
                tone.written()?.let(Style::Toned),
            )
        }
        is Piece.Badge -> put(STANDS_FOR, Style.Badge(piece.text, piece.tone.written() ?: WrittenTone.Neutral))
        is Piece.Fonso -> put(name(piece.id), Style.Mention(NamedInWords.Fonso(piece.id)))
        is Piece.Model -> put(piece.id, Style.Strong)
        is Piece.Elapsed -> put(time(piece))
        is Piece.Opens -> put(piece.label, Style.Strong)
    }
    return StyledText(text.toString(), styles)
}

/** One sign that stands for something without words. */
private const val STANDS_FOR = "\uFFFC"

private fun MakersTone.written(): WrittenTone? = when (this) {
    MakersTone.Plain -> null
    MakersTone.Quiet -> WrittenTone.Muted
    MakersTone.Info -> WrittenTone.Info
    MakersTone.Good -> WrittenTone.Success
    MakersTone.Careful -> WrittenTone.Warning
    MakersTone.Bad -> WrittenTone.Danger
}

@Composable
private fun OfTable(of: OfMaker, table: Table) {
    val unnamed = text(say(R.string.fonso))
    val written = remember(table, of.step.step.fonsos, unnamed) {
        val rows = table.rows.map { row -> TableRow(row.cells.map { cell -> cell.pieces.written({ of.nameOf(it, unnamed) }) { "" } }) }
        Written(listOf(Numbered(0, Block.Table(table.columns.map { it.align() }, table.columns.map { StyledText(it.label, emptyList()) }, rows, null))), null)
    }
    Column {
        WrittenWords(written, WordsLook.Body, NoLinks, remember(of) { PeopleOf { of.face(it) } }) {}
        StepWords.more(table.leftOut)?.let {
            Spacer(Modifier.height(6.dp))
            Paragraph(say(it), Letters.Small)
        }
    }
}

private fun ColumnOfTable.align() = if (numbers) Align.Right else Align.Unset
