package io.cortexkit.alfonso.home

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.BoardState
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HeldBack
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.LaneRow
import io.cortexkit.alfonso.bridge.Lanes
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.bridge.Speech
import io.cortexkit.alfonso.bridge.Standing as Stand
import io.cortexkit.alfonso.bridge.Unsent
import io.cortexkit.alfonso.bridge.artifacts.Page
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Says
import io.cortexkit.alfonso.ui.LocalWindowLayout
import io.cortexkit.alfonso.ui.SaysNote
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignedNote
import io.cortexkit.alfonso.ui.Standing
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.StandsRow
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Told
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.WaitsCard
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ArtifactWords
import io.cortexkit.alfonso.words.BoardWords
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

/** So many cards of what waits stand there at first. */
private const val FIRST_NEEDS = 3

/** A board that this phone has read since then counts as new enough to say nothing about it. */
private const val NEW_ENOUGH = 5 * 60 * 1_000L

/**
 * The page of one Fonso, from its creature down to what runs for it.
 *
 * @param board null for the moment in which the core hasn't given it yet. Then the lanes are those of the row, with their titles and beads.
 */
internal fun PageScope.fonso(row: HomeRow, board: Board?, beside: TabBeside?, offline: Sentence?, hand: Hand, does: (OnHome) -> Unit, goes: (ToHome) -> Unit) {
    item("head", "head") { Head(row, offline, hand, goes) }
    if (board != null && board.needs.isNotEmpty()) needs(row, board.needs, hand, goes)
    // One tab alone is none: then the board has a heading as every other part of a page.
    if (beside == null) section(say(R.string.board_heading), lanesOf(row, board)?.toLong())
    else item("tabs", "tabs") { TheTabs(lanesOf(row, board), beside) }
    if (beside?.isOn == true) artifacts(beside.page, does, goes) else lanes(row, board, hand, goes)
}

/**
 * The tab beside the board.
 *
 * @property page null for the moment in which the core hasn't given it yet.
 */
internal class TabBeside(val page: Page?, val isOn: Boolean, val turns: (Boolean) -> Unit)

@Composable
private fun TheTabs(lanes: Int?, beside: TabBeside) {
    val names = listOf(say(R.string.board_tab), say(R.string.artifacts_tab))
    val figures = listOf(lanes?.let { own(it.toString()) }, ArtifactWords.count(beside.page)?.let { say(it) })
    // Above the headings of the second tab there's room already.
    Column(Modifier.padding(top = 10.dp, bottom = if (beside.isOn) 0.dp else 8.dp)) {
        Tabs(
            names.zip(figures) { name, figure -> if (figure == null) name else name.saidAs(name + figure) }, if (beside.isOn) 1 else 0, { beside.turns(it == 1) },
            figures = figures, headingAt = 0.takeIf { LocalWindowLayout.current is WindowLayout.Desk },
        )
    }
}

/** How many lanes there are, as far as it's known. Null when it isn't, and for none. */
private fun lanesOf(row: HomeRow, board: Board?): Int? {
    if (board != null && board.facts.state != BoardState.NotReadYet) return board.lanes.size.takeIf { it > 0 }
    return (row.lanes as? Lanes.Listed)?.takeUnless { it.more }?.lanes?.size?.takeIf { it > 0 }
}

@Composable
private fun Head(row: HomeRow, offline: Sentence?, hand: Hand, goes: (ToHome) -> Unit) {
    val words = "words ${row.fonso.text}"
    val held = row.standing as? Stand.Held
    // A sentence of the computer about why it takes no turns stands in the place of its own words.
    val line = held?.says?.let(Line::Own) ?: HomeWords.speech(row.speech)
    val card = held?.card
    val told = if (held?.says == null) (row.speech as? Speech.Words)?.let { rememberTold(it.styledText) } else null
    val stands = timed { now -> HomeWords.standing(row, now) }
    Says(
        row.face.shown(), row.fonso.text, told?.told ?: Told(say(line)), hand.isOpen(words), { hand.turns(words, it) }, stands?.let { row.standing.withWords(it) },
        isPale = row.quiet == Quiet.Asleep || row.quiet == Quiet.AsleepForRestart,
        isOurs = line is Line.Ours || held?.says != null,
        onTap = if (card == null) null else ({ goes(ToHome.Approval(card)) }),
        onLink = { at -> told?.let { goes(ToHome.Linked(row.fonso, it.targets[at])) } },
    ) {
        row.quiet?.let { SaysNote(say(HomeWords.quiet(it)), if (it == Quiet.DoNotDisturb) Sign.BellOff else Sign.Quiet) }
        HomeWords.unsent(row)?.let { SaysNote(say(it), Sign.Send, if (row.unsent == Unsent.Stopped) Tone.Amber else Tone.Soft) }
        HomeWords.notRead(row)?.let { SaysNote(say(it), tone = Tone.Faint) }
        offline?.let { SaysNote(say(it), Sign.Away) }
    }
}

/** The head of the details: the same creature and the same line, without its words. */
@Composable
internal fun LowHead(row: HomeRow) {
    val stands = timed { now -> HomeWords.standing(row, now) }
    StandsRow(
        row.face.shown(), row.fonso.text, stands?.let { row.standing.withWords(it) }, HomeWords.place(row)?.let { say(it) },
        isPale = row.quiet == Quiet.Asleep || row.quiet == Quiet.AsleepForRestart,
    )
}

/** The color of the dot before the words that say where a Fonso stands. */
internal val Stand.dot: Stands get() = when (this) {
    Stand.Working -> Stands.Well
    is Stand.Paused, is Stand.Idle, Stand.Blocked, is Stand.SwitchingTo, is Stand.MovingTo -> Stands.Idle
    is Stand.Admission -> if (temporary) Stands.Waits else Stands.Wrong
    is Stand.Held -> when (why) {
        HeldBack.NeedsPermission, HeldBack.SpendCheck -> Stands.Waits
        HeldBack.Starting -> Stands.Idle
        HeldBack.CouldntStart -> Stands.Wrong
    }
    is Stand.SwitchStuck, is Stand.Failed -> Stands.Wrong
    is Stand.Refused, is Stand.TooOld, is Stand.NotAnswering, is Stand.Connecting, Stand.Updating, Stand.Archived, is Stand.Elsewhere, Stand.Unknown,
    Stand.NotReadYet, Stand.Unreadable, is Stand.MovedAway, is Stand.NotRunning,
    -> Stands.Off
}

private fun Stand.withWords(words: io.cortexkit.alfonso.ui.Words) = Standing(dot, words, tone, showsDot = this !is Stand.Paused)

/** An error that nobody has seen yet stands there in the color of danger. The core gives another standing once its chat was seen. */
private val Stand.tone get() = if (this is Stand.Failed) Tone.Brick else Tone.Soft

// ---- What waits for the person ----

private fun PageScope.needs(row: HomeRow, needs: List<NeedsRow>, hand: Hand, goes: (ToHome) -> Unit) {
    val key = "needs ${row.fonso.text}"
    val showsAll = hand.isOpen(key)
    section(say(R.string.board_heading_needs_you), row.badge.waiting.takeIf { it > 0 }, tone = Tone.Amber)
    for (one in if (showsAll) needs else needs.take(FIRST_NEEDS)) {
        item("needs ${one.key.named}", "needs") { WaitsCard(one) { goes(one.key.leads()) } }
    }
    val rest = needs.size - FIRST_NEEDS
    if (rest > 0) item("more needs") {
        Box(Modifier.padding(start = 24.dp)) { TextLink(if (showsAll) say(R.string.board_show_fewer) else say(BoardWords.more(rest.toLong())), { hand.turns(key, !showsAll) }) }
    }
}

private val NeedsKey.named: String get() = when (this) {
    is NeedsKey.Approval -> "approval ${approval.computer.text} ${approval.id.text}"
    is NeedsKey.Question -> "question ${question.text}"
    is NeedsKey.Feature -> "page ${waits.feature} ${waits.code} ${waits.computer.text}"
}

private fun NeedsKey.leads(): ToHome = when (this) {
    is NeedsKey.Approval -> ToHome.Approval(approval)
    is NeedsKey.Question -> ToHome.Question(question)
    is NeedsKey.Feature -> ToHome.Waiting(waits)
}

// ---- The board ----

private fun PageScope.lanes(row: HomeRow, board: Board?, hand: Hand, goes: (ToHome) -> Unit) {
    val listed = row.lanes as? Lanes.Listed
    // Only a board that this phone has never read in full. The row knows a little of it already, and that's more than nothing.
    val isUnread = board == null || board.facts.state == BoardState.NotReadYet
    val facts = board?.facts
    if (isUnread) {
        facts?.takeIf { it.trouble != null }?.let { one -> BoardWords.state(one, false, row.name, row.computer) }?.let { note(say(it)) }
            ?: HomeWords.lanes(row.lanes, row.name)?.let { note(say(it)) }
        for (lane in listed?.lanes.orEmpty()) item("lane ${lane.id}", "lane") { BriefLane(lane, row.fonso, hand) }
        return
    }
    BoardWords.state(board.facts, board.lanes.isNotEmpty(), row.name, row.computer)?.let { note(say(it)) }
    // The line below the creature says already when a computer that doesn't answer was seen last.
    if (board.facts.asOf != null && row.standing !is Stand.NotAnswering) item("age") { BoardAge(board.facts) }
    val (later, now) = board.lanes.partition { it.later != null }
    for (lane in now) lane(lane, row.fonso, hand, lane.lane.startsOpen, goes)
    if (later.isNotEmpty()) later(later, row.fonso, hand, goes)
    BoardWords.unreadableLanes(board.facts)?.let { note(say(it)) }
    if (board.facts.running.isNotEmpty()) item("runs") { SignedNote(Sign.People, say(BoardWords.running(board.facts.running))) }
}

@Composable
private fun BoardAge(facts: BoardFacts) {
    val words = timed { now -> if (now - (facts.asOf ?: now) < NEW_ENOUGH) null else BoardWords.age(facts, now) } ?: return
    Note(words)
}

private fun PageScope.lane(row: LaneRow, whose: FonsoId, hand: Hand, startsOpen: Boolean, goes: (ToHome) -> Unit) {
    val lane = row.lane
    val isOpen = hand.isOpen(laneKey(whose, lane.id), startsOpen)
    val showsFinished = hand.isOpen(finishedKey(whose, lane.id))
    val pieces = if (isOpen) piecesOf(lane, showsFinished) else emptyList()
    // Each piece gets only what never changes, so one in which nothing is new isn't even looked at again.
    if (pieces.size <= MOST_IN_ONE) return item("lane ${lane.id}", "lane") { LaneCard(row, whose, isOpen, showsFinished, hand, goes) }
    // A long one is made of pieces, so that only what is seen of it is made.
    item("lane ${lane.id}", "head of a lane") { LongHead(row, whose, hand, goes) }
    for (at in pieces.indices) {
        val piece = pieces[at]
        item("lane ${lane.id} ${piece.key}", "step") { LongPiece(piece, at == pieces.lastIndex, lane, whose, showsFinished, hand, goes) }
    }
}

private fun PageScope.later(rows: List<LaneRow>, whose: FonsoId, hand: Hand, goes: (ToHome) -> Unit) {
    val isOpen = hand.isOpen("later ${whose.text}")
    item("later", "later") { LaterCard(rows, whose, isOpen, hand) }
    // Whoever has unfolded them wants to see what is in them.
    if (isOpen) for (row in rows) lane(row, whose, hand, startsOpen = true, goes)
}
