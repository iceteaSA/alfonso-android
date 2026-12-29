package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.BellFacts
import io.cortexkit.alfonso.bridge.BellOrder
import io.cortexkit.alfonso.bridge.BellPart
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.SilentComputer
import io.cortexkit.alfonso.bridge.UnreadableComputer
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.approval.GlanceAsker
import io.cortexkit.alfonso.bridge.approval.GlanceLine
import io.cortexkit.alfonso.bridge.approvalwords.Headline

/** The words for the bell, and for the cards of what waits on the page of a Fonso. */
object BellWords {
    /** What a row is about, in large letters. The words of a question are the Fonso's own. */
    fun question(row: NeedsRow): Line {
        when (val headline = row.approvalWords?.line) {
            is Headline.Card -> return Line.Own(headline.title.text)
            is Headline.App -> return Line.Ours(headline.sentence.applicationSentence())
            null -> Unit
        }
        return when (val words = row.words) {
            is Words.Text -> Line.Own(words.text)
            is Words.Approval -> (words.line as? GlanceLine.Question)?.let { Line.Own(it.question.text) }
                ?: Line.Ours(say(R.string.bell_unreadable_approval))
            Words.Missing -> Line.Ours(
                when (val key = row.key) {
                    is NeedsKey.Question -> say(R.string.bell_unreadable_ask)
                    is NeedsKey.Approval -> say(R.string.bell_unreadable_approval)
                    is NeedsKey.Feature -> waits(key.waits)
                },
            )
        }
    }

    /** What waits at another page of the app, by its code. A code that this version doesn't know can only come from a newer core. */
    private fun waits(key: WaitsKey): Sentence = when (key.code) {
        "file-unsaved" -> say(R.string.bell_recovery_unsaved)
        "file-unfinished" -> say(R.string.bell_recovery_unfinished)
        else -> say(R.string.bell_unreadable_ask)
    }

    /** Why a row can't be opened. Null when it can. */
    fun cantOpen(row: NeedsRow): Sentence? = if (row.readable) null else say(R.string.bell_unreadable_do)

    /** The line above an approval: who asks, and on which computer. */
    fun byline(row: NeedsRow): Sentence {
        val asker = (row.words as? Words.Approval)?.asker
        row.approvalWords?.let {
            val place = it.place.takeIf { row.computerName != null && asker != GlanceAsker.Computer }
            val askedOn = it.askedOn.takeIf { place != null }
            return it.above.applicationSentence().then(place?.applicationSentence()).then(askedOn?.applicationSentence())
        }
        val who = when {
            row.fonso == null -> say(R.string.approval_needed)
            row.byWorker -> workerName(row.fonso?.name)
            else -> fonsoName(row.fonso?.name)
        }
        return if (row.computerName == null) who else who.then(computerName(row.computerName))
    }

    /** The heading above the questions of one Fonso, or above those that belong to no Fonso that the computers list. */
    fun group(row: NeedsRow): Sentence = row.fonso?.let { fonsoName(it.name) } ?: say(R.string.bell_heading_others)

    /** "One of Juniper's workers", for a question. Null when the Fonso asks itself. */
    fun worker(row: NeedsRow): Sentence? = if (row.byWorker) workerName(row.fonso?.name) else null

    private fun workerName(fonso: String?): Sentence =
        nameOf(fonso)?.let { say(R.string.bell_worker, it) } ?: say(R.string.bell_worker_unknown)

    /** The small marks at the foot of a card. The name of a draft is the last one, and it's somebody's own word. */
    fun marks(row: NeedsRow): List<Line> = buildList {
        if (row.kept) add(Line.Ours(say(R.string.item_parked)))
        if (row.stops) add(Line.Ours(say(R.string.bell_blocking)))
        if (row.hardToUndo) add(Line.Ours(say(R.string.bell_hard_to_undo)))
        if (row.moving) add(Line.Ours(say(R.string.bell_moving)))
        row.draft?.let { add(Line.Own(it)) }
    }

    /** How long it has waited. */
    fun age(row: NeedsRow, now: Long): Timed? = row.askedAt?.let { Ages.short(it, now) }

    /** What time does to it: when it ends, or when the Fonso goes on by itself. Null when it simply waits. */
    fun end(row: NeedsRow, now: Long): Timed? {
        // The core has said that it's over, or the clock says so a moment earlier.
        if (row.ended) return say(R.string.approval_expired).always()
        row.endsAt?.let { end ->
            return Spans.countdown(end, now, seconds = false)?.insideSpan { say(R.string.approval_expires_in, it) }
                ?: say(R.string.approval_expired).always()
        }
        return row.decidesAt?.let { at ->
            Spans.ahead(at, now)?.insideSpan { say(R.string.bell_goes_ahead, it) } ?: say(R.string.ask_ahead_any_time).always()
        }
    }

    /** "Asks from studio can't be read". Something may wait in a list that can't be read as a whole. */
    fun unreadable(computer: UnreadableComputer): Sentence = say(
        when {
            BellPart.Questions !in computer.parts -> R.string.bell_unread_approvals
            BellPart.Approvals !in computer.parts -> R.string.bell_unread_asks
            else -> R.string.bell_unread_both
        },
        computer.name.calledComputer(),
    )

    /** Below it: that nothing of it stands in the bell. */
    fun unreadableText(computer: UnreadableComputer): Sentence = say(
        when {
            BellPart.Questions !in computer.parts -> R.string.bell_none_of_approvals
            BellPart.Approvals !in computer.parts -> R.string.bell_none_of_asks
            else -> R.string.bell_none_of_both
        },
    )

    /** The card of a computer that doesn't answer or doesn't accept this phone any more. */
    fun silent(computer: SilentComputer, now: Long): Heading {
        if (computer.refused) return Heading(say(R.string.standing_refused, computer.name.calledComputer()), say(R.string.bell_computer_shows_last))
        computer.tooOld?.let { return Heading(HomeWords.tooOld(it, computer.name), say(R.string.bell_computer_shows_last)) }
        val title = say(R.string.bell_computer_silent, computer.name.calledComputer())
        val age = computer.lastAnswer?.let { Ages.ago(it, now) }
        val text = if (age == null || age.words == say(R.string.age_now)) say(R.string.bell_computer_shows_last)
        else say(R.string.bell_computer_last_seen, Filling.Span(age.words))
        return Heading(title, text, age?.changesAt)
    }

    /**
     * "Approvals 2", or only the word when there's none. All together are as many as the badge says: a computer that doesn't answer is nothing
     * that waits for the person.
     *
     * @param isDeleted whether the deletion of the account is one of its requests.
     */
    fun tab(tab: BellTab, facts: BellFacts, isDeleted: Boolean): Sentence = when (tab) {
        BellTab.All -> counted(facts.account + facts.approvals + facts.questions + facts.features + facts.notices, R.string.bell_tab_all, R.string.bell_tab_all_none)
        BellTab.Approvals -> counted(approvals(facts, isDeleted), R.string.bell_tab_approvals, R.string.bell_tab_approvals_none)
        BellTab.Asks -> counted(facts.questions, R.string.bell_tab_asks, R.string.bell_tab_asks_none)
        BellTab.Notices -> counted(facts.notices, R.string.bell_tab_notices, R.string.bell_tab_notices_none)
    }

    private fun counted(count: Long, some: Int, none: Int) = if (count == 0L) say(none) else say(some, number(count))

    /** How many cards stand below "Approvals". The deletion of the account isn't there: its card stands above everything, under every tab. */
    fun approvals(facts: BellFacts, isDeleted: Boolean): Long = facts.account + facts.approvals - if (isDeleted) 1 else 0

    /**
     * What stands on a part of the bell that has no row. It says that nothing waits only when the core is sure of it. The core knows
     * that for all parts together, so an empty part beside a full one is only said to be empty as far as the phone knows.
     */
    fun empty(tab: BellTab, facts: BellFacts): Sentence = when {
        facts.nothingWaits -> when (tab) {
            BellTab.All -> say(R.string.bell_nothing)
            BellTab.Approvals -> say(R.string.bell_no_approvals)
            BellTab.Asks -> say(R.string.bell_no_asks)
            BellTab.Notices -> say(R.string.notices_none)
        }
        facts.offline -> say(R.string.home_offline)
        else -> when (tab) {
            // Nobody is asking a computer that doesn't answer, so "Checking" would stand there for ever.
            BellTab.All -> say(if (facts.silent.isEmpty() && facts.unreadable.isEmpty()) R.string.bell_reading else R.string.bell_none_known)
            BellTab.Approvals, BellTab.Asks, BellTab.Notices -> say(R.string.bell_none_known)
        }
    }

    fun order(order: BellOrder): Sentence = when (order) {
        BellOrder.OldestFirst -> say(R.string.bell_oldest_first)
        BellOrder.NewestFirst -> say(R.string.bell_newest_first)
    }
}

/** The parts of the bell. */
enum class BellTab { All, Approvals, Asks, Notices }
