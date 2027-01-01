// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/said.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * Bare values to draw below the question, without shortening or translating them.
 *
 * They are the bytes of the card. A sign that nobody can see, or one that turns the direction of the text, is still in
 * them, so draw them the way every other raw text of a card is drawn.
 */
data class LeftOut(
    /**
     * The heading above them, right below the question. It's there whenever one of the others is.
     *
     * "This request also covers" stands there only if the card says nothing of them at all. If it has the short name of
     * a file, its whole path isn't something further, so then it's "This request covers".
     */
    val heading: Sentence?,
    /** The command as filed. */
    val command: String?,
    /** The unnamed paths in the card's order. */
    val paths: List<String>,
    /** The filed pattern of a lasting yes. */
    val pattern: String?,
)
