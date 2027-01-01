package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.devices.About
import io.cortexkit.alfonso.bridge.devices.Approvals
import io.cortexkit.alfonso.bridge.devices.Arrival
import io.cortexkit.alfonso.bridge.devices.Button
import io.cortexkit.alfonso.bridge.devices.Cancelled
import io.cortexkit.alfonso.bridge.devices.Check
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.bridge.devices.Doubt
import io.cortexkit.alfonso.bridge.devices.Ended
import io.cortexkit.alfonso.bridge.devices.Entry
import io.cortexkit.alfonso.bridge.devices.How
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.devices.Line
import io.cortexkit.alfonso.bridge.devices.Page
import io.cortexkit.alfonso.bridge.devices.Row
import io.cortexkit.alfonso.bridge.devices.SetUpLine
import io.cortexkit.alfonso.bridge.devices.SignIn
import io.cortexkit.alfonso.bridge.devices.Silence
import io.cortexkit.alfonso.bridge.devices.State
import io.cortexkit.alfonso.bridge.devices.Step
import io.cortexkit.alfonso.bridge.devices.System
import io.cortexkit.alfonso.bridge.devices.Then
import io.cortexkit.alfonso.bridge.devices.Who
import io.cortexkit.alfonso.bridge.devices.Yes

/**
 * The words for new devices of the account, for removals, and for a deletion of the account that somebody has asked for.
 *
 * What a device calls itself is its own word, and somebody who wants to get in may choose it. So it always stands between quotation
 * marks.
 */
object DeviceWords {
    /** The title of a row in the bell. */
    fun title(row: Row): Sentence = when (row) {
        Row.Deletion -> say(R.string.deletion_title)
        is Row.Card -> title(row.row.about, row.row.who)
        is Row.Unreadable -> say(R.string.device_unreadable)
        is Row.Addition -> row.additionRow.title.applicationSentence()
    }

    /** The title of the page. Once it's over, it says what it was about and not what is happening. */
    fun title(page: Page): Sentence = when (page.state) {
        is State.Ended -> when (page.about) {
            About.Joins -> say(if (page.who == Who.ThisPhone) R.string.device_title_join_this else R.string.device_title_join)
            About.IsRemoved -> say(if (page.who == Who.ThisPhone) R.string.device_title_remove_this else R.string.device_title_remove)
            About.GetsNewToken -> say(R.string.device_title_token)
            About.Links -> say(R.string.device_title_link)
        }
        State.Waiting, is State.Typing, is State.Answering, is State.Unsure, State.Unreadable -> title(page.about, page.who)
    }

    private fun title(about: About, who: Who): Sentence = when (about) {
        About.Joins -> which(who, R.string.device_joins_this, R.string.device_joins_computer, R.string.device_joins)
        About.IsRemoved -> which(who, R.string.device_removed_this, R.string.device_removed_computer, R.string.device_removed)
        About.GetsNewToken -> which(who, R.string.device_token_this, R.string.device_token_computer, R.string.device_token)
        About.Links -> say(R.string.device_links)
    }

    private fun which(who: Who, phone: Int, computer: Int, device: Int): Sentence = when (who) {
        Who.ThisPhone -> say(phone)
        Who.Computer -> say(computer)
        Who.Device, Who.Account -> say(device)
    }

    /** "It calls itself “Mila's laptop”". Null when it has no name that may be shown. */
    fun name(name: String?): Sentence? = quoted(name)?.let { say(R.string.device_calls_itself, it) }

    /**
     * What happens if nobody answers. It's the most important line on the page: whoever does nothing says yes.
     *
     * @param now the time of day.
     */
    fun silence(silence: Silence, who: Who, now: Long, clock: Clock): Timed {
        val time = clock.atOrOn(silence.at, now)
        fun which(then: Int, soon: Int, earliest: Int) = when {
            // The time was only the earliest one, so nothing has happened at it, and nobody may be told "soon".
            silence.isEarliest && silence.isDue -> R.string.earliest_is_over
            silence.isEarliest -> earliest
            silence.isDue -> soon
            else -> then
        }
        val words = say(
            when (silence.then) {
                Then.Joins -> which(R.string.silence_joins, R.string.silence_joins_soon, R.string.silence_joins_earliest)
                Then.IsRemoved -> if (who == Who.ThisPhone) which(R.string.silence_removes_this, R.string.silence_removes_this_soon, R.string.silence_removes_this_earliest)
                    else which(R.string.silence_removes, R.string.silence_removes_soon, R.string.silence_removes_earliest)
                Then.GetsNewToken -> which(R.string.silence_replaces, R.string.silence_replaces_soon, R.string.silence_replaces_earliest)
                Then.Links -> which(R.string.silence_links, R.string.silence_links_soon, R.string.silence_links_earliest)
            },
            time.filling,
        )
        return Timed(words, time.changesAt)
    }

    /** What a yes means, or what somebody has asked for. Null when the title says it all. */
    fun meaning(page: Page): Sentence? = when (page.about) {
        About.Joins -> if (page.joinsAsWholeComputer) say(R.string.device_whole_computer) else null
        About.Links -> say(R.string.device_links_text)
        About.IsRemoved, About.GetsNewToken -> null
    }

    /** That a yes removes another device, too. Null when it doesn't. */
    fun replaces(page: Page): Sentence? = page.replaces?.let { other ->
        val isThis = page.who == Who.ThisPhone
        quoted(other.name)?.let { say(if (isThis) R.string.device_also_removes_this_named else R.string.device_also_removes_named, it) } ?: say(
            if (other.isComputer) { if (isThis) R.string.device_also_removes_this_computer else R.string.device_also_removes_computer }
            else if (isThis) R.string.device_also_removes_this_device else R.string.device_also_removes_device,
        )
    }

    fun signedIn(signIn: SignIn): Sentence = when (signIn) {
        SignIn.Email -> say(R.string.device_signed_in_email)
        SignIn.GitHub -> with("GitHub")
        SignIn.Passkey -> say(R.string.device_signed_in_passkey)
        SignIn.Apple -> with("Apple")
        SignIn.Google -> with("Google")
        SignIn.NotRecorded -> say(R.string.sign_in_way_other)
    }

    private fun with(service: String) = say(R.string.device_signed_in, Filling.Name(service))

    fun system(system: System): Sentence = when (system) {
        System.MacOs -> say(R.string.system_mac)
        System.Linux -> say(R.string.system_linux)
        System.Windows -> say(R.string.system_windows)
        System.Android -> say(R.string.system_android)
    }

    /** "Asked Tue 14:02". */
    fun asked(page: Page, now: Long, clock: Clock): Timed =
        clock.near(page.asked, now).let { Timed(say(R.string.device_asked, Filling.Time(it.text)), it.changesAt) }

    /** What stands on one of the two answers. */
    fun button(button: Button, about: About): Sentence = when (button) {
        Button.No -> when (about) {
            About.Joins -> say(R.string.device_cancel_request)
            About.IsRemoved -> say(R.string.device_cancel_removal)
            About.GetsNewToken -> say(R.string.cancel)
            About.Links -> say(R.string.device_stop_link)
        }
        Button.Yes -> when (about) {
            About.Joins, About.Links -> say(R.string.act_approve)
            About.IsRemoved -> say(R.string.device_remove_now)
            About.GetsNewToken -> say(R.string.device_replace_now)
        }
    }

    /** What to type into the field for the code. */
    fun typing(page: Page): Sentence = when {
        // Only a removal shows its code, because the device that goes may be lost.
        page.code != null -> say(R.string.device_retype)
        else -> quoted(page.name)?.let { say(R.string.device_type_code, it) } ?: say(R.string.device_type_code_new)
    }

    /** What stands below the field. Null when it's the right code. */
    fun entry(entry: Entry, page: Page): Sentence? = when (entry) {
        is Entry.Incomplete -> count(R.plurals.device_missing, entry.missing)
        Entry.TooMany -> say(R.string.device_too_many)
        Entry.Wrong -> quoted(page.name)?.let { say(R.string.device_wrong, it) } ?: say(R.string.device_wrong_new)
        Entry.Right -> null
    }

    /** Why there's no yes. Null when there is one, and when nobody would look for it. */
    fun noYes(page: Page): Sentence? = when (page.yes) {
        Yes.Offered, Yes.Over, Yes.Never -> null
        Yes.NotSetUp -> key(page.approvals)?.let { it.text ?: it.title }
        Yes.ThisPhone -> say(if (page.about == About.Joins) R.string.waiting_text else R.string.device_not_you)
        Yes.SameDeviceJoins -> say(R.string.device_same_joins)
    }

    /** How it stands with an answer, or how the request has ended. Null while it simply waits. */
    fun state(page: Page): Sentence? = when (val state = page.state) {
        State.Waiting, is State.Typing -> null
        is State.Answering -> when (state.step) {
            Step.Preparing -> say(R.string.device_preparing)
            Step.Asking -> say(R.string.approval_verifying)
            Step.Sending -> say(R.string.approval_sending)
        }
        is State.Unsure -> when (state.doubt) {
            Doubt.MayHaveArrived -> say(R.string.device_may_have_arrived)
            Doubt.TookTooLong -> say(R.string.trouble_expired)
        }
        is State.Ended -> ended(state.ended)
        State.Unreadable -> say(R.string.device_unreadable)
    }

    private fun ended(ended: Ended): Sentence = when (ended) {
        is Ended.ByThisPhone -> byYou(ended.how)
        is Ended.Elsewhere -> ended.how?.let(::how) ?: say(R.string.device_elsewhere)
        is Ended.Before -> ended.how?.let(::how) ?: say(R.string.device_decided)
        is Ended.Over -> ended.how?.let(::how) ?: say(R.string.device_settled)
    }

    private fun byYou(how: How): Sentence = when (how) {
        How.Joined -> say(R.string.you_joined)
        How.NotJoined -> say(R.string.you_not_joined)
        How.Removed, How.RemovedForGood -> say(R.string.you_removed)
        How.Kept -> say(R.string.you_kept)
        How.TokenReplaced -> say(R.string.you_replaced)
        How.TokenKept -> say(R.string.you_kept_token)
        How.LinkStopped -> say(R.string.you_stopped_link)
        // Nobody decides these two on a phone.
        How.Superseded, How.Linked -> how(how)
    }

    private fun how(how: How): Sentence = when (how) {
        How.Joined -> say(R.string.it_joined)
        How.NotJoined -> say(R.string.it_not_joined)
        How.Removed -> say(R.string.it_removed)
        How.RemovedForGood -> say(R.string.it_removed_for_good)
        How.Kept -> say(R.string.it_kept)
        How.TokenReplaced -> say(R.string.it_replaced)
        How.TokenKept -> say(R.string.it_kept_token)
        How.Superseded -> say(R.string.it_superseded)
        How.LinkStopped -> say(R.string.it_stopped_link)
        How.Linked -> say(R.string.it_linked)
    }

    /** What has just happened. */
    fun line(line: Line): Sentence = when (line) {
        Line.RequestChanged -> say(R.string.device_changed)
        Line.TookTooLong -> say(R.string.trouble_expired)
        Line.NotArrived -> say(R.string.device_not_arrived)
        Line.RemovalNotFinished -> say(R.string.device_not_finished)
        Line.CouldNotSign -> say(R.string.device_no_signature)
        Line.SetUpFirst -> say(R.string.device_set_up_first)
        Line.Unreachable -> say(R.string.joining_no_connection)
        Line.UnreadableReply -> say(R.string.device_unreadable_reply)
        Line.NotSignedIn -> say(R.string.device_not_signed_in)
        Line.AccountNotActive -> say(R.string.refusal_not_active)
        Line.SignInAgain -> say(R.string.account_sign_in_again)
        Line.SignatureRefused -> say(R.string.device_signature_refused)
        Line.PhoneRemoved -> say(R.string.device_phone_removed)
        Line.RequestGone -> say(R.string.refusal_request_gone)
        Line.AlreadyDecided -> say(R.string.device_decided)
        Line.NoRoom -> say(R.string.device_no_room)
        Line.Busy -> say(R.string.device_busy)
        Line.NotNow -> say(R.string.device_not_now)
        Line.Refused -> say(R.string.refusal_other)
        Line.AppTooOld -> say(R.string.app_too_old)
    }

    // ---- The deletion of the account ----

    /** "Deletion starts on Sunday at 14:02. Any device can cancel it." Null as long as nobody knows when: then the title says it all. */
    fun starts(deletion: Deletion, now: Long, clock: Clock): Timed? = deletion.starts?.let { start ->
        // A time that has passed is no beginning any more, and the account hasn't said yet that it's gone.
        if (start.isDue) return say(R.string.del_due).always()
        val at = clock.atOrOn(start.at, now)
        // Why the account holds it back doesn't change what the person can do.
        Timed(say(if (start.hold == null) R.string.del_starts else R.string.del_starts_earliest, at.filling), at.changesAt)
    }

    /**
     * How a deletion has ended, or that nobody knows whether it was cancelled. Null while it waits, and while it's being cancelled: then the
     * button says so.
     */
    fun stands(deletion: Deletion): Sentence? = when (val stands = deletion.stands) {
        DeletionStands.Waits, DeletionStands.BeingCancelled -> null
        DeletionStands.Unsure -> say(R.string.del_cancel_unsure)
        is DeletionStands.Cancelled -> when (stands.by) {
            Cancelled.ByThisPhone -> say(R.string.del_cancelled)
            Cancelled.Already -> say(R.string.del_cancelled_already)
            Cancelled.Elsewhere -> say(R.string.del_cancelled_elsewhere)
            Cancelled.OnlyAdmin -> say(R.string.del_cancelled_admin)
        }
    }

    /** What the last "Cancel deletion" came to. Null when there's nothing to say. */
    fun line(deletion: Deletion): Sentence? = when (val line = deletion.line) {
        null -> null
        Line.NotArrived, Line.Unreachable -> say(R.string.del_cancel_unreachable)
        Line.Refused -> say(R.string.del_cancel_refused)
        else -> line(line)
    }

    /** When somebody has asked for it, as the value behind "Asked": "Today at 14:02". */
    fun asked(deletion: Deletion, now: Long, clock: Clock): Timed = clock.dayAndTime(deletion.asked, now)

    /** How they had signed in for it, as the value behind "Sign-in". */
    fun way(signIn: SignIn): Sentence = when (signIn) {
        SignIn.Email -> say(R.string.del_way_email)
        SignIn.GitHub -> say(R.string.name_github)
        SignIn.Passkey -> say(R.string.sign_in_way_passkey)
        SignIn.Apple -> say(R.string.name_apple)
        SignIn.Google -> say(R.string.name_google)
        SignIn.NotRecorded -> say(R.string.sign_in_way_other)
    }

    /** How this phone stands with its key for approvals. Null when all is well, and as long as nobody has looked. */
    fun key(approvals: Approvals): Heading? = if (approvals.isSettingUp) Heading(say(R.string.key_setting_up)) else when (approvals.key) {
        Key.NotLooked, Key.Ready -> null
        Key.ToSetUp -> Heading(say(R.string.approvals_set_up), say(R.string.key_set_up_text))
        Key.NoScreenLock -> Heading(say(R.string.approvals_set_up), say(R.string.key_no_lock))
        Key.NoFinger -> Heading(JoinWords.approveWith(Means.Fingerprint), say(R.string.approvals_no_finger))
        Key.NoSensor -> Heading(say(R.string.approvals_no_sensor_title), say(R.string.approvals_no_sensor))
        Key.Elsewhere -> Heading(say(R.string.key_elsewhere))
    }

    /** How the last attempt to set it up has ended. */
    fun setUp(line: SetUpLine): Sentence = when (line) {
        SetUpLine.NoKey -> say(R.string.key_not_made)
        SetUpLine.MayNotHaveFinished -> say(R.string.key_not_finished)
        SetUpLine.Mismatch -> say(R.string.key_mismatch)
        is SetUpLine.Same -> line(line.line)
    }

    /** That the list may be old, or that it's being read. Beside a failure stands "Try again". Null when there's nothing to say. */
    fun check(check: Check): Sentence? = when (check) {
        Check.NotYet, Check.Checked -> null
        Check.Checking -> say(R.string.account_checking)
        Check.Failed -> say(R.string.account_check_failed)
    }

    /** The page after a tapped alert, as long as there's no other place to go to. */
    fun arrival(arrival: Arrival): Sentence = when (arrival) {
        Arrival.Checking -> say(R.string.account_checking)
        Arrival.NothingWaits -> say(R.string.arrival_nothing)
        Arrival.Failed -> say(R.string.arrival_failed)
    }
}
