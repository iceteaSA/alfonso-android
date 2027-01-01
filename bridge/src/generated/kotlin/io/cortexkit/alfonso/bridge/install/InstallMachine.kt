// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/machine.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** A request that the pages of its package show, also when no sheet is open. */
data class UnderWay(
    /** What was tapped. */
    val asked: Asked,
    /** How it stands. */
    val state: State,
    /** It has no last word yet: "Installing…". */
    val isInstalling: Boolean,
)
