// Made by rust/phone-mirror from alfonso-rules/crates/package-words/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.packagewords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** One line, and whose words it has. */
sealed interface Line {
    /** The app's. */
    data class Ours(val sentence: Sentence) : Line

    /** A name, an address or a short text that somebody else wrote. Draw it as it is, without a voice's language. */
    data class Own(val text: String) : Line

    /** Paragraphs of an author. Draw them as plain text, with the marks that the rules have put into them. */
    data class Prose(val prose: io.cortexkit.alfonso.bridge.install.Prose) : Line
}

/** A label with what stands beside or below it. */
data class Fact(
    /** What it's about. */
    val label: Sentence,
    /** One or more lines. */
    val values: List<Line>,
)

/** Who has published something. */
data class By(
    /** The publisher. "CortexKit" stands here only for what the registry has certified, and never because of a name. */
    val name: Line,
    /** What the seal beside it says to somebody who listens. Without it there's no seal. */
    val certified: Sentence?,
)
