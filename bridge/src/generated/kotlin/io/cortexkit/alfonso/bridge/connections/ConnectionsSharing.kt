// Made by rust/phone-mirror from rust/phone-connections/src/sharing.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.connections

import io.cortexkit.alfonso.bridge.permissions.Sheet

/**
 * The rule of the draft would count on this computer only. The sentence for it stands beside the button, and "Add" adds
 * the rule.
 */
data class OnlyHere(
    /** From this moment on such a rule can count on all computers, in Unix milliseconds. `null` if that isn't known. */
    val fromMs: Long?,
    /**
     * The person has seen the sheet for all computers for this very rule, and the computer doesn't offer that any more.
     */
    val wasShared: Boolean,
)

/** The question before a rule is added for all computers. It lies over the draft. */
data class RuleSheet(
    /** The same sheet as for "Confirm…" on the page of the permissions, with one part. */
    val sheet: Sheet,
    /** The person has signed this rule already, and that didn't count any more: "This has changed meanwhile." */
    val hasChanged: Boolean,
    /**
     * The permission can be confirmed using the tap key registered in this session, without a separate check of the
     * person.
     */
    val takesATap: Boolean,
)

/** How far an "Always allow" for all computers is on its way. It says nothing about whether each of them has it. */
sealed interface RuleSharing {
    /** Nothing was added: what stood on the screen isn't so any more. "Add" prepares it anew. */
    data object Outdated : RuleSharing

    /** Nothing was added: what the computer has prepared can't be read, or isn't this rule. */
    data object CantConfirm : RuleSharing

    /** It's signed, and Service Connections hasn't said yet that it counts. */
    data object Adding : RuleSharing

    /**
     * Nobody knows whether Service Connections has added it, and it wasn't passed on. While the draft is open and "Add"
     * can be tapped, that sends the same signed permission once more.
     */
    data object AddNotKnown : RuleSharing

    /** It counts on this computer, and is on its way to the others. */
    data object Publishing : RuleSharing

    /** This computer passes it on to the others. */
    data object Published : RuleSharing

    /** It counts on this computer. It wasn't passed on, because the computer has refused that. */
    data class NotPublished(
        /** The computer's code, for the record and not for the person. */
        val code: String?,
    ) : RuleSharing

    /** It counts on this computer. It surely wasn't passed on. */
    data object PublishNotSent : RuleSharing

    /** It counts on this computer, and nobody knows whether it was passed on. */
    data object PublishNotKnown : RuleSharing
}
