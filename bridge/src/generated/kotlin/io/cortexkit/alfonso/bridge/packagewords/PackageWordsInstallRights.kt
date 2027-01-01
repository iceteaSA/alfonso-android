// Made by rust/phone-mirror from alfonso-rules/crates/package-words/src/install/rights.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.packagewords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** One right. It's never joined with another one, and no limit of it is left out. */
data class RightSays(
    /** What it allows. */
    val words: Sentence,
    /**
     * The exact name of what it's about, on a line of its own below. Always draw it: the words above can be the
     * publisher's, and those could say too little. Without it, the sentence already has the whole name.
     */
    val exact: List<String>,
)
