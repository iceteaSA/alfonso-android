package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.CheckFor
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.verify.Approve
import io.cortexkit.alfonso.bridge.verify.Asks
import io.cortexkit.alfonso.bridge.verify.Close
import io.cortexkit.alfonso.bridge.verify.Decline
import io.cortexkit.alfonso.bridge.verify.Failure
import io.cortexkit.alfonso.bridge.verify.Said
import io.cortexkit.alfonso.bridge.verify.Scope
import io.cortexkit.alfonso.bridge.verify.Sheet
import io.cortexkit.alfonso.bridge.verify.Stage

/**
 * The words around what a computer asks when it wants to know that it's really the person.
 *
 * What it asks for stands on the sheet word for word or in the shared translation, because that is what is signed. Its title is `prompt_its_you`.
 *
 * A function that has `steady` takes the clock that nobody can set, as `Core.steady()` gives it.
 */
object VerifyWords {
    /** "Approvals on home-pc asks:". The computer's name is this phone's own. */
    fun asks(sheet: Sheet, computer: ComputerName?): Sentence =
        nameOf(sheet.askedBy)?.let { say(R.string.verify_asks, it, computer.calledComputer()) } ?: say(R.string.verify_asks_unknown, computer.calledComputer())

    /** What stands in place of the request when it can't be shown. Null when it can. */
    fun cannotShow(sheet: Sheet, computer: ComputerName?): Sentence? = when (sheet.asks) {
        is Asks.Text, is Asks.Words, is Asks.Review -> null
        Asks.CannotBeShown -> say(R.string.verify_cannot_show, computer.calledComputer())
    }

    /** "Expires in 4:41.", with each second. Null when no time is shown, and when it's over. */
    fun expires(sheet: Sheet, steady: Long): Timed? {
        val end = sheet.endsAt ?: return null
        val left = between(steady, end)
        if (left <= 0) return null
        val seconds = (left - 1) / SECOND + 1
        val clock = "${seconds / 60}:${(seconds % 60).toString().padStart(2, '0')}"
        return Timed(say(R.string.verify_expires, Filling.Time(clock)), end - (seconds - 1) * SECOND)
    }

    /** "Check code 3FA-91C". The computer shows the same one. Null without a review. */
    fun checkCode(sheet: Sheet): Sentence? = (sheet.asks as? Asks.Review)?.let { nameOf(it.review.checkCode) }?.let { say(R.string.verify_code, it) }

    /** What stands on the button for the yes. Null when there's none. */
    fun approve(sheet: Sheet, means: Means): Sentence? = when (sheet.approve) {
        Approve.Works -> means.with(R.string.verify_approve)
        Approve.Waits -> when (sheet.stage) {
            Stage.Checking -> say(R.string.approval_verifying)
            Stage.Approving -> say(R.string.verify_approving)
            Stage.Open, Stage.Connecting, Stage.Declining, Stage.Over -> means.with(R.string.verify_approve)
        }
        Approve.GettingReady -> say(R.string.verify_getting_ready)
        Approve.ReadFirst -> say(R.string.verify_scroll)
        is Approve.NotHere, Approve.Not -> null
    }

    /** Why this phone can't say yes, in the words of the signed cards. Null when it can. */
    fun cannotApprove(sheet: Sheet, computer: ComputerName?): Sentence? =
        (sheet.approve as? Approve.NotHere)?.let { OutsideApprovalWords.notHere(it.why, computer, computer) }

    /** What stands on the button for the no. Null when there's none. */
    fun decline(sheet: Sheet): Sentence? = when (sheet.decline) {
        Decline.Works -> say(R.string.act_decline)
        Decline.Waits -> say(if (sheet.stage == Stage.Declining) R.string.verify_declining else R.string.act_decline)
        Decline.Not -> null
    }

    /** The button that leads out, with what stands above it. Null when there's no such button. */
    fun close(sheet: Sheet): Heading? = when (sheet.close) {
        null -> null
        Close.WithoutAnswering -> Heading(say(R.string.verify_close_without))
        Close.AnswerMayHaveArrived -> Heading(say(R.string.verify_close), say(R.string.verify_maybe_arrived))
    }

    /** What the sheet waits for, besides the person. Null when it's for nothing. */
    fun waits(sheet: Sheet, computer: ComputerName?): Sentence? = when (sheet.stage) {
        Stage.Connecting -> say(R.string.verify_connecting)
        Stage.Over -> say(R.string.verify_over, computer.calledComputer())
        Stage.Open, Stage.Checking, Stage.Approving, Stage.Declining -> null
    }

    /** At the foot: who can answer. Null when only this phone is asked and can't show it: above stands where the person can answer instead. */
    fun scope(sheet: Sheet): Sentence? = when (sheet.scope) {
        Scope.ThisDevice -> if (sheet.asks == Asks.CannotBeShown) null else say(R.string.verify_only_here)
        Scope.AllDevices -> say(R.string.verify_all_devices)
    }

    /** What has gone wrong last. The code of [Failure.Refused] stands only below "Details". */
    fun failure(failure: Failure, computer: ComputerName?): Sentence = when (failure) {
        Failure.NotVerified -> say(R.string.verify_incomplete)
        is Failure.CheckNotPossible -> OutsideApprovalWords.noCheck(failure.why)
        Failure.CouldNotCheckRequest -> say(R.string.verify_not_checked)
        Failure.NothingSent -> say(R.string.verify_nothing_sent)
        Failure.NotThroughYet -> say(R.string.verify_sending_again)
        Failure.BadStatement -> say(R.string.verify_bad_statement, computer.calledComputer())
        is Failure.Refused -> say(R.string.verify_refused)
    }

    /** What there is to say once a sheet is gone, or about an alert that was tapped. */
    fun said(said: Said, computer: ComputerName?): Sentence = when (said) {
        Said.Expired -> say(R.string.verify_expired)
        Said.ExpiredWithoutAWord -> say(R.string.verify_expired_silent, computer.calledComputer())
        Said.Withdrawn -> say(R.string.verify_withdrawn)
        Said.NoLongerOpen -> say(R.string.verify_no_longer_open)
        Said.AnsweredOrNoLongerOpen -> say(R.string.verify_answered)
        Said.AlertIsOver -> say(R.string.verify_alert_over)
        Said.AlertNotChecked -> say(R.string.verify_alert_unchecked)
    }

    // ---- Android's own page, when a page of the app wants to know that it's the person ----

    /** The title of Android's page for something on an open page. */
    fun check(check: CheckFor): Sentence = when (check) {
        is CheckFor.DeleteHistory -> say(R.string.history_delete_ask, check.computerName.calledComputer())
    }

    /** Android's page before a command runs that costs something or can't be undone. What the command is called is its service's word. */
    fun checkToRun(title: String): Heading = Heading(say(R.string.prompt_its_you), quoted(title)?.let { say(R.string.verify_run, it) })
}
