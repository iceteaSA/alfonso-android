// Made by rust/phone-mirror from rust/phone-restore/src/view.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.restore

import io.cortexkit.alfonso.bridge.causes.Trouble

/** What has become of the run. */
enum class State {
    /** There is work under way. */
    Running,

    /** The run stopped before it could finish. */
    Stopped,

    /** Some parts could not be put back. */
    Partial,

    /** The run finished. */
    Done,

    /** The changes on this computer were put back as before. */
    Undone,

    /** The time to finish the run has passed. */
    Expired,

    /** The phone doesn't have a label for this state. */
    Other,
}

/** What the run is doing now. */
enum class Phase {
    /** Finding what is already on this computer. */
    Here,

    /** Preparing the saved bytes. */
    Prepare,

    /** Checking before a part is put back. */
    Check,

    /** Putting back data or applying settings. */
    Place,

    /** Starting a part again. */
    Start,

    /** Reversing a change. */
    Undo,

    /** The phone doesn't have a label for this step. */
    Other,
}

/** How far a part has come. */
enum class PartState {
    /** This part hasn't started yet. */
    Waiting,

    /** This part is held while the restore runs. */
    Held,

    /** The part's data is being prepared. */
    Preparing,

    /** The part's data is ready to be put back. */
    Prepared,

    /** The part is being put back. */
    Placing,

    /** The part is back. */
    Back,

    /** The part was left out. */
    LeftOut,

    /** The part is as it was before the restore. */
    AsBefore,

    /** The phone doesn't have a label for this part's state. */
    Other,
}

/** Everything worth showing about the restore on an open computer page. */
data class Card(
    /** The current run or the last run still needing attention. */
    val run: Run?,
    /** Tasks in the computer's order. Completed tasks may stay until this page is closed. */
    val todo: List<Task>,
)

/** A run, its parts, and the facts that explain what has changed. */
data class Run(
    /** The run's display state. */
    val state: State?,
    /** What is happening now, when the run names a step. */
    val phase: Phase?,
    /** What the current step is about, if named. */
    val stepPart: String?,
    /** Whether this is an undo of the whole run rather than a single part. */
    val undoing: Boolean?,
    /** The combined progress, only during preparation and only when some part reports both byte counts. */
    val bytes: Bytes?,
    /** Whether a process is running the restore. A running state without a process isn't a failure. */
    val alive: Boolean?,
    /** Whether anything on the destination has changed. */
    val changed: Boolean?,
    /** Whether the lost computer is already out of the account. */
    val lostRemoved: Boolean?,
    /** The name of the lost computer. */
    val lostName: String?,
    /** Whether the lost computer and the destination are the same. */
    val lostThisComputer: Boolean?,
    /** The parts in plan order. */
    val parts: List<Part>,
    /** Causes for the run, put into the phone's language. */
    val trouble: Trouble?,
)

/** The two byte counts for one progress bar. */
data class Bytes(
    /** Prepared bytes so far. */
    val done: Long,
    /** Bytes to prepare in all. */
    val total: Long,
)

/** One row of the restore's parts. */
data class Part(
    /** The part's service id. */
    val id: String?,
    /** The localized name of the part, when this app knows it. */
    val name: String?,
    /** The part's state, when the computer names one. */
    val state: PartState?,
    /** Causes for this part. */
    val trouble: Trouble?,
)

/** A to-do row and the cause that explains it. */
data class Task(
    /** Give this back to set the tick. Without an unambiguous id the task is read-only. */
    val id: String?,
    /** Whether the row should look ticked. It may show a tick that is still on its way. */
    val done: Boolean?,
    /** The displayed tick is waiting for its answer or for a fresh reading afterwards. */
    val pending: Boolean,
    /** A newer cause code still gets a general message for its category. */
    val cause: Trouble?,
)

/** Why a tick didn't settle as requested. A refusal may also carry a cause. */
enum class Notice {
    /** Nothing was sent. */
    NotSent,

    /** The computer declined the tick. */
    Refused,

    /** The tick might have arrived, but the reply didn't. */
    MayHaveRun,
}
