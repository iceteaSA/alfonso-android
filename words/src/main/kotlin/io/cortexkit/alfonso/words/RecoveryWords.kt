package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.approval.NotHere as ApprovalNotHere
import io.cortexkit.alfonso.bridge.features.CardNow
import io.cortexkit.alfonso.bridge.features.CardPage
import io.cortexkit.alfonso.bridge.features.MakingNow
import io.cortexkit.alfonso.bridge.features.UnfinishedFile
import io.cortexkit.alfonso.bridge.recovery.Code
import io.cortexkit.alfonso.bridge.recovery.End
import io.cortexkit.alfonso.bridge.recovery.Line as RecoveryLine
import io.cortexkit.alfonso.bridge.recovery.Make
import io.cortexkit.alfonso.bridge.recovery.NoMake
import io.cortexkit.alfonso.bridge.recovery.NotOpened
import io.cortexkit.alfonso.bridge.recovery.OpeningPage
import io.cortexkit.alfonso.bridge.recovery.Refusal
import io.cortexkit.alfonso.bridge.recovery.Stage
import io.cortexkit.alfonso.bridge.recovery.Touch
import io.cortexkit.alfonso.bridge.recovery.Trouble as OpeningTrouble
import io.cortexkit.alfonso.bridge.signed.Clock as SignedClock

/**
 * The words for getting the vault back: the card on which a computer asks for a recovery passkey file, and the Settings
 * page that opens such a file to show its 24 recovery words.
 *
 * The file is never called a backup of the vault: [notVault] stands on the page of the card and on the saved page, and
 * [openingIntro] says it on the Settings page. The 24 words themselves never pass through a [Sentence]: the screen draws
 * them with `RecoveryWords.list()` from the bridge and wipes them with `wipe()` when the page goes.
 */
object RecoveryWords {

    /** Who asks, above the name of the computer. */
    fun sender(): Sentence = say(R.string.part_of_claustrum)

    /** The words of a card that isn't showing its making yet: being read, couldn't be read, or no longer open. Null when it is making. */
    fun cardNow(card: CardPage): Heading? = when (card.now) {
        is CardNow.Is -> null
        CardNow.Reading -> Heading(say(R.string.approval_opening))
        CardNow.NotRead -> Heading(say(R.string.cant_reach, card.name.calledComputer()), say(R.string.approval_away, card.name.calledComputer()))
        CardNow.NoLongerOpen -> Heading(say(R.string.approval_gone), say(R.string.approval_gone_from, card.name.calledComputer()))
    }

    /** That this file holds the key and not the vault. Never leave it out of a screen that offers or celebrates a file. */
    fun notVault(): Sentence = say(R.string.recovery_not_vault)

    /** On the card before the person answers: what the computer asks for and where the person can keep the file. */
    fun askedText(card: CardPage): Sentence = say(R.string.recovery_asked_text, card.name.calledComputer())

    /** Under "Make it with your fingerprint": the person will be asked more than once, for the passkey and to approve. */
    fun verifyNote(make: Make): Sentence? = when (make) {
        Make.Works -> say(R.string.recovery_verify_note)
        Make.Past, is Make.Not -> null
    }

    /** When the request runs out, on the steady clock of `page.endsAt`. Null when not asked now. */
    fun expiry(making: MakingNow, steady: Long): Timed? {
        if (making.page.stage != Stage.Asked) return null
        val at = making.page.endsAt ?: return null
        return Spans.countdown(at, steady, seconds = true)?.insideSpan { say(R.string.approval_expires_in, it) }
            ?: say(R.string.approval_expired).always()
    }

    /** "Recovery key 3f9c a1d2". Null when the card couldn't be read that far. */
    fun keyFact(making: MakingNow): Sentence? =
        making.shortKey?.let { say(R.string.recovery_key_line, nameOf(it) ?: Filling.Name("…")) }

    /** "Asked today at 14:02", from when the computer says it asked. Null when the card has no readable statement. */
    fun askedAt(making: MakingNow, now: Long, clock: Clock): Timed? {
        val facts = making.page.facts ?: return null
        val part = clock.dayAndTimeInside(facts.askedAtMs, now)
        return Timed(say(R.string.recovery_asked_at, part.filling), part.changesAt)
    }

    /**
     * The three steps on the page while making a file: Passkey, Approval, Sealing the file on studio. An empty list means
     * the screen shows no steps box in this stage.
     */
    fun steps(stage: Stage, computer: ComputerName?): List<RecoveryStep> = when (stage) {
        Stage.Passkey -> three(RecoveryMark.Now, RecoveryMark.Waits, RecoveryMark.Waits, computer)
        Stage.Approval -> three(RecoveryMark.Done, RecoveryMark.Now, RecoveryMark.Waits, computer)
        Stage.Sealing, Stage.Again, Stage.NeedsPasskey -> three(RecoveryMark.Done, RecoveryMark.Done, RecoveryMark.Now, computer)
        is Stage.Unsaved, is Stage.Saving -> three(RecoveryMark.Done, RecoveryMark.Done, RecoveryMark.Done, computer)
        Stage.Asked, Stage.CannotLock, Stage.Declining, is Stage.Saved, is Stage.Over -> emptyList()
    }

    private fun three(first: RecoveryMark, second: RecoveryMark, third: RecoveryMark, computer: ComputerName?) = listOf(
        RecoveryStep(say(R.string.sign_in_way_passkey), first),
        RecoveryStep(say(R.string.recovery_step_approval), second),
        RecoveryStep(say(R.string.recovery_sealing, computer.calledComputer()), third),
    )

    /** A step's mark in words for somebody who listens. */
    fun mark(mark: RecoveryMark): Sentence = when (mark) {
        RecoveryMark.Done -> say(R.string.done)
        RecoveryMark.Now -> say(R.string.step_running)
        RecoveryMark.Waits -> say(R.string.room_not_begun)
    }

    /** Why "Declining…" or writing the file shows no other words of its own: while declining, "Checking…". And what the passkey is needed for once more. */
    fun stageNote(stage: Stage): Sentence? = when (stage) {
        Stage.Declining -> say(R.string.standing_not_read)
        Stage.NeedsPasskey -> say(R.string.recovery_passkey_again)
        Stage.Asked, Stage.Passkey, Stage.CannotLock, Stage.Approval, Stage.Sealing, Stage.Again,
        is Stage.Unsaved, is Stage.Saving, is Stage.Saved, is Stage.Over -> null
    }

    /** "This passkey can’t lock a recovery file" with what the person can do instead. */
    fun cannotLock(card: CardPage): Heading = Heading(
        say(R.string.recovery_cant_lock),
        say(R.string.recovery_cant_lock_text, card.name.calledComputer()),
    )

    /** A partial copy at a provider that wouldn't let the app delete it. */
    fun leftBehind(name: String?): Heading = Heading(
        say(R.string.recovery_left_behind),
        if (name.isNullOrBlank()) say(R.string.recovery_left_behind_unnamed) else say(R.string.recovery_left_behind_named, plainOrMarked(name)),
    )

    fun notSavedOutside() = say(R.string.recovery_not_saved_outside)

    /** "Not saved yet…", after Android's file dialog was closed. Null before that and in other stages. */
    fun unsavedNote(stage: Stage): Sentence? = when (stage) {
        is Stage.Unsaved -> if (stage.wasClosed) say(R.string.recovery_not_saved_yet) else null
        Stage.Asked, Stage.Passkey, Stage.CannotLock, Stage.Approval, Stage.Sealing, Stage.Again, Stage.NeedsPasskey,
        is Stage.Saving, is Stage.Saved, Stage.Declining, is Stage.Over -> null
    }

    /** The words on the saved card: the saved sentence, the file name as its own line, what opens it, and that it isn't the vault. */
    fun savedLines(card: CardPage): List<Line> {
        val making = (card.now as? CardNow.Is)?.making ?: return emptyList()
        val stage = making.page.stage as? Stage.Saved ?: return emptyList()
        return listOf(
            Line.Ours(say(R.string.recovery_saved_title)),
            Line.Own(stage.name),
            Line.Ours(say(R.string.recovery_open_needs, marked(making.passkey))),
            Line.Ours(notVault()),
        )
    }

    /**
     * What is left for a passkey or a file: while [mayExist] is set, that the vault may have made a file that never arrived;
     * else, if a passkey was made with no file for it, that the passkey may still be in the password manager. Never both.
     */
    fun passkeyNote(card: CardPage): Sentence? {
        val page = (card.now as? CardNow.Is)?.making?.page ?: return null
        if (page.mayExist) return say(R.string.recovery_may_exist, card.name.calledComputer())
        if (!page.passkeyIsLeft) return null
        val passkey = (card.now as? CardNow.Is)?.making?.passkey
        return if (passkey != null) {
            say(R.string.recovery_passkey_left, marked(passkey))
        } else {
            say(R.string.recovery_passkey_left_noname)
        }
    }

    /** "Leave without saving? studio has to ask again." Null when leaving doesn't need to be asked. */
    fun leaveQuestion(card: CardPage): Heading? {
        val page = (card.now as? CardNow.Is)?.making?.page ?: return null
        if (!page.asksToLeave) return null
        return Heading(say(R.string.recovery_leave_title), say(R.string.recovery_leave_text, card.name.calledComputer()))
    }

    /** The label of a touch on the page, by the touch the screen sends for it. */
    fun button(touch: Touch): Sentence = when (touch) {
        Touch.Make -> say(R.string.recovery_make)
        Touch.Decline -> say(R.string.act_decline)
        Touch.AnotherManager -> say(R.string.recovery_another_manager)
        Touch.TryAgain -> say(R.string.try_again)
        Touch.Save -> say(R.string.recovery_save)
        Touch.Close -> say(R.string.done)
        Touch.Leave -> say(R.string.recovery_leave)
        Touch.Stay -> say(R.string.recovery_stay)
    }

    /** Why there is no button to make the file, or why it can't be tapped. Null when making works or the page is past it. */
    fun makeReason(card: CardPage): Sentence? {
        val page = (card.now as? CardNow.Is)?.making?.page ?: return null
        return when (val make = page.make) {
            Make.Works, Make.Past -> null
            is Make.Not -> noMake(make.why, card.name, page.declines)
        }
    }

    private fun noMake(why: NoMake, computer: ComputerName?, declines: Boolean): Sentence = when (why) {
        NoMake.CannotBeRead -> say(R.string.recovery_unreadable_card)
        is NoMake.Over -> when (why.clock) {
            SignedClock.Computer -> say(R.string.recovery_time_over, computer.calledComputer())
            SignedClock.Phone -> say(R.string.recovery_phone_clock)
        }
        NoMake.MayBeDeclined -> say(R.string.recovery_may_be_declined)
        NoMake.NoPasskeys -> say(R.string.recovery_no_passkeys)
        is NoMake.NotHere -> notHere(why.why, computer, declines)
    }

    private fun notHere(why: ApprovalNotHere, computer: ComputerName?, declines: Boolean): Sentence = when (why) {
        ApprovalNotHere.Preparing -> OutsideApprovalWords.notHere(why, computer, computer)
        ApprovalNotHere.NoScreenLock, ApprovalNotHere.NoFinger, ApprovalNotHere.NoSensor -> OutsideApprovalWords.notHere(why, computer, computer)
        ApprovalNotHere.NotAccepted ->
            if (declines) OutsideApprovalWords.notHere(why, computer, computer) else say(R.string.recovery_not_accepted, computer.calledComputer())
        ApprovalNotHere.NotAcceptedAtTheVault -> OutsideApprovalWords.notHere(why, computer, computer)
        ApprovalNotHere.VaultTakesNoPhones -> OutsideApprovalWords.notHere(why, computer, computer)
        ApprovalNotHere.VaultRefusesThisPhone -> OutsideApprovalWords.notHere(why, computer, computer)
        // Without the command line that an approval card shows below its sentence.
        is ApprovalNotHere.VaultWantsAWord -> say(R.string.recovery_confirm_first, computer.calledComputer())
        ApprovalNotHere.VaultIsElsewhere -> OutsideApprovalWords.notHere(why, computer, computer)
        ApprovalNotHere.VaultIsAway -> OutsideApprovalWords.notHere(why, computer, computer)
    }

    /** What has gone wrong last. */
    fun line(line: RecoveryLine, computer: ComputerName?): Sentence = when (line) {
        RecoveryLine.PasskeyFailed -> say(R.string.recovery_passkey_failed)
        RecoveryLine.CouldNotLock, RecoveryLine.WrongSignature -> say(R.string.recovery_phone_went_wrong)
        RecoveryLine.NotApproved -> say(R.string.line_nothing_approved)
        is RecoveryLine.NoCheck -> OutsideApprovalWords.noCheck(line.why)
        RecoveryLine.NotStored -> say(R.string.recovery_not_stored)
        is RecoveryLine.NoFileYet -> say(R.string.recovery_no_file_yet, computer.calledComputer())
        RecoveryLine.NotDeclined -> say(R.string.line_not_answered)
    }

    /** With "Try again" on [Stage.Again]: that the person won't be asked to approve it again. Null in every other stage. */
    fun againNote(stage: Stage): Sentence? = if (stage == Stage.Again) say(R.string.recovery_again_note) else null

    /** How a card has ended, or null for [End.Left], where the page closes and shows nothing. */
    fun end(end: End, card: CardPage): Sentence? = when (end) {
        End.Expired -> say(R.string.recovery_expired, card.name.calledComputer())
        End.Withdrawn -> say(R.string.approval_withdrawn)
        End.AnsweredElsewhere -> say(R.string.device_elsewhere)
        End.Declined -> say(R.string.approval_you_declined)
        End.NoLongerOpen -> say(R.string.approval_gone)
        is End.Refused -> refusal(end.refusal, (card.now as? CardNow.Is)?.making?.remedy, card.name)
        End.WrongFile -> say(R.string.recovery_cant_make_ask, card.name.calledComputer())
        End.NoAnswer -> say(R.string.recovery_no_answer, card.name.calledComputer())
        End.Left -> null
        End.WasApproved -> say(R.string.recovery_was_approved, card.name.calledComputer())
    }

    /**
     * Why a vault refused to make the file. A computer that the vault named and that is paired ([remedy]) is named where that
     * helps; [computer] is the computer of the card. Codes without a sentence of their own get "Couldn’t make the file. Ask again on …".
     */
    fun refusal(refusal: Refusal, remedy: ComputerName?, computer: ComputerName?): Sentence = when (val code = refusal.code) {
        Code.HomeElsewhere -> if (remedy != null) {
            say(R.string.recovery_home_on, computer.calledComputer(), remedy.calledComputer())
        } else {
            say(R.string.recovery_home_other, computer.calledComputer())
        }
        Code.SetupIncomplete -> say(R.string.recovery_setup_incomplete, computer.calledComputer(), computer.calledComputer())
        Code.NoRecoveryKey -> say(R.string.recovery_no_key, computer.calledComputer(), computer.calledComputer())
        Code.ChangeUnfinished -> say(R.string.recovery_changing_key, computer.calledComputer(), computer.calledComputer())
        Code.KeyChanged -> say(R.string.recovery_key_changed, computer.calledComputer(), computer.calledComputer())
        Code.CarrierRequired, Code.NotFound, Code.PhoneNotAttested, Code.InvalidParams, Code.PairingUnavailable,
        Code.PhoneNotRegistered, Code.ApprovalKeyUnproven, Code.ApprovalInvalid, Code.RequestUnknown, Code.InProgress,
        Code.TransportInvalid, Code.KeyUnreadable, Code.StoreError, Code.NoAnswerInTime, Code.ProviderUnavailable,
        Code.Warming, Code.Reloading, Code.TargetUnavailable, is Code.Other ->
            say(R.string.recovery_cant_make_ask, computer.calledComputer())
    }

    /** What to do when a refusal of the file has no advice of its own. */
    fun askAgainOn(computer: ComputerName?): Sentence = say(R.string.recovery_ask_again_on, computer.calledComputer())

    // ---- Opening a file from Settings ----

    fun openingTitle(opening: OpeningPage): Sentence = when (opening) {
        is OpeningPage.Start -> say(R.string.recovery_vault_title)
        is OpeningPage.Words -> say(R.string.recovery_words_title)
    }

    /** On "Vault recovery", each a paragraph of its own: what the file holds, and that a vault backup is needed as well. */
    fun openingIntro(): List<Sentence> = listOf(say(R.string.recovery_open_intro), say(R.string.recovery_open_backup))

    /** "Open a recovery file", or "Open another file" after a file didn't open. Null on the page of the words. */
    fun openButton(opening: OpeningPage): Sentence? = when (opening) {
        is OpeningPage.Start -> say(if (opening.trouble == null) R.string.recovery_open_file else R.string.recovery_open_another)
        is OpeningPage.Words -> null
    }

    /** Why the last chosen file didn't open, or null when no trouble is showing or the words are on the page. */
    fun openTroubleOrNull(opening: OpeningPage): Heading? = when (opening) {
        is OpeningPage.Words -> null
        is OpeningPage.Start -> opening.trouble?.let(::openTrouble)
    }

    fun openTrouble(trouble: OpeningTrouble): Heading = when (trouble) {
        OpeningTrouble.NotAFile -> Heading(say(R.string.recovery_not_a_file))
        is OpeningTrouble.NotOpened -> notOpenedHeading(trouble.notOpened)
    }

    private fun notOpenedHeading(notOpened: NotOpened): Heading = when (notOpened) {
        NotOpened.NoPasskey, NotOpened.NoValue, NotOpened.WrongValue, NotOpened.NotOnThisPhone, NotOpened.Failed -> Heading(
            say(R.string.recovery_no_passkey_opens),
            say(R.string.recovery_no_passkey_opens_text),
        )
    }

    /**
     * Above the 24 words on their page: "For studio’s vault · recovery key 3f9c a1d2" when [computer] is a known name,
     * else "Recovery key 3f9c a1d2". A file doesn't name its computer, so a caller passes the name only from where it opened.
     */
    fun wordsKeyLine(opening: OpeningPage, computer: ComputerName? = null): Sentence? = when (opening) {
        is OpeningPage.Start -> null
        is OpeningPage.Words -> if (nameOf(computer?.name) != null) {
            say(R.string.recovery_for_vault_key, computer.calledComputer(), nameOf(opening.shortKey) ?: Filling.Name("…"))
        } else {
            say(R.string.recovery_key_line, nameOf(opening.shortKey) ?: Filling.Name("…"))
        }
    }

    /**
     * Below the 24 words on their page: what restoring a vault also needs, and the warning.
     * The 24 words themselves are drawn from `RecoveryWords.list()` and wiped when the page goes, never put in a sentence.
     */
    fun wordsLines(opening: OpeningPage): List<Sentence> = when (opening) {
        is OpeningPage.Start -> emptyList()
        is OpeningPage.Words -> listOf(
            say(R.string.recovery_restore_needs),
            say(R.string.recovery_anyone_words),
        )
    }

    /** The "Done" button at the foot of the words page (sent as `OnRecovery.Back`, not a `Touch`). */
    fun wordsDoneButton(): Sentence = say(R.string.done)

    /** The title of a row for a file that isn't saved yet: "isn't saved yet" once the file is on this phone, else "isn't finished yet". */
    fun unfinishedTitle(file: UnfinishedFile): Sentence =
        say(if (file.hasFile) R.string.bell_recovery_unsaved else R.string.bell_recovery_unfinished)

    /** Below [unfinishedTitle]: "Made with studio, 21:40". */
    fun unfinishedNote(file: UnfinishedFile, clock: Clock): Sentence =
        say(R.string.recovery_unfinished_note, file.name.calledComputer(), Filling.Time(clock.time(file.since)))
}

enum class RecoveryMark { Done, Now, Waits }

data class RecoveryStep(val text: Sentence, val mark: RecoveryMark)
