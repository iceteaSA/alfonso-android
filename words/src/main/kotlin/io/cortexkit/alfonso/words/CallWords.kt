package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.CallConsent
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.call.CameraTrouble
import io.cortexkit.alfonso.bridge.call.Doing
import io.cortexkit.alfonso.bridge.call.Lens
import io.cortexkit.alfonso.bridge.call.Said
import io.cortexkit.alfonso.bridge.call.Side
import io.cortexkit.alfonso.bridge.call.State as CallState
import io.cortexkit.alfonso.bridge.call.Why as CallWhy

/**
 * The words of a call with a Fonso: its page, the bar over other pages, and what Android's call notification says.
 *
 * The notification's two texts are the ones that `call/` shows ("Connecting…", "Voice call"), so one thing has one name there and
 * here. What was said on the call stands as [Line.Own], never inside our sentence. The card of an ended call and the page
 * of its whole conversation get their finished sentences from `phone-chat`.
 */
object CallWords {
    fun title(page: CallPage): Sentence = fonsoName(page.name)
    fun noticeTitle(page: CallPage): Sentence = fonsoName(page.name)

    /** Under the name on the call's page: "Voice call", or "Voice call · 1:24" while it runs. */
    fun durationLine(page: CallPage, steady: Long): Timed = when (val state = page.state) {
        CallState.Connecting -> Timed(say(R.string.call_voice_call_label), null)
        is CallState.Running -> {
            val (text, next) = mmssTimer(state.since, steady)
            Timed(say(R.string.call_running_line, Filling.Time(text)), next)
        }
        is CallState.Over -> Timed(say(R.string.call_voice_call_label), null)
    }

    /** The bar on top of the other pages while a call is there ("Juniper · 1:24"). Null when there is no call page. */
    fun bar(page: CallPage?, steady: Long): Timed? {
        page ?: return null
        val who = Filling.Words(fonsoName(page.name))
        return when (val state = page.state) {
            CallState.Connecting -> Timed(say(R.string.parts, who, words(R.string.call_notice_connecting)), null)
            is CallState.Running -> {
                val (text, next) = mmssTimer(state.since, steady)
                Timed(say(R.string.parts, who, Filling.Time(text)), next)
            }
            is CallState.Over -> Timed(say(R.string.parts, who, words(R.string.call_voice_call_label)), null)
        }
    }

    /** The text of Android's own call notification, with the words of `call/`. The timer is Android's chronometer. */
    fun noticeText(page: CallPage): Sentence = when (page.state) {
        CallState.Connecting -> say(R.string.call_notice_connecting)
        is CallState.Running, is CallState.Over -> say(R.string.call_voice_call_label)
    }

    fun hangUpLabel(): Sentence = say(R.string.call_hang_up_label)

    /** The one line for what happens on the call page ("Connecting…", "Looking it up", "Passed to Juniper", an end). */
    fun status(page: CallPage, computer: ComputerName? = null): Sentence? = when (val state = page.state) {
        is CallState.Over -> why(page, computer)
        CallState.Connecting -> say(R.string.call_notice_connecting)
        is CallState.Running -> runningStatus(page, state, computer)
    }

    private fun runningStatus(page: CallPage, state: CallState.Running, computer: ComputerName?): Sentence? {
        when {
            page.isConnectingAgain -> return say(R.string.call_connecting_again)
            page.isOnHold -> return say(R.string.call_on_hold)
        }
        page.doing?.let { return doing(it, page.name) }
        return null
    }

    fun doing(doing: Doing, name: String? = null): Sentence = when (doing) {
        Doing.LookingUp -> say(R.string.call_looking_up)
        Doing.PassedOn -> say(R.string.call_passed_to, calledFonso(name))
    }

    /** The last thing said, by the person or by the voice: their own words. */
    fun said(page: CallPage): Line? = saidLine(page.said)

    fun saidLine(said: Said?): Line? = said?.let { own(it.text) }

    /** Small above the spoken line, who has said it: the Fonso's name, or "You". */
    fun speakerLabel(page: CallPage): Sentence? = page.said?.let { speaker(it.side == Side.Person, page.name) }

    /** Who has said something, on a call that runs or on one that is over. */
    fun speaker(isPerson: Boolean, name: String?): Sentence = if (isPerson) say(R.string.talk_you) else fonsoName(name)

    fun muteButton(isMuted: Boolean): Sentence = say(if (isMuted) R.string.call_unmute else R.string.call_mute)
    fun mutedNote(isMuted: Boolean): Sentence? = if (isMuted) say(R.string.call_muted) else null

    // ---- The question before the first call with a provider ----

    /** It names the provider that the computer has chosen for this call. Whoever changes what the notice says changes the number of its text in `consent.rs` of phone-core, too. */
    fun consentTitle(notice: CallConsent): Sentence = say(R.string.call_goes_title, calledProvider(notice.provider))

    /** The paragraphs, each with its sentences. */
    fun consentBody(notice: CallConsent): List<List<Sentence>> {
        val provider = calledProvider(notice.provider)
        val updates = if (notice.getsUpdates) say(R.string.call_shares_updates, provider) else null
        return listOf(listOf(say(R.string.call_shares_voice, provider)), listOfNotNull(say(R.string.call_shares_more), updates), listOf(say(R.string.call_shares_kept)))
    }

    fun consentNotNow(): Sentence = say(R.string.call_consent_not_now)
    fun consentAgree(): Sentence = say(R.string.call_consent_agree)

    // ---- Camera ----

    fun cameraButton(camera: CameraPage): Sentence? = when (camera) {
        CameraPage.NotOffered -> null
        is CameraPage.Off, is CameraPage.Starting, is CameraPage.On -> say(R.string.call_camera)
    }

    fun cameraNote(camera: CameraPage): Sentence? = when (camera) {
        CameraPage.NotOffered, is CameraPage.Starting, is CameraPage.On -> null
        is CameraPage.Off -> camera.why?.let(::cameraTrouble)
    }

    fun cameraTrouble(trouble: CameraTrouble): Sentence = when (trouble) {
        CameraTrouble.Denied -> say(R.string.call_camera_denied)
        CameraTrouble.Failed -> say(R.string.call_camera_failed)
    }

    fun lensName(lens: Lens): Sentence = when (lens) {
        Lens.Back -> say(R.string.call_lens_back)
        Lens.Front -> say(R.string.call_lens_front)
    }

    /** For the button on the own picture that turns to the other camera. */
    fun turnCamera(current: Lens): Sentence = when (current) {
        Lens.Back -> say(R.string.call_turn_front)
        Lens.Front -> say(R.string.call_turn_back)
    }

    // ---- Why a call is over, or couldn't start ----

    fun cause(page: CallPage): Trouble? = page.trouble.takeIf { page.state is CallState.Over }

    fun why(page: CallPage, computer: ComputerName? = null): Sentence? = cause(page)?.says?.applicationSentence()
        ?: (page.state as? CallState.Over)?.let { why(it.why, it.wasRunning, page.name, computer) }

    fun why(why: CallWhy, wasRunning: Boolean, name: String? = null, computer: ComputerName? = null): Sentence = when (why) {
        CallWhy.HungUp, CallWhy.ComputerEnded -> say(R.string.call_ended)
        CallWhy.ComputerForgot -> say(if (wasRunning) R.string.call_end_forgot else R.string.call_start_forgot)
        CallWhy.ProviderLost -> say(if (wasRunning) R.string.call_end_provider else R.string.call_start_provider)
        CallWhy.SoundFailed -> say(R.string.call_sound_failed)
        CallWhy.Silence, CallWhy.OnHoldTooLong, CallWhy.TooLong ->
            say(if (wasRunning) R.string.call_ended else R.string.call_cant_start)
        CallWhy.PermissionOver -> say(if (wasRunning) R.string.call_end_permission else R.string.call_start_permission)
        CallWhy.Unpaired -> say(R.string.call_unpaired, computer.calledComputer())
        is CallWhy.SpendLimit -> when {
            wasRunning -> say(R.string.call_end_spend)
            why.card != null -> say(R.string.call_start_spend_card)
            else -> say(R.string.call_start_spend)
        }
        is CallWhy.SpendingNotChecked -> say(
            when {
                why.unsettled -> if (wasRunning) R.string.call_end_spend_unsettled else R.string.call_start_spend_unsettled
                else -> if (wasRunning) R.string.call_end_spend_not_checked else R.string.call_start_spend_not_checked
            },
        )
        CallWhy.ModelsWithdrawn -> say(if (wasRunning) R.string.call_end_models else R.string.call_start_models)
        CallWhy.ModelsUnchecked -> say(if (wasRunning) R.string.call_ended else R.string.call_cant_start_unchecked)
        CallWhy.VoiceStaysHome -> say(if (wasRunning) R.string.call_end_stays_home else R.string.call_start_stays_home)
        CallWhy.MicrophoneDenied -> say(R.string.call_mic_denied)
        CallWhy.AndroidRefused -> say(R.string.call_android_refused)
        CallWhy.NoConnection -> say(
            if (wasRunning) R.string.call_end_no_connection else R.string.call_start_no_connection,
            computer.calledComputer(),
        )
        CallWhy.ComputerTooOld -> say(R.string.computer_update_it, computer.calledComputer())
        CallWhy.CannotYet -> say(R.string.call_cannot_yet, calledFonso(name))
        CallWhy.NotNow -> say(R.string.call_not_now, calledFonso(name))
        CallWhy.NotThisMoment -> say(R.string.call_not_this_moment, calledFonso(name))
        CallWhy.Moving -> say(R.string.call_moving, calledFonso(name))
        CallWhy.NotStored -> say(if (wasRunning) R.string.call_end_not_stored else R.string.call_start_not_stored)
        CallWhy.CouldNotStart -> say(if (wasRunning) R.string.call_ended else R.string.call_cant_start)
    }

    // ---- Buttons that stand on the call page whatever has happened ----

    fun speakerLabelButton(): Sentence = say(R.string.call_speaker)

    /** The phone's own earpiece in the list behind "Speaker". Android would call it by the model of the phone or in another language. */
    fun phoneLabel(): Sentence = say(R.string.call_way_phone)
    fun endLabel(): Sentence = say(R.string.call_end)
    fun tryAgainLabel(): Sentence = say(R.string.call_try_again)
    fun closeLabel(): Sentence = say(R.string.call_close)
    fun resumeLabel(): Sentence = say(R.string.call_resume)

    // ---- A call that is over ----

    /** What the person has said and the Fonso was told. Null when nothing of it can be seen. */
    fun passedOn(text: String): Sentence? = quoted(text)?.let { say(R.string.call_quoted, it) }
}
