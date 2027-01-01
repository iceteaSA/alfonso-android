// Made by rust/phone-mirror from rust/phone-core/src/fields.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.rooms.Addresses
import io.cortexkit.alfonso.bridge.voice.Strip

/** The content of [View.Fields]. */
data class FieldsFacts(
    /** The fields that are on the screen, also under a page that only covers them. */
    val fields: List<FieldFacts>,
)

/** What a screen has to know of a field that it shows. */
data class FieldFacts(
    /** The field. */
    val field: WritingField,
    /**
     * The edition of its words. **When it's higher than the one that the screen has got last, the screen reads the
     * field anew:** the field of a message with [Kind.ReadDraft], and every other one from its page, which has the same
     * number beside the words. A lower one says nothing: the draft was sent or deleted.
     */
    val edition: Long,
    /**
     * What stands in place of the field while something was said for it that isn't text yet. Meanwhile nobody types
     * there. Its moments are those of the clock that also runs while the phone sleeps.
     */
    val strip: Strip?,
    /** For a strip that has failed: what the person can do beside "Discard". */
    val offers: io.cortexkit.alfonso.bridge.voice.Offers?,
    /** The current words for a known cause in a failed strip, in place of its general explanation. */
    val trouble: Trouble?,
    /**
     * There's a button to say something into this field. Without one there's no Fonso whose computer could turn it into
     * text, that computer doesn't do it, or the words of the field are just on their way. There's none while a call
     * with a Fonso is there, because it has the microphone.
     */
    val hasButton: Boolean,
    /** For the field of a room. */
    val inRoom: FieldInRoom?,
    /**
     * How many bytes are left in a room post, shown for the final 1,024 bytes and beyond the limit.
     *
     * **It's below zero when the words are too many.** That can be, because words that come back into a field are never
     * cut. They can't be [sent][Refused.TooLong] then.
     */
    val left: Long?,
    /** How many bytes a chat request exceeds its computer's limit by, if it is too long. */
    val tooManyBytes: Long?,
    /** The computer for an existing recording, even when a new one would use another computer. */
    val recordingOn: ComputerKey?,
    /** The name for sentences about that recording, if the phone still knows it. */
    val recordingComputer: ComputerName?,
)

/** What follows from the words in the field of a room. It's as new as the last [Kind.Draft] or [Kind.ReadDraft]. */
data class FieldInRoom(
    /** Whom they address, by the rule of the computer that delivers the post. */
    val addresses: Addresses,
    /**
     * The switch "Urgent" stands above the field: the room is a channel, and somebody is addressed. In a meeting it
     * would change nothing.
     */
    val mayBeUrgent: Boolean,
)
