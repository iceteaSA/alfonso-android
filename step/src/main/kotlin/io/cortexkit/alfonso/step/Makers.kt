package io.cortexkit.alfonso.step

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.chat.DetailState
import io.cortexkit.alfonso.bridge.chat.Origin
import io.cortexkit.alfonso.bridge.chat.Whole
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.display.PageCard
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.CardPiece
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Ground
import io.cortexkit.alfonso.ui.Hairline
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.ReadingWords
import io.cortexkit.alfonso.words.StepWords
import io.cortexkit.alfonso.written.BeforeLine
import io.cortexkit.alfonso.written.Laid
import io.cortexkit.alfonso.written.LineInCard
import io.cortexkit.alfonso.written.OnWords
import io.cortexkit.alfonso.written.OnePiece
import io.cortexkit.alfonso.written.OpensWhat
import io.cortexkit.alfonso.written.PeopleOf
import io.cortexkit.alfonso.written.Piece
import io.cortexkit.alfonso.written.Sides
import io.cortexkit.alfonso.written.WordsLook
import io.cortexkit.alfonso.written.WordsOnPage
import io.cortexkit.alfonso.written.WrittenWords
import io.cortexkit.alfonso.written.rememberLaid
import io.cortexkit.alfonso.written.rememberWordsOnPage

// The page that the maker of a tool has drawn, or that all of our apps have for a tool whose maker hasn't. Anybody can be a maker, so what stands here is shown and
// does nothing: no address opens, nothing can be typed or sent, and a tap only copies, or leads to a page of the app that the app itself has offered. Its cards
// have no line and no shadow, unlike the app's own.

/** What the parts need of the page around them. */
@Immutable
internal class OfMaker(val step: ShownStep, val tree: Tree, val around: AroundStep, val goes: (ToStep) -> Unit) {
    /** Null for what this app has no page for. */
    fun opens(what: Opens?): (() -> Unit)? = what?.takeIf(around.opens)?.let { { goes(ToStep.Thing(it)) } }

    /** The same for a line of a card: the file of the card, at the place of that line. */
    fun opensAt(line: CodeLine, card: Chunk.ACard): (() -> Unit)? {
        val spot = line.spot ?: return null
        return (card.opens as? Opens.File)?.let { opens(it.copy(spot = spot)) }
    }

    /** A call that didn't answer has not returned an error. */
    val unanswered get() = step.step.row.unanswered
}

/**
 * The page that a tool has for its calls, drawn by its maker or the same in all of our apps.
 *
 * @param width how wide the sheet is. Null until that is known.
 * @param onDetails to the page that the app draws itself, with everything that went into the call and came out of it.
 * @return null while a very long page is still taken apart, or its long texts are measured.
 */
@Composable
internal fun makersPage(
    step: ShownStep, card: PageCard, width: Dp?, about: String, page: PageState, around: AroundStep, does: (OnStep) -> Unit, goes: (ToStep) -> Unit, onDetails: () -> Unit,
): Pieces? {
    val plan = rememberPlan(card) ?: return null
    val tree = plan.tree
    val of = remember(step, tree, around, goes) { OfMaker(step, tree, around, goes) }
    val codes = remember(plan, about) { plan.codes.associate { it.at to ComingCode("$about ${it.at}", it.code) } }
    val taps = remember(of) { tapsIn(of) }
    val texts = HashMap<Int, LongWords>()
    for (its in plan.longWords) key(its.at) { rememberLongWords(its, width, of)?.let { texts[its.at] = it } }
    if (texts.size < plan.longWords.size) return null
    // Which of the folded texts somebody has opened, by what stands in them: their places can be others when the page of a running call goes on.
    var open by rememberSaveable(about) { mutableStateOf(emptyList<Int>()) }
    val pieces = Pieces()
    pieces.one("top") { Spacer(Modifier.height(9.dp)) }
    fun put(root: Root) {
        when (root) {
            is Root.OfLines -> {
                val name = nameOf(tree, root)
                pieces.lines(codes.getValue(root.at), of, if (root.folded == null || name in open) null else root.folded) { open = open + name }
            }
            is Root.OfWords -> {
                val name = nameOf(tree, root)
                pieces.words(root, isOpen = root.beginning == null || name in open) { open = open + name }
            }
            is Root.OfWritten -> {
                val name = nameOf(tree, root)
                pieces.written(root, texts[root.at], of, isOpen = !root.folds || name in open, taps) { open = open + name }
            }
            is Root.OfRows -> pieces.rows(of, root)
            is Root.OfPrinting -> root.inner.forEach(::put)
            is Root.Whole -> pieces.whole(of, root.at)
        }
    }
    // Only one that is still running is followed. A page has one such part.
    val printing = step.step.output?.takeIf { it.from != Origin.Stored }
    for (root in plan.roots) if (root is Root.OfPrinting && printing != null) key(root.at) { pieces.Output(step, about, page, around, does) } else put(root)
    // A maker doesn't always name the pictures that came with the call, and the person still wants to see them.
    val unnamed = remember(step, tree) { tree.doesNotName(step.step.pictures).take(MOST_UNNAMED) }
    pieces.pictures(step, unnamed, around, goes)
    pieces.foot(step, does, onDetails)
    BringsCodes(remember(codes) { codes.values.toList() }, page)
    return pieces
}

private fun nameOf(tree: Tree, root: Root) = (tree.parts[root.at].shows as? Shows.Source)?.source?.text.hashCode()

/** As on the iPhone. All of them are behind "Details". */
private const val MOST_UNNAMED = 8

/** A part that is one piece of the page as it is. */
private fun Pieces.whole(of: OfMaker, at: Int) {
    val shows = of.tree.parts[at].shows
    when {
        shows is Shows.Opens -> of.opens(shows.opens)?.let { opens -> one("part $at") { WayRow(shows.label, opens) } }
        // It has its room at the sides itself, as every heading of the app.
        shows is Shows.Caption -> one("part $at", "section") { OfMakerPart(of, at, isInside = false) }
        else -> one("part $at") { OnPageItself(of, at) }
    }
}

@Composable
private fun OnPageItself(of: OfMaker, at: Int) {
    val shows = of.tree.parts[at].shows
    if (shows is Shows.Group && shows.group.card) return OfMakerPart(of, at, isInside = false)
    val side = if (shows.hasGround()) 16.dp else 20.dp
    Box(Modifier.padding(start = side, end = side, bottom = 12.dp).fillMaxWidth()) { OfMakerPart(of, at, isInside = true) }
}

/** It stands on a ground of its own, which begins further out than words do. */
private fun Shows.hasGround() = this is Shows.Callout || this is Shows.Slot

/** A row that leads somewhere, in the look of the maker's cards. */
@Composable
internal fun WayRow(words: String, onTap: () -> Unit, isInside: Boolean = false) =
    CardPiece(isFirst = true, isLast = true, Ground.Plain, isInside) { Row(own(words), end = End.Arrow, onTap = onTap) }

/** @param until so many lines are seen until somebody wants all of them. Null for all. */
private fun Pieces.lines(its: ComingCode, of: OfMaker, until: Int?, onOpen: () -> Unit) {
    val first = count
    val key = its.about
    its.code.chunks.forEachIndexed { at, chunk ->
        when (chunk) {
            is Chunk.AFile -> one("$key file $at") { OfFile(chunk) }
            is Chunk.Small -> one("$key small $at") { Note(say(chunk.words)) }
            is Chunk.ACard -> {
                val hasTitle = chunk.title.isNotEmpty()
                val all = (chunk.lines.last - chunk.lines.first + 1).toInt()
                val seen = minOf(all, until ?: all)
                if (hasTitle) one("$key title $at") { CardPiece(isFirst = true, isLast = seen == 0, Ground.Plain) { OfGroup(chunk, of.opens(chunk.opens)) } }
                many(seen, { "$key line ${chunk.lines.first + it}" }, "line") { nth ->
                    val number = chunk.lines.first + nth
                    ComingLine(its, number, isFirst = nth == 0 && !hasTitle, isLast = nth == seen - 1, remember(of, chunk, number) { of.opensAt(its.code.lines[(number - 1).toInt()], chunk) })
                }
                if (seen < all) showAll("$key all", onOpen)
            }
        }
    }
    its.pieces = first..<count
}

private fun Pieces.words(its: Root.OfWords, isOpen: Boolean, onOpen: () -> Unit) {
    val pieces = if (isOpen) its.pieces else listOf(its.beginning.orEmpty())
    many(pieces.size, { "words ${its.at} $it" }, if (its.isCode) "code words" else "words") { nth ->
        val (isFirst, isLast) = (nth == 0) to (nth == pieces.lastIndex)
        if (its.isCode) CardPiece(isFirst, isLast, Ground.Plain) {
            Box(Modifier.padding(start = 14.dp, end = 14.dp, top = if (isFirst) 11.dp else 0.dp, bottom = if (isLast) 11.dp else 0.dp)) { Paragraph(own(pieces[nth]), Letters.Code) }
        } else Box(Modifier.padding(start = 20.dp, end = 20.dp, bottom = if (isLast) 12.dp else 0.dp)) { Paragraph(own(pieces[nth]), Letters.Body) }
    }
    if (!isOpen) showAll("words ${its.at} all", onOpen)
    StepWords.moreLines(its.leftOut)?.let { one("words ${its.at} more") { Note(say(it)) } }
}

/** A long text, measured. @property short so many of its pieces are its beginning. */
private class LongWords(val laid: Laid, val on: WordsOnPage, val short: Int)

/** Null until it's measured. When it becomes another text, the one before stays until then. */
@Composable
private fun rememberLongWords(its: Root.OfWritten, width: Dp?, of: OfMaker): LongWords? {
    val on = rememberWordsOnPage(people = remember(of) { PeopleOf { of.face(it) } })
    val laid = if (width == null) null else rememberLaid(its.written, width - BESIDE * 2, edge = BESIDE)
    val high = with(LocalDensity.current) { SHORT.roundToPx() }
    return remember(laid, on, high) { laid?.let { LongWords(it, on, beginning(it.pieces, high)) } }
}

/** So many of these pieces, from the first one on, are at least this high. */
internal fun beginning(pieces: List<Piece>, high: Int): Int {
    var seen = 0
    val last = pieces.indexOfFirst { piece ->
        seen += piece.above + piece.height
        seen >= high
    }
    return if (last < 0) pieces.size else last + 1
}

/** The room at each side of words that stand on the page itself. */
private val BESIDE = 20.dp

/** About as high as [FOLDED] lines, and it grows with the letters. A piece ends only between two lines, so the beginning is a few lines longer. */
private val SHORT = 170.sp

/** @param long null for a text that is short enough to be measured where it's drawn. */
private fun Pieces.written(its: Root.OfWritten, long: LongWords?, of: OfMaker, isOpen: Boolean, taps: (OnWords) -> Unit, onOpen: () -> Unit) {
    if (long == null) one("words ${its.at}") {
        Box(Modifier.padding(start = BESIDE, end = BESIDE, bottom = 12.dp)) { WrittenWords(its.written, WordsLook.Body, OpensWhat.WebOnly, remember(of) { PeopleOf { of.face(it) } }, does = taps) }
    } else {
        val pieces = long.laid.pieces
        val seen = if (isOpen) pieces.size else long.short
        many(seen, { "words ${its.at} ${pieces[it].key}" }, "written") { nth ->
            Box(Modifier.padding(bottom = if (nth == seen - 1) 12.dp else 0.dp)) { OnePiece(long.laid, pieces[nth], long.on, sides = Sides(BESIDE, BESIDE), does = taps) }
        }
        if (seen < pieces.size) showAll("words ${its.at} all", onOpen)
    }
    StepWords.moreLines(its.leftOut)?.let { one("words ${its.at} more") { Note(say(it)) } }
}

/** What a tap in finished words does. A block is always whole here, and the core has no page for a diagram of a tool, so those two lead nowhere. */
internal fun tapsIn(of: OfMaker): (OnWords) -> Unit = { what ->
    when (what) {
        is OnWords.Opens -> (what.target as? Target.Web)?.let { of.goes(ToStep.Web(it)) }
        is OnWords.Fonso -> of.goes(ToStep.Fonso(FonsoId(what.id)))
        is OnWords.ShowsAll, is OnWords.Diagram -> Unit
    }
}

private fun Pieces.showAll(key: String, onOpen: () -> Unit) = one(key) { Box(Modifier.padding(start = 20.dp, bottom = 6.dp)) { TextLink(say(R.string.history_show_all), onOpen) } }

private fun Pieces.rows(of: OfMaker, its: Root.OfRows) {
    val shows = of.tree.parts[its.at].shows
    many(its.count, { "row ${its.at} $it" }, "row") { nth -> CardPiece(nth == 0, nth == its.count - 1, Ground.Plain) { RowOfPart(of, shows, nth) } }
    StepWords.more(its.leftOut)?.let { one("row ${its.at} more") { Note(say(it)) } }
}

@Composable
internal fun CodeLineOf(made: CodeOnPage, number: Long, isFirst: Boolean, isLast: Boolean, ground: Ground = Ground.Plain, isInside: Boolean = false, onTap: (() -> Unit)? = null) {
    val line = made.code.lines[(number - 1).toInt()]
    val before = when (made.code.columns) {
        0 -> BeforeLine.Nothing
        1 -> BeforeLine.Number(line.new, made.code.highest)
        else -> BeforeLine.OldAndNew(line.old, line.new, made.code.highest)
    }
    LineInCard(made.its, number, made.on, isFirst, isLast, before, line.ground, ground, isInside, onTap)
}

/** The name of a place in which something was found, above its lines. */
@Composable
internal fun OfGroup(chunk: Chunk.ACard, onTap: (() -> Unit)?) {
    val detail = chunk.detail.takeIf { it.isNotEmpty() }
    val file = chunk.file
    if (file != null) return Column {
        // The number of its lines unless the maker has something else to say of it.
        val about = dotted(listOfNotNull(file.folder.ifEmpty { null }?.let(::exact), detail?.let(::own) ?: say(ReadingWords.lines(file.lines))))
        AFile(exact(chunk.title), about, onTap)
        Hairline()
        Spacer(Modifier.height(5.dp))
    }
    if (onTap != null) return Row(own(chunk.title), detail?.let(::own), end = End.Arrow, onTap = onTap)
    Column(Modifier.padding(start = 14.dp, end = 14.dp, top = 11.dp, bottom = 2.dp)) {
        Paragraph(own(chunk.title), Letters.RowName)
        if (detail != null) Paragraph(own(detail), Letters.Small)
    }
}

/** A file by its name, with the button that opens it. Without [onOpen] the name stands there alone. */
@Composable
internal fun AFile(name: Words, about: Words?, onOpen: (() -> Unit)?) =
    if (onOpen == null) Row(name, about, titleLetters = Letters.RowName) else ActionRow(name, Action.Button(say(R.string.written_open), onPress = onOpen), about)

@Composable
internal fun OfFile(file: Chunk.AFile) = Column(Modifier.padding(start = 20.dp, end = 20.dp, top = 4.dp, bottom = 8.dp)) {
    InLine {
        if (file.name.isNotEmpty()) Paragraph(own(file.name), Letters.RowName)
        AddedAndRemoved(file.added ?: 0, file.removed ?: 0)
    }
    if (file.folder.isNotEmpty()) Paragraph(exact(file.folder), Letters.Small)
    for (one in file.about) Paragraph(say(one), Letters.Small)
}

/** What stands below the maker's parts: what is still to come of them, and the way to everything that the app knows of the call. */
private fun Pieces.foot(step: ShownStep, does: (OnStep) -> Unit, onDetails: () -> Unit) {
    val its = step.step
    val isReading = its.detail == DetailState.Reading || its.whole == Whole.Reading
    val hasFailed = its.detail == DetailState.Failed || its.whole == Whole.Failed
    if (hasFailed) one("not read") {
        StepWords.whole(Whole.Failed)?.let { Note(say(it)) }
        Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) { SmallButton(say(R.string.try_again), { does(OnStep.Again) }) }
    } else if (isReading) one("comes") { Box(Modifier.padding(start = 22.dp, bottom = 14.dp)) { Wheel() } }
    one("details") { CardPiece(isFirst = true, isLast = true, Ground.Plain) { Row(say(R.string.details), end = End.Arrow, onTap = onDetails) } }
}

/** The color of a few words of the maker. There are only the app's own. */
internal fun io.cortexkit.alfonso.bridge.display.Tone.shown(quiet: Tone = Tone.Soft): Tone = when (this) {
    io.cortexkit.alfonso.bridge.display.Tone.Plain -> Tone.Ink
    io.cortexkit.alfonso.bridge.display.Tone.Quiet -> quiet
    io.cortexkit.alfonso.bridge.display.Tone.Info -> Tone.Link
    io.cortexkit.alfonso.bridge.display.Tone.Good -> Tone.Moss
    io.cortexkit.alfonso.bridge.display.Tone.Careful -> Tone.Amber
    io.cortexkit.alfonso.bridge.display.Tone.Bad -> Tone.Brick
}
