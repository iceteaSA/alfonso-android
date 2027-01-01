// Made by rust/phone-mirror from alfonso-rules/crates/package-words/src/install/texts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.packagewords

import io.cortexkit.alfonso.bridge.install.Prose
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The words around a program or a comparison. */
data class TextSays(
    /** What it is. */
    val title: Sentence,
    /** The exact name of the package. */
    val `package`: Line,
    /** That it's loading or didn't come. */
    val state: Sentence?,
    /** How much of it is here. */
    val loaded: Sentence?,
    /** The button for another try. */
    val tryAgain: Sentence?,
    /** The language of a program. */
    val language: Line?,
    /** That these aren't all files. It stands above them. */
    val cut: Sentence?,
    /** The heading over the files. */
    val filesTitle: Sentence?,
    /** Each file that would be another one. */
    val files: List<FileSays>,
    /** Who uses the package. */
    val usedBy: UsedBySays?,
)

/** One file that an update would change. */
data class FileSays(
    /** Its path. */
    val path: Line,
    /** What happens to it. */
    val mark: Sentence,
    /** Its size and checksum now. */
    val before: Fact?,
    /** The same afterwards. */
    val after: Fact?,
    /** The lines that are different, one for one. */
    val lines: Prose?,
    /** That these lines aren't here. */
    val noLines: Sentence?,
)
