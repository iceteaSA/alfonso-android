// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/used.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** The Fonsos that use the packages of an update. */
data class UsedBy(
    /** Those that the computer names. */
    val users: List<User>,
    /** How many there are in all. */
    val total: Long,
    /** Not all of them are named, and the page has to say so. */
    val isCut: Boolean,
)

/** One use of a package. */
data class User(
    /** The Fonso's id. Two can have the same name. */
    val fonso: String,
    /** The package. */
    val `package`: String,
    /** What becomes of this use when the package goes: the computer's word. */
    val detach: String,
)
