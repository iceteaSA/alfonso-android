// Made by rust/phone-mirror from alfonso-rules/crates/phone-merge/src/member.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** A fleet member, which need not be paired with this phone. */
data class MemberComputer(
    /** The vault's `fed-computer:` id, also used to distinguish unnamed computers. */
    val id: String,
    /** The paired computer, when there is one. */
    val paired: ComputerKey?,
    /** Its name from the pairing or the account, when known. */
    val name: String?,
)
