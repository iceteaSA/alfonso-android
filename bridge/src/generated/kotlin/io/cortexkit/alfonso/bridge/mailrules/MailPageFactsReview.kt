// Made by rust/phone-mirror from alfonso-rules/crates/mail-page/src/facts/review.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.mailrules

/**
 * Wider access that ends with the change.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AccessLimit(
    /** Whose tools get limited. */
    val to: List<Source>,
    /** From when on. */
    val fromMs: Long?,
) {
    override fun toString() = "AccessLimit(..)"
}

/**
 * Why something wasn't done.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Refusal {
    /** Another Fonso has the address. */
    data class AddressTaken(
        /** Who. */
        val owner: Fonso,
    ) : Refusal {
        override fun toString() = "AddressTaken(..)"
    }

    /** Something is different from what the page showed. */
    data object Changed : Refusal

    /** The review is over. */
    data object Expired : Refusal

    /** The person wasn't verified. */
    data object NotVerified : Refusal

    /** Too many addresses. */
    data class TooMany(val number: Long) : Refusal {
        override fun toString() = "TooMany(..)"
    }

    /** A sender wasn't accepted. */
    data object NotAnAddress : Refusal

    /** The subject is too long. */
    data class SubjectTooLong(val number: Long) : Refusal {
        override fun toString() = "SubjectTooLong(..)"
    }

    /** This computer can't be reached. */
    data class Unreachable(val computer: Computer) : Refusal {
        override fun toString() = "Unreachable(..)"
    }

    /** The computer that was asked can't reach the others, so it can't change anything now. */
    data class CantReachOthers(val computer: Computer) : Refusal {
        override fun toString() = "CantReachOthers(..)"
    }

    /** This computer needs an update. */
    data class TooOld(val computer: Computer) : Refusal {
        override fun toString() = "TooOld(..)"
    }

    /** Anything else. */
    data object Other : Refusal
}

/**
 * What has become different while the page stood there.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Conflict {
    /** The address that the person wanted to assign. */
    AddressChanged,

    /** The assignment. */
    AssignmentChanged,

    /** The assignment is over. */
    Ended,
}
