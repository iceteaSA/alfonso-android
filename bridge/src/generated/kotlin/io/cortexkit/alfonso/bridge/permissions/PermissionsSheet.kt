// Made by rust/phone-mirror from alfonso-rules/crates/phone-permissions/src/sheet.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.permissions

import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.PermissionLine
import io.cortexkit.alfonso.bridge.signed.TimeState

/**
 * What the person reads before they sign: the bytes that are signed, and what the app itself knows about them. No other
 * text of a computer stands on it, also not the note that a row can bring along for the question before a removal. The
 * page of what a Fonso is made of has the same one when plugins are turned on for all computers.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Sheet(
    /** For `Permissions::sign`. */
    val id: QuestionId,
    /** What the signature does. */
    val change: SignedChange,
    /** The computer that has prepared it. A permission waits there. */
    val computer: ComputerName,
    /** Who holds the row that was pressed on. */
    val holder: HolderKey,
    /** As in [HolderRow.name]. */
    val holderName: String?,
    /** As in [HolderRow.needsId]. */
    val needsId: Boolean,
    /** Everything that is signed. **All of it has to be shown.** */
    val parts: List<SheetPart>,
    /** There's more in it than the person has pressed on, because it belongs together. They can only have all of it. */
    val belongsTogether: Boolean,
    /** After "Confirm all…": how many permissions wait there. It can be more than there are [Sheet.parts]. */
    val waiting: Long?,
    /** What they have pressed on, too, and what isn't in it. */
    val leftOut: List<LeftOut>,
    /** As in [Question.asksAgain], for a refusal. */
    val asksAgain: Boolean,
    /** As in [Question.countsAgain], for a refusal. */
    val countsAgain: List<OtherRow>,
    /**
     * Why more can count again than [Sheet.countsAgain] says: what isn't known now of the computers for which a refusal
     * is lifted.
     */
    val notKnown: List<Note>,
    /** Whether the phone is asking, or why nothing was signed. */
    val state: SheetState,
) {
    override fun toString() = "Sheet(..)"
}

/**
 * One of the things that are signed: a permission, or a lift with all refusals that it ends.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class SheetPart(
    /** One sentence for each row, in the owner's words. What is forbidden until now, if it's a lift. */
    val lines: List<PermissionLine>,
    /** The computers on which it counts then, or on which it isn't forbidden any more. `null`: all of the person. */
    val computers: List<Computer>?,
    /** When a permission ends by itself, in Unix milliseconds. */
    val endsAtMs: Long?,
) {
    override fun toString() = "SheetPart(..)"
}

/**
 * How far the signature is.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface SheetState {
    /** The person can say yes. */
    data object Ready : SheetState

    /** The phone is asking who they are. */
    data object Signing : SheetState

    /** Nothing was signed. They can say yes once more. */
    data class NotSigned(val notSigned: io.cortexkit.alfonso.bridge.permissions.NotSigned) : SheetState {
        override fun toString() = "NotSigned(..)"
    }
}

/**
 * Why nothing was signed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface NotSigned {
    /** The phone's check didn't complete. */
    data object NotVerified : NotSigned

    /** It can't be signed at this time: the record is from the future, so a clock is wrong, or it's too old by now. */
    data class Time(val timeState: TimeState) : NotSigned {
        override fun toString() = "Time(..)"
    }

    /** It didn't work on this phone. */
    data object NotPossible : NotSigned
}
