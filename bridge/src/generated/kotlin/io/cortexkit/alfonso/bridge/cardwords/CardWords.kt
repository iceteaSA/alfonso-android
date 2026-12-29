// Made by rust/phone-mirror from alfonso-rules/crates/card-words/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.cardwords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** A paragraph of one or more lines. */
data class Paragraph(
    /** Its lines, in order. */
    val lines: List<Sentence>,
)
