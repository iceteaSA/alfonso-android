// Made by rust/phone-mirror from rust/phone-all/src/restore.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.restore.Card
import io.cortexkit.alfonso.bridge.restore.Notice

/** Open the restore card alongside this computer's page. */
data class OpenRestore(
    /** Whose computer page is open. */
    val computer: ComputerKey,
)

/** Set the task's box to the requested value. */
sealed interface OnRestore {
    /** Press a task's box, including taking a tick back. */
    data class SetDone(
        /** The task id that was shown. */
        val id: String,
        /** Whether the person wants it ticked. */
        val done: Boolean,
    ) : OnRestore
}

/** The restore card and the result of a tap, for one open computer page. */
data class RestorePage(
    /** The computer whose page is open. */
    val computer: ComputerKey,
    /** Nothing to draw if the computer has no restore or tasks for this page. */
    val card: Card?,
    /** What went wrong with a tick, if anything. */
    val notice: Notice?,
    /** A refusal's cause when there is one. */
    val trouble: Trouble?,
)
