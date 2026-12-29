package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.history.Answer
import io.cortexkit.alfonso.bridge.history.By
import io.cortexkit.alfonso.bridge.history.Choices
import io.cortexkit.alfonso.bridge.history.Deleting
import io.cortexkit.alfonso.bridge.history.Deletion
import io.cortexkit.alfonso.bridge.history.Device
import io.cortexkit.alfonso.bridge.history.DeviceKind
import io.cortexkit.alfonso.bridge.history.Effect
import io.cortexkit.alfonso.bridge.history.Empty
import io.cortexkit.alfonso.bridge.history.Given
import io.cortexkit.alfonso.bridge.history.Missing
import io.cortexkit.alfonso.bridge.history.More
import io.cortexkit.alfonso.bridge.history.Named
import io.cortexkit.alfonso.bridge.history.Note
import io.cortexkit.alfonso.bridge.history.Page
import io.cortexkit.alfonso.bridge.history.Question
import io.cortexkit.alfonso.bridge.history.Row
import io.cortexkit.alfonso.bridge.history.What
import io.cortexkit.alfonso.bridge.history.Who
import io.cortexkit.alfonso.bridge.history.Whose
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.ComputerName as PairedName

/**
 * The words for the history of answers: who allowed what, when, and from where.
 *
 * What was asked for and the word for the answer are the computer's own and stand as they are. The app only says something where the
 * computer hasn't, and it never says "allowed" when nobody knows that.
 */
class HistoryWords(private val clock: Clock) {
    // ---- The list ----

    /** One line in the choice "Answered by". */
    fun whose(whose: Whose): Sentence = when (whose) {
        Whose.You -> say(R.string.history_you)
        Whose.YourFonsos -> say(R.string.history_your_fonsos)
        Whose.Everybody -> say(R.string.history_everybody)
    }

    /** What stands on the button for the Fonsos. */
    fun fonso(choices: Choices, page: Page): Sentence {
        val chosen = choices.fonso ?: return say(R.string.history_all_fonsos)
        return say(R.string.name_alone, calledFonso(page.fonsos.find { it.id == chosen }?.name))
    }

    /** The heading over the answers of a day: "Today". */
    fun day(row: Row, now: Long): Timed = clock.dayName(row.at, now)

    /** "14:02". */
    fun time(row: Row): Sentence = say(R.string.name_alone, Filling.Time(clock.time(row.at)))

    /** What was asked for, in large letters. */
    fun asked(row: Row): Line = asked(row.asked?.text, row.what)

    fun asked(answer: Answer): Line = asked(answer.title?.text ?: answer.summary?.text, answer.what)

    private fun asked(text: String?, what: What): Line = text?.ifBlank { null }?.let(Line::Own) ?: Line.Ours(
        when (what) {
            is What.Request -> say(R.string.history_a_request)
            What.PermissionRemoved, What.PermissionGiven, What.DenialLifted -> say(R.string.history_a_permission)
            What.HistoryDeleted -> say(R.string.history_was_deleted)
        },
    )

    /** Who asked: "Juniper", "One of Juniper's workers". What a worker was working on stands beside it as it is. */
    fun who(row: Row): Sentence = who(row.who) ?: say(R.string.history_nobody)

    /**
     * The line below what was asked for: who asked, and whom it's for. Nobody asks for what a person has given on the page of the permissions, so
     * there stand the Fonsos that got it. Null for what is about no Fonso.
     */
    fun asker(row: Row): Sentence? = when (row.what) {
        What.PermissionGiven, What.DenialLifted -> got(row.forWhom)
        What.HistoryDeleted -> who(row.who)
        is What.Request, What.PermissionRemoved -> who(row).then(forWhom(row))
    }

    /** "Cedar", "Cedar and Marble", "Cedar and 3 others". */
    private fun got(fonsos: List<Named>): Sentence = when (fonsos.size) {
        0 -> say(R.string.history_on_the_page)
        1 -> name(fonsos[0])
        2 -> say(R.string.name_alone, listed(listOf(called(fonsos[0]), calledFonso(fonsos[1].name)))!!)
        else -> count(R.plurals.room_and_others, fonsos.size - 1L, called(fonsos[0]))
    }

    /** A Fonso in the choice above the list. */
    fun name(fonso: Named): Sentence = say(R.string.name_alone, called(fonso))

    /** "Allowed once · this phone", and the computer where two rows would read the same without it. */
    fun result(row: Row): Sentence {
        val answer = when (val line = answer(row.given)) {
            is Line.Own -> nameOf(line.text)?.let { say(R.string.name_alone, it) } ?: say(R.string.history_answer_unknown)
            is Line.Ours -> line.sentence
        }
        return answer.then(by(row)).then(computer(row))
    }

    private fun who(who: Who): Sentence? = when (who) {
        is Who.Fonso -> say(R.string.name_alone, called(who.named))
        is Who.Worker -> say(R.string.bell_worker, calledFonso(who.of.name))
        is Who.Other -> nameOf(who.text.text)?.let { say(R.string.name_alone, it) }
        Who.NotNamed -> null
    }

    /** "for Cedar and Marble", behind it. Null when it's for whoever asked. */
    fun forWhom(row: Row): Sentence? = forWhom(row.forWhom)

    fun forWhom(answer: Answer): Sentence? = forWhom(answer.forWhom)

    private fun forWhom(fonsos: List<Named>): Sentence? = listed(fonsos.map { calledFonso(it.name) })?.let { say(R.string.history_for, it) }

    /** The answer: the computer's word for it, or what the app knows of it. */
    fun answer(given: Given): Line = given.answer?.text?.ifBlank { null }?.let(Line::Own) ?: Line.Ours(
        when (given.effect) {
            Effect.Allowed -> say(R.string.history_allowed)
            Effect.NotAllowed -> say(R.string.history_not_allowed)
            Effect.AllowedAgain -> say(R.string.history_allowed_again)
            Effect.Revoked -> say(R.string.history_revoked)
            Effect.Removed -> say(R.string.history_removed)
            Effect.Deleted -> say(R.string.history_deleted)
            Effect.NotKnown -> say(R.string.history_answer_unknown)
        },
    )

    /** Behind the answer, never at the beginning of a line: "this phone", "Alfonso on studio", "by Cedar". */
    fun by(row: Row): Sentence = when (val by = row.by) {
        is By.You -> device(by.device, isFirst = false)
        is By.Fonso -> say(R.string.history_by, calledFonso(by.named.name))
        By.NotKnown -> say(R.string.history_by_unknown)
    }

    private fun device(device: Device, isFirst: Boolean): Sentence {
        val unknown = if (isFirst) R.string.history_device_unknown_first else R.string.history_device_unknown
        return when (device) {
            Device.ThisPhone -> say(if (isFirst) R.string.history_this_phone_first else R.string.history_this_phone)
            is Device.Other -> named(device.name, device.kind) ?: say(unknown)
            is Device.AlfonsoOn -> nameOf(device.text)?.let { say(R.string.history_alfonso_on, it) } ?: say(unknown)
            is Device.NoLongerPaired -> nameOf(device.name)?.let {
                say(if (device.kind == DeviceKind.Computer) R.string.history_unpaired_alfonso_on else R.string.history_unpaired_named, it)
            }
                ?: say(if (isFirst) R.string.history_unpaired_first else R.string.history_unpaired)
            Device.NotKnown -> say(unknown)
        }
    }

    /** On a computer one answers in the app, so its name alone would sound as if the computer had done it. */
    private fun named(name: String?, kind: DeviceKind): Sentence? = nameOf(name)?.let {
        when (kind) {
            DeviceKind.Computer -> say(R.string.history_alfonso_on, it)
            DeviceKind.Phone, DeviceKind.NotKnown -> say(R.string.name_alone, it)
        }
    }

    /** The computer, where two rows would read the same without it. */
    fun computer(row: Row): Sentence? = row.computer?.let { say(R.string.history_on, it.calledComputer()) }

    /** Below the last row. Null when there's nothing to say. */
    fun more(more: More): Sentence? = when (more) {
        More.None, More.Can -> null
        More.Loading -> say(R.string.details_older_reading)
    }

    /** What stands in place of the rows. Null when there are some. Beside [Empty.NoneOfThese] stands "Show all". */
    fun empty(page: Page): Sentence? = when {
        page.rows.isNotEmpty() -> null
        page.isReading -> say(R.string.history_reading)
        else -> when (page.empty) {
            Empty.NothingYet -> say(R.string.history_nothing)
            Empty.NoneOfThese -> say(R.string.history_none)
            // The notes say which computers are missing.
            null -> say(R.string.rooms_not_whole)
        }
    }

    /** That answers of a computer are missing. Once below all of these stands "Pull down to try again." */
    fun note(note: Note, now: Long): Heading {
        val title = when (val why = note.why) {
            Missing.Unreached -> say(R.string.history_not_read, note.computer.calledComputer())
            Missing.NeedsUpdate -> say(R.string.history_needs_update, note.computer.calledComputer())
            is Missing.Refused, Missing.Unreadable -> say(R.string.history_not_shown, note.computer.calledComputer())
            Missing.Reading -> say(R.string.history_still_reading, note.computer.calledComputer())
            is Missing.Entries -> return Heading(count(R.plurals.history_unreadable, why.number, note.computer.calledComputer()))
        }
        val downTo = note.downTo?.takeIf { note.why != Missing.Reading }?.let { clock.near(it, now) } ?: return Heading(title)
        return Heading(title, say(R.string.history_missing_before, Filling.Time(downTo.text)), downTo.changesAt)
    }

    // ---- One answer ----

    /** "Juniper asked, on studio". */
    fun head(answer: Answer, askerLabel: String? = null): Sentence {
        val on = answer.computer.calledComputer()
        return when (val who = answer.who) {
            is Who.Fonso -> say(R.string.history_asked_on, called(who.named), on)
            is Who.Worker -> say(R.string.history_worker_asked_on, calledFonso(who.of.name), on)
            is Who.Other -> nameOf(askerLabel ?: who.text.text)?.let { say(R.string.history_asked_on, it, on) }
            Who.NotNamed -> null
        } ?: say(R.string.history_on, on)
    }

    /** The heading over the answer: "Your answer", "Cedar's answer". */
    fun heading(answer: Answer): Sentence = when (val by = answer.by) {
        is By.You -> say(R.string.history_your_answer)
        is By.Fonso -> say(R.string.history_its_answer, calledFonso(by.named.name))
        By.NotKnown -> say(R.string.history_answer)
    }

    /** Beside "When": "24 December 2026, 13:47:09". */
    fun exactly(answer: Answer): Sentence = say(R.string.name_alone, Filling.Time(clock.toTheSecond(answer.at)))

    /** Beside "From". */
    fun from(answer: Answer): Sentence = when (val by = answer.by) {
        is By.You -> device(by.device, isFirst = true)
        is By.Fonso -> say(R.string.name_alone, calledFonso(by.named.name))
        By.NotKnown -> say(R.string.history_by_unknown_first)
    }

    /** Beside "Verify it's you". Null when nothing is said about it. */
    fun verified(answer: Answer): Sentence? = if (answer.isVerified) say(R.string.history_verified) else null

    /** That this isn't all of it, one line for each reason. */
    fun notWhole(answer: Answer): List<Sentence> = listOfNotNull(
        if (answer.isShortened) say(R.string.history_shortened) else null,
        if (answer.isIncomplete) say(R.string.history_incomplete) else null,
    )

    /** The way to what a Fonso may do now: "Cedar's permissions". */
    fun permissions(fonso: Named): Sentence = say(R.string.history_permissions, calledFonso(fonso.name))

    // ---- Deleting ----

    /** The question before the history of one computer is deleted. The yes is [yes]. */
    fun question(question: Question): Heading =
        Heading(say(R.string.history_delete_ask, question.computer.calledComputer()), say(R.string.history_delete_text, question.computer.calledComputer()))

    /** "Delete with your fingerprint". */
    fun yes(means: Means): Sentence = means.with(R.string.secret_delete_yes)

    /** What became of it. */
    fun deletion(deletion: Deletion): Heading = when (val state = deletion.state) {
        Deleting.Verifying -> Heading(say(R.string.approval_verifying))
        Deleting.Sending -> Heading(say(R.string.history_deleting, deletion.computer.calledComputer()))
        Deleting.Checking -> Heading(say(R.string.history_checking, deletion.computer.calledComputer()))
        Deleting.Done -> Heading(say(R.string.history_done, deletion.computer.calledComputer()))
        Deleting.NotVerified -> Heading(say(R.string.history_not_verified))
        is Deleting.NoCheck -> Heading(say(R.string.history_no_check), OutsideApprovalWords.noCheck(state.why))
        Deleting.NotReached -> Heading(say(R.string.history_not_reached, deletion.computer.calledComputer()))
        Deleting.StillThere -> Heading(say(R.string.history_still_there, deletion.computer.calledComputer()))
        Deleting.NotKnown -> Heading(say(R.string.history_not_known, deletion.computer.calledComputer()))
        is Deleting.Refused -> Heading(say(R.string.history_refused, deletion.computer.calledComputer()))
    }

    private fun called(fonso: Named): Filling = calledFonso(fonso.name)
    private fun ComputerName.calledComputer(): Filling = PairedName(name, mark).calledComputer()
}
