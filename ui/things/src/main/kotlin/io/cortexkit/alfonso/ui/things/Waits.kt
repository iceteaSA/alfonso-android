package io.cortexkit.alfonso.ui.things

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.approval.GlanceLine
import io.cortexkit.alfonso.bridge.details.ClosedAsk
import io.cortexkit.alfonso.bridge.details.Outcome
import io.cortexkit.alfonso.ui.ApprovalCard
import io.cortexkit.alfonso.ui.AskCard
import io.cortexkit.alfonso.ui.CardMark
import io.cortexkit.alfonso.ui.ClosedAskCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WAIT_CARD_MARGIN
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.BellWords
import io.cortexkit.alfonso.words.DetailsWords
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.computerName

/** One thing that waits for the person, as the bell and the page of a Fonso show it. A row that can't be read leads nowhere. */
@Composable
fun WaitsCard(row: NeedsRow, margin: PaddingValues = WAIT_CARD_MARGIN, onTap: () -> Unit) {
    val opens = if (row.readable) onTap else null
    val question = row.approvalWords?.approvalHeadline()
        ?: ((row.words as? Words.Approval)?.line as? GlanceLine.Question)?.question?.approvalText(null)
        ?: say(BellWords.question(row))
    val why = BellWords.cantOpen(row)?.let { say(it) }
    val end = timed { now -> BellWords.end(row, now) }
    val age = timed { now -> BellWords.age(row, now) }
    when (row.key) {
        is NeedsKey.Question -> AskCard(
            question, opens, age, marks(row), BellWords.worker(row)?.let { say(it) }, end, why, margin,
            reviewNews = row.reviewNews?.let { say(it) },
        )
        // Its age would stand beside the time that is left, and only that one matters.
        is NeedsKey.Approval -> ApprovalCard(say(BellWords.byline(row)), question, opens, end, if (end == null) age else null, marks(row), why, margin = margin)
        is NeedsKey.Feature -> ApprovalCard(row.computerName?.let { say(computerName(it)) }, question, opens, end, age, sign = Sign.Key, margin = margin)
    }
}

@Composable
private fun marks(row: NeedsRow): List<CardMark> = BellWords.marks(row).map { CardMark(say(it), toneOf(it)) }

private fun toneOf(mark: Line) = when ((mark as? Line.Ours)?.sentence?.resource) {
    R.string.bell_blocking -> Tone.Brick
    R.string.bell_hard_to_undo -> Tone.Amber
    else -> Tone.Soft
}

/** An ask that is closed, in the history of a Fonso. */
@Composable
fun ClosedCard(ask: ClosedAsk, onTap: () -> Unit) {
    val clock = clock()
    val outcome = timed { now -> DetailsWords.closed(ask, now, clock) } ?: return
    ClosedAskCard(own(ask.question.text), ask.answer?.takeIf { it.isNotBlank() }?.let(::own), outcome, ask.outcome == Outcome.Answered, onTap)
}
