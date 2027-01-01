package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.context.Breakdown
import io.cortexkit.alfonso.bridge.context.Cache
import io.cortexkit.alfonso.bridge.context.Facts
import io.cortexkit.alfonso.bridge.context.Fills
import io.cortexkit.alfonso.bridge.context.Older
import io.cortexkit.alfonso.bridge.context.Part
import io.cortexkit.alfonso.bridge.context.StepRow
import io.cortexkit.alfonso.bridge.context.StepsStand
import io.cortexkit.alfonso.bridge.context.Summary
import io.cortexkit.alfonso.bridge.context.SummaryStands
import io.cortexkit.alfonso.bridge.context.Verdict
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.ContextPage
import io.cortexkit.alfonso.bridge.features.ContextShown
import io.cortexkit.alfonso.bridge.features.OnContext
import io.cortexkit.alfonso.bridge.features.StepsPiece
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Figure
import io.cortexkit.alfonso.ui.Figures
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Marked
import io.cortexkit.alfonso.ui.Meter
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.ShareLine
import io.cortexkit.alfonso.ui.SharesBar
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Total
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shareOf
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ContextWords
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed

/** What fills the chat's context, what became of the prompt's cache, and each step with it. */
internal fun PageScope.context(page: ContextPage, does: (OnContext) -> Unit, actions: TroubleActions? = null) {
    ContextWords.missing(page)?.let { return note(say(it)) }
    val tab = (page.shown as? ContextShown.Tab)?.contextTab ?: return
    val facts = tab.facts
    section(say(R.string.ask_context))
    // Without its computer nothing is on its way, so there's neither a wheel nor "Reading…".
    item("fills") {
        val away = timed { now -> HomeWords.away(page.on?.reach, page.on?.name, now) }
        if (facts.fills == Fills.Reading && away != null) Card { Paragraph(away) } else Filled(facts)
    }
    facts.summary?.let { item("summary") { Summarized(it, tab.summaryTrouble, actions) } }
    if (facts.cache.steps > 0) {
        section(say(R.string.context_cache))
        item("cache") { OfCache(facts.cache) }
    }
    section(say(R.string.context_steps))
    val steps = AllSteps(tab.steps)
    item("how the steps stand") {
        val clock = clock()
        val words = timed { now -> ContextWords.steps(page, tab, now, clock) }
        when {
            tab.facts.steps == StepsStand.Reading && HomeWords.away(page.on?.reach, page.on?.name, 0) != null -> Unit
            words != null -> Note(words)
            // While the services of the computer start, nobody can say yet that there are none.
            steps.isEmpty() && page.isStarting -> RowsCard { Row(say(R.string.context_steps_reading), start = Start.AWheel) }
        }
    }
    // The core reads older ones only when it hears that somebody comes near the last ones. It can't see that by itself.
    val near = steps.size - NEAR
    val hasMore = facts.older == Older.Exist
    val last = steps.lastOrNull()?.key
    val nearOnes = if (hasMore) (maxOf(0, near) until steps.size).mapTo(HashSet()) { steps[it].key } else emptySet<Any>()
    rowsCard(steps, { "step ${it.key.text}" }) { step ->
        if (step.key in nearOnes) NearTheEnd(steps.size, does)
        OfStep(step, isHole = step.key == facts.wholeDownTo && step.key != last)
    }
    if (hasMore && steps.isEmpty()) item("older") { NearTheEnd(0, does) }
    ContextWords.older(facts.older, page.on?.name)?.takeIf { steps.isNotEmpty() }?.let { note(say(it)) }
    if (facts.older == Older.NotLoaded) item("again") { MainButton(say(R.string.try_again), { does(OnContext.NearTheEnd) }, look = ButtonLook.Plain) }
    for (line in ContextWords.leftOut(facts)) note(say(line))
}

/** So many rows before the last one, the next ones are asked for. With a fling they are there before the finger has stopped. */
private const val NEAR = 12

@Composable
private fun NearTheEnd(size: Int, does: (OnContext) -> Unit) = LaunchedEffect(size) { does(OnContext.NearTheEnd) }

/** All steps as one list, without copying them: there can be a hundred thousand, and with each new one only one piece is another. */
private class AllSteps(private val pieces: List<StepsPiece>) : AbstractList<StepRow>(), RandomAccess {
    private val begins = IntArray(pieces.size + 1).also { all -> pieces.forEachIndexed { at, piece -> all[at + 1] = all[at] + piece.steps.size } }
    override val size get() = begins.last()

    override fun get(index: Int): StepRow {
        val found = begins.binarySearch(index)
        val piece = if (found >= 0) found else -found - 2
        return pieces[piece].steps[index - begins[piece]]
    }
}

@Composable
private fun Filled(facts: Facts) {
    val fills = facts.fills
    val words = ContextWords.fills(fills)?.let { say(it) }
    if (fills == Fills.Reading && words != null) return RowsCard { Row(words, start = Start.AWheel) }
    Card {
        when (fills) {
            is Fills.Measured -> Measured(fills.breakdown, facts)
            is Fills.NotManaged -> fills.provider?.let { Total(say(ContextWords.tokens(it)), say(R.string.context_in_prompt)) }
            Fills.Reading, Fills.CannotBreakDown, Fills.StartsWithNextMessage, Fills.NotRead -> Unit
        }
        if (words != null) Paragraph(words)
    }
}

@Composable
private fun Measured(of: Breakdown, facts: Facts) {
    val clock = clock()
    of.total?.let { Total(say(ContextWords.tokens(it)), say(ContextWords.total(of)), of.used?.let { used -> say(ContextWords.share(used)) }) }
    timed { now -> ContextWords.note(of, now, clock) }?.let { Paragraph(it, Letters.Small) }
    ContextWords.old(facts)?.let { Paragraph(say(it), Letters.Small, Tone.Amber) }
    ContextWords.past(of.isPastTheWindow)?.let { Paragraph(say(it), Letters.Small, Tone.Brick) }
    SharesBar(of.stretches.map { it.shown() })
    for (row in of.parts) ShareLine(shareOf(row.part), say(ContextWords.part(row)), say(ContextWords.size(row)))
    of.rest?.let { ShareLine(shareOf(null), say(ContextWords.part(null as Part?)), say(ContextWords.tokens(it))) }
}

@Composable
private fun Summarized(summary: Summary, trouble: Trouble?, actions: TroubleActions?) = RowsCard {
    val clock = clock()
    val title = timed { now -> ContextWords.summary(summary, now, clock).let { Timed(it.title, it.changesAt) } } ?: return@RowsCard
    val text = timed { now -> ContextWords.summary(summary, now, clock).let { said -> said.text?.let { Timed(it, said.changesAt) } } }
    Column {
        val textInRow = if (trouble == null) ContextWords.summaryMessage(summary)?.let { say(it) } ?: text else null
        Row(title, textInRow, end = ContextWords.progress(summary)?.let { End.Value(say(it)) })
        if (trouble != null) Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 14.dp)) {
            TroubleLines(trouble, actions, inCard = true)
            // A retry time still applies alongside the explanation; the generic pause note doesn't.
            val showsRetry = when (summary.stands) {
                SummaryStands.PausedAfterFailure, SummaryStands.WaitsForSpendLimit, SummaryStands.WaitsForSpendCheck -> true
                else -> false
            }
            if (showsRetry && text != null) Paragraph(text, Letters.Second)
        }
        summary.progress?.takeIf { it.all > 0 }?.let { Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 14.dp)) { Meter(it.done.toFloat() / it.all) } }
    }
}

@Composable
private fun OfCache(cache: Cache) = Figures(
    listOfNotNull(
        cache.read?.let { Figure(say(ContextWords.share(it)), say(ContextWords.cacheRead())) },
        Figure(own(cache.busts.toString()), say(ContextWords.busts(cache)), if (cache.busts > 0) Tone.Brick else Tone.Ink),
        Figure(own(cache.steps.toString()), say(ContextWords.steps(cache))),
    ),
)

@Composable
private fun OfStep(step: StepRow, isHole: Boolean) {
    val clock = clock()
    val more = ContextWords.notes(step).map { Marked(say(it), Tone.Soft) } + if (isHole) listOf(Marked(say(ContextWords.hole()), Tone.Amber)) else emptyList()
    val stands = when {
        step.isBust -> Stands.Wrong
        step.verdict == Verdict.Stable -> Stands.Well
        step.verdict == Verdict.Warning -> Stands.Waits
        else -> Stands.Idle
    }
    Row(
        say(ContextWords.verdict(step.verdict)), ContextWords.figures(step)?.let { say(it) }, Start.ADot(stands),
        tone = if (step.isBust) Tone.Brick else Tone.Ink, more = more, aside = timed { now -> clock.moment(step.at, now) },
        corner = ContextWords.kept(step)?.let { say(it) },
    )
}
