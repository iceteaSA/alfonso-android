// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/transfer.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** A state recognized on a recovery transfer. Missing and unrecognized values are unreadable. */
enum class TransferState {
    /** Waiting for an answer. */
    Pending,

    /** The computer says it has recorded an answer. */
    Answered,

    /** The requester took it back. */
    Withdrawn,

    /** Its time ran out. */
    Expired,

    /** No recognized state was supplied. */
    Unreadable,
}

/** The names and display ids, in the roles signed by the giving vault. */
data class TransferNames(
    /** The signed name of the giving computer. */
    val sender: String,
    /** The giving computer's fingerprint as displayed. */
    val senderId: String,
    /** The signed name of the receiving computer. */
    val receiver: String,
    /** The receiving computer's fingerprint as displayed. */
    val receiverId: String,
)

/** A coherent end as written on a reserved card. It does not show who sent an answer from this app. */
sealed interface TransferEnd {
    /** An Allow attributed to a paired device. */
    data class AllowedByDevice(
        /** The paired device named as the winner. */
        val device: Pairing,
        /** The recorded SHA-256 of the winning envelope. */
        val envelopeSha256: String,
    ) : TransferEnd

    /** An Allow attributed to the operator app on the giving computer. */
    data class AllowedAtComputer(
        /** The recorded SHA-256 of the winning envelope. */
        val envelopeSha256: String,
    ) : TransferEnd

    /** An unsigned Decline from a paired device or the giving computer. */
    data object Declined : TransferEnd

    /** Taken back with no recorded answer. */
    data object Withdrawn : TransferEnd

    /** Timed out with no recorded answer. */
    data object Expired : TransferEnd
}

/** What can be learned about a reserved recovery transfer, including when it cannot be signed. */
data class RecoveryTransfer(
    /** State of the card, independently of whether it is eligible. */
    val state: TransferState,
    /** Only present for a decoded statement from this pairing with all three markers in agreement. */
    val names: TransferNames?,
    /** SHA-256 of the decoded statement, independent of the current pairing. */
    val statementSha256: String?,
    /** Validity window from the statement, not from the surrounding card. */
    val window: Pair<Long, Long>?,
    /** The recorded winner fields alone do not prove that this app answered or that the key was delivered. */
    val end: TransferEnd?,
    /** Eligible for a named list row, which can include ended cards and does not check winner fields. */
    val listable: Boolean,
)
