// Made by rust/phone-mirror from rust/phone-causes/src/outbox.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.causes

import io.cortexkit.alfonso.bridge.outboxwords.Says
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** How a message looks, independently of what it says. */
enum class MessageLook {
    /** Still on its way. */
    OnItsWay,

    /** Waiting on this device. */
    Waiting,

    /** The computer has it, but it isn't in the list yet. */
    Taken,

    /** It won't go any further by itself. */
    Stopped,
}

/** The part of a message that explains its progress, or lack of it. */
data class MessageStanding(
    /** The appearance of the status. */
    val stands: MessageLook,
    /** The reason, if there is anything to say. */
    val says: Says?,
    /** The available commands, with their labels in display order. */
    val buttons: List<Pair<io.cortexkit.alfonso.bridge.outbox.Command, Sentence>>,
    /** The computer's code for a stopped message, for diagnostics only. */
    val code: String?,
)
