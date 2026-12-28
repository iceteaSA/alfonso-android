package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.journey.Busy
import io.cortexkit.alfonso.bridge.journey.Card
import io.cortexkit.alfonso.bridge.journey.CardState
import io.cortexkit.alfonso.bridge.journey.List as Computers
import io.cortexkit.alfonso.bridge.journey.Lost
import io.cortexkit.alfonso.bridge.journey.Mark
import io.cortexkit.alfonso.bridge.journey.OutOfReach
import io.cortexkit.alfonso.bridge.journey.Refusal
import io.cortexkit.alfonso.bridge.journey.Says
import io.cortexkit.alfonso.bridge.journey.ServiceSaid
import io.cortexkit.alfonso.bridge.journey.Start
import io.cortexkit.alfonso.bridge.journey.StartState
import io.cortexkit.alfonso.bridge.journey.StepIs
import io.cortexkit.alfonso.bridge.journey.StepNote
import io.cortexkit.alfonso.bridge.journey.Stop
import io.cortexkit.alfonso.bridge.journey.StopFailed
import io.cortexkit.alfonso.bridge.journey.StopRefusal
import io.cortexkit.alfonso.bridge.journey.Stuck
import io.cortexkit.alfonso.bridge.journey.Target
import io.cortexkit.alfonso.bridge.journey.WhyStopped

/**
 * The words for moving a Fonso to another computer. The phone isn't one of these computers, so no sentence says "here" or "this computer" for one.
 *
 * @param fonso its name.
 */
class JourneyWords(private val fonso: String?) {
    private val its get() = calledFonso(fonso)
    private val itsFirst get() = calledFonso(fonso)

    // ---- Choosing the computer ----

    /** "Move Juniper to another computer" */
    fun title(): Sentence = say(R.string.journey_title, its)

    /** What stands in place of the computers. Null when they are there. */
    fun list(list: Computers): Sentence? = when (list) {
        is Computers.Are -> null
        Computers.Reading -> say(R.string.journey_reading)
        Computers.NoOther -> say(R.string.journey_no_other)
        Computers.NotConfirmed -> say(R.string.journey_not_confirmed, its)
        Computers.Failed -> say(R.string.journey_not_read)
    }

    fun name(target: Target): Sentence = target.name.named()?.let { say(R.string.name_alone, it) } ?: say(R.string.journey_no_name)

    /** Below its name: whether it can take the Fonso, and what the phone knows of it. */
    fun says(says: Says, now: Long): Timed = when (says) {
        is Says.CanTake -> say(
            when (says.isPaired) {
                true -> R.string.journey_can_take_paired
                false -> R.string.journey_can_take_stranger
                null -> R.string.journey_can_take
            },
        ).always()
        is Says.NotConnected -> says.lastAnswer?.let { at -> Ages.ago(at, now).inside { say(R.string.journey_away_since, it) } } ?: say(R.string.journey_away).always()
        Says.CannotReadMemory -> say(R.string.journey_cannot_read_memory).always()
        is Says.CannotRead -> say(R.string.journey_cannot_read, part(says.service)).always()
        is Says.DoesntRun -> say(R.string.journey_doesnt_run, part(says.service)).always()
        Says.CannotTakeIt -> say(R.string.journey_cannot_take).always()
    }

    /** What a move to this computer does. */
    fun text(from: ComputerName?, to: Target): Sentence = to.name?.let { say(R.string.journey_text, itsFirst, from.calledComputer(), it.calledComputer()) }
        ?: say(R.string.journey_text_unknown, itsFirst, from.calledComputer())

    /** What it costs the person, each a paragraph. */
    fun costs(to: Target): List<Sentence> {
        val name = to.name?.calledComputer()
        fun cost(named: Int, unknown: Int, vararg with: Filling) =
            if (name == null) say(unknown, *with) else say(named, name, *with)
        val costs = to.costs
        val waits = costs.waitsFor.map(::part).distinct()
        return listOfNotNull(
            if (costs.isNotConnected) cost(R.string.journey_cost_away, R.string.journey_cost_away_unknown, its) else null,
            when (val why = costs.outOfReach) {
                null -> null
                OutOfReach.NotPaired -> cost(R.string.journey_cost_stranger, R.string.journey_cost_stranger_unknown, its)
                OutOfReach.MaybeNotPaired -> cost(R.string.journey_cost_maybe_stranger, R.string.journey_cost_maybe_stranger_unknown, its)
                is OutOfReach.TooOld -> if (why.older == Older.ThisApp) cost(R.string.journey_cost_old_app, R.string.journey_cost_old_app_unknown, its)
                    else cost(R.string.journey_cost_old_computer, R.string.journey_cost_old_computer_unknown, its)
            },
            listed(waits)?.let {
                if (waits.size == 1) cost(R.string.journey_cost_waits_one, R.string.journey_cost_waits_one_unknown, it, its)
                else cost(R.string.journey_cost_waits_many, R.string.journey_cost_waits_many_unknown, it, its)
            },
        )
    }

    /** "Move to home-pc" */
    fun button(to: Target): Sentence = to.name?.let { say(R.string.journey_move_yes, it.calledComputer()) } ?: say(R.string.setup_move_yes_unknown)

    // ---- The start ----

    /** What has become of the tap on the button. Null while it's on its way: the wheel says that. */
    fun start(start: Start): Sentence? = when (val state = start.state) {
        StartState.Underway -> null
        StartState.InDoubt -> say(R.string.journey_checking, start.from.calledComputer())
        StartState.DidntStart -> say(R.string.journey_didnt_start)
        is StartState.NotStored -> say(if (state.isFull) R.string.refused_storage_full else R.string.refused_storage)
        is StartState.Refused -> refusal(state.why, start.from, start.to)
    }

    /** What the computer itself has said about a refusal that this version doesn't know. For "Details" only. */
    fun details(start: Start): Line? = own((start.state as? StartState.Refused)?.why?.let { it as? Refusal.Other }?.message)

    private fun refusal(why: Refusal, from: ComputerName?, to: ComputerName?): Sentence = when (why) {
        is Refusal.Busy -> busy(why.busy, from)
        Refusal.MovedAway -> say(R.string.journey_moved_away, itsFirst, from.calledComputer())
        Refusal.TargetIsGone -> (to?.calledComputer()?.let { destination -> say(R.string.journey_target_gone, destination) } ?: say(R.string.journey_target_gone_unknown))
        Refusal.MovesAlready -> say(R.string.journey_moves_already, itsFirst)
        is Refusal.StillArrives -> why.service?.let(::knownPart)?.let { say(R.string.journey_still_arrives, itsFirst, it) } ?: say(R.string.journey_still_arrives_somehow, itsFirst)
        Refusal.TooManyMoves -> say(R.string.journey_too_many_moves, from.calledComputer())
        is Refusal.NotReady -> why.service?.let { say(R.string.journey_not_ready, part(it), its) } ?: say(R.string.journey_not_ready_part, its)
        is Refusal.TargetCannotRead -> why.service?.let { (to?.calledComputer()?.let { destination -> say(R.string.journey_target_cannot_read, destination, part(it), its) } ?: say(R.string.journey_target_cannot_read_unknown, part(it), its)) }
            ?: (to?.calledComputer()?.let { destination -> say(R.string.journey_target_cannot_read_all, destination, its) } ?: say(R.string.journey_target_cannot_read_all_unknown, its))
        is Refusal.NoProjectFolder -> nameOf(why.name)?.let { (to?.calledComputer()?.let { destination -> say(R.string.journey_no_project_folder, destination, it, destination) } ?: say(R.string.journey_no_project_folder_unknown, it)) } ?: say(R.string.setup_move_start_other)
        is Refusal.NoWorkspaceFolder -> nameOf(why.name)?.let { (to?.calledComputer()?.let { destination -> say(R.string.journey_no_workspace_folder, destination, it, destination) } ?: say(R.string.journey_no_workspace_folder_unknown, it)) } ?: say(R.string.setup_move_start_other)
        Refusal.TooManyChats -> say(R.string.journey_too_many_chats, itsFirst)
        Refusal.Declined -> say(R.string.journey_declined, its)
        Refusal.CouldntAsk -> say(R.string.journey_couldnt_ask, from.calledComputer(), its)
        Refusal.NotConnected -> say(R.string.journey_hub_not_ready)
        Refusal.SharingIsOff -> say(R.string.journey_sharing_off, its)
        Refusal.NotThere -> say(R.string.journey_not_there, itsFirst, from.calledComputer())
        is Refusal.Other -> say(R.string.setup_move_start_other)
    }

    private fun busy(busy: Busy, from: ComputerName?): Sentence = when (busy) {
        Busy.Writing -> say(R.string.journey_busy_writing, itsFirst)
        Busy.ChatIsOpen -> say(R.string.journey_busy_open, itsFirst)
        Busy.CannotTell -> say(R.string.journey_busy_unknown, itsFirst, from.calledComputer())
        is Busy.With -> say(R.string.journey_busy_with, itsFirst, part(busy.service))
        Busy.Something -> say(R.string.journey_busy_something, itsFirst)
    }

    // ---- The card ----

    fun cardTitle(card: Card): Sentence = when (card.state) {
        is CardState.Moves, is CardState.StopIsStuck -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_moving_to, destination) } ?: say(R.string.setup_move_to_unknown))
        is CardState.Moved -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_moved, destination) } ?: say(R.string.journey_moved_unknown))
        is CardState.Stopped -> say(R.string.journey_stopped)
    }

    /** Above the steps, when the move is stuck. */
    fun stuck(stuck: Stuck, card: Card): Sentence = when (stuck) {
        is Stuck.CouldntTakeOver -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_stuck_take_over, part(stuck.service), destination, its) } ?: say(R.string.journey_stuck_take_over_unknown, part(stuck.service), its))
        is Stuck.BrokeItsWord -> say(R.string.journey_stuck_broke_word, part(stuck.service))
        Stuck.WaitsForRepair -> say(R.string.journey_stuck)
    }

    /** @param isAway the other computer isn't connected, and the note below says that it can't take the Fonso. */
    fun step(what: StepIs, isAway: Boolean, card: Card): Sentence = when (what) {
        StepIs.Gathers -> say(R.string.journey_step_gathers, its)
        StepIs.Seals -> say(R.string.journey_step_seals)
        StepIs.Waits -> card.to?.calledComputer()?.let { say(if (isAway) R.string.journey_step_waits_away else R.string.journey_step_waits, it) }
            ?: say(if (isAway) R.string.journey_step_waits_away_unknown else R.string.journey_step_waits_unknown)
        StepIs.HandsOver -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_step_hands_over, its, destination) } ?: say(R.string.journey_step_hands_over_unknown, its))
        StepIs.Clears -> say(R.string.journey_step_clears, card.from.calledComputer())
    }

    /** What the mark of a step means, for TalkBack. */
    fun mark(mark: Mark): Sentence = say(
        when (mark) {
            Mark.None -> R.string.room_not_begun
            Mark.Done -> R.string.done
            Mark.Runs -> R.string.details_running
            Mark.Waits -> R.string.bead_waits
            Mark.Failed -> R.string.step_said_failed
        },
    )

    /** Below a step: why it waits, or that it didn't finish. */
    fun note(note: StepNote?, mark: Mark): Sentence? = when (note) {
        null -> if (mark == Mark.Failed) say(R.string.journey_didnt_finish) else null
        StepNote.NotConnected -> say(R.string.journey_note_away, its)
        is StepNote.GetsReady -> say(R.string.journey_note_gets_ready, part(note.service))
        is StepNote.WaitsFor -> say(R.string.journey_step_waits_away, part(note.service))
        StepNote.CannotReachIt -> say(R.string.journey_note_cannot_reach)
        StepNote.Waits -> say(R.string.bead_waits)
    }

    /** That it can't be stopped any more. Null for the rest, which is a button or nothing. */
    fun stop(stop: Stop, card: Card): Sentence? = if (stop == Stop.TooLate) (card.to?.calledComputer()?.let { destination -> say(R.string.journey_too_late, destination) } ?: say(R.string.journey_too_late_unknown)) else null

    fun stopFailed(failed: StopFailed): Sentence = when (failed.why) {
        StopRefusal.Declined -> say(R.string.journey_stop_declined)
        StopRefusal.CouldntAsk -> say(R.string.journey_stop_couldnt_ask, failed.from.calledComputer())
        StopRefusal.NoSuchMove -> say(R.string.journey_stop_no_move, failed.from.calledComputer(), its)
        StopRefusal.Failed -> say(R.string.setup_move_stop_other)
    }

    /** What stands on the card when no step does: how it has ended, or that the stop is stuck. */
    fun end(card: Card): List<Sentence> = when (val state = card.state) {
        is CardState.Moves -> emptyList()
        is CardState.StopIsStuck -> listOf(
            say(R.string.journey_stop_stuck, its, card.from.calledComputer()),
            state.service?.let { say(R.string.journey_stop_stuck_service, part(it), card.from.calledComputer()) } ?: say(R.string.journey_stop_stuck_part, card.from.calledComputer()),
        )
        is CardState.Moved -> listOf((card.to?.calledComputer()?.let { destination -> say(R.string.journey_lives_on, itsFirst, destination) } ?: say(R.string.journey_lives_on_unknown, itsFirst)))
        is CardState.Stopped -> listOf(say(R.string.journey_stays, itsFirst, card.from.calledComputer()), whyStopped(state.why, card))
    }

    /**
     * That the Fonso can't be reached from here any more. Null while it can, and as long as nobody can say it: somebody who has paired the computer
     * already mustn't be asked to add it.
     */
    fun notPaired(card: Card): Sentence? = if ((card.state as? CardState.Moved)?.isPaired == false) (card.to?.calledComputer()?.let { destination -> say(R.string.journey_not_paired, destination) } ?: say(R.string.journey_not_paired_unknown)) else null

    private fun whyStopped(why: WhyStopped, card: Card): Sentence = when (why) {
        WhyStopped.ByPerson -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_stopped_by_you, destination) } ?: say(R.string.journey_stopped_by_you_unknown))
        WhyStopped.CouldntFinish -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_stopped_itself, destination) } ?: say(R.string.journey_stopped_itself_unknown))
        is WhyStopped.ByService -> {
            val service = part(why.service)
            when (why.said) {
                ServiceSaid.HasNewerData -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_service_newer, service, its, destination) } ?: say(R.string.journey_service_newer_unknown, service, its))
                ServiceSaid.CouldntVerify -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_service_not_verified, service, its, destination) } ?: say(R.string.journey_service_not_verified_unknown, service, its))
                ServiceSaid.CouldntPrepare -> say(R.string.journey_service_not_prepared, service, its)
                ServiceSaid.Refused -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_service_refused, service, destination) } ?: say(R.string.journey_service_refused_unknown, service))
            }
        }
    }

    /** What didn't come along, each a paragraph. */
    fun losses(card: Card): List<Sentence> = (card.state as? CardState.Moved)?.losses.orEmpty().map { loss ->
        when (val what = loss.what) {
            Lost.StayedBehind -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_lost_stayed, destination, part(loss.service), its, card.from.calledComputer(), destination) } ?: say(R.string.journey_lost_stayed_unknown, part(loss.service), its, card.from.calledComputer()))
            is Lost.NotCarried -> (card.to?.calledComputer()?.let { destination -> say(R.string.journey_lost_some, part(loss.service), destination, number(what.count)) } ?: say(R.string.journey_lost_some_unknown, part(loss.service), number(what.count)))
        }
    }

    /** The computer's own words for whoever runs the services. For "Details" only. */
    fun details(card: Card): List<Line> = when (val state = card.state) {
        is CardState.Moves, is CardState.StopIsStuck -> emptyList()
        is CardState.Moved -> state.warnings.mapNotNull(::own)
        is CardState.Stopped -> listOfNotNull(own(state.details))
    }
}
