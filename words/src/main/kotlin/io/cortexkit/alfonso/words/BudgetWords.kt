package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.budgets.Allowance
import io.cortexkit.alfonso.bridge.budgets.Amount
import io.cortexkit.alfonso.bridge.budgets.AtLimit
import io.cortexkit.alfonso.bridge.budgets.CannotRead
import io.cortexkit.alfonso.bridge.budgets.CheckPage
import io.cortexkit.alfonso.bridge.budgets.CheckState
import io.cortexkit.alfonso.bridge.budgets.ComputerName
import io.cortexkit.alfonso.bridge.budgets.Covers
import io.cortexkit.alfonso.bridge.budgets.Decides
import io.cortexkit.alfonso.bridge.budgets.Difference
import io.cortexkit.alfonso.bridge.budgets.Kind
import io.cortexkit.alfonso.bridge.budgets.Media
import io.cortexkit.alfonso.bridge.budgets.MediaRule
import io.cortexkit.alfonso.bridge.budgets.Note
import io.cortexkit.alfonso.bridge.budgets.Outcome
import io.cortexkit.alfonso.bridge.budgets.Per
import io.cortexkit.alfonso.bridge.budgets.Reported
import io.cortexkit.alfonso.bridge.budgets.Row
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.Shown
import io.cortexkit.alfonso.bridge.budgets.SignInName
import io.cortexkit.alfonso.bridge.budgets.Span
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.budgets.WhenUnreachable
import io.cortexkit.alfonso.bridge.budgets.WhichComputer
import io.cortexkit.alfonso.bridge.budgets.Who
import io.cortexkit.alfonso.bridge.budgets.Why
import io.cortexkit.alfonso.bridge.ComputerName as PairedName

/** @property values more than one where a day and a month have limits of their own. */
class BudgetRule(val name: Sentence, val values: List<Sentence>)

/** One paragraph about how limits work: what it's about, and what is so on the computer whose reply is shown. */
class Explained(val title: Sentence, val lines: List<Sentence>)

/**
 * The words for the money that was really spent, and for its limits. The page is only to look at.
 *
 * **An amount that nobody has reported is a dash and never $0.** Whether a limit is reached is said only on the word of a computer.
 *
 * @property computer what a computer is called everywhere in the app. The rows have its name without the mark that tells two with one
 *   name apart.
 */
class BudgetWords(private val computer: (ComputerKey) -> PairedName?, private val clock: Clock) {
    // ---- Above the rows ----

    /** What stands there while the first answer is on its way. */
    fun reading(): Sentence = say(R.string.budgets_reading)

    /** Why nothing can be read. @param shown the last amounts, if there are any: then it's said from when they are. */
    fun cannotRead(cannot: CannotRead, shown: Shown?, now: Long): Heading {
        val on = named(cannot.computer)
        val asOf = shown?.let { clock.near(it.readAt, now) }
        val time = asOf?.let { Filling.Time(it.text) }
        fun late() = time?.let { say(R.string.budgets_as_of, it) }
        return when (cannot.why) {
            Why.NotAnswering -> Heading(
                when {
                    cannot.computers > 1 -> time?.let { say(R.string.budgets_all_silent_since, it) } ?: say(R.string.budgets_all_silent)
                    else -> time?.let { say(R.string.budgets_silent_since, on.calledComputer(), it) } ?: say(R.string.budgets_silent, on.calledComputer())
                },
                changesAt = asOf?.changesAt,
            )
            Why.TrackerDown ->
                Heading(time?.let { say(R.string.budgets_down_since, on.calledComputer(), it) } ?: say(R.string.budgets_down, on.calledComputer()), changesAt = asOf?.changesAt)
            Why.Older -> Heading(say(R.string.budgets_older, on.calledComputer(), on.calledComputer()), late(), asOf?.changesAt)
            Why.NotOffered -> Heading(say(R.string.budgets_closed, on.calledComputer()), late(), asOf?.changesAt)
        }
    }

    /** "Read 4 min ago". Null in the first minute. [now] is on the steady clock. */
    fun read(shown: Shown, now: Long): Timed? =
        if (between(shown.readAtSteady, now) < MINUTE) null else Ages.spelled(shown.readAtSteady, now).inside { say(R.string.budgets_read, it) }

    /** The heading over the rows of a section. Null for those that stand without one. */
    fun section(section: Section): Sentence? = when (section) {
        Section.About, Section.Uncounted, Section.Overall -> null
        Section.Computers -> say(R.string.budgets_by_computer)
        Section.Fonsos -> say(R.string.budgets_fonsos)
        Section.Projects -> say(R.string.budgets_projects)
        Section.SignIns -> say(R.string.budgets_per_use)
        Section.Media -> say(R.string.budgets_media)
        Section.AtLimit -> say(R.string.budgets_rules)
        Section.Reached -> say(R.string.budgets_reached)
    }

    /** One line for each computer on which something is set differently and that has no row to say so. */
    fun differ(shown: Shown): List<Sentence> =
        unlisted(shown).map { reportedName(it)?.let { name -> say(R.string.budgets_differ, name) } ?: say(R.string.budgets_differ_unknown) }

    /** The page lists the computers only when there are several, and one alone can be another one than the one that has replied. */
    private fun unlisted(shown: Shown): List<WhichComputer> {
        val whats = shown.rows.map { it.what }
        return whats.filterIsInstance<What.About>().flatMap { it.differ } - whats.filterIsInstance<What.Computer>().map { it.computer }.toSet()
    }

    /** Below a computer that has other limits or rules than the one that has replied. What they are stands in [explained]. */
    fun differ(computer: What.Computer): List<Sentence> = listOfNotNull(
        if (Difference.Limits in computer.differs) say(R.string.budget_limits_differ) else null,
        if (computer.differs.any { it != Difference.Limits }) say(R.string.budget_rules_differ) else null,
    )

    // ---- One row ----

    /** The first line of a row. Null for what has none: a card, a [rule], or something that is only in [explained]. */
    fun title(what: What, shown: Shown): Sentence? = when (what) {
        is What.About, is What.AboutMedia, What.Overall, What.EveryFonso, What.NoMediaRule, is What.AtLimit, is What.WhenUnreachable -> null
        is What.Uncounted -> key(what.name)?.let { say(R.string.name_alone, it) } ?: say(R.string.budget_another_key)
        is What.Computer -> calledSo(what.computer)
        is What.Fonso -> nameOf(what.name)?.let { say(R.string.name_alone, it) } ?: say(R.string.another_fonso_title)
        is What.Project -> say(R.string.name_alone, calledProject(what.name))
        is What.SignIn -> say(R.string.name_alone, nameOf(what.name?.name) ?: words(R.string.budget_another_sign_in))
        is What.More -> count(R.plurals.budget_folded, what.count)
        is What.MediaRule -> subject(what.mediaRule)
        is What.Reached -> reached(what)
    }

    /** What tells two spenders with the same name apart: the workspace of a project, the label of a key. */
    fun second(what: What): Sentence? = when (what) {
        is What.Project -> if (what.folded) null else nameOf(what.workspace)?.let { say(R.string.name_alone, it) }
        is What.SignIn -> if (what.folded) null else nameOf(what.name?.label)?.let { say(R.string.budget_api_key_named, it) } ?: say(R.string.budget_api_key)
        else -> null
    }

    /** How often a key without a price was used, below its name. */
    fun calls(uncounted: What.Uncounted): Sentence = count(R.plurals.budget_calls, uncounted.calls)

    /** A single key that no limit counts, in one sentence. Several stand as rows below a heading of their own. */
    fun uncounted(uncounted: What.Uncounted): Sentence =
        key(uncounted.name)?.let { count(R.plurals.budget_uncounted, uncounted.calls, it) } ?: count(R.plurals.budget_uncounted_unknown, uncounted.calls)

    private fun key(name: SignInName?): Filling? {
        val provider = nameOf(name?.name) ?: return null
        return nameOf(name?.label)?.let { words(R.string.parts, provider, it) } ?: provider
    }

    private fun zone(id: String, known: Int, unknown: Int): Sentence? =
        clock.zoneName(id)?.let { say(known, it) } ?: quoted(id)?.let { say(unknown, it) }

    /** Below a computer whose amounts may lack something. Null for a report that is up to date. */
    fun outOfDate(report: Reported, now: Long): Timed? = when (report) {
        is Reported.At -> null
        Reported.NotSynced -> say(R.string.budget_not_synced).always()
        is Reported.OutOfDate -> clock.dayAndTimeInside(report.at, now).let { Timed(say(R.string.budget_last_report, it.filling), it.changesAt) }
        Reported.Nothing -> say(R.string.budget_no_report).always()
    }

    /** What is set differently on another computer: how it is there. */
    private fun differs(difference: Difference): Sentence = when (difference) {
        Difference.Limits -> say(R.string.budget_differs_limits)
        is Difference.AtLimit -> say(
            when (difference.there) {
                AtLimit.Refuses -> R.string.budget_differs_refuses
                AtLimit.AsksFirst -> R.string.budget_differs_asks
            },
        )
        is Difference.WhenUnreachable -> say(
            when (difference.there) {
                WhenUnreachable.KeepsGoing -> R.string.budget_differs_goes_on
                WhenUnreachable.StopsPaidWork -> R.string.budget_differs_stops
            },
        )
        is Difference.TimeZone ->
            zone(difference.there, R.string.budget_differs_zone, R.string.budget_differs_zone_id) ?: say(R.string.budget_differs_something)
        Difference.Something -> say(R.string.budget_differs_something)
    }

    private fun reached(reached: What.Reached): Sentence {
        val isDay = reached.span == Span.Day
        val limit = inDollars(reached.limit)
        val who = when (val whose = reached.whose) {
            Who.Everyone -> return say(if (isDay) R.string.budget_all_reached_day else R.string.budget_all_reached_month, limit)
            Who.Some -> return say(if (isDay) R.string.budget_some_reached_day else R.string.budget_some_reached_month, limit)
            is Who.Fonso -> calledFonso(whose.name)
            is Who.Project -> marked(whose.name) ?: calledProject(null)
            is Who.Workspace -> marked(whose.name) ?: calledWorkspace(null)
            is Who.SignIn -> nameOf(whose.name?.name)
                ?: return say(if (isDay) R.string.budget_sign_in_reached_day else R.string.budget_sign_in_reached_month, limit)
        }
        return say(if (isDay) R.string.budget_reached_day else R.string.budget_reached_month, who, limit)
    }

    private fun marked(name: String?): Filling? = quoted(name)?.let { words(R.string.quoted, it) }

    /** "Today 14:02 · Waiting for your answer". */
    fun at(reached: What.Reached, now: Long): Timed {
        val day = clock.dayOf(reached.at, now)
        val how = when (reached.outcome) {
            Outcome.Refused -> say(R.string.budget_refused)
            Outcome.AskedFirst -> say(R.string.budget_asked_first)
            is Outcome.Waits -> say(R.string.budget_waits)
        }
        return Timed(say(R.string.day_then_time, day.first, Filling.Time(clock.time(reached.at))).then(how), day.changesAt)
    }

    // ---- The two columns ----

    /** What was spent, or a dash. */
    fun spent(amount: Amount): Sentence = amount.spent?.let(::dollars) ?: say(R.string.budget_no_amount)

    /** "of $25.00", beside or below it. Null without a limit: only for all together that is worth saying, see [noLimit]. */
    fun limitOf(amount: Amount): Sentence? = amount.limit?.let { say(R.string.budget_of, inDollars(it)) }

    fun noLimit(): Sentence = say(R.string.budget_no_limit_line)

    /** Beside a name whose limit is reached. */
    fun mark(mark: AtLimit): Sentence = when (mark) {
        AtLimit.Refuses -> say(R.string.budget_mark_refuses)
        AtLimit.AsksFirst -> say(R.string.budget_mark_asks)
    }

    /** What may be wrong with the amounts. Null for what only says how they come about, which is always so and stands in [explained]. */
    fun note(note: Note): Sentence? = when (note) {
        is Note.NotPriced -> count(R.plurals.budget_no_price, note.calls)
        is Note.CountsOnlyFor -> when (note.span) {
            Span.Day -> say(R.string.budget_only_today)
            Span.Month -> say(R.string.budget_only_month)
        }
        Note.CountsForNothing -> say(R.string.budget_counts_nothing)
        is Note.HeldToday, is Note.Parts, Note.IncludesLastReport -> null
    }

    // ---- The rules ----

    /** A setting and how it is. Null for a row that is none. */
    fun rule(row: Row, shown: Shown): BudgetRule? = when (val what = row.what) {
        What.EveryFonso -> {
            val limits = listOfNotNull(
                row.amounts?.today?.limit?.let { say(R.string.budget_a_day, inDollars(it)) }, row.amounts?.month?.limit?.let { say(R.string.budget_a_month, inDollars(it)) },
            )
            BudgetRule(
                say(if (shown.rows.any { (it.what as? What.Fonso)?.ownLimits == true }) R.string.budget_each_other_fonso else R.string.budget_each_fonso),
                limits.ifEmpty { listOf(say(R.string.budget_none)) },
            )
        }
        // The core says when nobody has set a rule. Beside a rule it stands for the rest.
        What.NoMediaRule -> BudgetRule(
            say(if (shown.rows.any { it.what is What.MediaRule }) R.string.budget_media_else else R.string.budget_all_media), listOf(say(R.string.budget_asks_always)),
        )
        is What.AtLimit -> BudgetRule(
            say(R.string.budget_at_limit),
            listOf(
                say(
                    when (what.atLimit) {
                        AtLimit.Refuses -> R.string.budget_work_refused
                        AtLimit.AsksFirst -> R.string.budget_mark_asks
                    },
                ),
            ),
        )
        is What.WhenUnreachable -> BudgetRule(
            say(R.string.budget_out_of_contact),
            listOf(
                say(
                    when (what.does) {
                        WhenUnreachable.KeepsGoing -> R.string.budget_work_goes_on
                        WhenUnreachable.StopsPaidWork -> R.string.budget_work_stops
                    },
                ),
            ),
        )
        else -> null
    }

    /** How limits work, with the settings of the computer whose reply this is. What the reply says nothing about isn't there. */
    fun explained(shown: Shown): List<Explained> = buildList {
        val on = named(shown.computer)
        val whats = shown.rows.map { it.what }
        val about = whats.firstNotNullOfOrNull { it as? What.About }
        add(Explained(say(R.string.budget_what_counts), listOf(say(R.string.budget_what_counts_text), say(R.string.budget_what_counts_extras))))
        add(
            Explained(
                say(R.string.budget_whose),
                listOfNotNull(
                    say(R.string.budgets_no_limits, on.calledComputer()).takeIf { about?.noLimits == true },
                    say(R.string.budgets_apply_on, on.calledComputer()),
                    about?.let { zone(it.timeZone, R.string.budgets_zone, R.string.budgets_zone_id) ?: say(R.string.budgets_zone_unknown) },
                ),
            ),
        )
        for (what in whats) if (what is What.AtLimit) add(
            Explained(
                say(R.string.budget_at_limit),
                when (what.atLimit) {
                    AtLimit.Refuses -> listOf(say(R.string.budget_refuses_text))
                    AtLimit.AsksFirst -> listOf(say(R.string.budget_asks_text), say(R.string.budget_asks_extra))
                },
            ),
        )
        for (what in whats) if (what is What.WhenUnreachable) add(
            Explained(
                say(R.string.budget_unreachable),
                when (what.does) {
                    WhenUnreachable.KeepsGoing -> listOf(say(R.string.budget_goes_on_text))
                    WhenUnreachable.StopsPaidWork ->
                        listOfNotNull(say(R.string.budget_stops_text, on.calledComputer()), if (what.mediaGoesOn) say(R.string.budget_stops_media) else null)
                },
            ),
        )
        add(Explained(say(R.string.budget_why_changes), listOf(say(R.string.budget_why_changes_text))))
        val differences = whats.filterIsInstance<What.Computer>().flatMap { one -> one.differs.map { calledSo(one.computer).then(differs(it)) } } +
            unlisted(shown).map { calledSo(it).then(say(R.string.budget_differs_something)) }
        if (differences.isNotEmpty()) add(Explained(say(R.string.budget_differences), differences))
        for (what in whats) if (what is What.AboutMedia) add(Explained(say(R.string.budgets_media), listOf(aboutMedia(what, on))))
        add(Explained(say(R.string.budget_changing), listOf(say(R.string.budget_changing_text, on.calledComputer()))))
    }

    private fun calledSo(which: WhichComputer): Sentence = reportedName(which)?.let { say(R.string.name_alone, it) } ?: say(R.string.another_computer_title)

    // ---- Generated media ----

    private fun aboutMedia(about: What.AboutMedia, on: PairedName?): Sentence = say(
        when (about.acrossComputers) {
            true -> R.string.budget_media_across
            false -> R.string.budget_media_alone
            null -> R.string.budget_media_on
        },
        on.calledComputer(),
    )

    /** Null when this version of the app can show all of the rules. */
    fun hidden(about: What.AboutMedia): Sentence? = when {
        about.isUnreadable -> say(R.string.budget_media_unreadable)
        about.unreadable > 0 -> count(R.plurals.budget_media_hidden, about.unreadable)
        else -> null
    }

    /** "Juniper · Images". */
    private fun subject(rule: MediaRule): Sentence {
        val who = when (val who = rule.who) {
            Who.Everyone -> say(R.string.budget_everyone)
            is Who.Fonso -> say(R.string.name_alone, calledFonso(who.name))
            is Who.Project -> say(R.string.name_alone, calledProject(who.name))
            is Who.Workspace -> say(R.string.name_alone, calledWorkspace(who.name))
            is Who.SignIn -> say(R.string.name_alone, nameOf(who.name?.name) ?: words(R.string.budget_a_sign_in))
            Who.Some -> say(R.string.budget_some)
        }
        val what = when (val covers = rule.covers) {
            Covers.Everything -> say(R.string.budget_all_media)
            is Covers.Only -> media(covers.media)
            Covers.Other -> say(R.string.budget_other_media)
        }
        return who.then(what)
    }

    fun media(media: Media): Sentence = when (media) {
        Media.Images -> say(R.string.budget_images)
        Media.Video -> say(R.string.budget_video)
        Media.Speech -> say(R.string.budget_speech)
        Media.Transcription -> say(R.string.budget_transcription)
        Media.Music -> say(R.string.budget_music)
    }

    /** "$5.00 a day · $1.20 left". */
    fun allows(allowance: Allowance): Sentence = when (allowance) {
        Allowance.AsksEveryTime -> say(R.string.budget_ask_every_time)
        is Allowance.Limit -> limit(allowance).then(left(allowance))
        Allowance.Unreadable -> say(R.string.budget_unshown)
    }

    private fun limit(limit: Allowance.Limit): Sentence = say(
        when (limit.per) {
            Per.Day -> R.string.budget_a_day
            Per.Month -> R.string.budget_a_month
            Per.Once -> R.string.budget_once
        },
        inDollars(limit.limit),
    )

    private fun left(limit: Allowance.Limit): Sentence? = limit.left?.let { say(R.string.budget_left, inDollars(it)) }

    // ---- The check of one Fonso ----

    /** What the check does, above the two choices. */
    fun about(check: CheckPage): Sentence =
        check.computer?.let { say(R.string.budget_check_text, named(it).calledComputer()) } ?: say(R.string.budget_check_text_somewhere)

    /** What stands on the button for the Fonso. */
    fun fonso(check: CheckPage): Sentence =
        check.fonso?.let { say(R.string.name_alone, calledFonso(it.name)) } ?: say(R.string.budget_choose_fonso)

    fun project(check: CheckPage): Sentence =
        check.project?.let { say(R.string.name_alone, calledProject(it.name)) } ?: say(R.string.budget_no_project)

    /** What stands in place of the answer. Null when it's there. */
    fun state(check: CheckPage): Sentence? {
        val on = check.computer?.let(::named)
        return when (val state = check.state) {
            CheckState.NoComputer -> say(R.string.budget_check_no_computer)
            CheckState.NoFonsos -> say(R.string.budget_check_no_fonsos)
            CheckState.NotChosen -> say(R.string.budget_check_choose)
            CheckState.Checking -> say(R.string.budget_checking)
            CheckState.Unreadable -> say(R.string.budget_check_unreadable)
            is CheckState.CannotRead -> when (state.why) {
                Why.NotAnswering -> say(R.string.budget_check_silent, on.calledComputer())
                Why.TrackerDown -> say(R.string.budget_check_down, on.calledComputer())
                Why.Older -> say(R.string.budget_check_older, on.calledComputer(), on.calledComputer())
                Why.NotOffered -> say(R.string.budget_check_closed, on.calledComputer())
            }
            is CheckState.Checked -> null
        }
    }

    /** What counts for one kind of media, one line for each rule. */
    fun decides(kind: Kind): List<Sentence> = buildList {
        add(
            when (val decides = kind.decides) {
                Decides.Nothing -> say(R.string.budget_check_default)
                is Decides.Rule -> subject(decides.mediaRule).then(allows(decides.mediaRule.allowance))
                Decides.SomeRuleThatAsks -> say(R.string.budget_check_some_rule)
                Decides.Unreadable -> say(R.string.budget_unshown)
            },
        )
        for (rule in kind.also) {
            // Beside a rule that isn't the one that decides, what is left says enough.
            val amount = (rule.allowance as? Allowance.Limit)?.let(::left) ?: allows(rule.allowance)
            add(say(R.string.budget_check_also, Filling.Words(subject(rule).then(amount))))
        }
        if (kind.unreadable > 0) add(count(R.plurals.budget_check_hidden, kind.unreadable))
    }

    private fun named(computer: ComputerName): PairedName = this.computer(computer.key) ?: PairedName(computer.name, null)
    private fun reportedName(which: WhichComputer): Filling.Name? = which.paired?.let { named(it).calledComputer() } ?: nameOf(which.reported)
}
