// Made by rust/phone-mirror from alfonso-rules/crates/phone-permissions/src/signed.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.permissions

/**
 * A row that the person has pressed on and that can't be signed now.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class LeftOut(
    /** The row, as it was when they pressed. */
    val row: OtherRow,
    /** Why. */
    val why: WhyLeftOut,
) {
    override fun toString() = "LeftOut(..)"
}

/**
 * Why a row can't be signed now.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface WhyLeftOut {
    /** It's another one by now, or it's gone, or it doesn't wait any more. */
    data object Changed : WhyLeftOut

    /** This module doesn't answer. It can be tried again. */
    data class ModuleAway(
        /** The module. */
        val module: Module,
        /** The computer on which it runs. */
        val computer: ComputerName,
    ) : WhyLeftOut {
        override fun toString() = "ModuleAway(..)"
    }

    /**
     * Only for a refusal: it's so new that its own computer hasn't signed it yet, which takes some seconds. After a
     * moment it can be tried again.
     */
    data object NotReady : WhyLeftOut

    /**
     * Only for a refusal: it's dated ahead, because the device that signed it has a wrong clock. It counts all the
     * same, and it can't be lifted before this moment. `null`: the computer didn't say when. Of several rows it's the
     * latest moment.
     */
    data class NotBefore(val number: Long?) : WhyLeftOut {
        override fun toString() = "NotBefore(..)"
    }

    /** The computer can't do this with this module. */
    data object NotPossible : WhyLeftOut
}
