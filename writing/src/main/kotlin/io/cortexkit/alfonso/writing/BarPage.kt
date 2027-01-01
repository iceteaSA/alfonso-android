package io.cortexkit.alfonso.writing

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.commands.Card
import io.cortexkit.alfonso.bridge.commands.CommandKey
import io.cortexkit.alfonso.bridge.commands.Ended
import io.cortexkit.alfonso.bridge.commands.Given
import io.cortexkit.alfonso.bridge.commands.ListRow
import io.cortexkit.alfonso.bridge.commands.Opens
import io.cortexkit.alfonso.bridge.commands.PreviewId
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.rooms.Addresses
import io.cortexkit.alfonso.bridge.rooms.Answered
import io.cortexkit.alfonso.bridge.voice.Offers
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.exchange.NotThere
import io.cortexkit.alfonso.ui.FaceOf

/** Whom the words are for. */
@Immutable
sealed interface To {
    /** @property computer the one that it's on, for the sentences that name it. */
    data class AFonso(val name: String?, val face: FaceOf, val computer: ComputerName?) : To

    /** @property canPost false when the room takes nothing from this person. */
    data class ARoom(val title: String?, val computer: ComputerName?, val canPost: Boolean) : To
}

/** Something that stands above the field until it's taken away. */
@Immutable
sealed interface Above {
    /** Whether the post wakes those whom it addresses at once. It's there as long as somebody is addressed. */
    data class Urgent(val isOn: Boolean, val addresses: Addresses) : Above

    /** The post of a room that these words answer. */
    data class Answers(val post: Answered) : Above

    /** The words are too many for one message. It goes by itself when they fit. */
    data object TooLong : Above

    /** Why the files can't go together. It goes with one of them. */
    data class Files(val why: End) : Above
    data class Said(val remark: Remark) : Above

    /** One of the picked files couldn't come. [number] is the one of `exchange.Added`. */
    data class NotAFile(val number: Long, val why: NotThere) : Above
    data class NotSpoken(val why: io.cortexkit.alfonso.writing.NotSpoken) : Above
}

/** How the button is held at this moment, as far as it's drawn. */
@Immutable
data class Held(val letGoCancels: Boolean, val hasButtons: Boolean)

/**
 * What the strip in the place of a field shows.
 *
 * @property strip what it is, by the core. Null without one.
 * @property held null while nobody speaks.
 * @property computer the one that makes the text, for the sentences that name it.
 */
@Immutable
internal data class SpokenPage(
    val strip: Strip?, val offers: Offers?, val trouble: io.cortexkit.alfonso.bridge.causes.Trouble?, val held: Held?, val computer: ComputerName?,
)

/**
 * Everything that the bar shows, but for the words themselves.
 *
 * @property coming the numbers of picked files that aren't ready yet.
 * @property strip what stands in the place of the field, by the core.
 * @property held null while nobody speaks.
 * @property isMicrophoneOff the person was asked and has said no for good.
 * @property hasButton something can be said into this field.
 * @property canBeStopped the Fonso works, and its reply can be stopped.
 * @property card the command that stands in the field.
 * @property thinks the message was just sent, and nothing has come back yet.
 * @property isWriting the cursor is in the field, and nobody has sent the keyboard away.
 * @property asks with each other number the field takes the cursor, see [Writing.asks].
 * @property tooManyBytes so much more the message has than its computer takes. Null while it fits.
 * @property choosesCommand the list of commands is open. The letters in the field only look for one, so there's nothing to send.
 */
@Immutable
data class BarPage(
    val to: To,
    val files: List<File> = emptyList(),
    val coming: List<Long> = emptyList(),
    val above: List<Above> = emptyList(),
    val strip: Strip? = null,
    val offers: Offers? = null,
    val trouble: io.cortexkit.alfonso.bridge.causes.Trouble? = null,
    val held: Held? = null,
    val isMicrophoneOff: Boolean = false,
    val hasButton: Boolean = false,
    val shakes: Int = 0,
    val canBeStopped: Boolean = false,
    val isStopping: Boolean = false,
    val card: Card? = null,
    val thinks: Boolean = false,
    val isWriting: Boolean = false,
    val choosesCommand: Boolean = false,
    val asks: Int = 0,
    val tooManyBytes: Long? = null,
)

/** What the person does on the bar. */
sealed interface OnBar {
    data object Send : OnBar
    data object Stop : OnBar

    /** The creature's button: its panel. */
    data object TapsFace : OnBar
    data class TakesOut(val file: File) : OnBar

    /** A photo, to look at it and to draw on it. */
    data class Opens(val photo: File) : OnBar
    data class CallsOff(val number: Long) : OnBar
    data class HasRead(val what: Above) : OnBar
    data class TurnsUrgent(val isOn: Boolean) : OnBar

    /** Without holding: TalkBack's own action, or a tap where a button is only for speaking. */
    data object Speaks : OnBar

    /** On the strip that stands in the place of the words. It's the same one in a field of a page. */
    sealed interface OnStrip : OnBar
    data class StopsSpeaking(val recording: RecordingId) : OnStrip
    data class CancelsSpeaking(val recording: RecordingId) : OnStrip
    data class UsesRecording(val recording: RecordingId) : OnStrip
    data class DiscardsRecording(val recording: RecordingId) : OnStrip

    /** The approval that lifts a spending limit. */
    data class OpensApproval(val card: String) : OnStrip
    data object OpensSettings : OnStrip
    data object LeavesMicrophoneOff : OnStrip
    data object DropsCommand : OnBar

    /** @property wasHeld for the whole time. */
    data class Runs(val seen: PreviewId, val wasHeld: Boolean) : OnBar
}

/** What lies over the page above the bar. There's never more than one of them. */
@Immutable
sealed interface OverPage {
    /** The names that fit to the letters behind the "@". [at] is where the arrows of a keyboard stand. */
    data class Names(val names: List<Mentioned>, val at: Int?) : OverPage
    data class Commands(val commands: List<ListRow>, val at: Int?) : OverPage

    /** The command in the field, with what it would do. */
    data class ACard(val card: Card) : OverPage

    /** How the last run has ended. */
    data class AnEnd(val end: Ended) : OverPage
}

/** The ways to add something to a message, in the panel of the creature. */
enum class Way { Photo, Camera, File, Draw }

/** What the person does with it. */
sealed interface OnOver {
    data class Mentions(val name: Mentioned) : OnOver
    data class Picks(val command: CommandKey) : OnOver
    data class Sets(val key: String, val given: Given) : OnOver
    data object Dismisses : OnOver
    data class OpensIt(val what: Opens) : OnOver
}
