// Made by rust/phone-mirror from rust/phone-core/src/calling/border.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.call.CameraId
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.call.CameraTrouble
import io.cortexkit.alfonso.bridge.call.CloseId
import io.cortexkit.alfonso.bridge.call.Doing
import io.cortexkit.alfonso.bridge.call.Hindrance
import io.cortexkit.alfonso.bridge.call.Lens
import io.cortexkit.alfonso.bridge.call.Message
import io.cortexkit.alfonso.bridge.call.Said
import io.cortexkit.alfonso.bridge.call.SayId
import io.cortexkit.alfonso.bridge.call.Sdp
import io.cortexkit.alfonso.bridge.call.Side
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.bridge.causes.Trouble

/**
 * The number of a call: 128 random bits in two halves. **The app draws it anew for each tap on the phone,** "Try again"
 * included, from a source that nobody can guess. A computer refuses a second call under an old number for ever.
 */
data class CallNumber(
    /** The higher half. */
    val high: Long,
    /** The lower half. */
    val low: Long,
)

/**
 * What the person does about a call. Each one gets a reply at once, and what comes of it stands in [View.Calls].
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnCall {
    /**
     * The person has tapped the phone beside this Fonso's name, or "Try again". The number is a new one.
     *
     * A recording stops only when Android is to prepare the call. The recorded part is still available in the chat's
     * input area. [Refused.NotNow] while another call is there or the phone is leaving its account.
     *
     * Only the route is looked up first. If it goes to a provider that the person hasn't agreed to yet,
     * [CallsFacts.asks] has the question, and only [OnCall.Agree] with the same number and provider lets the call go
     * on.
     */
    data class Begin(
        /** Whom the person calls. */
        val fonso: FonsoId,
        /** The current locale from Android, kept out of logs. */
        val language: String?,
    ) : OnCall {
        override fun toString() = "Begin(..)"
    }

    /**
     * "Agree and call", in the answer to [CallsFacts.asks], with [CallConsent.provider] as the person has read it. A
     * second one, and one to a question that is over or about another provider, does nothing. The computer's setting is
     * looked at once more then: if it leads to yet another provider, the next question comes under the same number.
     */
    data class Agree(val text: String) : OnCall {
        override fun toString() = "Agree(..)"
    }

    /**
     * "Not now", with [CallConsent.provider] as the person has read it. Like [OnCall.Agree] it only answers this very
     * question.
     */
    data class Decline(val text: String) : OnCall {
        override fun toString() = "Decline(..)"
    }

    /**
     * Leaving the page while only the provider is being checked. This does not end a call that goes on, but no question
     * comes up for it.
     */
    data object NotNow : OnCall

    /** "End call". */
    data object HangUp : OnCall

    /**
     * The person has switched the microphone off or on. It counts from the first sound on when the call is still
     * connecting.
     */
    data class Mute(val on: Boolean) : OnCall {
        override fun toString() = "Mute(..)"
    }

    /** The person wants to go on with a call that is on hold. */
    data object Resume : OnCall

    /**
     * The person has switched the camera on or off. **Ask Android for the permission before this:** a camera has ten
     * seconds to start.
     */
    data class Camera(val on: Boolean) : OnCall {
        override fun toString() = "Camera(..)"
    }

    /** Turn to the other camera. */
    data object TurnCamera : OnCall

    /** The person has closed the page of a call that is over. */
    data object Close : OnCall
}

/**
 * What Android says about a call, with the names of `phone_call`'s events. It gets no reply, and **what one core hasn't
 * heard is never given to the next one:** the call has ended with its core.
 */
sealed interface CallReport {
    /**
     * Whether the page of the call is on the screen, and not only the app. The camera ends when it isn't. Until it's
     * said, it isn't.
     */
    data class Shown(val on: Boolean) : CallReport

    /**
     * Android has the call, the service in the foreground runs, and the microphone is allowed. It answers
     * [CallOrder.Prepare].
     */
    data class Ready(val call: CallNumber) : CallReport

    /** Android doesn't let the call begin. It answers [CallOrder.Prepare]. */
    data class NotReady(val call: CallNumber, val hindrance: Hindrance) : CallReport

    /** The phone's offer, whole, or `null` when it couldn't be made. It answers [CallOrder.MakeOffer]. */
    data class Offer(val call: CallNumber, val sdp: Sdp?) : CallReport

    /** Android has given the sound to this call. */
    data class Active(val call: CallNumber) : CallReport

    /** Android has put the call on hold. */
    data class OnHold(val call: CallNumber) : CallReport

    /** The connection to the provider has failed for good. */
    data class Lost(val call: CallNumber) : CallReport

    /** The microphone or the loudspeaker can't be opened, or has failed for good. */
    data class SoundFailed(val call: CallNumber) : CallReport

    /**
     * A message of the provider. **Each one exactly once and in its order,** from the first one on: Google's say what a
     * call costs.
     */
    data class Provider(val call: CallNumber, val message: Message) : CallReport

    /**
     * The connection is closed, or there was none. It answers [CallOrder.Close]. Nothing of the old one may come any
     * more.
     */
    data class Closed(val close: CloseId) : CallReport

    /** The channel to Google has taken this message. It answers [CallOrder.Say]. */
    data class Told(val say: SayId) : CallReport

    /** This side was heard. Once a second for each side is enough. */
    data class Heard(val call: CallNumber, val side: Side) : CallReport

    /** The camera runs and gives pictures. */
    data class CameraOn(val camera: CameraId) : CallReport

    /** The camera didn't start, or it has stopped by itself. */
    data class CameraOff(val camera: CameraId, val why: CameraTrouble) : CallReport

    /** The person has silenced the call outside of the app, as in a car, or has taken that back. */
    data class Mute(val call: CallNumber, val on: Boolean) : CallReport

    /** The person has hung up in the notification, in a car or on a headset, or Android has ended the call. */
    data class HangUp(val call: CallNumber) : CallReport
}

/**
 * What Android has to do for a call, with the names of `phone_call`'s actions. Each one comes once, in its order. An
 * order about a call that is over does nothing.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface CallOrder {
    /**
     * Hang up whatever runs, also a call whose number nobody knows any more. **It's the first word of each core,**
     * because the last one may have ended in the middle of a call: nobody would end that one, and it costs money.
     */
    data object HangUpAll : CallOrder

    /** What may leave the phone from now on. Nothing else can let sound or a picture out, and it ends by itself. */
    data class Gate(
        /** For this call and no other one. */
        val call: CallNumber?,
        /** Sound of the microphone may go out. */
        val sound: Boolean,
        /** Pictures of the camera may go out. */
        val picture: Boolean,
        /** Not from this moment on, on the clock that runs while the phone sleeps (`elapsedRealtime`). */
        val until: Long,
    ) : CallOrder {
        override fun toString() = "Gate(..)"
    }

    /** Get Android ready for this call. */
    data class Prepare(
        /** The call. */
        val call: CallNumber,
        /** Whom the person calls. Its picture is that of its row. */
        val fonso: FonsoId,
        /** Its name, for the notification, a car and a watch. `null` as long as no computer has named it. */
        val name: String?,
    ) : CallOrder {
        override fun toString() = "Prepare(..)"
    }

    /** Make a connection to a provider of this kind, and answer with the phone's offer. */
    data class MakeOffer(val call: CallNumber, val kind: io.cortexkit.alfonso.bridge.call.Kind) : CallOrder {
        override fun toString() = "MakeOffer(..)"
    }

    /** Close the connection and keep Android's call. */
    data class Close(val call: CallNumber, val close: CloseId) : CallOrder {
        override fun toString() = "Close(..)"
    }

    /** Say this over Google's channel, behind everything that was given before. */
    data class Say(
        /** The call. */
        val call: CallNumber,
        /** Its number. */
        val say: SayId,
        /** The message, as text. */
        val message: Message,
    ) : CallOrder {
        override fun toString() = "Say(..)"
    }

    /** The provider's answer to the offer. */
    data class Connect(val call: CallNumber, val sdp: Sdp) : CallOrder {
        override fun toString() = "Connect(..)"
    }

    /** Ask Android for the sound. */
    data class Activate(val call: CallNumber) : CallOrder {
        override fun toString() = "Activate(..)"
    }

    /** Start this camera, in place of the one that runs. */
    data class StartCamera(
        /** The call. */
        val call: CallNumber,
        /** The number of this start. */
        val camera: CameraId,
        /** Which one. */
        val lens: Lens,
    ) : CallOrder {
        override fun toString() = "StartCamera(..)"
    }

    /** Stop the camera and let go of it. */
    data class StopCamera(val call: CallNumber) : CallOrder {
        override fun toString() = "StopCamera(..)"
    }

    /** The call is over. End everything but the channel for messages, over which Google still says what it has cost. */
    data class Farewell(val call: CallNumber) : CallOrder {
        override fun toString() = "Farewell(..)"
    }

    /** The call is over. End everything. */
    data class HangUp(val call: CallNumber) : CallOrder {
        override fun toString() = "HangUp(..)"
    }
}

/** The content of [View.Calls]. */
data class CallsFacts(
    /**
     * The call that is being made or runs, or the last one as long as its page stays. Every page can show the way back
     * to it.
     */
    val call: CallPage?,
    /**
     * The question after the computer has chosen a supported provider, but before any media or chat preparation. It
     * goes away by itself when the call couldn't begin any more or the app isn't in front.
     */
    val asks: CallConsent?,
    /** The phone stands beside the names of these Fonsos. There's none while a call is there. */
    val canBeCalled: List<FonsoId>,
)

/**
 * The privacy notice before the first call with a provider. Its agreement is kept for the current text, provider, phone
 * and account.
 */
data class CallConsent(
    /** The call that it's about, with the number of its [OnCall.Begin]. The answer needs the same. */
    val call: CallNumber,
    /** Whom the person calls. */
    val fonso: FonsoId,
    /** The company that would hear the call, by its name. The answer needs the same. */
    val provider: String,
    /**
     * This provider can also receive what is new in the chat and on the board during the call. The notice has a
     * sentence about it.
     */
    val getsUpdates: Boolean,
)

/**
 * The page of a call, which is also what a bar over the other pages and Android's notification show.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class CallPage(
    /** The call. */
    val call: CallNumber,
    /** With whom it is. */
    val fonso: FonsoId,
    /** The name that the Fonso had when the call began, if it had one. */
    val name: String?,
    /** The computer that it goes over. `null` when that one isn't paired any more. */
    val computer: ComputerKey?,
    /**
     * The approval that lifts a spending limit the call ended at, in the form that opens its page (`Kind::Open` with
     * `OpenPage::Approval`). It is `Some` only when the service named a usable card for it and the call's computer is
     * still paired, because a card is asked for at the computer of the call and only that computer can take its answer.
     */
    val card: ApprovalKey?,
    /** What Voice and Media says about the failure in the app's current language. */
    val trouble: Trouble?,
    /** How far it is. */
    val state: State,
    /**
     * The Fonso's creature as the page shows it: in the large size for this page once it is drawn, and a smaller
     * finished picture of the same creature until then, so nothing is empty meanwhile. It has the Fonso's own mood, and
     * `file` is `null` only when there is no picture of it on the phone yet. It is a plain file to draw or animate like
     * the smaller ones; how the page moves the creature stays the page's own.
     */
    val face: Face,
    /** The person has switched the microphone off. */
    val isMuted: Boolean,
    /** Android has put it on hold. The page offers to go on with it. */
    val isOnHold: Boolean,
    /** The camera. */
    val camera: CameraPage,
    /** What was said last. **It stays in memory:** no file, no record and no state that Android saves may have it. */
    val said: Said?,
    /** What the computer does for the call, or has done last. */
    val doing: Doing?,
    /** The connection to the provider is being made again, and nobody hears the person meanwhile. */
    val isConnectingAgain: Boolean,
    /** The call is over, and this page goes away by itself in a moment. */
    val closesByItself: Boolean,
    /** The call is over, and "Try again" helps. It's a new call with a new number. */
    val canTryAgain: Boolean,
) {
    override fun toString() = "CallPage(..)"
}
