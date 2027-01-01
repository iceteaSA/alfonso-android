// Made by rust/phone-mirror from rust/phone-devices/src/account_removal/contract.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.devices

/** Which sheet a tap, operation or read belongs to. */
@ConsistentCopyVisibility
data class Sheet internal constructor(
    /** The lifetime of the account that opened the sheet. */
    val account: Long,
    /** The caller's fresh sheet id. */
    val id: Long,
)

/** Where a displayed action was offered. */
@ConsistentCopyVisibility
data class DisplayedActions internal constructor(
    /** The displayed sheet. */
    val sheet: Sheet,
    /** The adapter's revision of that sheet's displayed actions. */
    val revision: Long,
)

/** The effective primary action, independent of the shared page's `works` flag. */
enum class EffectiveAction {
    /** No primary action is shown. */
    None,

    /** The shared control can be drawn but must not act. */
    Disabled,

    /** A new Remove press is accepted at this revision. */
    Remove,

    /** A new Try again press is accepted at this revision. */
    TryAgain,
}

/** Whether the sheet accepts dismissal, independent of the shared library's busy flag. */
enum class Dismissal {
    /** The sheet can close. */
    Allowed,

    /** The sheet cannot close. Navigation must not be queued while it is busy. */
    Busy,
}

/** What the page knows about the loss facts, separate from the shared backup warning. */
enum class LossFactsStatus {
    /** The new target's local facts have not been read yet. */
    NotYetRead,

    /** The current loss facts have been read. */
    Readable,

    /** The loss facts are unreadable, not empty. */
    Unreadable,
}

/**
 * Display-only data. Other connections carry only their row actions from `RemovalVisit`.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RemovalSheet(
    /** Sheet and revision to return with displayed actions. */
    val actions: DisplayedActions,
    /** Shared words, cards and Other connections rows rendered by `RemovalVisit`. */
    val rendered: RemovalPage,
    /** What the primary button can do now. */
    val primary: EffectiveAction,
    /** Whether the sheet can be dismissed. */
    val dismissal: Dismissal,
    /** Whether the loss facts were readable. */
    val lossFacts: LossFactsStatus,
    /** Whether the named card's Open the list control works at this revision. */
    val openChecklist: Boolean,
) {
    override fun toString() = "RemovalSheet(..)"
}
