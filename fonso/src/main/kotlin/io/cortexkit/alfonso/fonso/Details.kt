package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.ClosedLine
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.DetailsFacts
import io.cortexkit.alfonso.bridge.DetailsPage
import io.cortexkit.alfonso.bridge.EventLine
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.ListFacts
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.OnDetails
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.WorkLine
import io.cortexkit.alfonso.bridge.WorkPart
import io.cortexkit.alfonso.bridge.details.Card as WorkCard
import io.cortexkit.alfonso.bridge.details.Doing
import io.cortexkit.alfonso.bridge.details.Event
import io.cortexkit.alfonso.bridge.details.First
import io.cortexkit.alfonso.bridge.details.Happened
import io.cortexkit.alfonso.bridge.details.How
import io.cortexkit.alfonso.bridge.details.ItemChange
import io.cortexkit.alfonso.bridge.details.Older
import io.cortexkit.alfonso.bridge.details.Tab
import io.cortexkit.alfonso.bridge.details.Transcript
import io.cortexkit.alfonso.bridge.details.WholeRequest
import io.cortexkit.alfonso.bridge.details.WorkKind
import io.cortexkit.alfonso.bridge.details.WorkRow
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.features.OnShells
import io.cortexkit.alfonso.bridge.features.OnWorker
import io.cortexkit.alfonso.bridge.features.ShellsPage
import io.cortexkit.alfonso.bridge.features.WorkerPage
import io.cortexkit.alfonso.bridge.worker.State as WorkerState
import io.cortexkit.alfonso.ui.Bead
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Happening
import io.cortexkit.alfonso.ui.JobRow
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.ListOfFonso
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoomInFrame
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Standing
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.ClosedCard
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleCopyDetails
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.TroubleLook
import io.cortexkit.alfonso.ui.things.WaitsCard
import io.cortexkit.alfonso.ui.things.say as sayShared
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Clock
import io.cortexkit.alfonso.words.DetailsWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.WorkerWords
import io.cortexkit.alfonso.words.earliest
import io.cortexkit.alfonso.words.then

/** What a Fonso has done, as [DetailsPage] has it. */
@Immutable
data class Details(
    val of: FonsoId, val work: List<WorkLine>, val open: List<NeedsRow>, val closed: List<ClosedLine>, val timeline: List<EventLine>, val facts: DetailsFacts,
)

/** Null when the page isn't about a Fonso's history, which the core never says. */
fun DetailsPage.shown(): Details? = (view as? View.Details)?.let { Details(it.fonso, work, open, closed, timeline, facts) }

/** Where the details of a Fonso lead. */
sealed interface ToDetails {
    data class Question(val question: QuestionId) : ToDetails
    data class Approval(val approval: ApprovalKey) : ToDetails

    /** Something that waits at a page of its own. */
    data class Waiting(val waits: WaitsKey) : ToDetails

    /** What was said during a work, only to read. */
    data class Read(val transcript: Transcript) : ToDetails

    /** How a consult or a campaign ran, as a picture. */
    data class Run(val run: String) : ToDetails
}

/** The four tabs. The commands are a page of their own for the core, and [Tab] knows only the other three. */
private enum class Shows(val tab: Tab?) { Work(Tab.Work), Asks(Tab.Asks), Timeline(Tab.Timeline), Shells(null) }

/**
 * What a Fonso has done: the work that it has given to others, its questions, what has happened on its board, and the commands that run for it.
 *
 * @param name the Fonso's name, as the home page knows it. Null when it has none.
 * @param details null before the core has said anything about them, or when it speaks of another Fonso.
 * @param room the place in the frame of the home page: bar, color and dock stand around it.
 * @param head the creature and how it stands. The home page draws it, because the board has the same one.
 * @param shells null while that tab was never opened.
 * @param opensShells hears whether the tab with the commands is in front, because they are only read then.
 * @param wantsShells somebody comes for a command, so that tab opens.
 * @param canShowRun the same for the picture of a consult or a campaign.
 * @param computer the one that the Fonso is on, for what is offered there. Null when nobody knows it.
 */
@Composable
fun DetailsScreen(
    fonso: FonsoId, name: String?, details: Details?, shells: ShellsPage?, room: RoomInFrame, head: @Composable () -> Unit, does: (OnDetails) -> Unit,
    doesShells: (OnShells) -> Unit, goes: (ToDetails) -> Unit, opensShells: (Boolean) -> Unit, canShowRun: Boolean = true, computer: ComputerKey? = null,
    wantsShells: Boolean = false, worker: WorkerPage? = null, doesWorker: (OnWorker) -> Unit = {}, workReady: Boolean = true,
    causeActions: TroubleActions? = null,
) {
    // It's the same one for all Fonsos: whoever compares their work wants to see the work of the next one, too.
    var tab by rememberSaveable { mutableStateOf(Shows.Work) }
    val states = Shows.entries.map { key(it, fonso) { rememberPage(fonso.text) } }
    // Another Fonso can be on a computer that doesn't offer the commands. As long as nobody knows whether it does, they are there and say so themselves.
    // The home page holds what is offered for as long as somebody looks at the details, so no tab goes away under a finger.
    val hasShells = LocalOffers.current.has(AppPart.Shells, computer)
    val now = if (tab == Shows.Shells && !hasShells) Shows.Work else tab
    LaunchedEffect(now, fonso) { opensShells(now == Shows.Shells) }
    LaunchedEffect(wantsShells) { if (wantsShells) tab = Shows.Shells }
    val clock = clock()
    ListOfFonso(room, states[now.ordinal]) {
        item("head") { head() }
        item("tabs") { TheTabs(now, hasShells, details, shells) { tab = it } }
        if (now == Shows.Shells) shells(shells, details?.work.orEmpty(), name, doesShells)
        else if (details != null) {
            val isEmpty = details.work.isEmpty() && details.open.isEmpty() && details.closed.isEmpty() && details.timeline.isEmpty()
            // The work and the asks come with separate readings. A list that nobody has read yet says so itself, and "Showing the last details read" above it
            // would be wrong.
            val list = when (now) {
                Shows.Work -> details.facts.work.list
                Shows.Asks -> details.facts.closed
                Shows.Timeline -> details.facts.timeline
                Shows.Shells -> null
            }
            val isUnread = isEmpty || list?.first == First.NotRead
            item("note") { timed { at -> DetailsWords.note(details.facts, isUnread, at) }?.let { Note(it) } }
            // With nothing here and no computer that could bring it, that one sentence is all there is to say.
            if (!isEmpty || details.facts.silent == null) when (now) {
                Shows.Work -> work(details, clock, { goes(ToDetails.Read(it)) }, does)
                Shows.Asks -> asks(details, does, goes)
                Shows.Timeline -> timeline(details, clock, does)
                Shows.Shells -> Unit
            }
        } else item("reading") { RowsCard { Row(say(R.string.details_reading), start = Start.AWheel) } }
    }
    if (workReady) details?.facts?.card?.let { card ->
        val controls = worker?.takeIf { it.about.fonso == fonso && it.about.work == card.row.key }
        OneWork(card, name, canShowRun, does, goes, controls, doesWorker, causeActions)
    }
    shells?.shell?.let { if (now == Shows.Shells) ShellSheet(it, shells, details?.work.orEmpty(), name, doesShells) }
}

@Composable
private fun TheTabs(on: Shows, hasShells: Boolean, details: Details?, shells: ShellsPage?, opens: (Shows) -> Unit) = Tabs(
    Shows.entries.filter { it != Shows.Shells || hasShells }.map { one ->
        val name = say(one.tab?.let(DetailsWords::tab) ?: Sentence(R.string.shells_tab, null, emptyList()))
        val count = when (one) {
            Shows.Work -> details?.facts?.work?.active
            Shows.Asks -> details?.open?.size?.toLong()
            Shows.Timeline -> null
            Shows.Shells -> shells?.list?.runs
        }
        if (count == null || count == 0L) name else name + own(count.toString())
    },
    on.ordinal, { opens(Shows.entries[it]) },
)

// ---- Work ----

/** @param reads leads to what is said during a work. Null while the app has no page for that. */
private fun PageScope.work(details: Details, clock: Clock, reads: ((Transcript) -> Unit)?, does: (OnDetails) -> Unit) {
    val facts = details.facts.work
    if (facts.kinds.size > 1) item("kinds") {
        val kinds = listOf<WorkKind?>(null) + facts.kinds.map { it.kind }
        Chips(
            kinds.mapIndexed { at, kind ->
                val name = say(DetailsWords.choice(kind))
                facts.kinds.getOrNull(at - 1)?.active?.takeIf { it > 0 }?.let { name + own(it.toString()) } ?: name
            },
            setOf(kinds.indexOf(facts.chosen)), { does(OnDetails.Choose(kinds[it])) }, isFilter = true,
        )
    }
    for (part in WorkPart.entries) {
        val heading = DetailsWords.part(part) ?: continue
        val lines = details.work.filter { it.part == part }
        if (lines.isEmpty()) continue
        val count = when (part) {
            WorkPart.Running -> facts.runningCount
            WorkPart.Waiting -> facts.waitingCount
            WorkPart.Paused -> facts.pausedCount
            WorkPart.Other -> null
        }
        item("work section $part", "section") { Section(say(heading), count) }
        rowsCard(lines, { it.key.toString() }) { OfWork(it.row, reads, does) }
    }
    byDay(details.work.filter { it.part == WorkPart.Other }, "work", clock, { it.row.day }) { lines -> rowsCard(lines, { it.key.toString() }) { OfWork(it.row, reads, does) } }
    end(Tab.Work, facts.list, details.work.size, facts.chosen, does)
}

/**
 * Rows with a heading for each day. The days are the phone's: they depend on its time zone, and "Today" is another one after midnight.
 *
 * @param day null for a row whose day nobody knows. Those come last, below no heading.
 */
private fun <T> PageScope.byDay(rows: List<T>, what: String, clock: Clock, day: (T) -> Long?, shows: (List<T>) -> Unit) {
    var from = 0
    while (from < rows.size) {
        val first = day(rows[from])
        var to = from + 1
        while (to < rows.size && clock.isSameDay(first, day(rows[to]))) to++
        if (first != null) item("$what day $first") {
            timed { now -> clock.dayName(first, now) }?.let { Section(it) }
        }
        shows(rows.subList(from, to))
        from = to
    }
}

/** The end of a list: more of it, that there is nothing, or what this version can't read. */
private fun PageScope.end(tab: Tab, list: ListFacts, size: Int, chosen: WorkKind?, does: (OnDetails) -> Unit) {
    if (size == 0) item("empty $tab") {
        val words = say(DetailsWords.empty(tab, list, chosen))
        if (list.first == First.Reading) RowsCard { Row(words, start = Start.AWheel) } else Note(words)
    } else if (list.first == First.Reading && chosen != null) note(say(DetailsWords.empty(tab, list, chosen)))
    DetailsWords.unreadable(list)?.let { note(say(it)) }
    DetailsWords.older(tab, list.older)?.let { words ->
        item("older $tab") {
            // It comes by itself when somebody has scrolled down to here. When that brought nothing, the button is there to try again.
            var asked by remember(tab) { mutableIntStateOf(-1) }
            val asksNow = list.older == Older.More && asked != size
            LaunchedEffect(asksNow) {
                if (!asksNow) return@LaunchedEffect
                asked = size
                does(OnDetails.Older(tab))
            }
            MainButton(say(words), { does(OnDetails.Older(tab)) }, if (list.older == Older.Reading || asksNow) Press.UnderWay else Press.Yes, ButtonLook.Plain)
        }
    }
}

internal val WorkKind.sign get() = when (this) {
    WorkKind.Mason -> Sign.Tool
    WorkKind.Sidekick -> Sign.Search
    WorkKind.Consult -> Sign.Temple
    WorkKind.Campaign -> Sign.Flag
    is WorkKind.Other -> Sign.Box
}

/** Several models have worked on a consult or a campaign, so no single transcript has all of it. A picture shows how it ran. */
private val WorkKind.isRun get() = this == WorkKind.Consult || this == WorkKind.Campaign

@Composable
private fun OfWork(row: WorkRow, reads: ((Transcript) -> Unit)?, does: (OnDetails) -> Unit) = Column {
    val clock = clock()
    val said = timed { now ->
        val time = DetailsWords.time(row.time, now)
        val doing = DetailsWords.doing(row, now, clock)
        // It stands below "Running" already.
        if (row.doing == Doing.Running && time != null) time else Timed(doing.words.then(time?.words), earliest(doing.changesAt, time?.changesAt))
    }
    val isDone = row.doing == Doing.Ended(How.Done)
    val wait = row.launchWait
    val supporting = wait?.reasons?.map { sayShared(it) }.orEmpty()
    val retry = wait?.nextTry?.let { timed { now -> DetailsWords.nextTry(it, now, clock) } }
    val standing = if (wait == null) row.doing.shown() else Stands.Waits
    JobRow(
        row.key.kind.sign, row.title?.let { own(it.text) } ?: say(DetailsWords.kind(row.key.kind)), if (isDone || said == null) null else Standing(standing, said),
        { does(OnDetails.Card(row.key)) }, aside = if (isDone) said else null, badge = if (row.doing is Doing.Ended) null else row.model?.let { own(it.name) },
        over = DetailsWords.of(row)?.let { say(it) }, value = row.score?.let { say(DetailsWords.points(it)) }, below = row.below.toInt(),
        // The computer's prose can be arbitrarily long. A sentence of our own must fit in full.
        standingLines = if (row.trouble != null || row.failure == null) Int.MAX_VALUE else 1,
        supporting = if (retry == null) supporting else supporting + retry,
    )
    val live = row.transcript?.takeIf { row.doing == Doing.Running }
    if (live != null && reads != null) Box(Modifier.padding(start = (62 + 20 * row.below.toInt()).dp, end = 16.dp, bottom = 10.dp)) {
        SmallButton(say(R.string.work_live_transcript), { reads(live) }, look = ButtonLook.Quiet, about = row.title?.let { own(it.text) })
    }
}

private fun Doing.shown(): Stands = when (this) {
    Doing.Running -> Stands.Well
    Doing.WaitsForAnswer, is Doing.WaitsForMoney -> Stands.Waits
    Doing.WaitsForResearch, Doing.Waiting -> Stands.Idle
    is Doing.Paused, is Doing.Other, Doing.Unknown -> Stands.Off
    is Doing.Ended -> when (how) {
        How.Done -> Stands.Well
        How.Failed -> Stands.Wrong
        How.Stopped, is How.Other -> Stands.Off
    }
}

/** Everything about one piece of work. */
@Composable
private fun OneWork(
    card: WorkCard, fonso: String?, canShowRun: Boolean, does: (OnDetails) -> Unit, goes: (ToDetails) -> Unit,
    worker: WorkerPage?, doesWorker: (OnWorker) -> Unit, causeActions: TroubleActions?,
) {
    val row = card.row
    val trouble = row.trouble
    val closes = { does(OnDetails.Card(null)) }
    val kind = say(DetailsWords.kind(row.key.kind))
    val clock = clock()
    val controls = worker?.controls
    val workerFoot = controls != null && (controls.reserves || controls.actions.isNotEmpty() || controls.sending != null)
    Sheet(
        closes, row.title?.let { own(it.text) } ?: kind, DetailsWords.of(row)?.let { say(it) },
        foot = {
            if (row.key.kind.isRun) {
                if (canShowRun) MainButton(say(DetailsWords.showRun(row)), { goes(ToDetails.Run(row.key.id)) })
            } else if (workerFoot && controls != null) {
                val read = card.transcript
                WorkerButtons(controls, row.doing is Doing.Paused, read?.let { { goes(ToDetails.Read(it)) } }, DetailsWords.transcript(card), closes, doesWorker)
            } else {
                card.transcript?.let { read -> DetailsWords.transcript(card)?.let { words -> MainButton(say(words), { goes(ToDetails.Read(read)) }) } }
            }
            if (!workerFoot) MainButton(say(R.string.done), closes, look = ButtonLook.Plain)
        },
    ) {
        RowsCard {
            val took = row.time as? WorkTime.Took
            val since = if (workerFoot) row.time as? WorkTime.Since else null
            timed { now ->
                val doing = WorkerWords.state(controls?.state, fonso)?.let { Timed(it, null) } ?: DetailsWords.doing(row.doing, now, clock)
                val time = if (took == null && since == null) DetailsWords.time(row.time, now) else null
                Timed(doing.words.then(time?.words), earliest(doing.changesAt, time?.changesAt))
            }?.let { Line(kind, it, tone = Tone.Ink) }
            if (since != null) timed { now ->
                val start = clock.moment(since.since, now)
                val time = DetailsWords.time(since, now)
                Timed(start.words.then(time?.words), earliest(start.changesAt, time?.changesAt))
            }?.let { Line(say(R.string.worker_since), it, tone = Tone.Ink) }
            if (trouble != null) TroubleLines(trouble, causeActions, TroubleLook.Work)
            else row.failure?.text?.takeIf { it.isNotBlank() }?.let { reason ->
                SelectionContainer { Row(own(reason), tone = Tone.Soft) }
            }
            val controlState = worker?.controls?.state
            if (controlState == null || controlState == WorkerState.Paused || controlState == WorkerState.Unknown) {
                // Somebody's own words. Without a label nobody could tell what they are about.
                (row.doing as? Doing.Paused)?.reason?.let { Line(say(R.string.quotas_why), own(it.text), tone = Tone.Ink) }
            }
            if (took != null) timed { now -> DetailsWords.tookFromTo(took, now, clock) }?.let { Line(say(R.string.work_took), it, tone = Tone.Ink) }
            DetailsWords.model(row.model, card.effort)?.let { Line(say(R.string.model_label), say(it), tone = Tone.Ink) }
            row.score?.let { Line(say(R.string.work_score_label), say(DetailsWords.points(it)), tone = Tone.Ink) }
        }
        if (card.sessions.size > 1) RowsCard {
            for (one in card.sessions) {
                val transcript = one.transcript
                Row(
                    one.name?.let { own(it.text) } ?: kind, DetailsWords.model(one.model, one.effort)?.let { say(it) },
                    end = if (transcript == null) null else End.Arrow, onTap = if (transcript == null) null else ({ goes(ToDetails.Read(transcript)) }),
                )
            }
        }
        val request = card.request
        Paragraphs(listOf(say(DetailsWords.askedFor(fonso))), Letters.Small)
        if (request is WholeRequest.Words) Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) { Paragraph(own(request.words.text), Letters.Second, Tone.Ink) }
        else DetailsWords.request(request)?.let { Paragraphs(listOf(say(it))) }
        worker?.let { WorkerNotice(it, fonso) }
        // The link's touch target needs room at the end of the scroll, above the sheet's pinned buttons.
        if (trouble?.details != null && causeActions != null) {
            Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) { TroubleCopyDetails(trouble, causeActions) }
        }
    }
    worker?.controls?.question?.let { StopWorker(it, fonso, doesWorker) }
}

// ---- Asks and what has happened ----

private fun PageScope.asks(details: Details, does: (OnDetails) -> Unit, goes: (ToDetails) -> Unit) {
    if (details.open.isNotEmpty()) {
        section(say(R.string.details_open), details.open.size.toLong())
        for (row in details.open) item("open ${row.key}") {
            WaitsCard(row) {
                when (val key = row.key) {
                    is NeedsKey.Question -> goes(ToDetails.Question(key.question))
                    is NeedsKey.Approval -> goes(ToDetails.Approval(key.approval))
                    is NeedsKey.Feature -> goes(ToDetails.Waiting(key.waits))
                }
            }
        }
    }
    if (details.closed.isNotEmpty() || details.open.isNotEmpty()) section(say(R.string.details_closed))
    for (line in details.closed) item("closed ${line.key.text}", "closed") { ClosedCard(line.ask) { goes(ToDetails.Question(line.ask.id)) } }
    end(Tab.Asks, details.facts.closed, details.closed.size, null, does)
}

private fun PageScope.timeline(details: Details, clock: Clock, does: (OnDetails) -> Unit) {
    // Only the last word of the Fonso is what it says now.
    val newest = details.timeline.firstOrNull { it.event.what is Happened.Said }?.key
    byDay(details.timeline, "timeline", clock, { it.event.at }) { lines ->
        lines.forEachIndexed { at, line -> item("event ${line.key}", "event") { OfEvent(line.event, isLast = at == lines.lastIndex, isQuiet = line.key != newest) } }
    }
    end(Tab.Timeline, details.facts.timeline, details.timeline.size, null, does)
}

@Composable
private fun OfEvent(event: Event, isLast: Boolean, isQuiet: Boolean) {
    val clock = clock()
    val line = say(DetailsWords.happened(event, clock))
    when (val what = event.what) {
        is Happened.Said -> Happening(Bead.Said, own(what.words.text), line, isLast, isVoice = true, isQuiet = isQuiet)
        is Happened.Item -> Happening(
            what.bead.shown(), (what.text ?: what.lane)?.let { own(it.text) } ?: line, line, isLast, isGone = what.change == ItemChange.Removed,
        )
        is Happened.LaneAdded -> Happening(Bead.Thread, what.title?.let { own(it.text) } ?: line, line, isLast)
        is Happened.LaneRetired -> Happening(Bead.Thread, what.title?.let { own(it.text) } ?: line, line, isLast, isGone = true)
    }
}
