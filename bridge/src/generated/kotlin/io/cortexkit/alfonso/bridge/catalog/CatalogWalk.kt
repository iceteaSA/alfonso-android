// Made by rust/phone-mirror from alfonso-rules/crates/phone-catalog/src/walk.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.catalog

/** Why the public list couldn't be read as a whole. */
sealed interface PublicTrouble {
    /** The registry didn't answer. */
    data object NoAnswer : PublicTrouble

    /** It has answered with this status instead of a list. */
    data class Refused(
        /** The status. */
        val status: Long,
    ) : PublicTrouble

    /** What it has sent isn't a list that can be read. */
    data object Unreadable : PublicTrouble

    /** Its pages don't come to an end. */
    data object Endless : PublicTrouble
}
