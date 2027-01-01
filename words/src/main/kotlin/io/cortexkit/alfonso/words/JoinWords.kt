package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.AccountRow
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.Again
import io.cortexkit.alfonso.bridge.join.ConfirmAgain
import io.cortexkit.alfonso.bridge.join.ConfirmEnd
import io.cortexkit.alfonso.bridge.join.ConfirmPhase
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.PairingEnd
import io.cortexkit.alfonso.bridge.join.Phase
import io.cortexkit.alfonso.bridge.join.PhoneClock
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.join.Refusal
import io.cortexkit.alfonso.bridge.join.Stopping
import io.cortexkit.alfonso.bridge.join.Trouble
import io.cortexkit.alfonso.bridge.join.Unfinished
import io.cortexkit.alfonso.bridge.join.Way

/** The words for signing in and pairing. What stands on a page whatever has happened, such as its buttons, is in `strings.xml` alone. */
object JoinWords {
    /** What each page says. Null when none of them is open. */
    fun page(page: Page): Heading? = when (page) {
        is Page.SignIn -> Heading(say(R.string.sign_in_title), say(R.string.sign_in_text))
        is Page.EmailCode -> Heading(say(R.string.code_title), sentTo(page.address))
        is Page.Joining -> Heading(say(R.string.joining_title), page.trouble?.let(::trouble))
        is Page.WaitingForApproval -> Heading(say(R.string.waiting_title), say(R.string.waiting_text))
        // It has just come into the account although the person had changed their mind, so that's what they have to read.
        is Page.NoComputer -> if (page.afterAll) Heading(say(R.string.after_all_title), say(R.string.after_all_text))
        else Heading(say(R.string.no_computer_title), say(R.string.no_computer_text))
        is Page.Pairing -> pairing(page)
        is Page.Paired -> paired(page)
        is Page.PairingEnded -> {
            val title = if (page.why == PairingEnd.StillSaving) nameOf(page.name)?.let { say(R.string.pairing_title, it) }
                ?: say(R.string.pairing_title_unknown) else say(R.string.ended_title)
            Heading(title, ended(page.why, page.name))
        }
        is Page.Confirming -> confirming(page.phase, page.name)
        // Where nobody knows what has become of it, the title must not say that it's over.
        is Page.ConfirmingEnded -> Heading(if (isSettled(page.why)) say(R.string.ended_title) else say(R.string.pairing_title, called(page.name)), ended(page.why, page.name))
        Page.Done -> null
    }

    /**
     * Why the person is here again, or why the last try came to nothing, with the moment from which they can go on if the account has named one. It
     * stays the same sentence when that moment is over: it still says why, and until when it was so.
     */
    fun trouble(trouble: Trouble, now: Long, clock: Clock): Timed {
        val why = (trouble as? Trouble.Refused)?.why
        val until = (why as? Refusal.AskedBefore)?.until ?: (why as? Refusal.TooManyTries)?.until ?: return trouble(trouble).always()
        val moment = clock.atOrOn(until, now)
        return Timed(say(if (why is Refusal.AskedBefore) R.string.refusal_asked_before_until else R.string.refusal_too_many_tries_until, moment.filling), moment.changesAt)
    }

    /** The same reason without the moment, for a caller that has no clock. */
    fun trouble(trouble: Trouble): Sentence = when (trouble) {
        Trouble.WrongCode -> say(R.string.trouble_wrong_code)
        Trouble.TooManyTries -> say(R.string.trouble_too_many_tries)
        Trouble.Expired -> say(R.string.trouble_expired)
        is Trouble.TooManyRequests -> count(R.plurals.trouble_too_many_requests, maxOf(1, trouble.minutes))
        Trouble.NoSuchPasskey -> say(R.string.trouble_no_passkey)
        is Trouble.WayNotThere -> when (trouble.way) {
            Way.Email -> say(R.string.trouble_no_email)
            Way.Passkey -> say(R.string.trouble_no_passkey)
            Way.GitHub -> say(R.string.trouble_no_github)
            Way.Google -> say(R.string.trouble_no_google)
            Way.Apple -> say(R.string.trouble_no_apple)
        }
        Trouble.DidntWork -> say(R.string.trouble_didnt_work)
        Trouble.NoConnection -> say(R.string.joining_no_connection)
        Trouble.AccountKeyUnproven -> say(R.string.joining_key_unproven)
        is Trouble.Proxy -> AppWords.proxy(trouble.why)
        Trouble.MaybeAccepted -> say(R.string.trouble_maybe_accepted)
        Trouble.Interrupted -> say(R.string.trouble_interrupted)
        Trouble.AppTooOld -> say(R.string.app_too_old)
        Trouble.NoMailReachesIt -> say(R.string.trouble_no_mail)
        is Trouble.AddressHasAccount -> hasAccount(trouble.ways.list)
        is Trouble.Refused -> when (trouble.why) {
            Refusal.Declined -> say(R.string.refusal_declined)
            Refusal.AccountNotActive -> say(R.string.refusal_not_active)
            Refusal.AccountDeleted -> say(R.string.refusal_deleted)
            Refusal.AccountDeletionPending -> say(R.string.refusal_deletion_pending)
            Refusal.RequestNotFound -> say(R.string.refusal_request_gone)
            Refusal.Unconfirmed -> say(R.string.refusal_unconfirmed)
            Refusal.InAnotherAccount -> say(R.string.refusal_other_account)
            Refusal.AccountFull -> say(R.string.refusal_account_full)
            Refusal.DeviceRemoved -> say(R.string.refusal_removed)
            is Refusal.AskedBefore -> say(R.string.refusal_asked_before)
            is Refusal.TooManyTries -> say(R.string.refusal_too_many_tries)
            Refusal.TooManyWaiting -> say(R.string.refusal_too_many_waiting)
            Refusal.Refused -> say(R.string.refusal_other)
        }
    }

    /** With the ways to sign in that its account knows. None of them may be known. */
    private fun hasAccount(ways: List<Way>): Sentence {
        val named = ways.map { way ->
            when (way) {
                Way.Email -> words(R.string.trouble_way_email)
                Way.Passkey -> words(R.string.trouble_way_passkey)
                Way.GitHub -> Filling.Name("GitHub")
                Way.Google -> Filling.Name("Google")
                Way.Apple -> Filling.Name("Apple")
            }
        }
        // The recovery hint presents each known sign-in method as a separate alternative.
        val either = named.reduceRightOrNull { one, rest -> Filling.Listed(listOf(one, rest), alternatives = true) }
            ?: return say(R.string.trouble_has_account)
        return say(R.string.trouble_has_account_with, either)
    }

    /** The button for a way to sign in. */
    fun way(way: Way): Sentence = when (way) {
        Way.Email -> say(R.string.sign_in_email)
        Way.Passkey -> say(R.string.sign_in_passkey)
        Way.GitHub -> say(R.string.sign_in_github)
        Way.Google -> say(R.string.sign_in_google)
        Way.Apple -> say(R.string.sign_in_apple)
    }

    /**
     * The line below the field for the code: what's under way, or when another mail can be asked for. Null when it can be asked for
     * now.
     *
     * @param steady the steady clock, on which [Page.EmailCode.sendAgainAt] is, and the next change, too.
     */
    fun code(page: Page.EmailCode, steady: Long): Timed? = when {
        page.checking -> say(R.string.code_checking).always()
        page.sending -> say(R.string.code_sending).always()
        else -> Spans.countdown(page.sendAgainAt, steady, seconds = true)?.insideSpan { say(R.string.code_again_in, it) }
    }

    /** Where the code went. Also when the person signs in once more before their account is deleted. */
    fun sentTo(address: Address): Sentence? = nameOf(address.text)?.let { say(R.string.code_text, it) }

    /** What becomes of a request that the person has stopped. Null when they haven't. */
    fun stopping(stopping: Stopping): Sentence? = when (stopping) {
        Stopping.No -> null
        Stopping.UnderWay -> say(R.string.waiting_cancelling)
        Stopping.Failed -> say(R.string.waiting_cancel_failed)
        Stopping.AlreadyIn -> say(R.string.waiting_already_in)
    }

    private fun pairing(page: Page.Pairing): Heading {
        val name = nameOf(page.name)
        val title = name?.let { say(R.string.pairing_title, it) } ?: say(R.string.scan_title)
        return Heading(
            title,
            when (page.phase) {
                Phase.LookingAtTheCode -> say(R.string.pairing_checking_code)
                Phase.Connecting, Phase.ConnectingAgain -> name?.let { say(R.string.pairing_connecting, it) } ?: say(R.string.pairing_connecting_unknown)
                Phase.GettingReady -> say(R.string.pairing_getting_ready)
                is Phase.Words -> name?.let { say(R.string.pairing_words, it) } ?: say(R.string.pairing_words_unknown)
                Phase.DidItAccept -> name?.let { say(R.string.pairing_did_it_accept, it) } ?: say(R.string.pairing_did_it_accept_unknown)
            },
        )
    }

    /** The smaller line below: why the phone needs a moment, or what to do when the computer doesn't ask for the words. */
    fun pairingNote(page: Page.Pairing): Sentence? {
        val name = nameOf(page.name)
        return when (page.phase) {
            Phase.GettingReady -> name?.let { say(R.string.pairing_getting_ready_text, it) } ?: say(R.string.pairing_getting_ready_text_unknown)
            is Phase.Words -> name?.let { say(R.string.pairing_no_prompt, it) } ?: say(R.string.pairing_no_prompt_unknown)
            Phase.LookingAtTheCode, Phase.Connecting, Phase.DidItAccept, Phase.ConnectingAgain -> null
        }
    }

    private fun paired(page: Page.Paired): Heading = when (val proof = page.proof) {
        Proof.NotKnownYet, Proof.Accepted -> Heading(say(R.string.paired_title, called(page.name)), say(R.string.paired_text, called(page.name)))
        is Proof.NotAccepted -> Heading(say(R.string.proof_title, called(page.name)), notConfirmed(proof.why, ComputerName(page.name, null)))
    }

    // ---- Pairing by comparing codes, which another computer confirms ----

    private fun confirming(phase: ConfirmPhase, computer: String): Heading = when (phase) {
        ConfirmPhase.Connecting -> Heading(say(R.string.pairing_title, called(computer)), say(R.string.pairing_connecting, called(computer)))
        ConfirmPhase.GettingReady -> Heading(say(R.string.pairing_title, called(computer)), say(R.string.pairing_getting_ready))
        is ConfirmPhase.Compare -> Heading(say(R.string.compare_title), say(R.string.compare_text, called(phase.confirmer)))
        is ConfirmPhase.Waiting -> Heading(say(R.string.pairing_title, called(computer)), say(R.string.confirm_waiting, called(computer)))
    }

    /** The smaller line of each step: why the phone needs a moment, between which computers the code is compared, or what is still to be done. */
    fun confirmingNote(page: Page.Confirming): Sentence? = when (val phase = page.phase) {
        ConfirmPhase.Connecting -> null
        ConfirmPhase.GettingReady -> say(R.string.pairing_getting_ready_text, called(page.name))
        is ConfirmPhase.Compare -> say(R.string.compare_between, called(page.name), called(phase.confirmer))
        is ConfirmPhase.Waiting -> say(R.string.confirm_there, called(phase.confirmer))
    }

    /** Whether everybody knows that the phone wasn't paired. */
    private fun isSettled(why: ConfirmEnd) = when (why) {
        ConfirmEnd.Stopped, ConfirmEnd.NoAnswer, ConfirmEnd.NothingLeft -> false
        ConfirmEnd.DidntMatch, ConfirmEnd.Cancelled, ConfirmEnd.NotAdded, ConfirmEnd.NoConnection, ConfirmEnd.PhonesNotAccepted, ConfirmEnd.Refused,
        ConfirmEnd.NotSaved, ConfirmEnd.Failed -> true
    }

    /** A second paragraph below why it has ended. [ConfirmEnd.Stopped] has the same in its own sentence. */
    fun more(why: ConfirmEnd): Sentence? = if (why == ConfirmEnd.NoAnswer) say(R.string.confirm_may_have) else null

    /** The main button after it. */
    fun again(again: ConfirmAgain): Sentence = when (again) {
        ConfirmAgain.Back -> say(R.string.page_back)
        ConfirmAgain.TryAgain -> say(R.string.try_again)
        ConfirmAgain.CheckAgain -> say(R.string.device_check_again)
    }

    /**
     * What has to happen on another computer before this phone connects. The two names in it are what the person looks for on that screen, and the
     * command below it names nobody, so this has to say which computer it's about.
     */
    fun confirmFirst(row: AccountRow): Sentence = say(
        if (row.command == null) R.string.confirm_first_no_command else R.string.confirm_first,
        words(R.string.pair_app_computers), words(R.string.confirm_add), row.name.calledComputer(),
    )

    /** Whether a computer of the account can be reached just now. */
    fun online(row: AccountRow): Sentence = say(if (row.isOnline) R.string.account_online else R.string.account_offline)

    /** Above "Check again", when a computer's answer has never come. */
    fun unfinished(pairing: Unfinished): Sentence = say(R.string.unfinished_title, called(pairing.name))

    /** Why such a pairing has come to nothing, or why nobody knows whether it has. */
    fun ended(why: ConfirmEnd, computer: String): Sentence = when (why) {
        ConfirmEnd.DidntMatch -> say(R.string.confirm_didnt_match)
        ConfirmEnd.Cancelled -> say(R.string.confirm_cancelled)
        ConfirmEnd.NotAdded -> say(R.string.confirm_not_added, called(computer))
        ConfirmEnd.NoConnection -> say(R.string.confirm_no_connection, called(computer))
        ConfirmEnd.PhonesNotAccepted -> say(R.string.confirm_no_phones, called(computer))
        ConfirmEnd.Refused -> say(R.string.confirm_refused, called(computer))
        ConfirmEnd.NotSaved -> say(R.string.confirm_not_saved)
        ConfirmEnd.Failed -> say(R.string.confirm_failed, called(computer))
        ConfirmEnd.Stopped -> say(R.string.confirm_stopped, called(computer))
        ConfirmEnd.NoAnswer -> say(R.string.confirm_no_answer, called(computer))
        ConfirmEnd.NothingLeft -> say(R.string.confirm_nothing_left)
    }

    /** What is known when the page stops waiting. */
    fun ended(why: PairingEnd, computer: String?): Sentence {
        val name = nameOf(computer)
        return when (why) {
            PairingEnd.NotConfirmed -> name?.let { say(R.string.ended_not_saved, it) } ?: say(R.string.ended_not_saved_unknown)
            PairingEnd.NotInAccount -> say(R.string.ended_not_in_account)
            PairingEnd.NotReady -> say(R.string.ended_not_ready)
            PairingEnd.Declined -> name?.let { say(R.string.ended_declined, it) } ?: say(R.string.ended_declined_unknown)
            is PairingEnd.ExpiredBeforeWords -> when (why.clock) {
                PhoneClock.Wrong -> say(R.string.ended_expired_clock)
                PhoneClock.Right, PhoneClock.NotKnown -> say(R.string.ended_expired)
            }
            PairingEnd.ExpiredAfterWords -> name?.let { say(R.string.ended_expired_words, it) } ?: say(R.string.ended_expired_words_unknown)
            PairingEnd.DidntFinish, PairingEnd.TookTooLong -> name?.let { say(R.string.ended_didnt_finish, it) } ?: say(R.string.ended_didnt_finish_unknown)
            PairingEnd.StillSaving -> name?.let { say(R.string.ended_still_saving, it) } ?: say(R.string.ended_still_saving_unknown)
            PairingEnd.ComputerOffline -> name?.let { say(R.string.ended_offline, it) } ?: say(R.string.ended_offline_unknown)
            PairingEnd.NoNetworkPath -> name?.let { say(R.string.ended_no_path, it) } ?: say(R.string.ended_no_path_unknown)
            PairingEnd.LocalNetworkNotAllowed -> say(R.string.ended_not_allowed)
            PairingEnd.NotAPairingCode -> say(R.string.ended_not_a_code)
            PairingEnd.NewerVersion -> say(R.string.ended_newer)
            PairingEnd.AlreadyUsed -> say(R.string.ended_used)
            PairingEnd.SameName -> name?.let { say(R.string.ended_same_name, it) } ?: say(R.string.ended_same_name_unnamed)
        }
    }

    /** What to do about it, in a paragraph of its own. Only after a code that may be a fake. */
    fun advice(why: PairingEnd): Sentence? = when (why) {
        PairingEnd.NotConfirmed -> say(R.string.ended_fake_code)
        PairingEnd.NotInAccount, PairingEnd.NotReady, PairingEnd.Declined, is PairingEnd.ExpiredBeforeWords, PairingEnd.ExpiredAfterWords,
        PairingEnd.DidntFinish, PairingEnd.TookTooLong, PairingEnd.ComputerOffline, PairingEnd.NoNetworkPath, PairingEnd.LocalNetworkNotAllowed,
        PairingEnd.NotAPairingCode, PairingEnd.NewerVersion, PairingEnd.AlreadyUsed, PairingEnd.SameName, PairingEnd.StillSaving -> null
    }

    /** The main button after it. */
    fun again(again: Again): Sentence = when (again) {
        Again.Done -> say(R.string.done)
        Again.ThisCode, Again.AfterUpdate -> say(R.string.ended_scan_again)
        Again.NewCode -> say(R.string.ended_scan_new)
        Again.PairItToo -> say(R.string.ended_pair_too)
    }

    /** Whether something has to be said about how a computer trusts this phone. Null when it does, and as long as it hasn't said. */
    fun proof(proof: Proof, computer: ComputerName?): Heading? = when (proof) {
        Proof.NotKnownYet, Proof.Accepted -> null
        is Proof.NotAccepted -> Heading(
            when (proof.why) {
                ProofReason.RevokedLater -> say(R.string.proof_withdrawn_title)
                // The computer may still confirm it: by itself, or when the phone is paired once more.
                ProofReason.ListTooOld, ProofReason.Invalid -> say(R.string.proof_not_yet_title, computer.calledComputer())
                ProofReason.Unlocked, ProofReason.NotHardware, ProofReason.Revoked, ProofReason.OtherApp, ProofReason.Other ->
                    say(R.string.proof_title, computer.calledComputer())
            },
            why(proof.why, computer),
        )
    }

    /**
     * What it means that a computer doesn't trust this phone, on the page after the pairing and on the home page of somebody who has only that one.
     * Below some reasons the phone can still do something, or nobody knows yet that it can't, and [why] says so.
     */
    fun notConfirmed(reason: ProofReason, computer: ComputerName?): Sentence = say(
        when (reason) {
            ProofReason.RevokedLater, ProofReason.Invalid, ProofReason.ListTooOld -> R.string.proof_text_only
            ProofReason.Unlocked, ProofReason.NotHardware, ProofReason.Revoked, ProofReason.OtherApp, ProofReason.Other -> R.string.proof_text
        },
        computer.calledComputer(),
    )

    /** Why a computer doesn't trust this phone. */
    fun why(reason: ProofReason, computer: ComputerName?): Sentence = when (reason) {
        ProofReason.Unlocked -> say(R.string.proof_unlocked)
        ProofReason.NotHardware -> say(R.string.proof_not_hardware)
        ProofReason.Revoked -> say(R.string.proof_revoked)
        ProofReason.RevokedLater -> say(R.string.proof_revoked_later)
        ProofReason.OtherApp -> say(R.string.proof_other_app)
        ProofReason.ListTooOld -> say(R.string.proof_list_too_old, computer.calledComputer())
        ProofReason.Invalid -> say(R.string.proof_invalid, computer.calledComputer(), computer.calledComputer())
        ProofReason.Other -> say(R.string.proof_other, computer.calledComputer())
    }

    /** What stands above the command that confirms the app to a computer. */
    fun confirmWith(computer: ComputerName?): Sentence = say(R.string.proof_not_yet_text, computer.calledComputer())

    /** How a computer that isn't paired yet shows its code. The two names in it are what the person looks for on the computer's screen. */
    fun showCode(): Sentence = say(R.string.pair_app_text, words(R.string.pair_app_computers), words(R.string.pair_app_add))

    /** The same when the account has only one computer that isn't paired, so that everybody knows which one it is. */
    fun showCodeOf(computer: ComputerName): Heading =
        Heading(say(R.string.pair_one_title, computer.calledComputer()), say(R.string.pair_one_text, computer.calledComputer(), words(R.string.pair_app_computers), words(R.string.pair_app_add)))

    /** The same for a computer that has only a command line. The command is to be shown in letters of one width. */
    fun showCodeWithoutApp(command: String): Sentence = say(R.string.pair_no_app, Filling.Name(command))

    /** Beside the four words, while nobody has typed them yet. */
    fun waitingFor(computer: String?): Sentence =
        nameOf(computer)?.let { say(R.string.pairing_waiting, it) } ?: say(R.string.pairing_waiting_unknown)

    /** So many digits are still missing in a code that the person types. */
    fun digitsMissing(count: Int): Sentence = count(R.plurals.code_missing, count.toLong())

    /** Which name the account's list has for this phone. */
    fun thisPhone(name: String): Sentence? = nameOf(name)?.let { say(R.string.sign_in_this_phone, it) }

    /** The title of the page on which this phone becomes one that can approve. */
    fun approveWith(means: Means): Sentence = when (means) {
        Means.Fingerprint -> say(R.string.approvals_title_fingerprint)
        Means.Face -> say(R.string.approvals_title_face)
        Means.ScreenLock -> say(R.string.approvals_title_screen_lock)
    }

    private fun called(name: String) = ComputerName(name, null).calledComputer()
}
