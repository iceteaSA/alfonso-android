// Made by rust/phone-mirror from rust/phone-voice/src/failure.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.voice

/** Why a recording couldn't be turned into text. The recording is still there. */
data class Failure(
    /** What the page says. */
    val why: Why,
    /** The computer's code for it, for the details. Never its sentence. */
    val code: String?,
)

/** See [Failure]. */
sealed interface Why {
    /** The engine has heard no words. */
    data object NothingSaid : Why

    /** A spending limit is reached. */
    data class SpendingLimit(
        /** The approval that would lift it, if there is one. */
        val card: String?,
    ) : Why

    /** Spending limits couldn't be checked; no limit was known to have been reached. */
    data class SpendingNotChecked(
        /** Spending Tracker is still adding up earlier spending, rather than not answering. */
        val unsettled: Boolean,
    ) : Why

    /** CortexKit, which makes the list of models that the computers use, doesn't trust it any more. */
    data object ModelListWithdrawn : Why

    /** It can't be checked just now whether the list of models is still good. */
    data object ModelListUnchecked : Why

    /** There is no list of models just now. */
    data object ModelListMissing : Why

    /**
     * A setting keeps speech on the person's own devices, and none of their computers has offered an engine of its own.
     */
    data object StaysOnDevices : Why

    /** The computer has said that it doesn't give the word list, so nobody knows where the speech may go. */
    data object WordListRefused : Why

    /** No engine can be used. */
    data object NoEngine : Why

    /** There are engines, and none of them takes this recording. */
    data object NoEngineForThis : Why

    /** The speech model doesn't know the language that was spoken. */
    data class LanguageNotSupported(
        /** A language tag, if the computer has given one the app can use. */
        val language: String?,
    ) : Why

    /** The computer isn't there, or it doesn't answer. */
    data object NotAnswering : Why

    /** The computer isn't paired any more, and nobody can ask it what became of the recording. */
    data object NotPaired : Why

    /** The computer doesn't offer this to this phone. */
    data object NotOffered : Why

    /** It's still being turned into text, and it takes long. */
    data object TakesLong : Why

    /** The recording is larger than what the engine takes. */
    data object TooLarge : Why

    /** The recording has arrived with other bytes, again and again. */
    data object Damaged : Why

    /** The file is gone. Nothing can be done about it. */
    data object FileGone : Why

    /** Somebody has ended the job. */
    data object Ended : Why

    /** The computer has answered something that this version can't read. */
    data object Unreadable : Why

    /** Something else. The code says what. */
    data object Refused : Why
}

/** What stands beside "Discard". */
data class Offers(
    /** "Try again". */
    val tryAgain: Boolean,
    /** The way to this approval. */
    val card: String?,
)
