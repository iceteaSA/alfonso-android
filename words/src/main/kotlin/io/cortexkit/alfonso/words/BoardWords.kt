package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.Bead
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.BoardLane
import io.cortexkit.alfonso.bridge.BoardState
import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.ChainEnd
import io.cortexkit.alfonso.bridge.ChainTarget
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.LaneRow
import io.cortexkit.alfonso.bridge.Meta
import io.cortexkit.alfonso.bridge.Parked
import io.cortexkit.alfonso.bridge.Running
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.bridge.WorkKind

/** The words for a Fonso's board. The titles, the states and the steps themselves are the Fonso's own and don't come from here. */
object BoardWords {
    /**
     * What stands above the lanes, or in their place: that there are none, or that they are old. Null when there's nothing to say.
     *
     * @param hasLanes whether the page has any lane.
     * @param fonso the Fonso's name.
     * @param on the computer it's on, if the page names it.
     */
    fun state(board: BoardFacts, hasLanes: Boolean, fonso: String?, on: ComputerName?): Sentence? = when (board.state) {
        BoardState.NotReadYet -> when (board.trouble) {
            null -> say(R.string.board_reading)
            BoardTrouble.Fails -> say(R.string.board_unreadable)
            BoardTrouble.CantBeRead -> say(R.string.board_cant_be_read)
            BoardTrouble.NotOffered -> say(R.string.board_not_offered, on.calledComputer())
        }
        BoardState.NoBoard -> say(R.string.board_none)
        BoardState.Board -> when (board.trouble) {
            // A board of which some lanes can't be read isn't an empty one.
            null -> if (hasLanes || board.unreadableLanes > 0) null else empty(fonso)
            BoardTrouble.Fails -> say(R.string.board_old)
            BoardTrouble.CantBeRead -> say(R.string.board_old_cant_be_read)
            BoardTrouble.NotOffered -> say(R.string.board_old_not_offered, on.calledComputer())
        }
    }

    /** How old the board is, "Last read 12m ago", for a page whose computer doesn't answer. Null when the board is so now. */
    fun age(board: BoardFacts, now: Long): Timed? = board.asOf?.let { at -> Ages.ago(at, now).inside { say(R.string.board_as_of, it) } }

    internal fun empty(fonso: String?): Sentence = nameOf(fonso)?.let { say(R.string.board_empty, it) } ?: say(R.string.board_empty_unknown)

    /** How many lanes this version can't read. Null when it can read all. */
    fun unreadableLanes(board: BoardFacts): Sentence? = board.unreadableLanes.takeIf { it > 0 }?.let { count(R.plurals.board_unreadable_lanes, it) }

    /** The same for the steps of one lane. */
    fun unreadableItems(lane: BoardLane): Sentence? = lane.unreadableItems.takeIf { it > 0 }?.let { count(R.plurals.board_unreadable_items, it) }

    /** What a folded lane says: "3 open · 1 overdue". What can't be read counts as open, because nobody knows that it's finished. */
    fun folded(lane: BoardLane): Sentence {
        val open = open(lane.items.size - lane.finished + lane.unreadableItems, lane.finished)
        return if (lane.overdue > 0) open.then(overdue(lane.overdue)) else open
    }

    internal fun open(open: Long, finished: Long): Sentence = when {
        open > 0 -> count(R.plurals.lane_open, open)
        finished > 0 -> say(R.string.lane_all_done)
        else -> say(R.string.lane_no_items)
    }

    fun overdue(count: Long): Sentence = count(R.plurals.lane_overdue, count)

    /** The line behind which the finished steps are folded. */
    fun finished(lane: BoardLane): Sentence = say(R.string.board_finished, number(lane.finished))

    /** The button below the first three things that need the person: "4 more". */
    fun more(count: Long): Sentence = say(R.string.board_show_more, number(count))

    /** What stands beside the title of a lane that has time: "next: 28 Dec". Null for the others. */
    fun later(row: LaneRow, now: Long, clock: Clock): Timed? = row.later?.let { at ->
        val day = clock.dayToCome(at, now)
        Timed(say(R.string.board_later_next, Filling.Time(day.text)), day.changesAt)
    }

    /** The work that runs for the whole board: "3 workers running · 1 consult". */
    fun running(running: List<Running>): Sentence =
        work(running) { count(R.plurals.board_workers, it) } ?: say(R.string.board_no_work)

    /** The same below one lane, "2 workers on this thread". Null when nothing runs for it. */
    fun running(lane: BoardLane): Sentence? = work(lane.running) { count(R.plurals.board_workers_on_lane, it) }

    private fun work(running: List<Running>, workers: (Long) -> Sentence): Sentence? {
        val others = running.filter { it.kind is WorkKind.Other }.sumOf { it.count }
        val known = running.filter { it.count > 0 }.mapNotNull {
            when (it.kind) {
                WorkKind.Worker -> workers(it.count)
                WorkKind.Consult -> count(R.plurals.board_consults, it.count)
                // Several kinds without a name are one number, because the page couldn't tell them apart.
                is WorkKind.Other -> null
            }
        }
        val all = if (others > 0) known + count(R.plurals.board_other_work, others) else known
        return all.reduceOrNull { line, next -> line.then(next) }
    }

    /** The one line below a step. Null when it has none. */
    fun meta(meta: Meta, now: Long): Timed? = when (meta) {
        is Meta.Waits -> waits(meta.target, meta.since, now)
        is Meta.WaitEnded -> ended(meta).behind(meta.since, now)
        is Meta.Due -> due(meta, now)
        is Meta.ChangedAt -> Ages.changed(meta.at, now)
        Meta.Nothing -> null
    }

    /** "Waits for you", "Waiting on Moss", without a time. */
    internal fun waitsFor(target: Target): Sentence =
        if (target is Target.YourAnswer) say(R.string.bead_waits_for_you) else waits(target, null, 0).words

    private fun waits(target: Target, since: Long?, now: Long): Timed {
        val age = since?.let { Ages.short(it, now) }
        fun alone(sentence: Int) = say(sentence).then(age?.words).let { Timed(it, age?.changesAt) }
        val what = when (target) {
            is Target.YourAnswer -> return yourAnswer(target.parked, since, now)
            is Target.Described -> quoted(target.words.text)?.let { words(R.string.quoted, it) } ?: return alone(R.string.item_waiting_outside)
            Target.Outside -> return alone(R.string.item_waiting_outside)
            is Target.Fonso -> nameOf(target.fonso.name) ?: return age?.insideSpan { say(R.string.item_waiting_since_unknown, it) }
                ?: say(R.string.item_waiting_unknown).always()
            Target.Worker -> return alone(R.string.item_waiting_worker)
            Target.Consult -> return alone(R.string.item_waiting_consult)
            Target.Ci -> return alone(R.string.item_waiting_ci)
            Target.Timer -> return alone(R.string.item_waiting_timer)
            Target.GitHub -> return alone(R.string.item_waiting_github)
            Target.Git -> return alone(R.string.item_waiting_git)
            Target.File -> return alone(R.string.item_waiting_file)
            Target.Watcher -> return alone(R.string.item_waiting_watcher)
        }
        return age?.insideSpan { say(R.string.item_waiting_since, what, it) } ?: say(R.string.item_waiting, what).always()
    }

    /** A question to the person: it waits for them, or they have put it off. */
    private fun yourAnswer(parked: Parked?, since: Long?, now: Long): Timed {
        val (at, alone, with) = if (parked == null) Triple(since, R.string.item_your_answer, R.string.item_your_answer_since)
        else Triple(parked.since, R.string.item_parked, R.string.item_parked_since)
        if (at == null) return say(alone).always()
        return Ages.short(at, now).inside { say(with, it) }
    }

    private fun ended(meta: Meta.WaitEnded): Sentence = when (val target = meta.target) {
        is Target.YourAnswer -> say(if (meta.removed) R.string.removed_you else R.string.ended_you)
        is Target.Fonso -> nameOf(target.fonso.name)?.let { say(if (meta.removed) R.string.removed_fonso else R.string.ended_fonso, it) }
            ?: say(if (meta.removed) R.string.removed_fonso_unknown else R.string.ended_fonso_unknown)
        is Target.Described, Target.Outside -> other(meta, R.string.ended_outside)
        Target.Worker -> other(meta, R.string.ended_worker)
        Target.Consult -> other(meta, R.string.ended_consult)
        Target.Ci -> other(meta, R.string.ended_ci)
        Target.Timer -> other(meta, R.string.ended_timer)
        Target.GitHub -> other(meta, R.string.ended_github)
        Target.Git -> other(meta, R.string.ended_git)
        Target.File -> other(meta, R.string.ended_file)
        Target.Watcher -> other(meta, R.string.ended_watcher)
    }

    private fun other(meta: Meta.WaitEnded, ended: Int) = say(if (meta.removed) R.string.removed_other else ended)

    /** The core says whether it's late. The clock on the screen may be a moment ahead of it and never contradicts it. */
    private fun due(due: Meta.Due, now: Long): Timed {
        if (due.overdue) return Spans.since(due.at, now, overdue)
        return Spans.until(due.at, now, dueIn) ?: say(R.string.item_due_now).always()
    }

    private val overdue = SpanForms(R.plurals.item_overdue_minutes, R.plurals.item_overdue_hours, R.plurals.item_overdue_days)
    private val dueIn = SpanForms(R.plurals.item_due_in_minutes, R.plurals.item_due_in_hours, R.plurals.item_due_in_days)

    /** What the wait of a step waits for in the end, in a second line. */
    fun chainEnd(end: ChainEnd, now: Long): Timed = when (val target = end.target) {
        is ChainTarget.Question -> yourAnswer(target.parked, end.since, now)
        is ChainTarget.Fonso -> (nameOf(target.fonso.name)?.let { say(R.string.name_alone, it) } ?: say(R.string.another_fonso)).behind(end.since, now)
    }

    private fun Sentence.behind(since: Long?, now: Long): Timed {
        val age = since?.let { Ages.short(it, now) } ?: return always()
        return Timed(then(age.words), age.changesAt)
    }

    /** How a step stands, for somebody who hears the page: everybody else sees the color of its bead. */
    fun bead(bead: Bead): Sentence = when (bead) {
        Bead.Done -> say(R.string.bead_done)
        Bead.WaitsForYou -> say(R.string.bead_waits_for_you)
        Bead.Overdue -> say(R.string.bead_overdue)
        Bead.Active -> say(R.string.bead_active)
        Bead.WaitsForOther -> say(R.string.bead_waits)
        Bead.Pending -> say(R.string.bead_pending)
        Bead.Unknown -> say(R.string.bead_unknown)
    }

}
