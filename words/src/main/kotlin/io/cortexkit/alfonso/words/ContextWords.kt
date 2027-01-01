package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.context.Bar
import io.cortexkit.alfonso.bridge.context.Breakdown
import io.cortexkit.alfonso.bridge.context.Cache
import io.cortexkit.alfonso.bridge.context.Cause
import io.cortexkit.alfonso.bridge.context.Facts
import io.cortexkit.alfonso.bridge.context.Fate
import io.cortexkit.alfonso.bridge.context.Fills
import io.cortexkit.alfonso.bridge.context.NoSteps
import io.cortexkit.alfonso.bridge.context.Older
import io.cortexkit.alfonso.bridge.context.OtherModel
import io.cortexkit.alfonso.bridge.context.PanelFills
import io.cortexkit.alfonso.bridge.context.Part
import io.cortexkit.alfonso.bridge.context.PartRow
import io.cortexkit.alfonso.bridge.context.Rebuilt
import io.cortexkit.alfonso.bridge.context.RebuiltFor
import io.cortexkit.alfonso.bridge.context.Share
import io.cortexkit.alfonso.bridge.context.StepRow
import io.cortexkit.alfonso.bridge.context.StepsStand
import io.cortexkit.alfonso.bridge.context.Summary
import io.cortexkit.alfonso.bridge.context.SummaryStands
import io.cortexkit.alfonso.bridge.context.Tokens
import io.cortexkit.alfonso.bridge.context.Verdict
import io.cortexkit.alfonso.bridge.context.WindowFrom
import io.cortexkit.alfonso.bridge.features.ContextPage
import io.cortexkit.alfonso.bridge.features.ContextTab

/** The words for what fills the context of a chat, for the summary under way, and for the steps with what became of the prompt's cache. */
object ContextWords {
    /** "124k", or "≈124k" for an estimate. */
    fun tokens(tokens: Tokens): Sentence = estimate(tokens(tokens.count), tokens.isEstimate)

    /** "62%", or "≈62%" for an estimate. */
    fun share(share: Share): Sentence = estimate(percent(share.part), share.isEstimate)

    private fun estimate(words: Sentence, isEstimate: Boolean) = if (isEstimate) say(R.string.context_estimate, Filling.Words(words)) else words

    /** What stands in place of the whole page. Null when it's there. */
    fun missing(page: ContextPage): Sentence? = if (page.on == null) say(R.string.context_nowhere) else null

    // ---- What fills it ----

    /** Behind the total: "of 200k usable tokens". */
    fun total(breakdown: Breakdown): Sentence = total(breakdown.window)
    fun total(bar: Bar): Sentence = total(bar.window)

    private fun total(window: Long?): Sentence =
        window?.let { say(R.string.context_of_usable, Filling.Words(tokens(it))) } ?: say(R.string.context_in_context)

    /** Everything that stands in small letters below the total. Null when there is nothing. */
    fun note(breakdown: Breakdown, now: Long, clock: Clock): Timed? {
        val window = when (breakdown.windowFrom) {
            null -> null
            WindowFrom.RefusedRequest -> say(R.string.context_window_refused)
            is WindowFrom.Other -> say(R.string.context_window_other)
        }
        val measured = breakdown.measuredAt?.let { asOf(it, now, clock) }
        val said = listOfNotNull(window, if (breakdown.hasEstimates) say(R.string.context_estimates) else null, measured?.words)
        return said.reduceOrNull { all, next -> all.then(next) }?.let { Timed(it, measured?.changesAt) }
    }

    private fun asOf(at: Long, now: Long, clock: Clock): Timed =
        clock.near(at, now).let { Timed(say(R.string.context_as_of, Filling.Time(it.text)), it.changesAt) }

    /** That the next reply may be cut short. Null when there's room. */
    fun past(isPastTheWindow: Boolean): Sentence? = if (isPastTheWindow) say(R.string.context_past) else null

    /**
     * What stands in place of the bar and its parts. Null when they are there. Beside the provider's own number
     * (`context_in_prompt`) it says that this number is all there is.
     */
    fun fills(fills: Fills): Sentence? = when (fills) {
        Fills.Reading -> say(R.string.context_reading)
        is Fills.Measured -> null
        is Fills.NotManaged -> notManaged(fills.provider)
        Fills.CannotBreakDown -> say(R.string.context_cannot)
        Fills.StartsWithNextMessage -> say(R.string.context_starts_later)
        Fills.NotRead -> say(R.string.context_not_read)
    }

    /** The same for the panel that opens over a chat. */
    fun fills(fills: PanelFills): Sentence? = when (fills) {
        PanelFills.Reading -> say(R.string.context_reading)
        is PanelFills.Bar -> null
        is PanelFills.NotManaged -> notManaged(fills.provider)
        PanelFills.CannotBreakDown -> say(R.string.context_cannot)
        PanelFills.StartsWithNextMessage -> say(R.string.context_starts_later)
        PanelFills.NotRead -> say(R.string.context_not_read)
    }

    private fun notManaged(provider: Tokens?) = say(if (provider == null) R.string.context_not_managed else R.string.context_provider_alone)

    /** That what is shown is older, because the last reading has failed. Null when it hasn't, and when nothing is shown. */
    fun old(facts: Facts): Sentence? = if (facts.fillsFailed && facts.fills is Fills.Measured) say(R.string.context_from_before) else null

    /** "Memory · 31". */
    fun part(row: PartRow): Sentence = part(row.part).then(row.things?.let { say(R.string.name_alone, number(it)) })

    /** The name of a part, also for a colored part of the bar. Null is what no part accounts for. */
    fun part(part: Part?): Sentence = when (part) {
        null -> say(R.string.context_unattributed)
        Part.SystemPrompt -> say(R.string.context_system_prompt)
        Part.ToolDefinitions -> say(R.string.context_tool_definitions)
        Part.Memory -> say(R.string.context_memory)
        Part.ProjectDocs -> say(R.string.context_project_docs)
        Part.UserProfile -> say(R.string.context_user_profile)
        Part.Summaries -> say(R.string.context_summaries)
        Part.RecentMessages -> say(R.string.context_recent)
        Part.ToolCalls -> say(R.string.context_tool_calls)
        Part.Reasoning -> say(R.string.context_reasoning)
        Part.LastMessage -> say(R.string.context_last_message)
        Part.YourMessages -> say(R.string.context_your_messages)
        Part.Notices -> say(R.string.context_notices)
        Part.RunnerNotes -> say(R.string.context_runner_notes)
        is Part.Other -> say(R.string.context_other_part)
    }

    /** How large a part is. One without a number was not counted, which is something else than 0. */
    fun size(row: PartRow): Sentence = row.tokens?.let(::tokens) ?: say(R.string.context_not_counted)

    // ---- The summary under way ----

    /** The computer's own words about why a summary is waiting or paused. */
    fun summaryMessage(summary: Summary): Line? = own(summary.message)

    /** How the summary of older messages stands, and below that what comes next. */
    fun summary(summary: Summary, now: Long, clock: Clock): Heading {
        fun at(moment: Long?, words: Int, otherwise: Int): Timed =
            moment?.let { clock.near(it, now) }?.let { Timed(say(words, Filling.Time(it.text)), it.changesAt) } ?: say(otherwise).always()

        fun heading(title: Timed, text: Sentence? = null) = Heading(title.words, text, title.changesAt)
        fun retry(title: Int): Heading {
            val next = summary.nextTry?.let { clock.near(it, now) }
            val text = next?.let { say(R.string.context_summary_again, Filling.Time(it.text)) }
            return Heading(say(title), text, next?.changesAt)
        }
        return when (summary.stands) {
            SummaryStands.Running -> {
                val began = summary.beganAt?.let { clock.near(it, now) }
                val text = began?.let { say(R.string.context_summary_began, Filling.Time(it.text)).then(run(summary, R.string.context_summary_run)) }
                    ?: run(summary, R.string.context_summary_run_first)
                Heading(say(R.string.context_summarizing), text, began?.changesAt)
            }
            SummaryStands.WaitsForAccount -> heading(at(summary.nextTry, R.string.context_summary_until, R.string.context_summary_account))
            SummaryStands.WaitsForSignIn -> Heading(say(R.string.context_summary_sign_in))
            SummaryStands.WaitsForModel -> Heading(say(R.string.context_summary_model))
            SummaryStands.WaitsForSpendLimit -> retry(R.string.command_spend_limit)
            SummaryStands.WaitsForSpendCheck -> retry(R.string.command_spend_check)
            SummaryStands.Waits -> Heading(say(R.string.context_summary_waits))
            // What the person can do says the computer itself, see `summaryMessage`.
            SummaryStands.NoModel -> Heading(say(R.string.context_summary_paused))
            SummaryStands.Paused -> Heading(say(R.string.context_summary_paused), say(R.string.context_summary_next))
            SummaryStands.PausedAfterFailure -> retry(R.string.context_summary_failed)
            SummaryStands.Finished ->
                heading(at(summary.endedAt, R.string.context_summarized_at, R.string.context_summarized), say(R.string.context_summarized_means))
            SummaryStands.Stopped -> heading(at(summary.endedAt, R.string.context_summary_stopped_at, R.string.context_summary_stopped))
            SummaryStands.StoppedByAChange -> heading(
                at(summary.endedAt, R.string.context_summary_stopped_at, R.string.context_summary_stopped), say(R.string.context_summary_changed),
            )
        }
    }

    private fun run(summary: Summary, words: Int): Sentence? = summary.run?.let { say(words, number(it)) }

    /** Beside its title: "34 of 120", "5 waiting", or how many messages were summarized in the end. */
    fun progress(summary: Summary): Sentence? {
        val progress = summary.progress ?: return summary.waiting?.let { say(R.string.context_summary_waiting, number(it)) }
        return if (summary.stands == SummaryStands.Finished) count(R.plurals.lost_posts, progress.done)
        else say(R.string.step_place, number(progress.done), number(progress.all))
    }

    // ---- The cache and the steps ----

    /** The names below the three numbers. */
    fun cacheRead(): Sentence = say(R.string.context_read_from_cache)
    fun busts(cache: Cache): Sentence = say(if (cache.busts == 1L) R.string.context_bust else R.string.context_busts)
    fun steps(cache: Cache): Sentence = say(if (cache.steps == 1L) R.string.context_step else R.string.context_steps)

    /** How the reading of the steps stands. Null when all of them are here, and while the services of the computer are still starting. */
    fun steps(page: ContextPage, tab: ContextTab, now: Long, clock: Clock): Timed? {
        val computer = page.on?.name
        val hasSteps = tab.steps.isNotEmpty()
        return when (val stand = tab.facts.steps) {
            StepsStand.Reading -> if (hasSteps) null else say(R.string.context_steps_reading).always()
            StepsStand.Current -> if (hasSteps) null else say(R.string.context_no_steps).always()
            StepsStand.NotRead -> say(if (hasSteps) R.string.context_steps_missing else R.string.context_steps_not_read).always()
            StepsStand.Resting -> tab.heardAt?.let { asOf(it, now, clock) }
            is StepsStand.Unavailable -> if (page.isStarting) null else say(
                when (stand.noSteps) {
                    NoSteps.NotPermitted -> R.string.context_not_shared
                    NoSteps.CannotFilter -> R.string.context_cannot_filter
                    NoSteps.NotOffered -> R.string.context_not_kept
                },
                computer.calledComputer(),
            ).always()
        }
    }

    /** At the foot of the steps. Null while the older ones come by themselves. Below [Older.NotLoaded] stands "Try again". */
    fun older(older: Older, computer: ComputerName?): Sentence? = when (older) {
        Older.Unknown -> say(R.string.context_older_unknown, computer.calledComputer())
        Older.Nothing -> say(R.string.context_oldest)
        Older.Exist -> null
        Older.Loading -> say(R.string.context_older_loading)
        Older.NotLoaded -> say(R.string.context_older_not_loaded)
        Older.NotShown -> say(R.string.context_older_not_shown)
    }

    /** Below the row [Facts.wholeDownTo], if there are rows behind it. */
    fun hole(): Sentence = say(R.string.context_hole)

    /** At the very end, one line for each thing: which steps aren't among the rows. */
    fun leftOut(facts: Facts): List<Sentence> = listOfNotNull(
        if (facts.unreadable > 0) count(R.plurals.context_unreadable, facts.unreadable) else null,
        if (facts.undated > 0) count(R.plurals.context_undated, facts.undated) else null,
    )

    fun verdict(verdict: Verdict): Sentence = when (verdict) {
        Verdict.ColdStart -> say(R.string.context_cold_start)
        Verdict.Stable -> say(R.string.context_stable)
        Verdict.Warning -> say(R.string.context_warning)
        Verdict.Bust -> say(R.string.context_bust)
        Verdict.FullBust -> say(R.string.context_full_bust)
        Verdict.Unknown, is Verdict.Other -> say(R.string.context_unknown)
    }

    /** "98% kept". Null when nobody has said it. */
    fun kept(step: StepRow): Sentence? = step.kept?.let { say(R.string.context_kept, Filling.Words(percent(it))) }

    /** "Read 121k · Wrote 2.1k · New 318 · Out 1.2k". A number that wasn't reported isn't there, and is never a 0. */
    fun figures(step: StepRow): Sentence? = listOfNotNull(
        step.read?.let { figure(R.string.context_read, it) },
        step.wrote?.let { figure(R.string.context_wrote, it) },
        step.new?.let { figure(R.string.context_new, it) },
        step.out?.let { figure(R.string.context_out, it) },
    ).reduceOrNull { all, next -> all.then(next) }

    private fun figure(words: Int, tokens: Tokens) = say(words, Filling.Words(tokens(tokens)))

    /** Everything below the numbers of a step, one line for each thing. */
    fun notes(step: StepRow): List<Sentence> = buildList {
        if (step.isEstimatedFromTheAnswer) add(say(R.string.context_from_answer))
        if (step.isEstimatedFromTheRequest) add(say(R.string.context_from_request))
        if (step.promptGotSmaller) add(say(R.string.context_smaller))
        step.cause?.let { add(cause(it)) }
        step.rebuilt?.let { addAll(rebuilt(it)) }
    }

    private fun cause(cause: Cause): Sentence = when (cause) {
        Cause.AccountOrModel -> say(R.string.context_why_model)
        Cause.Expired -> say(R.string.context_why_expired)
        Cause.ToolsOrInstructions -> say(R.string.context_why_tools)
        Cause.HistoryRebuilt -> say(R.string.context_why_rebuilt)
        Cause.SavedReasoning -> say(R.string.context_why_reasoning)
        Cause.Unexplained -> say(R.string.context_why_unknown)
        is Cause.Other -> say(R.string.context_why_other)
    }

    private fun rebuilt(rebuilt: Rebuilt): List<Sentence> = listOfNotNull(
        say(
            when (rebuilt.why) {
                RebuiltFor.Full -> if (rebuilt.inAnEmergency) R.string.context_built_full_emergency else R.string.context_built_full
                RebuiltFor.CacheLost -> if (rebuilt.inAnEmergency) R.string.context_built_cache_emergency else R.string.context_built_cache
                RebuiltFor.HistoryChanged -> if (rebuilt.inAnEmergency) R.string.context_built_changed_emergency else R.string.context_built_changed
                RebuiltFor.Refresh -> if (rebuilt.inAnEmergency) R.string.context_built_refresh_emergency else R.string.context_built_refresh
                RebuiltFor.OwnChanges -> if (rebuilt.inAnEmergency) R.string.context_built_own_emergency else R.string.context_built_own
                RebuiltFor.Asked -> if (rebuilt.inAnEmergency) R.string.context_built_asked_emergency else R.string.context_built_asked
                is RebuiltFor.Other -> if (rebuilt.inAnEmergency) R.string.context_built_other_emergency else R.string.context_built_other
            },
        ),
        when (rebuilt.fate) {
            null -> null
            Fate.Refused -> say(R.string.context_rebuilt_refused)
            Fate.NotDelivered -> say(R.string.context_rebuilt_undelivered)
        },
        changed(rebuilt)?.let { say(R.string.context_changed, it) },
        rebuilt.dropped?.let { dropped ->
            dropped.tokens?.let { count(R.plurals.context_dropped_tokens, dropped.messages, Filling.Words(tokens(it))) }
                ?: count(R.plurals.context_dropped, dropped.messages)
        },
    )

    private fun changed(rebuilt: Rebuilt): Filling? = listOfNotNull(
        rebuilt.model?.let(::model),
        if (rebuilt.instructionsChanged) words(R.string.context_changed_prompt) else null,
        if (rebuilt.toolsChanged) words(R.string.context_changed_tools) else null,
    ).reduceRightOrNull { one, rest -> words(R.string.list_comma, one, rest) }

    private fun model(model: OtherModel): Filling.Words {
        val (before, after) = quoted(model.before) to quoted(model.after)
        return when {
            after == null -> words(R.string.context_changed_model)
            before == null -> words(R.string.context_changed_model_to, after)
            else -> words(R.string.context_changed_model_from, before, after)
        }
    }
}
