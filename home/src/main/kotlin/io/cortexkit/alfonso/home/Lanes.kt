package io.cortexkit.alfonso.home

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.BoardLane
import io.cortexkit.alfonso.bridge.ChainTarget
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Item
import io.cortexkit.alfonso.bridge.Lane
import io.cortexkit.alfonso.bridge.LaneRow
import io.cortexkit.alfonso.bridge.Meta
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.ui.Age
import io.cortexkit.alfonso.ui.AgeForm
import io.cortexkit.alfonso.ui.AnswerPill
import io.cortexkit.alfonso.ui.Bead
import io.cortexkit.alfonso.ui.Beads
import io.cortexkit.alfonso.ui.CardPiece
import io.cortexkit.alfonso.ui.FinishedSteps
import io.cortexkit.alfonso.ui.FoldingCard
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Marked
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Step
import io.cortexkit.alfonso.ui.StepNote
import io.cortexkit.alfonso.ui.ThreadBrief
import io.cortexkit.alfonso.ui.ThreadHead
import io.cortexkit.alfonso.ui.ThreadNote
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.ToldWords
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.BoardWords
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.bridge.Bead as CoreBead
import io.cortexkit.alfonso.bridge.words.StyledText

/** A card with more pieces than this is a piece of the page for each of them. */
internal const val MOST_IN_ONE = 9

/** So many beads fit beside each other on the smallest phone. */
private const val MOST_BEADS = 12

/** What stands below the title of an unfolded lane. */
@Immutable
internal sealed interface LanePart {
    val key: String

    data object Finished : LanePart {
        override val key = "finished"
    }

    data class AStep(val item: Item, val isFinished: Boolean) : LanePart {
        override val key get() = "step ${item.id}"
    }

    data object Unreadable : LanePart {
        override val key = "unreadable"
    }

    data object Running : LanePart {
        override val key = "running"
    }
}

internal fun piecesOf(lane: BoardLane, showsFinished: Boolean): List<LanePart> = buildList {
    // The finished ones are the first in the list, the core says how many.
    val done = lane.finished.toInt()
    // One alone takes no more room than the line that would stand for it.
    if (done > 1) add(LanePart.Finished)
    for (at in (if (showsFinished || done == 1) 0 else done) until lane.items.size) add(LanePart.AStep(lane.items[at], at < done))
    if (lane.unreadableItems > 0) add(LanePart.Unreadable)
    if (lane.running.isNotEmpty()) add(LanePart.Running)
}

/** Under which names [Hand] keeps that a lane is unfolded, that its finished steps are, and the note of one step. */
internal fun laneKey(whose: FonsoId, lane: String) = "lane ${whose.text} $lane"
internal fun finishedKey(whose: FonsoId, lane: String) = "finished ${whose.text} $lane"
private fun noteKey(whose: FonsoId, lane: String, step: String) = "note ${whose.text} $lane $step"

/** A lane as one card, folded or with few steps. */
@Composable
internal fun LaneCard(row: LaneRow, whose: FonsoId, isOpen: Boolean, showsFinished: Boolean, hand: Hand, goes: (ToHome) -> Unit) {
    val lane = row.lane
    val key = laneKey(whose, lane.id)
    val pieces = remember(lane, isOpen, showsFinished) { if (isOpen) piecesOf(lane, showsFinished) else emptyList() }
    FoldingCard(key, isOpen) {
        LaneHead(row, whose, isOpen, goes) { hand.turns(key, !isOpen) }
        for (at in pieces.indices) LanePiece(pieces[at], at == pieces.lastIndex, lane, whose, showsFinished, hand, goes)
    }
}

/** The title of a long one, which is always unfolded. */
@Composable
internal fun LongHead(row: LaneRow, whose: FonsoId, hand: Hand, goes: (ToHome) -> Unit) =
    CardPiece(isFirst = true, isLast = false) { LaneHead(row, whose, true, goes) { hand.turns(laneKey(whose, row.lane.id), false) } }

@Composable
internal fun LongPiece(piece: LanePart, isLast: Boolean, lane: BoardLane, whose: FonsoId, showsFinished: Boolean, hand: Hand, goes: (ToHome) -> Unit) =
    CardPiece(isFirst = false, isLast) { LanePiece(piece, isLast, lane, whose, showsFinished, hand, goes) }

/** A lane before its page is there: what the row of the home page knows of it. It opens as soon as the rest has come. */
@Composable
internal fun BriefLane(lane: Lane, whose: FonsoId, hand: Hand) = FoldingCard(laneKey(whose, lane.id), false) {
    ThreadHead(own(lane.title), false, { hand.turns(laneKey(whose, lane.id), true) }, say(HomeWords.lane(lane)), beads = beadsOf(lane))
}

@Composable
private fun LaneHead(row: LaneRow, whose: FonsoId, isOpen: Boolean, goes: (ToHome) -> Unit, onTurn: () -> Unit) {
    val lane = row.lane
    val status = lane.status?.let { rememberTold(it) }
    val clock = clock()
    val next = if (row.later == null) null else timed { now -> BoardWords.later(row, now, clock) }
    val changed = lane.changedAt
    val marks = if (isOpen) emptyList() else buildList {
        if (lane.waitsForYou) add(Marked(say(R.string.item_your_answer), Tone.Amber))
        if (lane.overdue > 0) add(Marked(say(BoardWords.overdue(lane.overdue)), Tone.Brick))
    }
    ThreadHead(
        own(lane.title.text), isOpen, onTurn, say(BoardWords.folded(lane)),
        age = when {
            next != null -> ({ Paragraph(next, Letters.Meta, Tone.Faint) })
            changed != null -> ({ Age(changed, AgeForm.Short) })
            else -> null
        },
        beads = if (isOpen) null else beadsOf(lane), marks, status?.told, { at -> status?.let { goes(ToHome.Linked(whose, it.targets[at])) } },
    )
    if (isOpen && lane.items.isEmpty() && lane.unreadableItems == 0L && lane.running.isEmpty()) Spacer(Modifier.height(14.dp))
}

@Composable
private fun LanePiece(
    piece: LanePart, isLast: Boolean, lane: BoardLane, whose: FonsoId, showsFinished: Boolean, hand: Hand, goes: (ToHome) -> Unit,
) {
    // The line ends at the last step, whatever small words come behind it.
    val isLastStep = isLast || piece is LanePart.AStep && piece.item === lane.items.lastOrNull() || piece == LanePart.Finished && !showsFinished && lane.finished.toInt() == lane.items.size
    when (piece) {
        LanePart.Finished -> FinishedSteps(if (showsFinished) say(R.string.board_hide_finished) else say(BoardWords.finished(lane)), showsFinished, isLastStep) { hand.turns(finishedKey(whose, lane.id), !showsFinished) }
        is LanePart.AStep -> OneStep(piece.item, whose, lane.id, piece.isFinished && showsFinished, isLastStep, hand, goes)
        LanePart.Unreadable -> BoardWords.unreadableItems(lane)?.let { ThreadNote(say(it), isLast) }
        LanePart.Running -> BoardWords.running(lane)?.let { ThreadNote(say(it), isLast, Sign.People) }
    }
}

@Composable
private fun OneStep(item: Item, whose: FonsoId, lane: String, isFinished: Boolean, isLast: Boolean, hand: Hand, goes: (ToHome) -> Unit) {
    val asks = item.question
    val text = rememberTold(item.text)
    // The Fonso's note to itself, which often has ids in it. It stands there only after a tap. A tap on a step with a question leads to the
    // question instead, and that says more than the note.
    val note = item.followUp.takeIf { asks == null }
    val key = noteKey(whose, lane, item.id)
    val showsNote = note?.let { hand.isOpen(key) }
    val next = if (showsNote == true) note.let { rememberTold(it) } else null
    val taps: (() -> Unit)? = when {
        asks != null -> ({ goes(ToHome.Question(asks)) })
        showsNote != null -> ({ hand.turns(key, !showsNote) })
        else -> null
    }
    Step(
        item.bead.look, say(BoardWords.bead(item.bead)), text.told, isLast, isFinished, taps,
        { goes(ToHome.Linked(whose, text.targets[it])) }, next?.told, { at -> next?.let { goes(ToHome.Linked(whose, it.targets[at])) } }, showsNote,
    ) {
        MetaLine(item.meta, hand)
        item.chainEnd?.let { end ->
            val words = timed { now -> BoardWords.chainEnd(end, now) } ?: return@let
            when (val target = end.target) {
                is ChainTarget.Question -> AnswerPill(words, target.parked != null, isBehind = true)
                is ChainTarget.Fonso -> StepNote(words, Sign.Behind)
            }
        }
    }
}

/** The core makes each page anew, and gives the same words again as long as nothing in them is new. */
@Composable
internal fun rememberTold(words: StyledText): ToldWords = remember(words) { words.shown() }

/** The question that a step waits for, itself or at the end of its chain. */
private val Item.question: QuestionId? get() =
    ((meta as? Meta.Waits)?.target as? Target.YourAnswer)?.question ?: (chainEnd?.target as? ChainTarget.Question)?.question

@Composable
private fun MetaLine(meta: Meta, hand: Hand) {
    val words = timed { now -> BoardWords.meta(meta, now) } ?: return
    when (meta) {
        is Meta.Waits -> when (val target = meta.target) {
            is Target.YourAnswer -> AnswerPill(words, target.parked != null)
            is Target.Fonso -> StepNote(words, Sign.Clock, target.fonso.id?.let { hand.faceOf(it) })
            else -> StepNote(words, Sign.Clock)
        }
        is Meta.WaitEnded -> StepNote(words, Sign.Tick, tone = Tone.Faint)
        is Meta.Due -> StepNote(words, tone = if (meta.overdue) Tone.Brick else Tone.Faint)
        is Meta.ChangedAt -> StepNote(words, tone = Tone.Faint)
        Meta.Nothing -> Unit
    }
}

/** The lanes that have time, as one card with a line for each. */
@Composable
internal fun LaterCard(rows: List<LaneRow>, whose: FonsoId, isOpen: Boolean, hand: Hand) = FoldingCard(whose.text, isOpen) {
    val clock = clock()
    ThreadHead(say(R.string.board_later), isOpen, { hand.turns("later ${whose.text}", !isOpen) }, own(rows.size.toString()), { Paragraph(own(rows.size.toString()), Letters.Meta, Tone.Faint) })
    if (!isOpen) for (row in rows) ThreadBrief(own(row.lane.title.text), timed { now -> BoardWords.later(row, now, clock) })
    Spacer(Modifier.height(14.dp))
}

private val CoreBead.look: Bead get() = when (this) {
    CoreBead.Done -> Bead.Done
    CoreBead.WaitsForYou -> Bead.Yours
    CoreBead.Overdue -> Bead.Late
    CoreBead.Active -> Bead.Active
    CoreBead.WaitsForOther -> Bead.Waits
    CoreBead.Pending -> Bead.Open
    CoreBead.Unknown -> Bead.Unknown
}

/**
 * The beads of a folded lane, in the order of its steps. What isn't finished comes first when there's no room for all: a hidden one of them could
 * hide that something waits for the person.
 */
internal fun beadsOf(lane: BoardLane): Beads = beadsOf(lane.finished.toInt(), lane.items.drop(lane.finished.toInt()).map { it.bead.look })

/** The same from the numbers alone, in the order in which most work goes on. */
internal fun beadsOf(lane: Lane): Beads {
    val open = ArrayList<Bead>()
    // Whatever number a computer sends, no more are made than can be drawn. The rest is only counted.
    fun add(count: Long, bead: Bead) = repeat(minOf(count, 1_000L).toInt()) { open += bead }
    add(lane.active, Bead.Active)
    add(lane.waitingForOthers, Bead.Waits)
    add(lane.waitingForPerson, Bead.Yours)
    add(lane.pending, Bead.Open)
    return beadsOf(minOf(lane.done, 1_000_000L).toInt(), open)
}

private fun beadsOf(done: Int, open: List<Bead>): Beads {
    val shownOpen = minOf(open.size, MOST_BEADS)
    val shownDone = minOf(done, MOST_BEADS - shownOpen)
    return Beads((done - shownDone).toLong(), List(shownDone) { Bead.Done } + open.take(shownOpen), (open.size - shownOpen).toLong())
}
