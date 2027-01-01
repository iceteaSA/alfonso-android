// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/texts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** A text for a page of its own. It's handed out once, because it can be long. */
data class Text(
    /** Its number. */
    val id: TextId,
    /** What it is. */
    val of: TextOf,
    /** The text. */
    val content: TextContent,
)

/** What stands on the page of a text. */
sealed interface TextContent {
    /** The whole program, checked against the review. */
    data class Source(
        /** Its language. */
        val language: String,
        /** Its lines. The last one is the last one of the file. */
        val text: Prose,
    ) : TextContent

    /** The files that are different. */
    data class Files(val comparison: Comparison) : TextContent
}

/** The files of one package before and after an update. */
data class Comparison(
    /** The files that are different. */
    val files: List<FileChange>,
    /** **These aren't all files,** and the page has to say so. */
    val filesAreCut: Boolean,
    /** Who uses the package. */
    val usedBy: UsedBy?,
)

/** One file that an update would change. */
data class FileChange(
    /** Its path within the package. */
    val path: String,
    /** What would happen to it. */
    val change: Changed,
    /** How it is now. */
    val before: FileState?,
    /** How it would be. */
    val after: FileState?,
    /**
     * The lines that are different. `null` if the computer doesn't show them, for example because it's no text or too
     * long.
     */
    val lines: Prose?,
)

/** One version of a file. */
data class FileState(
    /** How long it is. */
    val bytes: Long,
    /** Its SHA-256. */
    val digest: String,
)
