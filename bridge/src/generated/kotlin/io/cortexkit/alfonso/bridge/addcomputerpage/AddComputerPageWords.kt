// Made by rust/phone-mirror from alfonso-rules/crates/add-computer-page/src/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.addcomputerpage

import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * The page in words, in the order in which it's drawn. See `Page`.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PageWords(
    /** The title. */
    val title: Sentence,
    /** A sentence in bold, before the others. */
    val strong: Sentence?,
    /** The paragraphs in the card. */
    val texts: List<Sentence>,
    /** The heading above the rows. The app draws it in capitals if its headings are. */
    val heading: Sentence?,
    /** The rows, by `Row::key`. */
    val rows: List<RowWords>,
    /** The paragraphs below the rows. */
    val below: List<Sentence>,
    /** The sentence right above the buttons. */
    val note: Sentence?,
    /** The words of `Page::main`. */
    val main: Sentence?,
    /** The words of `Page::second`. */
    val second: Sentence?,
) {
    override fun toString() = "PageWords(..)"
}

/**
 * A row in words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RowWords(
    /** By what it's known again. */
    val key: RowKey,
    /** The name on the left. */
    val name: Sentence,
    /** What stands on the right. */
    val says: Sentence?,
) {
    override fun toString() = "RowWords(..)"
}
