// Made by rust/phone-mirror from alfonso-rules/crates/phone-catalog/src/computers.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.catalog

import io.cortexkit.alfonso.bridge.ComputerKey

/** What the person calls a computer. */
data class ComputerName(
    /** The computer. */
    val key: ComputerKey,
    /** Its name. */
    val name: String,
    /** The first characters of its key. Only there when another paired computer has the same name. */
    val mark: String?,
)
