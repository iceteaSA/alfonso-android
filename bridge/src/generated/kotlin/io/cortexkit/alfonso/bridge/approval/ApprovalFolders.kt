// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/folders.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

import io.cortexkit.alfonso.bridge.cardwords.Choice

/** The folder answers of one card. The same id on another reading need not name the same folder. */
data class FolderChoice(
    /** What the confirmation button would allow. */
    val chosen: Choice,
    /** The folders that can be chosen, from the narrowest to the widest. */
    val offered: List<Choice>,
)
