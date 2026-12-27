package io.cortexkit.alfonso.call

import android.app.PendingIntent
import android.graphics.drawable.Icon

/** The random number of a call: the 128 bits that the core calls it by, in two halves. */
data class CallNumber(val high: Long, val low: Long)

/** WebRTC's description of one side of a connection. It holds network addresses, so its [toString] only says how long it is. */
class Sdp(val text: String) {
    override fun toString() = "Sdp(${text.length} letters)"
}

/** Whose voices speak. The person sees no difference, and for the connection it's a large one. */
enum class Kind {
    /** OpenAI's. The computer listens in, so the provider's messages only say what the page shows. */
    OpenAi,

    /** Google's. Only the phone is connected, so everything between the voice and the computer goes over its messages. */
    Google,
}

/** One of the phone's two cameras. A call begins with the one at the back. */
enum class Lens { Back, Front }

/** Who is called, for Android's notification, a car and a watch. */
class Who(
    val name: String,
    /** The Fonso's picture. */
    val picture: Icon?,
    /** What a tap on the notification opens: the page of the call. */
    val open: PendingIntent?,
)

/**
 * What the core wants done. These are the actions of `phone_call` in which Android has a part, with the same names, and
 * they have to come in the core's order.
 *
 * An order for a call that is over, or that nobody here knows, does nothing and gets no answer.
 */
sealed interface Order {
    /**
     * What may leave the phone from now on, for [call] and no other. **Nothing else here can let sound or a picture out.**
     * It counts at once, on whatever thread it's given, and ends by itself at [until], on `SystemClock.elapsedRealtime()`.
     */
    data class Gate(val call: CallNumber?, val sound: Boolean, val picture: Boolean, val until: Long) : Order {
        companion object {
            val Shut = Gate(null, sound = false, picture = false, until = Long.MIN_VALUE)
        }
    }

    /** Answered with [Report.Ready] or [Report.NotReady]. A call that is still there from before is hung up first. */
    class Prepare(val call: CallNumber, val who: Who) : Order

    /** Answered with [Report.Offer]. While another connection of this call is still there, it does nothing. */
    data class MakeOffer(val call: CallNumber, val kind: Kind) : Order

    /**
     * Closes the connection and keeps everything else of the call: Android's call, the service, and where the sound comes out.
     * Answered with [Report.Closed] when it's really gone, also when there was none. Google ends a call as soon as a second
     * connection to it comes, so the next offer waits for that.
     */
    data class Close(val call: CallNumber, val close: Long) : Order

    /**
     * Says this to Google, as text, behind everything that was given before. Answered with [Report.Told] when the channel has taken
     * it. If the connection ends first, there's no answer.
     */
    class Say(val call: CallNumber, val say: Long, val message: ByteArray) : Order {
        override fun toString() = "Say($say, ${message.size} bytes)"
    }

    /**
     * The call is over, and only what Google still says is waited for. Everything of the call ends at once, and the connection
     * stays without any sound in either direction until [HangUp]. [Say] and [Report.Provider] still work.
     */
    data class Farewell(val call: CallNumber) : Order

    /** The provider's answer to the offer. There's [Report.Lost] if no connection can be made with it, and otherwise nothing. */
    data class Connect(val call: CallNumber, val answer: Sdp) : Order

    /** Asks Android for the sound. Answered with [Report.Active], or with [Report.OnHold] when another call keeps it. */
    data class Activate(val call: CallNumber) : Order

    /**
     * The voice is ready, but another call can still have the sound. This does not ask Android for it, and gets no answer.
     * The only one that is no action of `phone_call`: the core gives no order then, so the app reads it from the page of the call.
     */
    data class VoiceReady(val call: CallNumber) : Order

    /**
     * Answered with [Report.CameraOn] or [Report.CameraOff], also when it's stopped or replaced before it runs. It takes the
     * place of the camera that is on.
     */
    data class StartCamera(val call: CallNumber, val camera: Long, val lens: Lens) : Order

    data class StopCamera(val call: CallNumber) : Order

    /** Ends everything of this call. It gets no answer, and coming twice or for an unknown call does nothing. */
    data class HangUp(val call: CallNumber) : Order
}

/** Why Android doesn't let a call begin. */
enum class Hindrance {
    /** The person hasn't allowed the microphone. */
    Microphone,

    /** Android has refused the call or its service in the foreground. */
    System,
}

/** Why there's no picture. */
enum class CameraTrouble {
    /** The person hasn't allowed the camera. */
    Denied,

    /** It couldn't start, the provider takes no picture, or it has stopped by itself. */
    Failed,
}

/** The two who talk. */
enum class Side { Person, Fonso }

/** What has happened: the events of `phone_call` that come from Android, with the same names. */
sealed interface Report {
    data class Ready(val call: CallNumber) : Report

    data class NotReady(val call: CallNumber, val hindrance: Hindrance) : Report

    /**
     * The phone's offer with every address in it, or null when it couldn't be made. With OpenAI's voices that ends the call. With
     * Google's the core may want another try.
     */
    data class Offer(val call: CallNumber, val offer: Sdp?) : Report

    /** Android has given the sound to this call. It answers [Order.Activate], and also comes by itself, as from a car. */
    data class Active(val call: CallNumber) : Report

    data class OnHold(val call: CallNumber) : Report

    /**
     * There's no connection to the provider any more, and this one won't come back. With OpenAI's voices the call has ended by that.
     * With Google's it stays, and the core orders [Order.Close] and a new one, or the end.
     */
    data class Lost(val call: CallNumber) : Report

    /** The connection is gone. **Whatever was said about it stands before this, and nothing comes after it.** */
    data class Closed(val close: Long) : Report

    /** Google's channel has taken this message. */
    data class Told(val say: Long) : Report

    /**
     * The microphone or the loudspeaker can't be opened, or has failed for good. A call in which one side is never heard still
     * costs money, so it ends the call like [Lost].
     */
    data class SoundFailed(val call: CallNumber) : Report

    /** A message of the provider, in their order. It can hold what was said, so [toString] only says how long it is. */
    class Provider(val call: CallNumber, val message: ByteArray) : Report {
        override fun toString() = "Provider(${message.size} bytes)"
    }

    /** This side was heard. Said about once a second at most. */
    data class Heard(val call: CallNumber, val side: Side) : Report

    /** This camera gives pictures. */
    data class CameraOn(val camera: Long) : Report

    /** This camera didn't start, or it has stopped by itself. */
    data class CameraOff(val camera: Long, val trouble: CameraTrouble) : Report

    /** The person has silenced the call outside of the app, as in a car, or has taken that back. */
    data class Mute(val call: CallNumber, val isMuted: Boolean) : Report

    /** The person has hung up in the notification, in a car or on a headset, or Android has ended the call. */
    data class HangUp(val call: CallNumber) : Report
}

/** Where the sound of a call comes out. */
data class SoundWay(val id: String, val kind: Kind, val name: String) {
    enum class Kind { Earpiece, Speaker, Headset, Bluetooth, Other }
}

/** The ways that the sound can take now, for the list behind "Speaker", and the one that it takes. */
data class SoundWays(val ways: List<SoundWay>, val present: SoundWay?) {
    companion object {
        val None = SoundWays(emptyList(), null)
    }
}
