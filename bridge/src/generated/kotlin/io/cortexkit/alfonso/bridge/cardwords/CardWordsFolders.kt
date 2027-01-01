// Made by rust/phone-mirror from alfonso-rules/crates/card-words/src/folders.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.cardwords

/** Which answer is chosen. */
data class Choice(
    /** The id of the option. */
    val id: String,
    /** The absolute folder, exactly as the card has it. */
    val folder: String,
)
