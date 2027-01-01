package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.question.About
import io.cortexkit.alfonso.bridge.question.Along
import io.cortexkit.alfonso.bridge.question.AnsweredBy
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Armed
import io.cortexkit.alfonso.bridge.question.Attachment
import io.cortexkit.alfonso.bridge.question.AttachmentKind
import io.cortexkit.alfonso.bridge.question.Canceled
import io.cortexkit.alfonso.bridge.question.CannotAnswer
import io.cortexkit.alfonso.bridge.question.ChosenBy
import io.cortexkit.alfonso.bridge.question.Entry
import io.cortexkit.alfonso.bridge.question.FormField
import io.cortexkit.alfonso.bridge.question.Kept
import io.cortexkit.alfonso.bridge.question.Leaves
import io.cortexkit.alfonso.bridge.question.NoPhoto
import io.cortexkit.alfonso.bridge.question.NotYet
import io.cortexkit.alfonso.bridge.question.Notice
import io.cortexkit.alfonso.bridge.question.OwnWordsFor
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.PhotoProblem
import io.cortexkit.alfonso.bridge.question.Problem
import io.cortexkit.alfonso.bridge.question.RecordedAnswer
import io.cortexkit.alfonso.bridge.question.ReviewedDocument
import io.cortexkit.alfonso.bridge.question.Sending
import io.cortexkit.alfonso.bridge.question.Settled
import io.cortexkit.alfonso.bridge.question.Silence
import io.cortexkit.alfonso.bridge.question.Speaker
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.bridge.question.Way
import io.cortexkit.alfonso.bridge.question.What
import io.cortexkit.alfonso.bridge.question.Who
import io.cortexkit.alfonso.bridge.question.Why

/** The words for the page of a question. The words of the question and of its options are the Fonso's own and don't come from here. */
object QuestionWords {
    /** The title of the page: "Juniper asks". */
    fun title(page: Page): Sentence = when (page.state) {
        State.Looking -> page.who?.let(::who) ?: say(R.string.ask_opening)
        is State.Away, is State.Gone, State.Open, State.Sending, State.Unsure, is State.Settled -> page.who?.let(::who) ?: say(R.string.who_a_fonso_asks)
    }

    private fun who(who: Who): Sentence {
        val name = nameOf(who.fonso?.name)
        return when {
            !who.isWorker -> name?.let { say(R.string.who_asks, it) } ?: say(R.string.who_a_fonso_asks)
            name != null -> say(R.string.who_worker_asks, name)
            else -> say(R.string.who_a_worker_asks)
        }
    }

    /** What stands on the page when it isn't simply open: that it's looked for, can't be reached, is on its way, or how it has ended. */
    fun state(page: Page): Heading? = when (val state = page.state) {
        State.Open -> null
        State.Looking -> Heading(say(R.string.ask_opening))
        is State.Away -> state.computer?.calledComputer()?.let { Heading(say(R.string.cant_reach, it), say(R.string.ask_away, it)) }
            ?: Heading(say(R.string.cant_reach_unknown), say(R.string.ask_away_unknown))
        is State.Gone -> Heading(
            say(R.string.ask_gone),
            state.computer.named()?.let { say(R.string.ask_gone_from, it) } ?: say(R.string.ask_gone_everywhere),
        )
        State.Sending -> Heading(say(R.string.ask_sending))
        State.Unsure -> Heading(say(R.string.ask_unsure))
        is State.Settled -> settled(state.settled, page)
    }

    private fun settled(settled: Settled, page: Page): Heading = when (settled) {
        is Settled.Answered -> Heading(
            when (settled.by) {
                AnsweredBy.Elsewhere -> say(R.string.ask_answered_elsewhere)
                AnsweredBy.Here, null -> say(R.string.ask_answered)
                AnsweredBy.AnotherFonso -> recipient(page)?.let { say(R.string.ask_another_answered, it) } ?: say(R.string.ask_another_answered_unknown)
            },
            if (settled.isDelivered) null else say(R.string.ask_delivering),
        )
        is Settled.WentAhead -> Heading(say(R.string.ask_went_ahead))
        is Settled.Dismissed -> Heading(say(R.string.ask_dismissed))
        is Settled.Canceled -> Heading(
            say(R.string.ask_cancelled),
            when (settled.canceled) {
                Canceled.WorkEnded ->
                    if (page.recipient == null) say(R.string.ask_cancelled_work_ended)
                    else recipient(page)?.let { say(R.string.ask_another_work_ended, it) } ?: say(R.string.ask_another_work_ended_unknown)
                Canceled.Unsaid, is Canceled.Other ->
                    if (page.recipient == null) say(R.string.ask_cancelled_before)
                    else recipient(page)?.let { say(R.string.ask_another_cancelled, it) } ?: say(R.string.ask_another_cancelled_unknown)
            },
        )
    }

    /** What stands in the place of a question that can't be read. Null when it can: then the screen draws its own words. */
    fun question(about: About): Sentence? = if (about.question == null) say(R.string.bell_unreadable_ask) else null

    /** The small marks below the question. */
    fun marks(about: About): List<Sentence> = listOfNotNull(
        about.urgency?.let(::urgency),
        if (about.damage) say(R.string.ask_damage) else null,
        if (about.hardToUndo) say(R.string.bell_hard_to_undo) else null,
    )

    /** "Stopped until you answer", or until the Fonso answers that it went to. Null when the one that asks goes on meanwhile. */
    fun stops(page: Page): Sentence? = when {
        page.about?.stops != true -> null
        page.recipient == null -> say(R.string.ask_stops)
        else -> recipient(page)?.let { say(R.string.ask_another_stops, it) } ?: say(R.string.ask_another_stops_unknown)
    }

    fun age(about: About, now: Long): Timed? = about.askedAt?.let { Ages.short(it, now) }

    /** The service may have new words for it one day. They say nothing to a person, so such a question has no mark. */
    private fun urgency(word: String): Sentence? = when (word) {
        "low" -> say(R.string.ask_urgency_low)
        "high" -> say(R.string.ask_urgency_high)
        "urgent" -> say(R.string.ask_urgency_urgent)
        else -> null
    }

    /** What happens if nobody answers. What the Fonso would do then stands in [About.defaultDecision], in its own words. */
    fun silence(silence: Silence, now: Long): Timed? = when (silence) {
        Silence.Waits -> null
        Silence.NeverAhead -> say(R.string.ask_never_ahead).always()
        is Silence.AheadAt -> Spans.inWords(silence.at, now)?.insideSpan { say(R.string.ask_ahead_in, it) } ?: say(R.string.ask_ahead_any_time).always()
        Silence.AheadAnyTime -> say(R.string.ask_ahead_any_time).always()
    }

    /** What a form does then: it has recommended answers and no words for it. Null for everything that waits. */
    fun silenceOfAForm(silence: Silence): Sentence? = when (silence) {
        Silence.Waits, Silence.NeverAhead -> null
        is Silence.AheadAt, Silence.AheadAnyTime -> say(R.string.ask_silence_form)
    }

    /** Why there is nothing to answer with. Null when there is. */
    fun cannot(answering: Answering): Sentence? = when (answering) {
        // Why a proposal can't be accepted is said by HiringWords.
        is Answering.Plain, is Answering.Form, is Answering.Proposal -> null
        is Answering.Cannot -> when (answering.cannotAnswer) {
            CannotAnswer.Unreadable -> say(R.string.ask_form_unreadable)
            CannotAnswer.Hiring -> say(R.string.ask_cant_hiring)
            is CannotAnswer.OtherPurpose -> say(R.string.ask_cant_purpose)
        }
    }

    /** What stands below a question of a form that this version can't show. Null for all others. */
    fun newer(field: FormField): Sentence? = when (field) {
        is FormField.Recommended -> say(R.string.ask_form_newer)
        is FormField.Options, is FormField.Text, is FormField.Number -> null
    }

    /** The heading above the rounds of a form that were answered before. Null when there are none. */
    fun earlier(answering: Answering.Form): Sentence? = when (val rounds = answering.earlier.size) {
        0 -> null
        1 -> say(R.string.ask_earlier)
        else -> count(R.plurals.ask_earlier_rounds, rounds.toLong())
    }

    /** What the first of two taps has done. */
    fun armed(armed: Armed): Sentence = when (armed) {
        Armed.Answer -> say(R.string.ask_armed)
        Armed.Dismiss -> say(R.string.ask_armed_dismiss)
    }

    /**
     * What another tap on a chosen option does. Only the option goes out, and the person's own text stays behind: they have to read that before
     * the second tap, because they may have written it for this answer.
     */
    fun armed(leaves: Leaves?): Sentence {
        val notes = leaves?.let { NoteWords.counted(it.notes) }
        val leavesText = leaves?.text == true
        return when {
            notes == null -> say(if (leavesText) R.string.ask_armed_without_text else R.string.ask_armed_option)
            else -> say(if (leavesText) R.string.ask_armed_with_notes_without_text else R.string.ask_armed_with_notes, notes)
        }
    }

    /** Why the answer to a question of a form can't go as it is. */
    fun problem(problem: Problem, computer: ComputerName?): Sentence = when (problem) {
        Problem.ChooseOne -> say(R.string.problem_choose_one)
        is Problem.TooLong -> say(R.string.problem_too_long, number(problem.limit))
        Problem.NotANumber -> say(R.string.problem_not_a_number)
        is Problem.OutOfRange -> {
            val low = problem.min?.let(Filling::Decimal)
            val high = problem.max?.let(Filling::Decimal)
            when {
                low != null && high != null -> say(R.string.problem_between, low, high)
                low != null -> say(R.string.problem_at_least, low)
                high != null -> say(R.string.problem_at_most, high)
                else -> say(R.string.problem_out_of_range)
            }
        }
        is Problem.OffStep -> say(R.string.problem_off_step, Filling.Decimal(problem.step), Filling.Decimal(problem.from))
        Problem.NotWhole -> say(R.string.problem_not_whole)
        Problem.OwnEmpty -> say(R.string.problem_own_empty)
        is Problem.OwnTooLong -> say(R.string.problem_own_too_long, number(problem.limit))
        Problem.OwnRepeated -> say(R.string.problem_own_repeated)
        Problem.OwnNotTaken -> computer?.let { say(R.string.problem_own_not_taken, it.calledComputer()) } ?: say(R.string.problem_own_not_taken_unknown)
        Problem.NotAnOption -> say(R.string.problem_not_an_option)
        is Problem.Refused -> say(R.string.problem_refused)
    }

    /** A recorded answer, in one or two lines: the options that were chosen, and the person's own words beside them. */
    fun answer(answer: RecordedAnswer?): List<Line> = when (answer) {
        null -> listOf(Line.Ours(say(R.string.answer_missing)))
        is RecordedAnswer.Options -> {
            val options = answer.labels.filter { it.isNotBlank() }.joinToString().ifEmpty { null }?.let(Line::Own)
            val own = quoted(answer.own)?.let { Line.Ours(say(R.string.answer_own, it)) }
            listOfNotNull(options, own).ifEmpty { listOf(Line.Ours(say(R.string.answer_none))) }
        }
        is RecordedAnswer.Text -> listOf(if (answer.text.isBlank()) Line.Ours(say(R.string.answer_empty)) else Line.Own(answer.text))
        is RecordedAnswer.Number -> listOf(Line.Own(listOfNotNull(answer.number, answer.unit?.ifBlank { null }).joinToString(" ")))
        is RecordedAnswer.Other -> listOf(Line.Ours(say(R.string.answer_unknown)))
    }

    /** "Recommended", beside an answer that nobody chose. Nothing is said when it isn't known who did. */
    fun chosenBy(by: ChosenBy): Sentence? = when (by) {
        ChosenBy.Recommended -> say(R.string.ask_recommended)
        ChosenBy.Person, is ChosenBy.Other -> null
    }

    /** Who has written an entry of the talk. */
    fun speaker(speaker: Speaker, fonso: String?): Sentence = when (speaker) {
        Speaker.Person -> say(R.string.talk_you)
        Speaker.Fonso -> fonsoName(fonso)
        is Speaker.Other -> say(R.string.talk_other)
    }

    /** How far a question back has got: one grey tick, or two green ones. */
    fun way(way: Way, fonso: String?, now: Long, clock: Clock): Sentence = when (way) {
        Way.OnItsWay -> say(R.string.talk_on_its_way)
        Way.Sent -> say(R.string.talk_sent)
        is Way.Reached -> {
            val time = Filling.Time(clock.time(way.at))
            val name = nameOf(fonso)
            if (clock.isToday(way.at, now)) {
                if (name == null) say(R.string.talk_reached_unknown, time) else say(R.string.talk_reached, name, time)
            } else {
                val day = Filling.Time(clock.day(way.at))
                if (name == null) say(R.string.talk_reached_day_unknown, day, time) else say(R.string.talk_reached_day, name, day, time)
            }
        }
    }

    /** When an entry was written: "14:05". Its own [way] says it for a question back. */
    fun time(entry: Entry, clock: Clock): String? = entry.at?.let(clock::time)

    /** The title of an attachment, or what it is when it has none. */
    fun attachment(attachment: Attachment): Line = attachment.title?.ifBlank { null }?.let(Line::Own) ?: Line.Ours(kind(attachment.kind))

    fun kind(kind: AttachmentKind): Sentence = when (kind) {
        AttachmentKind.File -> say(R.string.attachment_file)
        AttachmentKind.Artifact -> say(R.string.attachment_artifact)
        AttachmentKind.Link -> say(R.string.attachment_link)
        is AttachmentKind.Other -> say(R.string.attachment_other)
    }

    /** Why an attachment can't be opened. Null when it can. */
    fun cantOpen(attachment: Attachment): Sentence? = when {
        attachment.opens != null -> null
        attachment.kind == AttachmentKind.Link -> say(R.string.attachment_no_address)
        else -> say(R.string.attachment_no_place)
    }

    /** "Parked for later · 5d". The note below it is the person's own. */
    fun kept(kept: Kept, now: Long): Timed {
        val at = kept.at ?: return say(R.string.item_parked).always()
        return Ages.short(at, now).inside { say(R.string.item_parked_since, it) }
    }

    /** "Ask Juniper a question". */
    fun askBackTitle(page: Page): Sentence =
        nameOf(page.who?.fonso?.name)?.let { say(R.string.talk_ask, it) } ?: say(R.string.talk_ask_unknown)

    /** What parking does. Longer when the field for the note is open. */
    fun parking(page: Page, isFormOpen: Boolean): Sentence {
        val name = nameOf(page.who?.fonso?.name)
        return if (name == null) say(if (isFormOpen) R.string.park_form_explained_unknown else R.string.park_explained_unknown)
        else say(if (isFormOpen) R.string.park_form_explained else R.string.park_explained, name)
    }

    /** Why something can't be done now. Null when it can. */
    fun cant(what: What, page: Page): Sentence? {
        val allowed = when (what) {
            What.Answer -> page.can.send
            What.AskBack -> page.can.askBack
            What.Keep, What.TakeBack -> page.can.keep
            What.Dismiss -> page.can.dismiss
            What.OpenAgain, What.ParkAgain -> return null
        }
        return when (allowed) {
            Allowed.Yes -> null
            is Allowed.No -> notYet(allowed.why, what, page)
        }
    }

    /**
     * Why the person's own words can't be sent now, whether an option is chosen or not. Null when they can.
     *
     * The button beside the text field sends only what is typed there. So when an option is chosen already, this asks for words and not for another
     * choice.
     */
    fun cantSendWords(page: Page): Sentence? = when (val allowed = page.can.sendWords) {
        Allowed.Yes -> null
        is Allowed.No -> {
            val hasChosen = (page.answering as? Answering.Plain)?.options.orEmpty().any { it.isChosen }
            if (allowed.why == NotYet.Nothing && hasChosen) say(R.string.cant_nothing_typed) else notYet(allowed.why, What.Answer, page)
        }
    }

    private fun notYet(why: NotYet, what: What, page: Page): Sentence? = when (why) {
        NotYet.NotOpen -> say(R.string.cant_not_open)
        NotYet.CannotAnswer -> page.answering?.let(::cannot)
        NotYet.NotOffered -> when (what) {
            What.Answer -> say(R.string.cant_answer_not_offered)
            What.AskBack -> say(R.string.cant_ask_back_not_offered)
            What.Keep, What.TakeBack -> page.computer?.let { say(R.string.cant_park_not_offered, it.calledComputer()) } ?: say(R.string.cant_park_not_offered_unknown)
            What.Dismiss -> page.computer?.let { say(R.string.cant_dismiss_not_offered, it.calledComputer()) } ?: say(R.string.cant_dismiss_not_offered_unknown)
            What.OpenAgain, What.ParkAgain -> null
        }
        NotYet.Busy -> say(R.string.cant_busy)
        NotYet.Moving -> moving(page)
        NotYet.Checking -> say(R.string.cant_checking)
        NotYet.Unreachable -> page.computer?.let { say(R.string.cant_reach, it.calledComputer()) } ?: say(R.string.cant_reach_unknown)
        NotYet.NotPaired -> say(R.string.refused_not_paired)
        NotYet.Nothing -> say(
            if (what == What.AskBack) R.string.cant_nothing_back
            else if ((page.answering as? Answering.Plain)?.options?.isEmpty() == true) R.string.cant_nothing_typed
            else R.string.cant_nothing,
        )
        NotYet.HasProblems -> say(R.string.cant_problems)
        NotYet.PhotosNotTaken -> say(R.string.photos_not_here)
        NotYet.TooManyPhotos -> say(R.string.photos_enough)
        NotYet.ForAnotherFonso -> forAnother(page)
    }

    /** Above the foot of a question that went to another Fonso. The person can only read it. */
    fun forAnother(page: Page): Sentence {
        val who = nameOf(page.who?.fonso?.name)
        val recipient = recipient(page)
        if (who == null) return if (recipient == null) say(R.string.ask_for_another_neither_known)
            else say(R.string.ask_for_another_sender_unknown, recipient)
        return if (recipient == null) say(R.string.ask_for_another_recipient_unknown, who)
        else say(R.string.ask_for_another, who, recipient, recipient)
    }

    private fun recipient(page: Page): Filling.Name? = nameOf(page.recipient?.name)

    /** For a page whose Fonso is moving, see [Page.moving]. */
    fun moving(page: Page): Sentence =
        nameOf(page.who?.fonso?.name)?.let { say(R.string.cant_moving, it) } ?: say(R.string.cant_moving_sender_unknown)

    /**
     * What has just happened.
     *
     * @param isForm whether the question is a form, which has several answers.
     */
    fun notice(notice: Notice, isForm: Boolean, computer: ComputerName?, fonso: String?): Sentence = when (notice) {
        Notice.AnswerSent -> say(if (isForm) R.string.notice_answers_sent else R.string.notice_answer_sent)
        Notice.AlreadyAnswered -> say(if (isForm) R.string.notice_already_answered_form else R.string.notice_already_answered)
        Notice.Updated -> say(R.string.notice_updated)
        Notice.FormChanged -> say(R.string.notice_form_changed)
        is Notice.Settling -> when (notice.what) {
            What.Answer -> say(R.string.ask_unsure)
            What.AskBack -> say(R.string.settling_back)
            What.Keep -> say(R.string.settling_park)
            What.TakeBack -> say(R.string.settling_unpark)
            What.Dismiss -> say(R.string.settling_dismiss)
            What.OpenAgain, What.ParkAgain -> say(R.string.again_settling)
        }
        is Notice.NotDone -> notDone(notice.what, notice.why, computer, fonso)
    }

    private fun notDone(what: What, why: Why, computer: ComputerName?, fonso: String?): Sentence = when (why) {
        Why.NotPaired -> notDone(what, say(R.string.refused_not_paired))
        Why.Unreachable -> when (what) {
            What.Answer -> say(R.string.not_done_answer_unreachable)
            What.Dismiss -> say(R.string.not_done_dismiss_unreachable)
            What.AskBack, What.Keep, What.TakeBack, What.OpenAgain, What.ParkAgain -> notDone(what, computer?.let { say(R.string.why_unreachable, it.calledComputer()) } ?: say(R.string.why_unreachable_unknown))
        }
        Why.Updating -> notDone(what, computer?.let { say(R.string.why_updating, it.calledComputer()) } ?: say(R.string.why_updating_unknown))
        Why.Restoring -> say(R.string.end_restoring, computer.calledComputer())
        Why.NotStored -> notDone(what, say(R.string.why_not_stored))
        // It may arrive after all, so this one must not say that it wasn't done.
        Why.Unknown -> when (what) {
            What.Answer -> say(R.string.unknown_answer)
            What.AskBack -> say(R.string.unknown_back)
            What.Keep -> say(R.string.unknown_park)
            What.TakeBack -> say(R.string.unknown_unpark)
            What.Dismiss -> say(R.string.unknown_dismiss)
            What.OpenAgain, What.ParkAgain -> say(R.string.again_settling)
        }
        Why.NeedsChanges -> say(R.string.cant_problems)
        Why.Ended -> notDone(what, say(R.string.cant_not_open))
        Why.Moving -> if (what == What.OpenAgain || what == What.ParkAgain) AgainWords.moving(fonso)
        else notDone(what, nameOf(fonso)?.let { say(R.string.moves_elsewhere, it) } ?: say(R.string.moves_elsewhere_sender_unknown))
        Why.MovedAway -> notDone(what, nameOf(fonso)?.let { say(R.string.moved_away_answer, it) } ?: say(R.string.moved_away_answer_sender_unknown))
        is Why.AgainBlocked -> AgainWords.blocked(why.reason)
        Why.WithoutPhotos -> when (what) {
            What.Answer -> say(R.string.photos_nothing_answered)
            What.AskBack -> say(R.string.photos_nothing_asked)
            What.Keep, What.TakeBack, What.Dismiss, What.OpenAgain, What.ParkAgain -> say(R.string.photos_nothing_sent)
        }
        Why.OnlyPhotos -> notDone(what, say(R.string.photos_only))
        Why.TakesNoPhotos -> notDone(what, say(R.string.photos_not_here))
        Why.Notes -> say(R.string.along_not_sent)
        Why.NewNotes -> say(R.string.along_new)
        is Why.Refused -> when (what) {
            What.Answer -> say(R.string.not_done_answer_refused)
            What.Dismiss -> say(R.string.not_done_dismiss_refused)
            What.AskBack, What.Keep, What.TakeBack, What.OpenAgain, What.ParkAgain -> notDone(what, say(R.string.why_refused))
        }
    }

    private fun notDone(what: What, why: Sentence): Sentence {
        val nothing = when (what) {
            What.Answer -> R.string.not_done_answer
            What.AskBack -> R.string.not_done_back
            What.Keep -> R.string.not_done_park
            What.TakeBack -> R.string.not_done_unpark
            What.Dismiss -> R.string.not_done_dismiss
            What.OpenAgain -> R.string.again_move_not_opened
            What.ParkAgain -> R.string.not_done_park
        }
        return say(R.string.not_done, words(nothing), Filling.Words(why))
    }

    // ---- What goes with an answer ----

    /** What there is to know about the document of the question, one line for each thing. Empty when there's nothing. */
    fun document(document: ReviewedDocument): List<Sentence> = listOfNotNull(
        NoteWords.notSent(document.unsent),
        if (document.cannot > 0) count(R.plurals.notes_cant_be_sent, document.cannot) else null,
        NoteWords.newAnswers(document.newAnswers),
    )

    /** What becomes of the notes on that document when the person sends the answer. Null when there are none. */
    fun along(along: Along): Sentence? = when (along) {
        Along.Nothing -> null
        is Along.Go -> NoteWords.counted(along.count)?.let { say(if (isOne(along.count)) R.string.along_goes else R.string.along_go, it) }
        is Along.NotSent -> say(R.string.along_not_sent)
        is Along.Stay -> say(R.string.along_stay)
        Along.Sent -> say(R.string.along_sent)
    }

    /** Why the computer doesn't take the notes, below [along]. Null when it hasn't said. */
    fun alongProblem(along: Along, computer: ComputerName?): Sentence? =
        ((along as? Along.NotSent)?.problem)?.let { NoteWords.problem(it, computer) }

    /** What stands on the button: "Send answer with 2 notes". */
    fun send(along: Along?, isForm: Boolean): Sentence =
        (along as? Along.Go)?.let { NoteWords.counted(it.count) }?.let { say(R.string.along_send, it) }
            ?: say(if (isForm) R.string.ask_send_form else R.string.ask_send)

    private fun isOne(count: Count) = count.notes + count.answers + count.marks == 1L

    /** Why no photo can be added, or not this one. */
    fun photo(why: NoPhoto): Sentence = when (why) {
        NoPhoto.NotOpen -> say(R.string.cant_not_open)
        NoPhoto.NotForThisQuestion -> say(R.string.photos_not_here)
        NoPhoto.Enough -> say(R.string.photos_enough)
        NoPhoto.OnItsWay -> say(R.string.photos_on_the_way)
        NoPhoto.NotAPhoto -> say(R.string.photos_kinds)
        is NoPhoto.TooLarge -> say(R.string.photo_too_large, sized(why.limit))
    }

    /** Why this photo couldn't go the last time. */
    fun photo(problem: PhotoProblem, computer: ComputerName?): Sentence = when (problem) {
        PhotoProblem.NotOnThePhone -> say(R.string.photo_gone)
        PhotoProblem.Damaged -> say(R.string.photo_damaged)
        PhotoProblem.TooLarge -> computer?.let { say(R.string.photo_smaller, it.calledComputer()) } ?: say(R.string.photo_smaller_unknown)
        PhotoProblem.NotTaken -> computer?.let { say(R.string.photo_not_taken, it.calledComputer()) } ?: say(R.string.photo_not_taken_unknown)
        is PhotoProblem.Refused -> computer?.let { say(R.string.photo_refused, it.calledComputer()) } ?: say(R.string.photo_refused_unknown)
    }

    /** What is on its way: "Sending photo 1 of 3…". Beside it stands "Stop" as long as [Sending.canBeTakenBack]. */
    fun sending(sending: Sending, fonso: String?): Sentence {
        if (sending.waitsForAMove) return nameOf(fonso)?.let { say(R.string.ask_waits_for_move, it) } ?: say(R.string.ask_waits_for_move_sender_unknown)
        sending.bringsPhotos?.let { return say(R.string.photo_sending, number(it.number), number(it.of)) }
        return when (sending.what) {
            What.Answer -> say(R.string.ask_sending)
            What.AskBack -> say(R.string.ask_sending_back)
            What.Dismiss -> say(R.string.ask_sending_dismiss)
            What.Keep, What.TakeBack, What.OpenAgain, What.ParkAgain -> say(R.string.post_sending)
        }
    }

    /** What the person's unsent words were for. */
    fun ownWords(what: OwnWordsFor): Sentence = when (what) {
        OwnWordsFor.Answer -> say(R.string.own_words_answer)
        is OwnWordsFor.Question -> quoted(what.title)?.let { say(R.string.own_words_answer_to, it) } ?: say(R.string.own_words_answer)
        OwnWordsFor.Reply -> say(R.string.own_words_reply)
        OwnWordsFor.Back -> say(R.string.own_words_back)
        OwnWordsFor.Note -> say(R.string.own_words_note)
    }
}
