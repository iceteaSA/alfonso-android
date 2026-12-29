package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.NotesAbout
import io.cortexkit.alfonso.bridge.OpenedNotes
import io.cortexkit.alfonso.bridge.TextIs
import io.cortexkit.alfonso.bridge.VersionIs
import io.cortexkit.alfonso.bridge.VersionShows
import io.cortexkit.alfonso.bridge.notes.AnswerRow
import io.cortexkit.alfonso.bridge.notes.Author
import io.cortexkit.alfonso.bridge.notes.Bar
import io.cortexkit.alfonso.bridge.notes.CannotOpen
import io.cortexkit.alfonso.bridge.notes.CannotQuote
import io.cortexkit.alfonso.bridge.notes.CannotShow
import io.cortexkit.alfonso.bridge.notes.Copy
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.notes.Earlier
import io.cortexkit.alfonso.bridge.notes.Kept
import io.cortexkit.alfonso.bridge.notes.Kind
import io.cortexkit.alfonso.bridge.notes.NotBegun
import io.cortexkit.alfonso.bridge.notes.Problem
import io.cortexkit.alfonso.bridge.notes.Row
import io.cortexkit.alfonso.bridge.notes.RowIs
import io.cortexkit.alfonso.bridge.notes.Spot
import io.cortexkit.alfonso.bridge.notes.Stands
import io.cortexkit.alfonso.bridge.notes.State
import io.cortexkit.alfonso.bridge.notes.Takes
import io.cortexkit.alfonso.bridge.notes.TooLong
import io.cortexkit.alfonso.bridge.notes.Version
import io.cortexkit.alfonso.bridge.notes.Way
import io.cortexkit.alfonso.bridge.notes.WayOut
import io.cortexkit.alfonso.bridge.notes.Where

/**
 * The words for the notes on a document.
 *
 * @param fonso where a function has it: the name of the Fonso that gets the notes.
 * @param computer where a function has it: the computer that keeps them.
 */
object NoteWords {
    /** What stands in place of the document while the page doesn't know which one it is, or that there's none. Null when it does. */
    fun opened(opened: OpenedNotes, computer: ComputerName?): Sentence? = when (opened) {
        OpenedNotes.Looking -> say(R.string.notes_looking)
        is OpenedNotes.On -> null
        is OpenedNotes.Cannot -> when (opened.why) {
            CannotOpen.Gone -> gone(computer)
            CannotOpen.NotOnThePhone -> say(R.string.notes_not_on_phone)
            CannotOpen.NoAnswer -> say(R.string.notes_no_answer, computer.calledComputer())
        }
    }

    private fun gone(computer: ComputerName?) = say(R.string.notes_gone, computer.calledComputer())

    /**
     * One line in the bar: why no notes can be written, or what isn't as it should be. The most important one. Null when all is well.
     *
     * @param isLastCopy the document has gone, and what is shown is [NotesAbout.lastCopy]. That one is known also while the document is there.
     */
    fun about(about: NotesAbout, computer: ComputerName?, isLastCopy: Boolean): Sentence? = when (about.takes) {
        Takes.NotText -> say(R.string.notes_only_text)
        Takes.Unreadable -> say(R.string.notes_unreadable)
        Takes.Notes -> kept(about.kept) ?: earlier(about.earlier, computer) ?: when (about.text) {
            TextIs.CannotRead -> say(R.string.notes_text_unreadable)
            TextIs.None, TextIs.Coming, is TextIs.Shown -> if (isLastCopy) say(R.string.notes_last_copy) else null
        }
    }

    /** That what was typed is only in memory. Null as long as nothing has gone wrong. */
    fun kept(kept: Kept): Sentence? = when (kept) {
        Kept.Yes, Kept.Soon -> null
        Kept.Failed -> say(R.string.notes_not_saved_yet)
    }

    private fun earlier(earlier: Earlier, computer: ComputerName?): Sentence? = when (earlier) {
        Earlier.Looking, Earlier.Known -> null
        Earlier.Failed -> say(R.string.notes_not_checked)
        Earlier.Gone -> gone(computer)
    }

    /** Why the note that was just wanted hasn't begun. */
    fun notBegun(why: NotBegun): Sentence = when (why) {
        is NotBegun.Passage -> when (why.why) {
            CannotQuote.TooLong -> say(R.string.notes_passage_too_long)
            CannotQuote.NotAPassage -> say(R.string.notes_mark_words)
        }
        NotBegun.OtherVersion -> say(R.string.notes_other_version)
        NotBegun.TakesNone -> say(R.string.notes_takes_none)
        NotBegun.WholeDocument -> say(R.string.notes_change_needs_words)
    }

    /** What stands in the bar when nothing is on its way: "1 note, 2 replies and 1 mark not sent · 3 open", "3 open notes", or how many notes there are. */
    fun bar(bar: Bar): Sentence {
        val unsent = notSent(sum(bar.toSend, bar.unfinished))
        val answers = newAnswers(bar.newAnswers)
        val notes = when {
            unsent != null -> unsent.then(if (bar.open > 0) say(R.string.notes_open, number(bar.open)) else null)
            bar.open > 0 -> count(R.plurals.notes_open_count, bar.open)
            bar.notes == 0L -> say(R.string.notes_none)
            else -> count(R.plurals.note_count, bar.notes)
        }
        return notes.then(answers)
    }

    /** Below the field for an answer, which goes nowhere by itself. */
    fun goesAlong(fonso: String?): Sentence = say(R.string.note_goes_along, calledFonso(fonso))

    /** Above the talk about a note: "Open · 1 answer". An answer that isn't sent says so itself and isn't counted. */
    fun status(row: Row): Sentence = mark(row).then(answers(row))

    /** The last line of a note in the list. What is new or was refused goes first. */
    fun inList(row: Row, computer: ComputerName?): Sentence {
        row.problem?.let { return problem(it, computer) }
        if (row.stands != Stands.Sent) return say(if (row.stands == Stands.Draft) R.string.note_not_sent else R.string.post_sending)
        val new = row.answers.count { it.isNew }.toLong()
        return mark(row).then(newAnswers(new) ?: answers(row))
    }

    private fun answers(row: Row): Sentence? =
        row.answers.count { it.stands == Stands.Sent }.toLong().takeIf { it > 0 }?.let { count(R.plurals.notes_answers, it) }

    /** What TalkBack says for the number beside a passage: "Note 2". */
    fun numbered(number: Int): Sentence = say(R.string.note_says, number(number.toLong()))

    /** The same as something that TalkBack can do at the passage: "Open note 2". */
    fun openNumbered(number: Int): Sentence = say(R.string.note_open, number(number.toLong()))

    /** What a suggestion wants in place of the passage. Null for any other note. */
    fun wording(row: Row): Sentence? {
        val wording = row.wording ?: return null
        return quoted(wording)?.let { say(R.string.note_replace_with, it) } ?: say(R.string.note_deletes)
    }

    /** "1 new answer". Null when there's none. */
    fun newAnswers(count: Long): Sentence? = if (count > 0) count(R.plurals.notes_new_answers, count) else null

    /** That some of it can't go with the next "Send". Null when all of it can. */
    fun unfinished(bar: Bar): Sentence? =
        (bar.unfinished.notes + bar.unfinished.answers + bar.unfinished.marks).takeIf { it > 0 }?.let { count(R.plurals.notes_unfinished, it) }

    /** What becomes of what was sent, or why it wasn't. It stands in the bar before everything else. Null when nothing has been. */
    fun sending(bar: Bar, fonso: String?, computer: ComputerName?): Sentence? {
        bar.way?.let { return way(it, fonso, computer) }
        bar.notSent?.let {
            // The marked note says the reason itself.
            return if (it.isMarked) say(R.string.notes_fix_marked)
            else say(R.string.not_done, words(R.string.notes_not_sent_alone), Filling.Words(problem(it.problem, computer)))
        }
        return if (bar.isSent) say(R.string.notes_sent_to, calledFonso(fonso)) else null
    }

    private fun way(way: Way, fonso: String?, computer: ComputerName?): Sentence = when (way) {
        Way.Sending -> say(R.string.post_sending)
        is Way.Waits -> {
            val waits = if (way.isMoving) say(R.string.moves_elsewhere, calledFonso(fonso)) else say(R.string.notes_wait, computer.calledComputer())
            // The button deletes only this one, and the bar counts others above it.
            if (way.end == WayOut.Delete) say(R.string.not_done, Filling.Words(mayHaveArrived(way.holds)), Filling.Words(waits)) else waits
        }
        is Way.NotChecked -> say(R.string.notes_not_checked)
        is Way.Unsure -> say(R.string.notes_unsure)
    }

    private fun mayHaveArrived(holds: Count): Sentence =
        counted(holds)?.takeUnless { holds.isOneNote }?.let { say(R.string.notes_last_unsure_several, it) } ?: say(R.string.notes_last_unsure)

    /** The button with which a set that waits can be ended. */
    fun wayOut(waits: Way.Waits): Sentence = when (waits.end) {
        WayOut.TakeBack -> say(R.string.offer_edit)
        WayOut.Delete -> say(if (waits.holds.isOneNote) R.string.notes_delete_last else R.string.notes_delete_last_several)
    }

    private val Count.isOneNote get() = notes == 1L && answers == 0L && marks == 0L

    /** "Send to Juniper". */
    fun send(fonso: String?): Sentence = say(R.string.notes_send_to, calledFonso(fonso))

    /** Above the notes in the list that this phone still has, and above those that the Fonso has. */
    fun notSentYet(): Sentence = say(R.string.note_not_sent)
    fun sentTo(fonso: String?): Sentence = say(R.string.notes_sent_to, calledFonso(fonso))

    /** "1 note, 2 replies and 1 mark not sent". Null when there's nothing. */
    fun notSent(count: Count): Sentence? = counted(count)?.let { say(R.string.notes_not_sent, it) }

    /** "2 notes and 1 mark". Null when there's nothing. */
    internal fun counted(count: Count): Filling? = listed(
        listOf(R.plurals.note_count to count.notes, R.plurals.reply_count to count.answers, R.plurals.mark_count to count.marks)
            .filter { it.second > 0 }.map { (words, many) -> Filling.Words(count(words, many)) },
    )

    private fun sum(one: Count, other: Count) = Count(one.notes + other.notes, one.answers + other.answers, one.marks + other.marks)

    /** Why something wasn't taken. */
    fun problem(problem: Problem, computer: ComputerName?): Sentence = when (problem) {
        is Problem.TooLong -> when (problem.what) {
            TooLong.Words -> say(R.string.note_too_long)
            TooLong.Wording -> say(R.string.note_wording_too_long)
            TooLong.Quote -> say(R.string.note_quote_too_long)
            null -> say(R.string.notes_too_long)
        }
        Problem.NoteGone -> say(R.string.note_gone, computer.calledComputer())
        Problem.ReviewGone -> say(R.string.notes_begin_anew, computer.calledComputer())
        Problem.MarkUnknown -> say(R.string.note_mark_unknown)
        Problem.AttachmentChanged -> say(R.string.note_attachment_changed)
        Problem.NotText -> say(R.string.notes_only_text)
        Problem.WhichQuestion -> say(R.string.note_which_question, computer.calledComputer())
        Problem.NotStored -> say(R.string.why_not_stored)
        Problem.NotWithTheAnswer -> say(R.string.notes_answer_without)
        is Problem.Refused -> say(R.string.notes_refused, computer.calledComputer())
    }

    /** What sort of note it is. */
    fun kind(kind: Kind): Sentence = when (kind) {
        Kind.Comment -> say(R.string.note_comment)
        Kind.Question -> say(R.string.note_ask)
        Kind.Change -> say(R.string.note_change)
        Kind.Finding -> say(R.string.note_finding)
        is Kind.Other -> say(R.string.note_other)
    }

    /** How the note is marked: "Done", or "Done · not sent" for a mark that only this phone knows. */
    fun mark(row: Row): Sentence {
        val own = row.ownMark ?: return mark(row.mark.state)
        val mark = Filling.Words(mark(own.state))
        return when (own.stands) {
            Stands.Draft -> say(R.string.mark_not_sent, mark)
            Stands.OnItsWay -> say(R.string.mark_on_the_way, mark)
            Stands.Sent -> mark(own.state)
        }
    }

    private fun mark(state: State): Sentence = when (state) {
        State.Open -> say(R.string.mark_open)
        State.Done -> say(R.string.mark_done)
        State.WontFix -> say(R.string.mark_wont_fix)
        is State.Other -> say(R.string.mark_other)
    }

    /** Where the note stands when it isn't beside its passage. Null when it is. */
    fun spot(spot: Spot): Sentence? = when (spot) {
        is Spot.At, Spot.NoText -> null
        Spot.Whole -> say(R.string.note_whole)
        Spot.NotInThisVersion -> say(R.string.note_not_here)
    }

    /** Who has written it, and that it isn't sent: "You · Not sent". */
    fun author(row: Row, fonso: String?): Sentence = author(row.author, fonso).then(stands(row.stands))

    fun author(answer: AnswerRow, fonso: String?): Sentence = author(answer.author, fonso).then(stands(answer.stands))

    private fun author(author: Author, fonso: String?): Sentence = when (author) {
        Author.Person -> say(R.string.talk_you)
        is Author.Fonso -> fonsoName(fonso)
        is Author.Other -> say(R.string.chat_someone_else)
    }

    private fun stands(stands: Stands): Sentence? = when (stands) {
        Stands.Draft -> say(R.string.note_not_sent)
        Stands.OnItsWay -> say(R.string.post_sending)
        Stands.Sent -> null
    }

    /** Who has written it and when: "You · 13:20". Something that isn't sent has no time, and [author] says so already. */
    fun author(who: Sentence, at: Long?, now: Long, clock: Clock): Timed {
        if (at == null) return who.always()
        return clock.point(at, now).let { Timed(who.then(say(R.string.name_alone, Filling.Time(it.text))), it.changesAt) }
    }

    /** What stands on an earlier version in the strip: "Your notes · 13:20". */
    fun version(version: Version, now: Long, clock: Clock): Timed {
        val at = version.at ?: return say(R.string.version_earlier).always()
        return clock.point(at, now).let { Timed(say(R.string.version_yours, Filling.Time(it.text)), it.changesAt) }
    }

    /** The two ways to see an earlier version. */
    fun shows(shows: VersionShows): Sentence = when (shows) {
        VersionShows.AsItWas -> say(R.string.version_as_it_was)
        VersionShows.Changes -> say(R.string.version_changes)
    }

    /** What stands in place of the lines of an earlier version. Null when they are there. */
    fun version(version: VersionIs, computer: ComputerName?): Sentence? = when (version) {
        VersionIs.Coming -> say(R.string.doc_loading)
        is VersionIs.Cannot -> cannot(version.reason, computer)
        is VersionIs.Rows -> null
        VersionIs.Unchanged -> say(R.string.version_same)
        is VersionIs.TooLong -> say(R.string.version_too_long)
    }

    private fun cannot(why: CannotShow, computer: ComputerName?): Sentence = when (why) {
        is CannotShow.NoCopy -> when (val copy = why.copy) {
            is Copy.Stored -> say(R.string.version_none)
            Copy.TooLarge -> say(R.string.version_copy_too_large)
            is Copy.None -> when (copy.why) {
                "file_unreadable" -> say(R.string.version_unreadable)
                "remote_computer" -> say(R.string.version_other_computer)
                "version_mismatch" -> say(R.string.version_changed_before)
                "not_captured" -> say(R.string.version_before_copies)
                else -> say(R.string.version_no_copy)
            }
        }
        CannotShow.Mismatch -> say(R.string.version_mismatch)
        CannotShow.NotText -> say(R.string.version_not_text)
        CannotShow.TooLarge -> say(R.string.version_too_large)
        CannotShow.Gone -> say(R.string.version_gone, computer.calledComputer())
        CannotShow.NotShared -> say(R.string.version_not_shared, computer.calledComputer())
        CannotShow.Refused -> say(R.string.version_refused, computer.calledComputer())
        CannotShow.NotReachable -> say(R.string.version_no_answer, computer.calledComputer())
        CannotShow.Interrupted -> say(R.string.version_interrupted)
    }

    /** Where a note was in the version that it was written on: "Lines 8–10". */
    fun where(where: Where): Sentence = when (where) {
        is Where.Lines -> StepWords.lines(where.first, where.last)
        Where.Whole -> say(R.string.note_whole)
        Where.NotPlaced -> say(R.string.note_not_placed)
    }

    /** "14 unchanged lines". Null for a row that has a line of its own. */
    fun folded(row: RowIs): Sentence? = when (row) {
        is RowIs.Line, is RowIs.Same, is RowIs.Gone, is RowIs.New -> null
        is RowIs.Folded -> count(R.plurals.version_folded, row.count)
    }
}
