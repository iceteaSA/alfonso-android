package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FieldFacts
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.voice.Failure
import io.cortexkit.alfonso.bridge.voice.NotBegun
import io.cortexkit.alfonso.bridge.voice.Offers
import io.cortexkit.alfonso.bridge.voice.Stopped
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.bridge.voice.Why
import java.util.Locale

/**
 * The words for a voice message in a field: the strip while it is recorded and while it becomes text, what went wrong,
 * what can be done next, and why nothing was recorded.
 *
 * `stripSpoken` is what somebody hears from TalkBack. Moments of `Strip.Recording` are on the steady clock, as `steady` is.
 */
object VoiceWords {
    sealed interface FailureText {
        data class Cause(val trouble: Trouble) : FailureText
        data class Fallback(val says: Sentence, val spoken: Sentence) : FailureText
    }

    /** The time on the strip, such as "0:14". */
    fun time(strip: Strip, steady: Long): Timed? {
        val recording = strip as? Strip.Recording ?: return null
        return timer(recording.since, steady)
    }

    /** The strip's main line. Null while it only shows the dot, the moving line and the time. */
    fun stripText(strip: Strip?, computer: ComputerName? = null): Sentence? = when (strip) {
        null, is Strip.Recording -> null
        is Strip.Working -> say(R.string.voice_working)
        is Strip.Stopped -> stoppedText(strip.why)
        is Strip.Failed -> failure(strip.failure, computer)
    }

    /** What TalkBack says about the strip: with the timer while recording, and the longer explanation on a failure. */
    fun stripSpoken(strip: Strip, steady: Long, computer: ComputerName? = null): Timed? = when (strip) {
        is Strip.Recording -> {
            val (text, next) = mmssTimer(strip.since, steady)
            Timed(say(R.string.voice_spoken_recording, Filling.Time(text)), next)
        }
        is Strip.Working -> say(R.string.voice_working).always()
        is Strip.Stopped -> stoppedText(strip.why).always()
        is Strip.Failed -> failureSpoken(strip.failure, computer).always()
    }

    /** The quiet way out beside the strip: "Cancel" while it works, "Discard" when it waits or failed. */
    fun secondaryButton(strip: Strip?): Sentence? = when (strip) {
        null, is Strip.Recording, is Strip.Working -> null
        is Strip.Stopped, is Strip.Failed -> say(R.string.voice_discard)
    }

    /** The filled button of the strip: "Cancel", "Use it" or "Try again", as the core's offers say. */
    fun primaryButton(field: FieldFacts): Sentence? = primaryButton(field.strip, field.offers)

    fun primaryButton(strip: Strip?, offers: Offers?): Sentence? = when (strip) {
        null, is Strip.Recording -> null
        is Strip.Working -> say(R.string.voice_cancel)
        is Strip.Stopped -> say(R.string.voice_use_it)
        is Strip.Failed -> if (offers?.tryAgain == false) null else say(R.string.voice_try_again)
    }

    fun secondaryButton(field: FieldFacts): Sentence? = secondaryButton(field.strip)

    /** The way to the approval that lifts a spending limit. Null when there is none. */
    fun openCard(field: FieldFacts): Sentence? = openCard(field.strip, field.offers)

    fun openCard(strip: Strip?, offers: Offers?): Sentence? =
        if (strip is Strip.Failed && offers?.card != null) say(R.string.voice_open_card) else null

    /** Why nothing is recorded for `OnVoice.Begin`. Also what a `Refused.Voice` says. */
    fun notBegun(why: NotBegun): Sentence = when (why) {
        is NotBegun.Records -> say(R.string.voice_other_recording)
        is NotBegun.StripStands -> say(R.string.voice_finish_last)
        NotBegun.IdInUse -> say(R.string.voice_not_begun)
    }

    /** The sentence in the strip for a failure. */
    fun failure(failure: Failure, computer: ComputerName? = null): Sentence =
        routingFailure(failure) ?: stripFailure(failure.why, computer)

    /** What TalkBack says for a failure (the longer sentence where there is one). */
    fun failureSpoken(failure: Failure, computer: ComputerName? = null): Sentence =
        routingFailure(failure) ?: spokenFailure(failure.why, computer)

    /** A shared cause replaces both versions of the fallback, so TalkBack reads the same advice that is drawn. */
    fun failure(failure: Failure, computer: ComputerName?, trouble: Trouble?): FailureText =
        if (trouble == null) FailureText.Fallback(failure(failure, computer), failureSpoken(failure, computer))
        else FailureText.Cause(trouble)

    private fun routingFailure(failure: Failure): Sentence? =
        if (failure.code == "routing_not_ready") say(R.string.voice_routing_not_ready) else null

    private fun stoppedText(why: Stopped): Sentence = when (why) {
        Stopped.CutOff, Stopped.AppEnded -> say(R.string.voice_stopped)
    }

    private fun timer(since: Long, steady: Long): Timed {
        val (text, next) = mmssTimer(since, steady)
        return Timed(say(R.string.name_alone, Filling.Time(text)), next)
    }

    private fun stripFailure(why: Why, computer: ComputerName?): Sentence = when (why) {
        Why.NothingSaid, Why.Damaged, Why.Ended, Why.Unreadable, Why.Refused -> say(R.string.voice_generic)
        is Why.SpendingLimit -> say(R.string.voice_spending_limit)
        is Why.SpendingNotChecked -> say(if (why.unsettled) R.string.voice_spend_unsettled else R.string.voice_spend_not_checked)
        Why.ModelListWithdrawn -> say(R.string.voice_model_list_withdrawn)
        Why.ModelListUnchecked, Why.ModelListMissing -> say(R.string.voice_model_list_unchecked)
        Why.StaysOnDevices -> say(R.string.voice_stays_on_devices)
        Why.WordListRefused -> say(R.string.voice_word_list_refused, computer.calledComputer())
        Why.NoEngine -> say(R.string.voice_no_engine, computer.calledComputer())
        Why.NoEngineForThis -> say(R.string.voice_no_engine_for_this)
        is Why.LanguageNotSupported -> languageName(why.language, Locale.ENGLISH)
            ?.let { say(R.string.voice_language_not_supported, Filling.Language(why.language, say(R.string.name_alone, Filling.Name(it)))) }
            ?: say(R.string.voice_language_not_supported_unknown)
        Why.NotAnswering -> say(R.string.voice_not_answering, computer.calledComputer())
        Why.NotPaired -> say(R.string.voice_not_paired, computer.calledComputer())
        Why.NotOffered -> say(R.string.voice_not_offered, computer.calledComputer())
        Why.TakesLong -> say(R.string.voice_takes_long)
        Why.TooLarge -> say(R.string.voice_too_large)
        Why.FileGone -> say(R.string.voice_file_gone)
    }

    private fun spokenFailure(why: Why, computer: ComputerName?): Sentence = when (why) {
        is Why.SpendingLimit -> say(
            if (why.card != null) R.string.voice_spoken_spend_card else R.string.voice_spoken_spend,
        )
        Why.ModelListWithdrawn -> say(R.string.voice_spoken_withdrawn)
        Why.ModelListUnchecked, Why.ModelListMissing -> say(R.string.voice_spoken_unchecked)
        Why.StaysOnDevices -> say(R.string.voice_spoken_stays, computer.calledComputer())
        Why.NothingSaid, Why.Damaged, Why.Ended, Why.Unreadable, Why.Refused, Why.NoEngineForThis,
        Why.TakesLong, Why.TooLarge, Why.FileGone, Why.WordListRefused, Why.NoEngine, Why.NotAnswering,
        Why.NotPaired, Why.NotOffered, is Why.LanguageNotSupported, is Why.SpendingNotChecked,
        -> stripFailure(why, computer)
    }

    // ---- Static words that a screen draws while the microphone is off or the hold ends ----

    fun buttonLabel(): Sentence = say(R.string.voice_button)
    fun dictateLabel(): Sentence = say(R.string.voice_dictate)
    fun releaseToCancel(): Sentence = say(R.string.voice_release_cancel)
    fun micOff(): Sentence = say(R.string.voice_mic_off)
    fun settingsLabel(): Sentence = say(R.string.voice_mic_settings)
    fun okLabel(): Sentence = say(R.string.voice_ok)
    fun holdInCall(): Sentence = say(R.string.voice_hold_in_call)
    fun holdMicBusy(): Sentence = say(R.string.voice_hold_mic_busy)
    fun holdNoSpace(): Sentence = say(R.string.voice_hold_no_space)
}
