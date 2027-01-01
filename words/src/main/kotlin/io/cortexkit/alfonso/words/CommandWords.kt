package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.commands.Card
import io.cortexkit.alfonso.bridge.commands.CommandKey
import io.cortexkit.alfonso.bridge.commands.Doing
import io.cortexkit.alfonso.bridge.commands.Ended
import io.cortexkit.alfonso.bridge.commands.Fact
import io.cortexkit.alfonso.bridge.commands.Field
import io.cortexkit.alfonso.bridge.commands.Figure
import io.cortexkit.alfonso.bridge.commands.How
import io.cortexkit.alfonso.bridge.commands.Notice
import io.cortexkit.alfonso.bridge.commands.OpenRun
import io.cortexkit.alfonso.bridge.commands.OpensKind
import io.cortexkit.alfonso.bridge.commands.PreviewState
import io.cortexkit.alfonso.bridge.commands.Row
import io.cortexkit.alfonso.bridge.commands.Summary
import io.cortexkit.alfonso.bridge.commands.SummaryStep
import io.cortexkit.alfonso.bridge.commands.WhyNothing

/**
 * The words for commands with "/" and for what became of them. What a command is called, what it says that it would do, its values
 * and its facts are the words of its service, and stand on the card as they are.
 *
 * @property fonso the name of the Fonso whose chat it is.
 * @property computer the one that the chat is on.
 */
class CommandWords(private val fonso: String?, private val computer: ComputerName?) {
    /** The service that has a command, in grey behind its title. */
    fun service(key: CommandKey): Sentence = partName(key.service)

    /** What a fact says. A dash if the app can't read it. */
    fun fact(fact: Fact): Line = own(fact.text) ?: Line.Ours(say(R.string.command_dash))

    /** "61% (was 78%)", the number that a command would change. */
    fun figure(figure: Figure): Line {
        val then = nameOf(figure.then.text) ?: return Line.Ours(say(R.string.command_dash))
        val was = nameOf(figure.was) ?: return fact(figure.then)
        return Line.Ours(say(R.string.command_was, then, was))
    }

    /** What has to be said about one of the values. Null when it's taken and can be changed. */
    fun value(row: Row): Sentence? = when {
        row.isNotTaken -> say(R.string.command_not_taken)
        row.field is Field.Fixed -> say(R.string.command_fixed, marked(row.label))
        else -> null
    }

    /** How it stands with the preview: what is missing, or why the command can't run now. Null when it can, and what it does is on the card. */
    fun preview(card: Card): Sentence? = when (card.preview.state) {
        PreviewState.NeedsValues -> say(R.string.command_needs_values)
        PreviewState.Reads -> if (card.preview.shown == null) say(R.string.command_reading) else null
        PreviewState.Failed -> say(R.string.command_not_read)
        PreviewState.IsThere -> card.preview.shown?.let { shown -> if (shown.isPossible) null else cannot(shown.reason, card.key.service) }
    }

    /** New reasons can come at any time. The person never sees one, only that it can't run. */
    private fun cannot(reason: String?, service: String): Sentence = when (reason) {
        "nothing_to_land" -> say(R.string.command_cant_nothing)
        "queued_in_recent_tail" -> say(R.string.command_cant_recent, calledFonso(fonso))
        "thinking_hold" -> say(R.string.command_cant_thinking, calledFonso(fonso))
        "summary_running" -> say(R.string.command_cant_summary)
        "not_managed" -> say(R.string.command_cant_not_managed, part(service))
        "not_bound" -> say(R.string.command_cant_not_there, part(service))
        "nothing_running" -> say(R.string.command_nothing_running)
        "program_not_answering" -> say(R.string.command_program_silent)
        "not_supported_here" -> say(R.string.command_program_cant)
        "already_on" -> say(R.string.command_already_on)
        "already_off" -> say(R.string.command_already_off)
        else -> say(R.string.command_cant_other)
    }

    /** What TalkBack says for the button. It names the command, so that nobody presses it for another one. */
    fun run(card: Card): Sentence = nameOf(card.title)?.takeIf { card.doing !is Doing.Runs }?.let { say(R.string.command_run, it) }
        ?: say(R.string.command_running)

    /** What stands on the button, right beside the name of the command. */
    fun runShort(card: Card): Sentence = say(if (card.doing is Doing.Runs) R.string.command_running else R.string.command_run_short)

    /** Above "Run" while Context and Memory Manager already does by itself what the command asks for. */
    fun joins(card: Card): Heading? =
        if (card.joinsSummary) Heading(say(R.string.command_joins), say(R.string.command_joins_text)) else null

    /** What is under way. */
    fun doing(doing: Doing, now: Long, clock: Clock): Heading = when (doing) {
        Doing.ReadsFirst -> Heading(say(R.string.command_reading))
        Doing.Checks -> Heading(say(R.string.approval_verifying))
        Doing.Runs -> Heading(say(R.string.command_running))
        Doing.WaitsForApproval -> Heading(say(R.string.command_waits_for_approval))
        Doing.LooksWhatHappened -> Heading(say(R.string.command_looks))
        is Doing.Summarizes -> doing.summary?.let { summary(it, now, clock) } ?: Heading(say(R.string.command_begins))
    }

    /** What the person has to know before the next press. */
    fun notice(notice: Notice, key: CommandKey): Sentence = when (notice) {
        is Notice.NothingRan -> nothing(notice.why, key)
        Notice.Hold -> say(R.string.command_hold)
        Notice.NotChecked -> say(R.string.command_not_checked)
        Notice.CheckNotPossible -> say(R.string.command_no_check)
        Notice.ReplyNotEnded -> say(R.string.command_reply_not_ended)
        Notice.HasChanged -> say(R.string.command_changed)
    }

    private fun nothing(why: WhyNothing, key: CommandKey): Sentence = when (why) {
        WhyNothing.Stale -> say(R.string.command_changed)
        WhyNothing.NotReady -> say(R.string.command_not_ready)
        WhyNothing.NotReached -> say(R.string.command_not_reached, part(key.service), computer.calledComputer())
        WhyNothing.NotStored -> say(R.string.command_not_stored)
        WhyNothing.NotAllowed -> say(R.string.command_not_allowed, computer.calledComputer())
        WhyNothing.ValueNotTaken -> say(R.string.command_value_refused)
        is WhyNothing.Said -> when (why.word) {
            "approval_declined" -> say(R.string.command_declined)
            "approval_expired" -> say(R.string.command_expired)
            "approval_unavailable" -> say(R.string.command_no_approval)
            "approval_busy" -> say(R.string.command_other_approval)
            "device_proof_required" -> say(R.string.command_no_proof)
            "request_conflict" -> say(R.string.command_conflict)
            "no_safe_boundary" -> say(R.string.command_nothing_to_summarize)
            // Not why: a stop can also have been refused or overtaken, and then something may still be running.
            "not_applied" -> say(R.string.command_nothing_changed)
            else -> say(R.string.command_refused)
        }
        is WhyNothing.Refused -> say(R.string.command_refused)
    }

    /** How a run has ended, in no other sense than its service has said it. */
    fun ended(ended: Ended): Sentence = when (val how = ended.how) {
        How.Applied -> say(R.string.command_done)
        How.Scheduled -> say(R.string.command_scheduled, calledFonso(fonso))
        How.Started -> say(R.string.command_started)
        How.StopIncomplete -> say(R.string.command_stop_incomplete)
        How.ReplyNotEnded -> say(R.string.command_reply_not_ended)
        is How.NothingRan -> nothing(how.why, ended.key)
        is How.OtherWord -> say(R.string.command_other_end)
        How.Open -> say(R.string.command_uncertain, calledFonso(fonso))
    }

    /** The button that opens what a run has made. */
    fun opens(kind: OpensKind): Sentence = when (kind) {
        OpensKind.Question -> say(R.string.command_open_question)
        OpensKind.Artifact -> say(R.string.command_open_artifact)
    }

    /** At the end of the chat, about a run from before the app was closed. */
    fun openRun(run: OpenRun): Sentence = say(R.string.command_open_run, marked(run.title))

    // ---- A summary of the history ----

    /** How far a summary is, on the card. [progress] stands beside its title. */
    fun summary(summary: Summary, now: Long, clock: Clock): Heading = when (val step = summary.step) {
        SummaryStep.Runs -> {
            val guidance = say(R.string.command_summary_guidance)
            // It isn't counted yet as one that a model has written.
            val text = summary.runs?.takeIf { summary.total != null && it < Long.MAX_VALUE }
                ?.let { say(R.string.command_summary_run, number(it + 1), Filling.Words(guidance)) }
            Heading(summary.total?.let { say(R.string.command_summarizing, number(it)) } ?: say(R.string.context_summarizing), text ?: guidance)
        }
        is SummaryStep.WaitsForAccount -> step.until?.let { clock.near(it, now) }
            ?.let { Heading(say(R.string.command_account_until, Filling.Time(it.text)), say(R.string.command_account_until_text), it.changesAt) }
            ?: Heading(say(R.string.command_account))
        SummaryStep.WaitsForPerson -> Heading(say(R.string.command_sign_in))
        SummaryStep.WaitsForCapacity -> Heading(say(R.string.command_model))
        SummaryStep.Waits -> Heading(say(R.string.context_summary_waits))
        is SummaryStep.FailedRun -> clock.near(step.again, now)
            .let { Heading(say(R.string.command_run_failed), say(R.string.command_run_again, Filling.Time(it.text)), it.changesAt) }
        SummaryStep.Paused -> Heading(say(R.string.command_paused), say(R.string.context_summary_next))
        is SummaryStep.Finished -> finished(summary, step, now, clock)
        is SummaryStep.Stopped -> {
            val at = step.ended?.let { clock.near(it, now) }
            Heading(
                at?.let { say(R.string.command_stopped_at, Filling.Time(it.text)) } ?: say(R.string.command_stopped),
                if (step.historyChanged) say(R.string.context_summary_changed) else null,
                at?.changesAt,
            )
        }
    }

    private fun finished(summary: Summary, step: SummaryStep.Finished, now: Long, clock: Clock): Heading {
        val title = summary.done?.let { say(R.string.command_summarized, Filling.Words(count(R.plurals.lost_posts, it))) } ?: say(R.string.context_summarized)
        val means = say(R.string.command_summary_means, calledFonso(fonso))
        val began = summary.started?.let { clock.near(it, now) } ?: return Heading(title, means)
        val ended = step.ended?.let { clock.near(it, now) } ?: return Heading(title, means)
        val text = say(R.string.command_summary_from_to, Filling.Time(began.text), Filling.Time(ended.text), Filling.Words(means))
        return Heading(title, text, earliest(began.changesAt, ended.changesAt))
    }

    /** "340 of 1199", and at the end "4 runs". Null when nobody has said it. */
    fun progress(summary: Summary): Sentence? {
        if (summary.step is SummaryStep.Finished) return summary.runs?.let { count(R.plurals.command_runs, it) }
        val (done, all) = (summary.done ?: return null) to (summary.total ?: return null)
        return say(R.string.step_place, number(done), number(all))
    }

    /** That a summary goes on when its card is closed. Null when it's over. */
    fun closing(summary: Summary): Sentence? = when (summary.step) {
        SummaryStep.Runs, is SummaryStep.WaitsForAccount, SummaryStep.WaitsForPerson, SummaryStep.WaitsForCapacity, SummaryStep.Waits,
        is SummaryStep.FailedRun, SummaryStep.Paused -> say(R.string.command_closing)
        is SummaryStep.Finished, is SummaryStep.Stopped -> null
    }

    /** The one quiet line at the end of the chat: "Context and Memory Manager is summarizing older messages · 340 of 1199". */
    fun line(summary: Summary, now: Long, clock: Clock): Timed {
        if (summary.step == SummaryStep.Runs) return say(R.string.command_chat_line).then(progress(summary)).always()
        // The line has only the title, and a time in the text doesn't change that.
        return summary(summary, now, clock).let { said -> Timed(said.title, said.changesAt.takeIf { said.title.with.any { it is Filling.Time } }) }
    }
}
