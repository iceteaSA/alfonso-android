package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.DetailsFacts
import io.cortexkit.alfonso.bridge.ListFacts
import io.cortexkit.alfonso.bridge.WorkPart
import io.cortexkit.alfonso.bridge.details.Card
import io.cortexkit.alfonso.bridge.details.ClosedAsk
import io.cortexkit.alfonso.bridge.details.Doing
import io.cortexkit.alfonso.bridge.details.Event
import io.cortexkit.alfonso.bridge.details.First
import io.cortexkit.alfonso.bridge.details.Happened
import io.cortexkit.alfonso.bridge.details.How
import io.cortexkit.alfonso.bridge.details.ItemChange
import io.cortexkit.alfonso.bridge.details.ModelName
import io.cortexkit.alfonso.bridge.details.Older
import io.cortexkit.alfonso.bridge.details.Outcome
import io.cortexkit.alfonso.bridge.details.Score
import io.cortexkit.alfonso.bridge.details.Tab
import io.cortexkit.alfonso.bridge.details.WholeRequest
import io.cortexkit.alfonso.bridge.details.WaitRetry
import io.cortexkit.alfonso.bridge.details.WorkKind
import io.cortexkit.alfonso.bridge.details.WorkRow
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence

/** The words for the page that says what a Fonso has done. */
object DetailsWords {
    fun tab(tab: Tab): Sentence = when (tab) {
        Tab.Work -> say(R.string.details_work)
        Tab.Asks -> say(R.string.details_asks)
        Tab.Timeline -> say(R.string.details_timeline)
    }

    /** The heading of a part of the work. Null for the last one, which has a heading for each day: see [Clock.dayName]. */
    fun part(part: WorkPart): Sentence? = when (part) {
        WorkPart.Running -> say(R.string.details_running)
        WorkPart.Waiting -> say(R.string.details_waiting)
        WorkPart.Paused -> say(R.string.details_paused)
        WorkPart.Other -> null
    }

    /** What stands in place of an empty list. */
    fun empty(tab: Tab, list: ListFacts, chosen: WorkKind?): Sentence = when (list.first) {
        First.Reading -> say(
            when (chosen.takeIf { tab == Tab.Work }) {
                null -> R.string.details_reading
                WorkKind.Mason -> R.string.details_reading_masons
                WorkKind.Sidekick -> R.string.details_reading_sidekicks
                WorkKind.Consult -> R.string.details_reading_consult
                WorkKind.Campaign -> R.string.details_reading_campaigns
                is WorkKind.Other -> R.string.details_reading_other
            },
        )
        First.NotRead -> say(R.string.details_not_read)
        First.Read -> when (tab) {
            Tab.Work -> say(R.string.details_no_work)
            Tab.Asks -> say(R.string.details_no_asks)
            Tab.Timeline -> say(R.string.details_no_events)
        }
    }

    /** The button below a list. Null when nothing is there. */
    fun older(tab: Tab, older: Older): Sentence? = when (older) {
        Older.Nothing, Older.Unknown -> null
        Older.Reading -> say(R.string.details_older_reading)
        Older.More -> when (tab) {
            Tab.Work -> say(R.string.details_older_work)
            Tab.Asks -> say(R.string.details_older_asks)
            Tab.Timeline -> say(R.string.details_older_events)
        }
    }

    /** How many rows this version can't read. Null when it's none. */
    fun unreadable(list: ListFacts): Sentence? = if (list.unreadable > 0) count(R.plurals.details_unreadable, list.unreadable) else null

    /**
     * That the page is old, or that there's nothing because the computer is silent. Null when all is well.
     *
     * @param isEmpty whether nothing at all is on the page.
     */
    fun note(facts: DetailsFacts, isEmpty: Boolean, now: Long): Timed? {
        val silent = facts.silent
        if (silent != null && isEmpty) return say(R.string.details_silent, calledFonso(facts.row?.name), silent.calledComputer()).always()
        if (silent != null) {
            val title = say(R.string.bell_computer_silent, silent.calledComputer())
            val age = facts.asOf?.let { at -> Ages.ago(at, now).inside { say(R.string.board_as_of, it) } } ?: return title.always()
            return Timed(title.then(age.words), age.changesAt)
        }
        return if (facts.trouble != null && !isEmpty) say(R.string.details_old).always() else null
    }

    // ---- Work ----

    /** "Claude Opus 5.6 · high". The effort is the computer's own word. */
    fun model(model: ModelName?, effort: String?): Sentence? =
        listOfNotNull(nameOf(model?.name), nameOf(effort)).map { say(R.string.name_alone, it) }.reduceOrNull { all, next -> all.then(next) }

    /** What sort of work it is, also for one without a title. */
    fun kind(kind: WorkKind): Sentence = when (kind) {
        WorkKind.Mason -> say(R.string.work_mason)
        WorkKind.Sidekick -> say(R.string.work_sidekick)
        WorkKind.Consult -> say(R.string.work_consult)
        WorkKind.Campaign -> say(R.string.work_campaign)
        is WorkKind.Other -> say(R.string.work_other)
    }

    /** The same as a choice. All of it with null. */
    fun choice(kind: WorkKind?): Sentence = when (kind) {
        null -> say(R.string.work_all)
        WorkKind.Mason -> say(R.string.work_masons)
        WorkKind.Sidekick -> say(R.string.work_sidekicks)
        WorkKind.Consult -> say(R.string.work_consult)
        WorkKind.Campaign -> say(R.string.work_campaigns)
        is WorkKind.Other -> say(R.string.work_other)
    }

    /** How a piece of work stands. */
    fun doing(row: WorkRow, now: Long, clock: Clock): Timed =
        if (row.launchWait != null) say(R.string.details_waiting).always()
        else failure(row.failure?.text, row.trouble?.let { it.short ?: it.says }, now, clock) ?: doing(row.doing, now, clock)

    /** The shared sentence keeps its punctuation; only its time is written in the phone's clock format. */
    fun nextTry(retry: WaitRetry, now: Long, clock: Clock): Timed? = if (retry.at <= now) null else Timed(
        retry.words.applicationSentence { piece ->
            (piece as? Piece.Time)?.let { say(R.string.name_alone, Filling.Time(clock.time(it.at))) }
        }, retry.at,
    )

    internal fun failure(reason: String?, cause: SharedSentence?, now: Long, clock: Clock): Timed? =
        cause?.timedSentence(clock, now)?.inside { say(R.string.how_failed_with_reason, it) }
            ?: quoted(reason)?.let { say(R.string.how_failed_with_reason, words(R.string.quoted, it)) }?.always()

    fun doing(doing: Doing, now: Long, clock: Clock): Timed = when (doing) {
        Doing.Running -> say(R.string.details_running).always()
        Doing.WaitsForAnswer -> say(R.string.doing_waits_answer).always()
        Doing.WaitsForResearch -> say(R.string.doing_waits_research).always()
        is Doing.WaitsForMoney -> doing.resetsAt?.takeIf { it > now }?.let { at ->
            clock.near(at, now).let { Timed(say(R.string.doing_waits_money_until, Filling.Time(it.text)), earliest(it.changesAt, at)) }
        } ?: say(R.string.doing_waits_money).always()
        Doing.Waiting -> say(R.string.doing_waiting).always()
        is Doing.Paused -> say(R.string.details_paused).always()
        is Doing.Ended -> when (doing.how) {
            How.Done -> say(R.string.bead_done)
            How.Failed -> say(R.string.how_failed)
            How.Stopped -> say(R.string.how_stopped)
            is How.Other -> say(R.string.end_ended)
        }.always()
        is Doing.Other, Doing.Unknown -> say(R.string.doing_unknown).always()
    }

    /** The one time that is said about it: how long it works, waits, or took. Null when nobody knows. */
    fun time(time: WorkTime, now: Long): Timed? = when (time) {
        is WorkTime.Since -> {
            // As if it had begun later by the time in which it was paused.
            val start = plus(time.since, maxOf(0, time.pausedFor)) ?: Long.MAX_VALUE
            val worked = between(start, now)
            val step = if (worked < DAY) MINUTE else HOUR
            Timed(took(worked), plus(start, (worked / step + 1) * step))
        }
        is WorkTime.InState -> Ages.short(time.since, now)
        is WorkTime.Took -> took(time.time).always()
        WorkTime.Unknown -> null
    }

    /** "38m", "1h 5m", "2d 3h". */
    /**
     * "38m, 13:19 to 13:57", for the page of one work. What went on past midnight has the days, too.
     *
     * The first number can be smaller than the time between the two others, because it leaves out the pauses.
     */
    fun tookFromTo(took: WorkTime.Took, now: Long, clock: Clock): Timed {
        val how = Filling.Span(took(took.time))
        if (clock.isSameDay(took.began, took.ended)) {
            return say(R.string.work_took_from_to, how, Filling.Time(clock.time(took.began)), Filling.Time(clock.time(took.ended))).always()
        }
        val (began, ended) = clock.near(took.began, now) to clock.near(took.ended, now)
        return Timed(say(R.string.work_took_from_to, how, Filling.Time(began.text), Filling.Time(ended.text)), earliest(began.changesAt, ended.changesAt))
    }

    /** The button that leads to the picture of a consult or a campaign. */
    fun showRun(row: WorkRow): Sentence = say(if (row.doing == Doing.Running) R.string.work_show_running else R.string.work_show_ran)

    private fun took(time: Long): Sentence {
        val minutes = maxOf(0, time) / MINUTE
        val hours = minutes / 60
        return when {
            minutes < 1 -> say(R.string.took_none)
            hours < 1 -> say(R.string.age_minutes, number(minutes))
            hours < 24 -> if (minutes % 60 == 0L) say(R.string.age_hours, number(hours)) else say(R.string.took_hours_minutes, number(hours), number(minutes % 60))
            hours % 24 == 0L -> say(R.string.age_days, number(hours / 24))
            else -> say(R.string.took_days_hours, number(hours / 24), number(hours % 24))
        }
    }

    /** "in “Release week”": the work that has started this one, where it isn't the row above. */
    fun of(row: WorkRow): Sentence? = quoted(row.of?.text)?.let { say(R.string.work_in, it) }

    /** "Score 9.4". The number alone stands in the row. */
    fun score(score: Score): Sentence = say(R.string.work_score, Filling.Decimal(score.tenths / 10.0))

    /** The number alone, where "Score" stands beside it or the row says nothing else in numbers. */
    fun points(score: Score): Sentence = say(R.string.name_alone, Filling.Decimal(score.tenths / 10.0))

    /** Above the request on the card: "What Juniper asked for". */
    fun askedFor(fonso: String?): Sentence = say(R.string.work_asked_for, calledFonso(fonso))

    /** What stands on the card in place of what was asked for. Null when that is there. */
    fun request(request: WholeRequest): Sentence? = when (request) {
        is WholeRequest.Words -> null
        WholeRequest.Nothing -> say(R.string.work_no_request)
        WholeRequest.NotRead, WholeRequest.Reading -> say(R.string.work_request_reading)
    }

    /** The button that opens what was said during the work. Null when there's nothing to open. */
    fun transcript(card: Card): Sentence? = when {
        card.transcript == null -> null
        card.row.doing == Doing.Running -> say(R.string.work_live_transcript)
        else -> say(R.string.work_transcript)
    }

    // ---- Asks and what has happened ----

    /** "You answered · Yesterday 17:20". */
    fun closed(ask: ClosedAsk, now: Long, clock: Clock): Timed {
        val what = when (ask.outcome) {
            Outcome.Answered -> say(R.string.closed_you_answered)
            Outcome.Dismissed -> say(R.string.ask_dismissed)
            Outcome.Expired -> say(R.string.approval_expired)
            is Outcome.Other -> say(R.string.closed_other)
        }
        val at = ask.closedAt?.let { clock.point(it, now) } ?: return what.always()
        return Timed(what.then(say(R.string.name_alone, Filling.Time(at.text))), at.changesAt)
    }

    /** What has happened, below the words of the item or the lane. Null when the Fonso has only said something. */
    fun happened(happened: Happened): Sentence? = when (happened) {
        is Happened.Said -> null
        is Happened.Item -> change(happened.change)
        is Happened.LaneAdded -> happened.items?.let { count(R.plurals.event_lane_added_with, it) } ?: say(R.string.event_lane_added)
        is Happened.LaneRetired -> say(R.string.event_lane_retired)
    }

    /** The whole line below something that has happened: "Done · 13:57". Of something that the Fonso has said, only the time. */
    fun happened(event: Event, clock: Clock): Sentence {
        val at = say(R.string.name_alone, Filling.Time(clock.time(event.at)))
        return happened(event.what)?.then(at) ?: at
    }

    private fun change(change: ItemChange): Sentence = when (change) {
        ItemChange.Added -> say(R.string.event_added)
        ItemChange.Removed -> say(R.string.event_removed)
        ItemChange.Started -> say(R.string.event_started)
        ItemChange.Done -> say(R.string.bead_done)
        ItemChange.Reopened -> say(R.string.event_reopened)
        is ItemChange.Waits -> change.target?.let(BoardWords::waitsFor) ?: say(R.string.bead_waits)
        ItemChange.PutBack -> say(R.string.event_put_back)
        is ItemChange.Other, ItemChange.Changed -> say(R.string.event_changed)
    }
}
