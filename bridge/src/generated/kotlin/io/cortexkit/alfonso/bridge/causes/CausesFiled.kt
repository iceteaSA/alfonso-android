// Made by rust/phone-mirror from alfonso-rules/crates/card-words/src/filed.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.causes

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** A paragraph made of lines that the reader keeps together. */
data class Paragraph(
    /** Lines, in reading order. */
    val lines: List<Sentence>,
)

/** What a service wrote in a notice. */
data class NoticeText(
    /** The replacement for the original title, if the reader wrote one. */
    val title: List<Paragraph>?,
    /** The replacement for the original body, if the reader wrote one. */
    val body: List<Paragraph>?,
    /** The replacement for how it ended, once that's over and the service gave words for it. */
    val resolution: List<Paragraph>?,
)
