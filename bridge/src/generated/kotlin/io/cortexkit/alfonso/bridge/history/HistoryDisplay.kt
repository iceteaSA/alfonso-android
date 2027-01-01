// Made by rust/phone-mirror from alfonso-rules/crates/phone-history/src/display.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.history

import io.cortexkit.alfonso.bridge.causes.Paragraph

/** A language's complete reading of an entry. Without it, the entry is shown as filed. */
data class EntryWording(
    /** What language a screen reader should use for the app's paragraphs. */
    val language: String,
    /** The paths shown by the reader. A present path without paragraphs stands as written. */
    val texts: List<Pair<String, List<Paragraph>?>>,
)
