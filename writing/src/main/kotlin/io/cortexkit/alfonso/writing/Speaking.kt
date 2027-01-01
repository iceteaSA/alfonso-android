package io.cortexkit.alfonso.writing

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnVoice
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.voice.NotBegun
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.ui.Levels
import io.cortexkit.alfonso.ui.Touches
import io.cortexkit.alfonso.voice.Hold
import io.cortexkit.alfonso.voice.HoldSays
import io.cortexkit.alfonso.voice.HoldState
import io.cortexkit.alfonso.voice.RecordingEnd
import io.cortexkit.alfonso.voice.Why
import java.util.UUID

/** Why nothing was recorded. It's said for some seconds in the place of the strip. */
sealed interface NotSpoken {
    /** The recorder couldn't begin. */
    data class Phone(val why: Why) : NotSpoken

    /** The core didn't want it. */
    data class Core(val end: End) : NotSpoken
}

/** What only the screen can do for a voice message, while there is one. */
interface ForSpeaking {
    /** The button was tapped and not held. */
    fun tapped()

    /** The app may not use the microphone yet. This hold has recorded nothing. */
    fun asksForMicrophone()

    /** The phone makes a short tick. */
    fun ticks()

    /**
     * Where the cursor is, in UTF-16 units, for a field of a question or a note. The core has to have every letter that stands there when this
     * returns. Null for the end of the words, and for a message, whose draft says it.
     */
    fun cursor(): Long? = null
}

/**
 * Speaking into one field: the button that is held, and what the strip shows before the core says it. The rules of holding are those of
 * [Hold], and what becomes of a recording is the core's business.
 *
 * It lives as long as the app, because a recording that was started without a finger goes on when Android makes the screen anew.
 */
@Stable
class Speaking internal constructor(
    private val field: WritingField, private val core: ToCore, private val later: Later, private val hold: Hold, private val saves: () -> Unit,
) : Touches {
    /** How the button is held now. */
    var state by mutableStateOf<HoldState>(HoldState.Idle)
        private set
    val levels = Levels()

    /** The recording that has begun here last. */
    var recording: RecordingId? = null
        private set
    var notSpoken by mutableStateOf<NotSpoken?>(null)
        private set

    /** Rises when a hold can't begin because something that was said before still stands in the field. */
    var shakes by mutableIntStateOf(0)
        private set

    /** The person has said no to the microphone, and only Android's settings help. */
    var isMicrophoneOff by mutableStateOf(false)
        private set

    /** The screen, while there is one. */
    var screen: ForSpeaking? = null

    private var callOff: (() -> Unit)? = null
    private var goesAway: (() -> Unit)? = null

    override fun down(width: Int, height: Int, at: Long) = does(hold.down(width, height, at))
    override fun move(x: Float, y: Float, at: Long) = does(hold.move(x, y, at))
    override fun up(x: Float, y: Float, at: Long) = does(hold.up(x, y, at))
    override fun takenAway(at: Long) = does(hold.takenAway(at))

    /** For people who can't hold: "Record a voice message" in TalkBack's menu, and a tap where the button is only for speaking. */
    fun starts() = does(hold.startWithoutHolding(later.now()))

    /** "Stop" in the strip. */
    fun stops(strip: RecordingId) {
        val said = hold.stop(later.now())
        // Nobody here has begun it any more, for example after the app was made anew. It runs all the same.
        if (said == null) say(OnVoice.LetGo(strip)) else does(said)
    }

    /** "Cancel" in the strip while it's recorded. */
    fun cancels(strip: RecordingId) {
        val said = hold.cancel()
        if (said == null) say(OnVoice.Discard(strip)) else does(said)
    }

    /** "Use it", "Try again". */
    fun uses(strip: RecordingId) = say(OnVoice.Use(strip))

    /** "Cancel" while it becomes text, "Discard". */
    fun discards(strip: RecordingId) = say(OnVoice.Discard(strip))

    fun hasRead() {
        notSpoken = null
    }

    fun microphoneIs(isOff: Boolean) {
        isMicrophoneOff = isOff
    }

    // ---- From the recorder ----

    internal fun level(level: Float) = levels.add(level)

    internal fun ended(end: RecordingEnd) {
        val said = when (end) {
            is RecordingEnd.NotBegun -> {
                hold.ended()
                says(NotSpoken.Phone(end.why))
                null
            }
            RecordingEnd.Discarded -> null
            is RecordingEnd.Kept -> when (end.why) {
                Why.Asked -> null
                // Only the button knows whether the finger is still on it.
                Why.TimeIsUp -> hold.timeIsUp()
                else -> null.also { hold.ended() }
            }
        }
        does(said)
    }

    // ----

    private fun does(said: HoldSays?) {
        state = hold.state
        callOff?.invoke()
        callOff = hold.wakeAt?.let { at -> later.after((at - later.now()).coerceAtLeast(0)) { does(hold.tick(later.now())) } }
        val its = recording
        when (said) {
            null -> Unit
            HoldSays.Tap -> screen?.tapped()
            HoldSays.AskForMicrophone -> screen?.asksForMicrophone()
            HoldSays.Begin -> begins()
            HoldSays.LetGo -> {
                screen?.ticks()
                if (its != null) say(OnVoice.LetGo(its))
            }
            HoldSays.Discard, HoldSays.TooShort -> if (its != null) say(OnVoice.Discard(its))
            HoldSays.CutOff, HoldSays.TimeIsUp -> if (its != null) say(OnVoice.CutOff(its))
        }
    }

    private fun begins() {
        val new = RecordingId(UUID.randomUUID().toString())
        recording = new
        levels.clear()
        notSpoken = null
        screen?.ticks()
        // The words go where the cursor is. For a message the core knows that from the last draft, and every other field says it here.
        saves()
        core.give(Kind.Voice(OnVoice.Begin(new, field, screen?.cursor())), null) { end ->
            if (end == End.Done || recording != new) return@give
            hold.ended()
            does(null)
            if (((end as? End.Refused)?.why as? Refused.Voice)?.why is NotBegun.StripStands) shakes++
            says(NotSpoken.Core(end))
        }
    }

    private fun says(what: NotSpoken) {
        notSpoken = what
        goesAway?.invoke()
        goesAway = later.after(SAID_FOR) { notSpoken = null }
    }

    private fun say(what: OnVoice) {
        core.give(Kind.Voice(what), null) {}
    }

    internal companion object {
        const val SAID_FOR = 4_000L
    }
}
