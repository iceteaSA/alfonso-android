// Made by rust/phone-mirror from rust/phone-all/src/restore.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey

/** Open the restore card alongside this computer's page. */
data class OpenRestore(
    /** Whose computer page is open. */
    val computer: ComputerKey,
)

/** Set the task's box to the requested value. */
sealed interface OnRestore {
    /** Press a task's box, including taking a tick back. */
    data class SetDone(
        /** The checklist on which the person saw this row. */
        val run: String,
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
    /** The restore itself. Without one there's nothing to draw above the tasks. */
    val run: RestoreRun?,
    /** What is left to do. It can stay after the run is gone, and can belong to another one. */
    val checklist: RestoreChecklist?,
    /** What went wrong with a tick, if anything. */
    val notice: RestoreNotice?,
)
