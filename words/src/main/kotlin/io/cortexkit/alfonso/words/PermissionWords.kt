package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.permissions.NotSigned
import io.cortexkit.alfonso.bridge.permissions.Place
import io.cortexkit.alfonso.bridge.permissions.Question
import io.cortexkit.alfonso.bridge.permissions.Row
import io.cortexkit.alfonso.bridge.permissions.Sheet
import io.cortexkit.alfonso.bridge.permissions.SheetPart
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.ComputerName as PairedName
import io.cortexkit.alfonso.bridge.approval.NotHere as CannotSign

/**
 * What is said about permissions beside the words of the core. The page of the permissions has nearly all of its sentences from there. Here are the few
 * that it alone has, and the words for a permission that is signed on a page of another area.
 */
object PermissionWords {
    // ---- On the page of the permissions ----

    /** "studio:", in front of the reason that this computer has given. Null when it's the only computer, because its name stands on the row already. */
    fun says(place: Place, row: Row): Sentence? = if (row.places.size == 1) null else say(R.string.perm_says, inside(place.computer))

    /** In place of the button, until the end of the question was in sight. */
    fun scroll(question: Question): Sentence = say(if (question.change == Change.Revoke) R.string.perm_scroll_revoke else R.string.text_scroll)

    /** What the button does, while nothing is chosen for it. */
    fun press(question: Question): Sentence = say(if (question.change == Change.Revoke) R.string.perm_revoke else R.string.perm_sheet_again_yes)

    // ---- On pages of other areas ----

    /** "Checked 5 min ago", at the top. Both moments are on the steady clock. */
    fun checked(at: Long, now: Long): Timed {
        val since = between(at, now)
        fun next(unit: Long) = plus(at, (since / unit + 1) * unit)
        return when {
            since < MINUTE -> Timed(say(R.string.perm_checked_now), next(MINUTE))
            since < HOUR -> Timed(say(R.string.perm_checked_minutes, number(since / MINUTE)), next(MINUTE))
            since < DAY -> Timed(say(R.string.perm_checked_hours, number(since / HOUR)), next(HOUR))
            else -> Timed(count(R.plurals.perm_checked_days, since / DAY), next(DAY))
        }
    }

    /** Before the person confirms what a page of another area has prepared. */
    fun title(sheet: Sheet): Sentence = say(if (sheet.parts.size > 1) R.string.perm_sheet_confirm_many else R.string.perm_sheet_confirm)

    /** Below the lines of one part: on which computers it counts then, and when it ends. The lines are the owner's own sentences. */
    fun where(part: SheetPart, now: Long, clock: Clock): Timed {
        val on = part.computers?.let { OutsideApprovalWords.on(it, areAll = true) } ?: say(R.string.perm_all_computers)
        val end = part.endsAtMs?.let { clock.near(it, now) } ?: return on.always()
        return Timed(on.then(say(R.string.lasts_until, Filling.Time(end.text))), end.changesAt)
    }

    /** "32 of 47", when more permissions wait to be confirmed than one signature can take. Null when it takes all of them. */
    fun some(sheet: Sheet): Sentence? =
        sheet.waiting?.takeIf { it > sheet.parts.size }?.let { say(R.string.perm_sheet_some, number(sheet.parts.size.toLong()), number(it)) }

    /** That they can't be confirmed one by one. */
    fun afterwards(sheet: Sheet): List<Sentence> = listOfNotNull(if (sheet.belongsTogether) say(R.string.perm_sheet_whole_confirm) else null)

    /** Why this phone can't sign what stands on the sheet. Then the sheet has no button. */
    fun cannotSign(why: CannotSign, sheet: Sheet): Sentence =
        // The sentence of a card goes on with "You can still decline", and here is nothing to decline.
        if (why == CannotSign.NotAccepted) say(R.string.perm_here_not_accepted, inside(sheet.computer)) else OutsideApprovalWords.notHere(why, null, paired(sheet.computer))

    /** Why nothing was signed. Null when nothing has gone wrong. */
    fun notSigned(sheet: Sheet): Sentence? = when (val state = sheet.state) {
        SheetState.Ready, SheetState.Signing -> null
        is SheetState.NotSigned -> when (val why = state.notSigned) {
            NotSigned.NotVerified -> say(R.string.perm_not_verified)
            is NotSigned.Time -> OutsideApprovalWords.time(why.timeState)
            NotSigned.NotPossible -> say(R.string.perm_sheet_not_signed)
        }
    }

    private fun paired(computer: ComputerName) = PairedName(computer.name, computer.mark)
    private fun inside(computer: ComputerName) = paired(computer).calledComputer()
}
