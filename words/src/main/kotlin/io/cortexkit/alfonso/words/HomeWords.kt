package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.Badge
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DockFilter
import io.cortexkit.alfonso.bridge.HeldBack
import io.cortexkit.alfonso.bridge.HomeFacts
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Lane
import io.cortexkit.alfonso.bridge.Lanes
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.PauseWords
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.RowPart
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.Speech
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Unsent
import io.cortexkit.alfonso.bridge.programs.Program

/** The words for the row of a Fonso and for the computers. */
object HomeWords {
    /** The one line that says where a Fonso stands. */
    fun standing(row: HomeRow, now: Long): Timed = standing(row.standing, row.computer, now)

    /** @param on the computer that the Fonso is on, if the page names it. */
    fun standing(standing: Standing, on: ComputerName?, now: Long): Timed = when (standing) {
        is Standing.Refused -> (if (on == null) say(R.string.standing_refused_unknown) else say(R.string.standing_refused, on.calledComputer())).always()
        is Standing.TooOld -> tooOld(standing.older, on).always()
        is Standing.NotAnswering -> notAnswering(standing.lastAnswer, now)
        is Standing.Connecting -> say(R.string.computer_connecting).always()
        Standing.Updating -> say(R.string.computer_updating).always()
        Standing.Archived -> say(R.string.standing_archived).always()
        is Standing.SwitchingTo -> say(R.string.standing_switching, program(standing.program)).always()
        is Standing.SwitchStuck -> say(R.string.standing_switch_stuck, program(standing.program)).always()
        is Standing.MovingTo -> {
            val to = standing.computer
            if (to == null) say(if (standing.waiting) R.string.standing_move_waits_unknown else R.string.standing_moving_unknown).always()
            else say(if (standing.waiting) R.string.standing_move_waits else R.string.standing_moving, to.calledComputer()).always()
        }
        is Standing.Elsewhere -> {
            val where = nameOf(standing.name)
            if (where == null) say(if (standing.notPaired) R.string.standing_elsewhere_not_paired_unknown else R.string.standing_elsewhere_unknown).always()
            else say(if (standing.notPaired) R.string.standing_elsewhere_not_paired else R.string.standing_elsewhere, where).always()
        }
        Standing.Unknown -> say(R.string.standing_unknown).always()
        Standing.NotReadYet -> say(R.string.standing_not_read).always()
        Standing.Unreadable -> say(R.string.standing_unreadable).always()
        is Standing.MovedAway -> Ages.ago(standing.at, now).inside { say(R.string.standing_moved, it) }
        is Standing.NotRunning -> since(standing.endedAt, now, R.string.standing_not_running, R.string.standing_not_running_since)
        is Standing.Admission -> say(if (standing.temporary) R.string.standing_no_messages_yet else R.string.standing_no_messages).always()
        // The computer's own sentence about it, `says`, stands where the Fonso's words are otherwise.
        is Standing.Held -> when (standing.why) {
            HeldBack.NeedsPermission -> say(R.string.standing_waits_permission)
            HeldBack.SpendCheck -> say(R.string.post_spend_check)
            HeldBack.Starting -> say(R.string.standing_starting_chat)
            HeldBack.CouldntStart -> say(R.string.standing_couldnt_start)
        }.always()
        is Standing.Paused -> pauseSentence(standing.words).always()
        Standing.Working -> say(R.string.standing_working).always()
        Standing.Blocked -> say(R.string.standing_blocked).always()
        is Standing.Failed -> Ages.short(standing.at, now).inside { say(R.string.standing_failed_since, it) }
        is Standing.Idle -> since(standing.since, now, R.string.standing_idle, R.string.standing_idle_since)
    }

    /** The pause text is already written in the app's language. */
    fun pauseLine(words: PauseWords): Sentence = pauseText(words.line)

    fun pauseSentence(words: PauseWords): Sentence = pauseText(words.sentence)

    private fun pauseText(written: String): Sentence = if (written.isBlank()) say(R.string.standing_idle)
        else say(R.string.name_alone, Filling.Exact(written))

    /** Whether a computer answers: on the page of the computers, and wherever else one stands. */
    fun reach(reach: Reach, on: ComputerName?, now: Long): Timed = when (reach) {
        Reach.Answering -> say(R.string.computer_connected).always()
        is Reach.Connecting -> say(R.string.computer_connecting).always()
        is Reach.Silent -> notAnswering(reach.lastAnswer, now)
        Reach.Updating -> say(R.string.computer_updating).always()
        is Reach.Refused -> say(R.string.computer_refused).always()
        is Reach.NotPaired -> say(R.string.computer_not_in_account).always()
        is Reach.TooOld -> tooOld(reach.older, on).always()
    }

    /**
     * What stands in place of something that only this computer can say: "studio · Not answering · last seen 2h ago". Null while it answers or is just
     * being connected, because then it's on its way.
     */
    fun away(reach: Reach?, computer: ComputerName?, now: Long): Timed? {
        if (reach == null || reach == Reach.Answering || reach is Reach.Connecting) return null
        val away = this.reach(reach, computer, now)
        return Timed(computerName(computer).then(away.words), away.changesAt)
    }

    /** A longer explanation that's only shown on the computer's own page. */
    fun whySilent(reach: Reach, on: ComputerName): Sentence? = when ((reach as? Reach.Silent)?.reason) {
        SilentReason.MayBeUnpaired -> say(R.string.computer_may_be_unpaired)
        SilentReason.AccountUnreachable -> if (on == null) say(R.string.computer_account_unreachable_unknown) else say(R.string.computer_account_unreachable, on.calledComputer())
        SilentReason.NoAnswer, SilentReason.Failed, null -> null
    }

    internal fun tooOld(older: Older, on: ComputerName?): Sentence = when (older) {
        Older.ThisApp -> say(R.string.computer_update_app)
        Older.TheOther -> if (on == null) say(R.string.computer_update_it_unknown) else say(R.string.computer_update_it, on.calledComputer())
    }

    /** "Connected · 2 Fonsos". */
    fun computer(row: PairedRow, now: Long): Timed = reach(row.reach, row.name, now).let { Timed(it.words.then(fonsos(row.fonsos)), it.changesAt) }

    /** "2 Fonsos". */
    fun fonsos(count: Long): Sentence = count(R.plurals.computer_fonsos, count)

    /** What it works in and on which computer: "Harbour walk · studio". Null when the page names neither. */
    fun place(row: HomeRow): Sentence? {
        val computer = row.computer?.let { computerName(it) }
        return nameOf(row.project)?.let { say(R.string.name_alone, it).then(computer) } ?: computer
    }

    /** Why nothing reaches a Fonso now, or only quietly. */
    fun quiet(quiet: Quiet): Sentence = when (quiet) {
        Quiet.Asleep -> say(R.string.quiet_asleep)
        Quiet.AsleepForRestart -> say(R.string.quiet_restart)
        Quiet.DoNotDisturb -> say(R.string.quiet_do_not_disturb)
    }

    /** What stands in a Fonso's bubble. */
    fun speech(speech: Speech): Line = when (speech) {
        is Speech.Words -> Line.Own(speech.styledText.text)
        Speech.NothingPosted -> Line.Ours(say(R.string.speech_nothing))
        Speech.NotReadYet -> Line.Ours(say(R.string.board_reading))
        // The line below the bubble says why, see `notRead`.
        Speech.CouldntBeRead -> Line.Ours(say(R.string.speech_unreadable))
    }

    /** What stands in place of the lanes. Null when there are some. */
    fun lanes(lanes: Lanes, fonso: String?): Sentence? = when (lanes) {
        is Lanes.Listed -> if (lanes.lanes.isEmpty()) BoardWords.empty(fonso) else null
        Lanes.NoBoard -> say(R.string.board_none)
        Lanes.NotReadYet -> say(R.string.board_reading)
        Lanes.CouldntBeRead -> say(R.string.board_unreadable)
    }

    /** What a folded lane says beside its title. */
    fun lane(lane: Lane): Sentence {
        val open = lane.active + lane.waitingForOthers + lane.waitingForPerson + lane.pending
        return BoardWords.open(open, lane.done)
    }

    /** "Couldn't read the board and asks from studio." Null when everything could be read. */
    fun notRead(row: HomeRow): Sentence? {
        val (named, unknown) = when (row.unreadableParts.toSet()) {
            emptySet<RowPart>() -> return null
            setOf(RowPart.Board) -> R.string.not_read_board to R.string.not_read_board_unknown
            setOf(RowPart.Questions) -> R.string.not_read_asks to R.string.not_read_asks_unknown
            setOf(RowPart.Work) -> R.string.not_read_work to R.string.not_read_work_unknown
            setOf(RowPart.Board, RowPart.Questions) -> R.string.not_read_board_asks to R.string.not_read_board_asks_unknown
            setOf(RowPart.Board, RowPart.Work) -> R.string.not_read_board_work to R.string.not_read_board_work_unknown
            setOf(RowPart.Questions, RowPart.Work) -> R.string.not_read_asks_work to R.string.not_read_asks_work_unknown
            else -> R.string.not_read_all to R.string.not_read_all_unknown
        }
        return if (row.computer == null) say(unknown) else say(named, row.computer.calledComputer())
    }

    /** The dot at "Rooms" in the menu, for somebody who hears the page. Null when there's none. */
    fun rooms(facts: HomeFacts): Sentence? = if (facts.roomsNameYou) say(R.string.rooms_name_you) else null

    /** How the person's own messages to a Fonso stand that haven't left the phone. Null when there are none. */
    fun unsent(row: HomeRow): Sentence? = when (row.unsent) {
        null -> null
        Unsent.Waits -> say(R.string.unsent_waits)
        Unsent.Stopped -> say(R.string.unsent_stopped)
    }

    /** What waits at a Fonso, for somebody who hears the page and doesn't see the number. Null when nothing does. */
    fun deskWaiting(count: Long): Sentence = say(R.string.desk_waiting_count, number(count))

    fun badge(badge: Badge): Sentence? = when {
        badge.exact -> if (badge.waiting == 0L) null else count(R.plurals.badge_waiting, badge.waiting)
        badge.waiting == 0L -> say(R.string.badge_unknown)
        else -> count(R.plurals.badge_at_least, badge.waiting)
    }

    /**
     * What stands on the home page when it has no row.
     *
     * @param computer a paired computer, if there is only one.
     */
    fun empty(facts: HomeFacts, computer: ComputerName?): Heading = when {
        // There are Fonsos then, and only the filter hides them.
        facts.filter == DockFilter.FitsNobody -> Heading(say(R.string.filter_none_home))
        facts.namesRead -> Heading(say(R.string.home_empty), say(R.string.home_empty_do, computer.calledComputer()))
        facts.offline -> Heading(say(R.string.home_offline))
        else -> Heading(say(R.string.home_reading))
    }

    /** Why nothing new can come: the phone has no network, or the proxy of its network is in the way. Null when neither is so. */
    fun offline(facts: HomeFacts, trouble: AccountTrouble?): Sentence? = if (facts.offline) say(R.string.home_offline) else AppWords.proxy(trouble)

    /** For less than 90 seconds, "last seen" would only repeat that it doesn't answer. */
    private fun notAnswering(lastAnswer: Long?, now: Long): Timed {
        if (lastAnswer == null) return say(R.string.computer_not_answering).always()
        val age = Ages.ago(lastAnswer, now)
        if (age.words == say(R.string.age_now)) return Timed(say(R.string.computer_not_answering), age.changesAt)
        return age.inside { say(R.string.computer_not_answering_since, it) }
    }

    private fun since(at: Long?, now: Long, alone: Int, with: Int): Timed =
        if (at == null) say(alone).always() else Ages.ago(at, now).inside { say(with, it) }

    /** The program that a Fonso runs in. For one that this version doesn't know, the computer's own word never reaches the screen. */
    internal fun program(program: Program): Filling = knownProgram(program) ?: calledProgram(null)

    /** What a program is called everywhere in the app. Null for one that this version doesn't know. */
    internal fun knownProgram(program: Program): Filling? = when (program) {
        Program.OpenCode -> R.string.program_opencode
        Program.ClaudeCode -> R.string.program_claude_code
        Program.ModelRunner -> R.string.program_model_runner
        Program.Antigravity -> R.string.program_antigravity
        Program.Pi -> R.string.program_pi
        is Program.Other -> null
    }?.let { words(it) }
}

/** "the board, asks and work". Null when there is nothing to name. */
internal fun listed(parts: List<Filling>, alternatives: Boolean = false): Filling? = when (parts.size) {
    0 -> null
    1 -> parts[0]
    else -> Filling.Listed(parts, alternatives)
}
