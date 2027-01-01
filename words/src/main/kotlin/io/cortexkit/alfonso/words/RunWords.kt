package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.run.Card
import io.cortexkit.alfonso.bridge.run.Detail
import io.cortexkit.alfonso.bridge.run.Over
import io.cortexkit.alfonso.bridge.run.Picture
import io.cortexkit.alfonso.bridge.run.RunKind
import io.cortexkit.alfonso.bridge.run.Shown
import io.cortexkit.alfonso.bridge.run.Stands
import io.cortexkit.alfonso.bridge.run.State
import io.cortexkit.alfonso.bridge.run.StepKind
import io.cortexkit.alfonso.bridge.run.Whole
import io.cortexkit.alfonso.bridge.run.Why

/** The words for the picture of how a consult or a campaign ran. The names of its steps and grounds stand there as they are. */
object RunWords {
    /** The title of the run, or what it is when the computer has given none. */
    fun title(shown: Shown): Line = own(shown.title.text) ?: Line.Ours(
        when (shown.kind) {
            RunKind.Consult -> say(R.string.work_consult)
            RunKind.Campaign -> say(R.string.work_campaign)
            is RunKind.Other -> say(R.string.run_kind_run)
        },
    )

    /**
     * The line about the whole: "7 of 12 done · 1 paused · running 24m". When the page couldn't be read anew it says nothing about a
     * run that was still going on, because nobody knows whether it is.
     */
    fun whole(whole: Whole, stands: Stands, now: Long): Timed {
        val steps = say(R.string.run_done, number(whole.done), number(whole.steps))
            .then(if (whole.paused > 0) say(R.string.run_paused_steps, number(whole.paused)) else null)
        val state = state(whole, now) ?: return steps.always()
        if (stands != Stands.Good && !isOver(whole.state)) return steps.always()
        return Timed(steps.then(state.words), state.changesAt)
    }

    private fun isOver(state: State): Boolean = when (state) {
        State.Done, State.Failed, State.Cancelled, State.Skipped -> true
        State.NotStarted, State.Running, State.Waiting, State.WaitsForAnswer, State.Paused, State.WaitsForReview, State.Unknown -> false
    }

    private fun state(whole: Whole, now: Long): Timed? {
        fun timed(words: Int, alone: Int): Timed = time(whole.time, now)?.inside { say(words, it) } ?: say(alone).always()
        return when (whole.state) {
            State.NotStarted -> say(R.string.run_is_pending).always()
            State.Running -> timed(R.string.run_running, R.string.shells_running)
            State.Waiting -> say(R.string.doing_waiting).always()
            State.WaitsForAnswer -> say(R.string.doing_waits_answer).always()
            State.Paused -> say(R.string.run_is_paused).always()
            State.WaitsForReview -> say(R.string.run_is_delivered).always()
            State.Done -> timed(R.string.run_finished, R.string.run_is_finished)
            State.Failed -> timed(R.string.run_failed, R.string.run_is_failed)
            State.Cancelled -> timed(R.string.run_cancelled, R.string.run_is_cancelled)
            State.Skipped -> say(R.string.run_is_skipped).always()
            State.Unknown -> null
        }
    }

    /** That not all steps are here. */
    fun cut(whole: Whole): Sentence? = if (!whole.isCut) null else whole.ofAll?.let { say(R.string.run_showing, number(whole.steps), number(it)) }
        ?: say(R.string.run_showing_first, number(whole.steps))

    /** What has to be said above the picture, or in its place. Null when it's as the computer has it. */
    fun note(page: RunPage): Sentence? {
        val computer: ComputerName = page.computer?.name ?: return say(R.string.run_not_paired)
        val hasPicture = page.shown != null
        return when (val stands = page.stands) {
            Stands.Good -> if (hasPicture) null else say(R.string.run_reading)
            Stands.NotRefreshed -> say(if (hasPicture) R.string.run_old else R.string.run_not_read)
            is Stands.Over -> when (stands.over) {
                Over.NoRecord -> say(R.string.run_no_record, computer.calledComputer())
                Over.NotOffered -> say(R.string.run_not_offered, computer.calledComputer())
                Over.NotThisPhone -> say(R.string.run_not_this_phone, computer.calledComputer())
                Over.NotUnderstood -> say(R.string.run_not_understood, computer.calledComputer())
            }
        }
    }

    // ---- One step ----

    fun name(card: Card): Line = own(card.name.text) ?: Line.Ours(kind(card.kind))

    /** What a step is, for one without a name. */
    private fun kind(kind: StepKind): Sentence = when (kind) {
        StepKind.Classify -> say(R.string.run_kind_classify)
        StepKind.Gather -> say(R.string.run_kind_gather)
        StepKind.Seat -> say(R.string.run_kind_seat)
        StepKind.Reader -> say(R.string.run_kind_reader)
        StepKind.Increment -> say(R.string.run_kind_increment)
        StepKind.Synthesis -> say(R.string.run_kind_synthesis)
        StepKind.Partition -> say(R.string.run_kind_part)
        StepKind.Clarify -> say(R.string.run_kind_clarify)
        StepKind.Plan -> say(R.string.run_kind_plan)
        StepKind.Round -> say(R.string.run_kind_round)
        StepKind.Discussion -> say(R.string.run_kind_discussion)
        StepKind.Aggregate -> say(R.string.run_kind_aggregate)
        StepKind.Decision -> say(R.string.run_kind_decision)
        StepKind.Mint -> say(R.string.run_kind_slice_plan)
        StepKind.Slice -> say(R.string.run_kind_slice)
        StepKind.Verify -> say(R.string.run_kind_verify)
        StepKind.Execution -> say(R.string.work_mason)
        is StepKind.Other -> say(R.string.context_step)
    }

    /** "Claude Opus 5.6 · high": the names that the model and its effort have at the computer. Null when it has said neither. */
    fun model(card: Card): Line? = own(listOfNotNull(card.model?.name, card.effort).filter { it.isNotBlank() }.joinToString(" · "))

    fun state(state: State): Sentence = when (state) {
        State.NotStarted -> say(R.string.bead_pending)
        State.Running -> say(R.string.step_running)
        State.Waiting -> say(R.string.bead_waits)
        State.WaitsForAnswer -> say(R.string.run_state_answer)
        State.Paused -> say(R.string.details_paused)
        State.WaitsForReview -> say(R.string.run_state_delivered)
        State.Done -> say(R.string.bead_done)
        State.Failed -> say(R.string.how_failed)
        State.Cancelled -> say(R.string.ask_cancelled)
        State.Skipped -> say(R.string.run_state_skipped)
        State.Unknown -> say(R.string.context_unknown)
    }

    /** "Running · 24m", or "Failed · Replaced", for which the time would leave no room. */
    fun status(card: Card, now: Long): Timed = status(card, now, state(card.state).always())

    /** A listener has room for the explanation, even when the drawn card doesn't. */
    fun spokenStatus(card: Card, now: Long, clock: Clock): Timed =
        status(card, now, DetailsWords.failure(card.failure?.text, card.cause, now, clock) ?: state(card.state).always())

    private fun status(card: Card, now: Long, state: Timed): Timed {
        if (card.detail is Detail.Replaced) return Timed(state.words.then(say(R.string.perm_state_replaced)), state.changesAt)
        val time = time(card.time, now) ?: return state
        return Timed(state.words.then(time.words), earliest(state.changesAt, time.changesAt))
    }

    /** The computer's own short word about a step, such as "2 of 2 seats", behind [status]. */
    fun detail(card: Card): Line? = when (val detail = card.detail) {
        null, is Detail.Replaced -> null
        is Detail.Words -> own(detail.words.text)
    }

    /** Why another attempt has taken the place of this one, for somebody who listens. A card has no room for it. */
    fun why(card: Card): Sentence? = (card.detail as? Detail.Replaced)?.let {
        when (it.why) {
            Why.RunnerRestarted -> say(R.string.run_why_restarted)
            Why.HitItsTimeLimit -> say(R.string.run_why_limit)
            Why.NoResult -> say(R.string.run_why_no_result)
            Why.RanOutOfTime -> say(R.string.run_why_time)
            Why.NoRecord -> say(R.string.run_why_no_record)
            Why.RunnerNotReached -> say(R.string.run_why_not_reached)
            Why.Other -> say(R.string.run_why_other)
        }
    }

    /** "after “Gather” and “Seat 1”", for somebody who listens. Null for a step that needed none. */
    fun after(card: Card, picture: Picture): Sentence? {
        val before = card.after.mapNotNull { number -> picture.cards.getOrNull(number.coerceIn(0, Int.MAX_VALUE.toLong()).toInt()) }
        return listed(before.map { words(R.string.quoted, marked(it.name.text)) })?.let { say(R.string.run_after, it) }
    }

    /** What a tap does, for somebody who listens. Null for a step without a chat. */
    fun opens(card: Card): Sentence? = card.opens?.let { say(R.string.run_opens_chat) }

    /** A step that is over within a minute says its seconds: "Done · 4s". Everything else is as at any other work. */
    private fun time(time: WorkTime, now: Long): Timed? =
        if (time is WorkTime.Took && time.time < MINUTE) Spans.took(0, time.time).always() else DetailsWords.time(time, now)
}
