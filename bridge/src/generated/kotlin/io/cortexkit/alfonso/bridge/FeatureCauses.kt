// Made by rust/phone-mirror from rust/phone-feature/src/causes.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.causes.Trouble

/** What is wrong with one of the computers of a page that shows several. */
data class CauseOn(
    /** The computer, by the same name and mark as in the page's own note about it. */
    val computer: ComputerName,
    /** What is wrong. */
    val trouble: Trouble,
)
