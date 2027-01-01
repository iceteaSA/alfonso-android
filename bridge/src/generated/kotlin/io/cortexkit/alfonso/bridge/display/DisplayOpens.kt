// Made by rust/phone-mirror from rust/phone-display/src/opens.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.display

/** A thing of the app that a card may lead to. There is nothing else: no address, and nothing outside the app. */
sealed interface Opens {
    /** A question to the person, by its id. */
    data class Question(val id: String) : Opens

    /** Something that a Fonso has made or sent, by its id. */
    data class Artifact(val id: String) : Opens

    /** A piece of work, by its id. */
    data class Work(val id: String) : Opens

    /** What this chat's Fonso and another one have written to each other, by the other one's id. */
    data class Fonso(val id: String) : Opens

    /** A command that runs or ran in the background, by its id. */
    data class Shell(val id: String) : Opens

    /** A file on the computer of this chat, with the place in it that the page is about. */
    data class File(
        /** The file. */
        val file: CallFile,
        /** The place. `null` for the file as a whole. */
        val spot: Spot?,
    ) : Opens
}

/**
 * A file that the page of a call names. Only `file_to_open` makes one that opens.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class CallFile(
    /**
     * Where it is on its computer, letter for letter as the call has it. The screen shows [CallFile.name] and
     * [CallFile.folder] instead.
     */
    val path: String,
    /** The id of the computer on which the call ran. */
    val computer: String,
    /** The last part of the path, for the screen. */
    val name: String,
    /** The folder as the call names it, for the screen. Empty for a file right in the folder of the project. */
    val folder: String,
) {
    override fun toString() = "CallFile(..)"
}

/**
 * A place in a file.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Spot(
    /** The number of the line, counted from one. */
    val line: Long,
    /**
     * All of that line, without its end, as it was when the call read it. `null` when the call has less than the whole
     * line, or something else in its place. Then nobody can say whether the line is still the same.
     */
    val found: String?,
) {
    override fun toString() = "Spot(..)"
}
