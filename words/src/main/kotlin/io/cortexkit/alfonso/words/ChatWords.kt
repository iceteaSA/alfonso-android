package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.HeldBack
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.chat.Edge
import io.cortexkit.alfonso.bridge.chat.Facts
import io.cortexkit.alfonso.bridge.chat.Finding
import io.cortexkit.alfonso.bridge.chat.Hit
import io.cortexkit.alfonso.bridge.chat.Level
import io.cortexkit.alfonso.bridge.chat.Looking
import io.cortexkit.alfonso.bridge.chat.Person
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Shows
import io.cortexkit.alfonso.bridge.chat.Speaker
import io.cortexkit.alfonso.bridge.chat.Stands
import io.cortexkit.alfonso.bridge.chat.Stays
import io.cortexkit.alfonso.bridge.chat.Stretch
import io.cortexkit.alfonso.bridge.chat.Why
import io.cortexkit.alfonso.bridge.outbox.TakingBack

/**
 * The words for a chat and the search in it. Most rows of a chat hold finished words already, which all apps of Alfonso share. These
 * are for the codes beside them. The core supplies the words for a pending message.
 */
object ChatWords {
    /**
     * What stands in place of the chat, or above the rows that are there. Null when the chat is simply shown.
     *
     * @param hasRows some of the chat is there to be read. Then it's only said that nothing new comes, and never that it can't be read.
     * @param fonso the name of the Fonso whose chat it is.
     */
    fun shows(shows: Shows, fonso: String?, computer: ComputerName?, hasRows: Boolean): Sentence? = when (shows) {
        Shows.Nothing -> say(R.string.chat_reading)
        Shows.Chat -> null
        Shows.NoMessages -> say(R.string.chat_empty)
        is Shows.Trouble -> why(shows.why, fonso, computer, hasRows)
        // Nothing is tried again here, so a sentence that promises it would be wrong.
        is Shows.Closed -> when (shows.why) {
            Why.Unlocking, Why.Busy, Why.NotRunning, Why.Unreachable, Why.Failed -> say(if (hasRows) R.string.news_cant_read else R.string.chat_cant_read, computer.calledComputer())
            Why.NotPaired, Why.RefusesPhone, Why.NotBackedUp, is Why.Restoring -> why(shows.why, fonso, computer, hasRows)
            Why.Private, Why.Archived, Why.LivesElsewhere, Why.TooOld, Why.NoLongerKept, Why.NotAllowed, is Why.ProgramIsOff -> why(shows.why, fonso, computer, hasRows)
        }
    }

    private fun why(why: Why, fonso: String?, computer: ComputerName?, hasRows: Boolean): Sentence = when (why) {
        Why.NotPaired -> say(R.string.chat_transcript_not_paired)
        Why.RefusesPhone -> say(if (hasRows) R.string.news_refuses_phone else R.string.chat_refuses_phone, computer.calledComputer())
        is Why.Restoring -> reported(why.text) ?: say(R.string.chat_restore_underway)
        Why.NotBackedUp -> notBackedUp(computer)
        Why.Private -> say(if (hasRows) R.string.news_private else R.string.chat_private)
        Why.Archived -> say(if (hasRows) R.string.news_archived else R.string.chat_archived)
        Why.LivesElsewhere -> say(R.string.stop_moved, calledFonso(fonso))
        Why.TooOld -> say(if (hasRows) R.string.news_too_old else R.string.chat_too_old, computer.calledComputer())
        Why.Unlocking -> say(R.string.chat_unlocking)
        Why.NoLongerKept -> say(R.string.chat_not_kept, computer.calledComputer())
        Why.NotAllowed -> say(if (hasRows) R.string.news_not_allowed else R.string.chat_not_allowed, computer.calledComputer())
        Why.Busy -> say(if (hasRows) R.string.news_busy else R.string.chat_busy, computer.calledComputer())
        Why.NotRunning -> say(R.string.chat_not_running, computer.calledComputer())
        Why.Unreachable -> if (hasRows) noNews(computer) else say(R.string.chat_unreachable, computer.calledComputer())
        Why.Failed -> say(if (hasRows) R.string.news_failed else R.string.chat_failed, computer.calledComputer())
        is Why.ProgramIsOff -> nameOf(why.name)?.let { say(R.string.chat_program_off, it) } ?: say(R.string.chat_program_off_unknown)
    }

    /** Above messages that are there: only the new ones don't come. The same in a chat, a room and a conversation of two Fonsos. */
    internal fun noNews(computer: ComputerName?): Sentence =
        if (computer == null) say(R.string.news_unreachable_unknown) else say(R.string.news_unreachable, computer.calledComputer())

    fun notBackedUp(computer: ComputerName?): Sentence = say(R.string.chat_not_backed_up, computer.calledComputer())

    fun stillAsleep(fonso: String?): Sentence = say(R.string.chat_still_asleep, calledFonso(fonso))

    /** One quiet line about the chat, although its rows are there: what may be missing or old. Null when there's nothing to say. */
    fun note(facts: Facts, fonso: String?, computer: ComputerName?): Sentence? = when {
        facts.notAnswering -> say(R.string.chat_no_news, computer.calledComputer())
        facts.takingIn -> say(R.string.chat_taking_in, computer.calledComputer())
        facts.hostUnknown -> say(R.string.chat_host_unknown, calledFonso(fonso))
        else -> null
    }

    /** What becomes of the message that the chat should go to. Below [Looking.Failed] stands "Try again". */
    fun looking(looking: Looking): Sentence? = when (looking) {
        Looking.No -> null
        Looking.Looks -> say(R.string.chat_looking)
        Looking.Gone -> say(R.string.chat_message_gone)
        Looking.Failed -> say(R.string.chat_message_failed)
    }

    /** The button at the end of a stretch from further back. Null when the chat ends there. */
    fun below(edge: Edge): Sentence? = when (edge) {
        Edge.Unknown, Edge.Whole -> null
        Edge.More -> say(R.string.chat_to_newest)
    }

    /**
     * How a message stands that was written on another device. The row has words for it already ([Person.says] and [Person.why]).
     * These are for one that comes without.
     */
    fun stands(stands: Stands): Sentence = when (stands) {
        Stands.Waiting -> say(R.string.post_waiting_fonso)
        Stands.Sent -> say(R.string.talk_sent)
        Stands.Failed -> say(R.string.stop_title)
        Stands.Unknown -> say(R.string.stop_maybe)
    }

    /** What has become of the wish to delete it. Null when there's none, and when it has just worked, because then the row goes. */
    fun takenBack(person: Person): Sentence? = when (person.stays) {
        null -> if (person.isTakenBack) say(R.string.chat_taking_back) else null
        Stays.HasArrived -> say(R.string.chat_has_it_already)
        Stays.StillWaits -> say(R.string.chat_still_waits)
        Stays.CannotBe -> say(R.string.chat_cant_take_back)
    }

    /** The same for a message of this phone. Nobody knows yet whether it works, so it's only said that it's under way. */
    fun takingBack(takingBack: TakingBack): Sentence = when (takingBack) {
        TakingBack.Edit, TakingBack.Delete -> say(R.string.chat_taking_back)
    }

    /** The last line of a chat while the Fonso works: "Editing handout.md…", or only that it works. */
    fun now(now: Says.Now): Sentence = nameOf(now.doing)?.let { say(R.string.chat_doing, it) } ?: say(R.string.standing_working)

    /**
     * Above an empty chat of a Fonso that takes no turns yet: "Mila waits for a permission". Below it stands [Standing.Held.says], the
     * computer's own sentence, as it is.
     */
    fun held(held: Standing.Held, fonso: String?): Sentence = when (held.why) {
        HeldBack.NeedsPermission -> say(R.string.held_permission, calledFonso(fonso))
        HeldBack.SpendCheck -> say(R.string.post_spend_check)
        HeldBack.Starting -> say(R.string.held_starting, calledFonso(fonso))
        HeldBack.CouldntStart -> say(R.string.held_couldnt_start, calledFonso(fonso))
    }

    /** "+3" and "−1": lines that are new, and lines that went. */
    fun added(lines: Long): Sentence = say(R.string.chat_added, number(lines))
    fun removed(lines: Long): Sentence = say(R.string.chat_removed, number(lines))

    /** How long something took, such as a step of the work, or takes, such as a video: "2m 14s". */
    fun took(from: Long, to: Long): Sentence = Spans.took(from, to)

    /** How long a step runs by now. It's at least a minute, because a row that counts seconds would be drawn anew each second. */
    fun runs(since: Long, now: Long): Timed = Spans.runs(since, now, seconds = false)

    /** What stands beside "Send again" for a message of which nobody knows whether it has arrived. */
    fun twoCopies(fonso: String?): Sentence = say(R.string.chat_two_copies, calledFonso(fonso))

    /** "2 failed", at the end of the line of a stretch of work. Null when nothing has. */
    fun failed(stretch: Stretch): Sentence? = if (stretch.failed > 0) say(R.string.chat_failed_steps, number(stretch.failed)) else null

    /** "~1200 tok", what the results of a stretch have cost. */
    fun tokens(stretch: Stretch): Sentence? = stretch.tokens?.let { say(R.string.chat_tokens, number(it)) }

    /** How much of a Fonso's work a chat shows, as a choice. */
    fun level(level: Level): Sentence = when (level) {
        Level.Conversation -> say(R.string.level_conversation)
        Level.Activity -> say(R.string.level_activity)
        Level.Work -> say(R.string.level_work)
        Level.Everything -> say(R.string.level_everything)
    }

    /** What the chat shows at this level, below its name. */
    fun about(level: Level, fonso: String?): Sentence = when (level) {
        Level.Conversation -> say(R.string.level_conversation_about, calledFonso(fonso))
        Level.Activity -> say(R.string.level_activity_about)
        Level.Work -> say(R.string.level_work_about)
        Level.Everything -> say(R.string.level_everything_about)
    }

    /** What the choice of the level is about. */
    fun levels(fonso: String?): Sentence = say(R.string.chat_detail_about, calledFonso(fonso))

    /**
     * What stands below the search field when the page needs a status or a retry prompt.
     *
     * @param hasHits whether any are on the page, also those of before. The search goes from the newest message to the oldest.
     * @param hasGap the search answered but missed part of the chat, so it can't say there were no results.
     */
    fun finding(finding: Finding, hasHits: Boolean, computer: ComputerName?, hasGap: Boolean = false): Sentence? = when (finding) {
        Finding.Nothing -> say(R.string.search_empty)
        Finding.Looking -> if (hasHits) null else say(R.string.search_looking)
        Finding.Found -> if (hasHits || hasGap) null else say(R.string.search_nothing)
        Finding.Failed -> when {
            !hasHits -> say(R.string.search_failed)
            computer == null -> say(R.string.search_unreachable_unknown)
            else -> say(R.string.search_unreachable, computer.calledComputer())
        }
        Finding.NotAvailable -> say(R.string.search_not_there)
    }

    /** Who has said what was found. */
    fun speaker(speaker: Speaker, fonso: String?): Sentence = when (speaker) {
        Speaker.You -> say(R.string.talk_you)
        Speaker.Fonso -> fonsoName(fonso)
        Speaker.Other -> say(R.string.chat_someone_else)
    }

    /** When it was said, as short as it can be without a doubt. */
    fun time(hit: Hit, now: Long, clock: Clock): Timed {
        val at = hit.at ?: return say(R.string.search_no_time).always()
        return clock.point(at, now).let { Timed(say(R.string.name_alone, Filling.Time(it.text)), it.changesAt) }
    }
}
