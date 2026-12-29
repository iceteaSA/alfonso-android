// Made by rust/phone-mirror from rust/phone-call/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.call

/** How far a call is. */
sealed interface State {
    /** It's being made. Nobody can hear the person yet. */
    data object Connecting : State

    /** It runs. */
    data class Running(
        /** Since this moment of the steady clock, so that the page can count the seconds itself. */
        val since: Long,
    ) : State

    /** It's over. `Page::closes_by_itself` says whether the page stays. */
    data class Over(
        /** Why. */
        val why: Why,
        /** Whether it had begun. "The call ended: …" and "Couldn't start the call: …" are two sentences. */
        val wasRunning: Boolean,
    ) : State
}

/** The camera, as the page shows it. */
sealed interface CameraPage {
    /** There's no button: the provider takes no picture on this call, or it hasn't answered yet. */
    data object NotOffered : CameraPage

    /** It's off, and perhaps the last try has failed. */
    data class Off(val why: CameraTrouble?) : CameraPage

    /** It starts. It doesn't look "on" yet. */
    data class Starting(val lens: Lens) : CameraPage

    /** It's on. */
    data class On(val lens: Lens) : CameraPage
}

/** What the Fonso's computer does for the call. */
enum class Doing {
    /** It looks something up for the voice. */
    LookingUp,

    /** It has passed something on to the Fonso. */
    PassedOn,
}

/** Why a call is over. */
sealed interface Why {
    /** The person has ended it. */
    data object HungUp : Why

    /** The computer has ended it and names no reason. */
    data object ComputerEnded : Why

    /**
     * The computer doesn't know the call any more or doesn't take what is said on it, so nobody there would end or
     * count it.
     */
    data object ComputerForgot : Why

    /**
     * The connection to the provider is lost, or the provider has hung up. There's no way back into the same call, or
     * none that has worked in time.
     */
    data object ProviderLost : Why

    /**
     * The microphone or the loudspeaker can't be used, perhaps because another app has it. It's said in every step of a
     * call.
     */
    data object SoundFailed : Why

    /** Nobody has said a word for a minute. */
    data object Silence : Why

    /** It was on hold for a minute. */
    data object OnHoldTooLong : Why

    /** It has lasted an hour. */
    data object TooLong : Why

    /** The computer's permission couldn't be renewed. */
    data object PermissionOver : Why

    /** The computer isn't paired any more. */
    data object Unpaired : Why

    /** A spending limit is reached. */
    data class SpendLimit(
        /**
         * The approval card about it that the person can approve, if the service named a usable one. A card is asked
         * for at the computer of the call. Without a usable card the end asks the person for nothing they could open
         * here.
         */
        val card: String?,
    ) : Why

    /** Spending limits couldn't be checked; no limit was known to have been reached. */
    data class SpendingNotChecked(
        /** Spending Tracker is still adding up earlier spending, rather than not answering. */
        val unsettled: Boolean,
    ) : Why

    /** CortexKit doesn't trust its list of models any more. */
    data object ModelsWithdrawn : Why

    /** CortexKit can't check its list of models at the moment. */
    data object ModelsUnchecked : Why

    /** A setting keeps the person's voice on their own devices. */
    data object VoiceStaysHome : Why

    /** The person hasn't allowed the microphone. */
    data object MicrophoneDenied : Why

    /** Android has refused the call. */
    data object AndroidRefused : Why

    /** The computer isn't connected. */
    data object NoConnection : Why

    /** This Fonso's voice needs something that the computer doesn't offer yet. CortexKit has to be updated there. */
    data object ComputerTooOld : Why

    /** The Fonso can't take calls, and trying again changes nothing. */
    data object CannotYet : Why

    /** The Fonso can't take calls at the moment. */
    data object NotNow : Why

    /** The Fonso can't take the call in this moment. Another try may work at once. */
    data object NotThisMoment : Why

    /** The Fonso is moving to another computer. */
    data object Moving : Why

    /** The phone's storage has failed. A call without a line in it could stay open for ever, so there's none. */
    data object NotStored : Why

    /** Something else has gone wrong. */
    data object CouldNotStart : Why
}
