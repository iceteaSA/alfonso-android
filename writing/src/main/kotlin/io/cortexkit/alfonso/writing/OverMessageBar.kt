package io.cortexkit.alfonso.writing

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.commands.Card
import io.cortexkit.alfonso.bridge.commands.Doing
import io.cortexkit.alfonso.bridge.commands.Ended
import io.cortexkit.alfonso.bridge.commands.Fact
import io.cortexkit.alfonso.bridge.commands.Field
import io.cortexkit.alfonso.bridge.commands.Given
import io.cortexkit.alfonso.bridge.commands.How
import io.cortexkit.alfonso.bridge.commands.Page
import io.cortexkit.alfonso.bridge.commands.PreviewState
import io.cortexkit.alfonso.bridge.commands.Row as OneValue
import io.cortexkit.alfonso.bridge.commands.Shown
import io.cortexkit.alfonso.bridge.commands.Summary
import io.cortexkit.alfonso.bridge.commands.SummaryStep
import io.cortexkit.alfonso.bridge.commands.Table
import io.cortexkit.alfonso.bridge.commands.Tone as FactTone
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.FactGrid
import io.cortexkit.alfonso.ui.FactOf
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.NumberAtEnd
import io.cortexkit.alfonso.ui.Offer
import io.cortexkit.alfonso.ui.OverCard
import io.cortexkit.alfonso.ui.OverHeading
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Progress
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.SmallField
import io.cortexkit.alfonso.ui.SwitchAtEnd
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.ValueRow
import io.cortexkit.alfonso.ui.WayToAdd
import io.cortexkit.alfonso.ui.WaysToAdd
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.CommandWords
import io.cortexkit.alfonso.words.Heading
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.WritingWords
import io.cortexkit.alfonso.words.computerName

/** What stands above the bar, over the page. */
@Composable
fun OverMessageBar(over: OverPage, to: To, does: (OnOver) -> Unit) {
    val words = remember(to) { CommandWords((to as? To.AFonso)?.name, to.computer) }
    when (over) {
        is OverPage.Names -> OverCard(say(if (to is To.ARoom) R.string.room_members else R.string.project_fonsos), isList = true) {
            over.names.forEachIndexed { at, one ->
                Offer(
                    own(if (one.isEverybody) "@${one.name}" else one.name), { does(OnOver.Mentions(one)) },
                    second = if (one.isEverybody) say(R.string.writing_everybody) else one.computer?.let { say(computerName(it)) }, face = one.face,
                    sign = if (one.isEverybody) Sign.People else null, isAt = at == over.at, isLast = at == over.names.lastIndex,
                    said = say(if (one.isEverybody) Sentence(R.string.writing_mention_everybody, null, emptyList()) else WritingWords.mention(one.name)),
                )
            }
        }
        is OverPage.Commands -> OverCard(say(R.string.writing_commands), isList = true) {
            over.commands.forEachIndexed { at, one ->
                Offer(
                    own(one.title), { does(OnOver.Picks(one.key)) }, say(words.service(one.key)), own(one.summary).takeIf { one.summary.isNotBlank() }, isAt = at == over.at,
                    isLast = at == over.commands.lastIndex,
                )
            }
        }
        is OverPage.ACard -> OverCard(own(over.card.title)) { CardOf(over.card, words, does) }
        is OverPage.AnEnd -> OverCard(own(over.end.title)) { EndOf(over.end, words, does) }
    }
}

/** The tiles in the panel of the creature. */
@Composable
internal fun Ways(ways: List<Way>, most: Long, adds: (Way) -> Unit) {
    if (ways.isEmpty()) return Paragraph(say(WritingWords.full(most)))
    WaysToAdd(
        ways.map { way ->
            when (way) {
                Way.Photo -> WayToAdd(Sign.Picture, say(R.string.writing_photo)) { adds(way) }
                Way.Camera -> WayToAdd(Sign.Camera, say(R.string.call_camera)) { adds(way) }
                Way.Draw -> WayToAdd(Sign.Pen, say(R.string.photo_draw)) { adds(way) }
                Way.File -> WayToAdd(Sign.File, say(R.string.attachment_file)) { adds(way) }
            }
        },
    )
}

// ---- A command ----

@Composable
private fun CardOf(card: Card, words: CommandWords, does: (OnOver) -> Unit) {
    OverHeading(own(card.title), say(words.service(card.key)))
    val first = if (card.doing == null) card.rows.firstOrNull { it.field.isTyped }?.key else null
    for (row in card.rows) Value(row, card.canBeChanged, words, takesFocus = row.key == first, does)
    val doing = card.doing
    if (doing != null) Under(doing, words)
    words.joins(card)?.let { Told(it, Sign.Clock, Tone.Soft) }
    val shown = card.preview.shown
    if (shown != null && doing !is Doing.Summarizes) shown.effect?.takeIf { it.isNotBlank() }?.let { Below { Paragraph(own(it)) } }
    val stands = words.preview(card)
    if (stands != null) {
        val isBad = card.preview.state == PreviewState.IsThere
        Below {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (card.preview.state == PreviewState.Reads) Box(Modifier.padding(end = 9.dp)) { Wheel() }
                Paragraph(say(stands), Letters.Second, if (isBad) Tone.Ink else Tone.Soft)
            }
        }
    }
    if (shown != null) Known(shown, words)
    card.notice?.let { Box(Modifier.padding(top = 8.dp, bottom = 4.dp)) { Paragraph(say(words.notice(it, card.key)), Letters.Second, Tone.Ink) } }
    ((doing as? Doing.Summarizes)?.summary)?.let(words::closing)?.let {
        Box(Modifier.fillMaxWidth().padding(top = 8.dp), Alignment.CenterEnd) { Paragraph(say(it), Letters.Small, Tone.Soft) }
    }
}

private val Field.isTyped get() = this is Field.Text || this is Field.Number || this is Field.Fonso

@Composable
private fun Value(row: OneValue, canBeChanged: Boolean, words: CommandWords, takesFocus: Boolean, does: (OnOver) -> Unit) {
    val name = own(row.label)
    val below = words.value(row)?.let { say(it) }
    fun sets(given: Given) = does(OnOver.Sets(row.key, given))
    when (val field = row.field) {
        is Field.Number -> ValueRow(name, below) {
            NumberAtEnd { SmallField(name, field.text, { sets(Given.Text(it)) }, isNumber = true, isOff = !canBeChanged, isWrong = row.isNotTaken, takesFocus) }
        }
        is Field.Text -> ValueRow(name, below, isWide = true) { SmallField(name, field.text, { sets(Given.Text(it)) }, isOff = !canBeChanged, isWrong = row.isNotTaken, takesFocus = takesFocus) }
        is Field.Fonso -> ValueRow(name, below, isWide = true) { SmallField(name, field.name, { sets(Given.Text(it)) }, isOff = !canBeChanged, isWrong = row.isNotTaken, takesFocus = takesFocus) }
        is Field.Choice -> ValueRow(name, below, isWide = true) {
            val at = field.options.indexOfFirst { it.value == field.chosen }
            Chips(field.options.map { own(it.label) }, if (at < 0) emptySet() else setOf(at), { if (canBeChanged) sets(Given.Choice(field.options[it].value)) }, isInCard = true)
        }
        is Field.Switch -> ValueRow(name, below) { SwitchAtEnd(field.isOn, name, { sets(Given.Switch(it)) }, if (canBeChanged) Press.Yes else Press.UnderWay) }
        Field.Fixed -> if (below != null) Below { Paragraph(below) }
    }
}

/** Something that the app says in a tinted box. */
@Composable
private fun Told(heading: Heading, sign: Sign?, tone: Tone, summary: Summary? = null, words: CommandWords? = null) {
    val part = summary?.takeIf { it.step == SummaryStep.Runs }?.let { of ->
        val all = of.total ?: return@let null
        of.done?.let { if (all > 0) it.toFloat() / all else null }
    }
    Progress(say(heading.title), heading.text?.let { say(it) }, sign, tone, summary?.let { words?.progress(it) }?.let { say(it) }, part)
}

@Composable
private fun Under(doing: Doing, words: CommandWords) {
    val clock = clock()
    val heading = remembered { now -> words.doing(doing, now, clock) }
    val summary = (doing as? Doing.Summarizes)?.summary
    if (summary != null) return Told(heading, summary.step.sign, summary.step.tone, summary, words)
    val waits = doing == Doing.WaitsForApproval
    Told(heading, if (waits) Sign.Hand else null, if (waits) Tone.Amber else Tone.Ink)
}

/** A heading with a time in it, made anew when the time is another one. */
@Composable
private fun remembered(of: (Long) -> Heading): Heading {
    // The part for times knows only one sentence, and this has two. So the last one is kept beside it.
    val last = remember { arrayOfNulls<Heading>(1) }
    timed { now -> of(now).also { last[0] = it }.let { Timed(it.title, it.changesAt) } }
    return checkNotNull(last[0])
}

private val SummaryStep.sign: Sign? get() = when (this) {
    SummaryStep.Runs -> null
    is SummaryStep.WaitsForAccount, SummaryStep.WaitsForCapacity, SummaryStep.Waits -> Sign.Clock
    SummaryStep.WaitsForPerson -> Sign.Person
    is SummaryStep.FailedRun -> Sign.Warning
    SummaryStep.Paused -> Sign.Pause
    is SummaryStep.Finished -> Sign.Good
    is SummaryStep.Stopped -> Sign.Bad
}

private val SummaryStep.tone get() = when (this) {
    is SummaryStep.Finished -> Tone.Moss
    SummaryStep.WaitsForPerson, is SummaryStep.FailedRun -> Tone.Amber
    SummaryStep.Runs -> Tone.Ink
    is SummaryStep.WaitsForAccount, SummaryStep.WaitsForCapacity, SummaryStep.Waits, SummaryStep.Paused, is SummaryStep.Stopped -> Tone.Soft
}

@Composable
private fun Below(content: @Composable () -> Unit) = Box(Modifier.padding(bottom = 10.dp)) { content() }

@Composable
private fun Fact.shown(words: CommandWords) = FactOf(own(label), say(words.fact(this)), if (text == null) Tone.Soft else tone.shown)

private val FactTone.shown get() = when (this) {
    FactTone.Neutral, FactTone.Info -> Tone.Ink
    FactTone.Success -> Tone.Moss
    FactTone.Warning -> Tone.Amber
    FactTone.Danger -> Tone.Brick
}

/** What a command would do, in the service's own facts. */
@Composable
private fun Known(shown: Shown, words: CommandWords) {
    val figure = shown.figure?.let { FactOf(own(it.then.label), say(words.figure(it)), it.then.tone.shown) }
    val facts = shown.facts.map { it.shown(words) } + listOfNotNull(figure)
    if (facts.isNotEmpty()) FactGrid(facts)
    val table = shown.table?.takeIf { it.rows.isNotEmpty() } ?: return
    var isOpen by rememberSaveable { mutableStateOf(false) }
    TextLink(say(if (isOpen) R.string.command_hide else R.string.command_show), { isOpen = !isOpen })
    if (isOpen) Rows(table, words)
}

/** Each row of a table below the other, because no phone is wide enough for a table with many columns. */
@Composable
private fun Rows(table: Table, words: CommandWords) = Column {
    for (row in table.rows) {
        if (row.cells.size == 1 && table.columns.size == 1) {
            FactGrid(listOf(FactOf(own(row.label), say(words.fact(row.cells[0])), row.cells[0].tone.shown)))
            continue
        }
        Box(Modifier.padding(top = 8.dp, bottom = 2.dp)) { Paragraph(own(row.label), Letters.Second, Tone.Ink) }
        FactGrid(row.cells.mapIndexed { at, cell -> FactOf(own(table.columns.getOrElse(at) { "" }), say(words.fact(cell)), cell.tone.shown) })
    }
}

@Composable
private fun EndOf(end: Ended, words: CommandWords, does: (OnOver) -> Unit) {
    OverHeading(own(end.title), say(words.service(end.key)))
    val (sign, tone) = when (end.how) {
        How.Applied, How.Scheduled, How.Started -> Sign.Good to Tone.Moss
        // Somebody has to look: something may still be running, or nobody knows what has happened.
        How.StopIncomplete, How.ReplyNotEnded, How.Open -> Sign.Warning to Tone.Amber
        is How.NothingRan, is How.OtherWord -> Sign.Bad to Tone.Soft
    }
    Progress(say(words.ended(end)), sign = sign, tone = tone)
    if (end.facts.isNotEmpty()) FactGrid(end.facts.map { it.shown(words) })
    // With large letters the second one goes into a line of its own.
    FlowRow(
        Modifier.fillMaxWidth(), if (end.opens == null) Arrangement.End else Arrangement.SpaceBetween, Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        end.opens?.let { opens -> SmallButton(say(words.opens(opens.kind)), { does(OnOver.OpensIt(opens)) }) }
        SmallButton(say(R.string.command_dismiss), { does(OnOver.Dismisses) })
    }
}

/**
 * The quiet line at the end of the chat, for whoever draws the chat: how far a summary is whose card is closed, or that nobody knows yet what
 * became of a run from before the start. Nothing when there's neither.
 */
@Composable
fun CommandAtEnd(page: Page, to: To.AFonso) {
    val words = remember(to) { CommandWords(to.name, to.computer) }
    val clock = clock()
    val run = page.openRun
    val summary = page.summary
    val said: Words = when {
        run != null -> say(words.openRun(run))
        summary != null -> timed { now -> words.line(summary, now, clock) } ?: return
        else -> return
    }
    Row(Modifier.padding(horizontal = 2.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        if (run != null || summary?.step == SummaryStep.Runs) Box(Modifier.padding(end = 9.dp)) { Wheel() }
        Paragraph(said, Letters.Small)
    }
}
