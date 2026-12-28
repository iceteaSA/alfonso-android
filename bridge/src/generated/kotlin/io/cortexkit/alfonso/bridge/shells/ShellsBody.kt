// Made by rust/phone-mirror from rust/phone-shells/src/body.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.shells

/** Which text of a page. The page of a shell has only an output, and all others are those of a step of a chat. */
sealed interface TextId {
    /** The command. */
    data object Command : TextId

    /** What the Fonso says that the command is for. */
    data object About : TextId

    /** One of the call's arguments, by its place in the list of them. */
    data class Field(val number: Long) : TextId

    /** All arguments, as they were written. */
    data object Arguments : TextId

    /** The change of a file. */
    data object Change : TextId

    /** What the call has given back. */
    data object Output : TextId
}

/** A text that the screen can ask for, line by line. */
data class Text(
    /** By which it's asked for. */
    val id: TextId,
    /**
     * Names this very text on the page. When the page has another one in its place, that has another number, and no
     * line of this one belongs to it. An output that only grows, or loses its oldest lines, keeps its number.
     */
    val number: Long,
    /**
     * The number of its first line. It's one, except for the output of a running command whose oldest lines were let
     * go.
     */
    val first: Long,
    /** How many lines there are. */
    val lines: Long,
    /** How many bytes. */
    val bytes: Long,
    /** The text itself, if it's one short line. Then nothing has to be asked for. */
    val whole: String?,
)

/** Some lines of a text. */
data class StepLines(
    /** At most 200 lines and at most 64 KB. There is one at least, unless none was left. */
    val lines: List<StepLine>,
    /** There are lines before these. */
    val moreBefore: Boolean,
    /** There are lines behind these. */
    val moreBehind: Boolean,
)

/** One line of a text. */
data class StepLine(
    /**
     * Its number in the text. The same line has the same number as long as the text is there. In a change it isn't the
     * number of a line in the file: that one is in [What].
     */
    val number: Long,
    /** The line. Of a long one it's the beginning. */
    val text: String,
    /** So many of its bytes are missing here. When it isn't zero, the screen says that the line is cut. */
    val missing: Long,
    /** What it is. */
    val what: What,
)

/** What a line is. */
sealed interface What {
    /** A line of the text. */
    data object Plain : What

    /** A change begins here. The line itself is empty. */
    data class Head(val head: io.cortexkit.alfonso.bridge.shells.Head) : What

    /** A line that both files have, with its number in the old one and in the new one. None where that isn't known. */
    data class Same(
        /** In the old file. */
        val old: Long?,
        /** In the new file. */
        val new: Long?,
    ) : What

    /** A line that went, with its number in the old file. */
    data class Gone(val line: Long?) : What

    /** A line that is new, with its number in the new file. */
    data class New(val line: Long?) : What

    /** The lines with these numbers went, and the call doesn't say what they were. The line itself is empty. */
    data class GoneUnseen(
        /** The first of them. */
        val from: Long,
        /** The last of them. */
        val to: Long,
    ) : What

    /**
     * Agent Foundational Toolkit has held a piece back, because it couldn't tell whether there's a secret in it. The
     * line itself is empty.
     */
    data object Withheld : What

    /** So many bytes are missing here. The line itself is empty. */
    data class Lost(val bytes: Long) : What
}

/** The beginning of a change. */
data class Head(
    /** Which one it is, counted from one, and how many there are. */
    val nth: Pair<Long, Long>,
    /** The file. */
    val path: String,
    /** The file's new name, if it was moved. */
    val to: String?,
    /** What was done to the file. */
    val how: Changed,
    /** The line of the file where it begins, if that is known. */
    val line: Long?,
    /** What stands there, in the words of the call: a function's name. */
    val at: String?,
    /** Whether its lines have numbers. If not, there is no column for them. */
    val isNumbered: Boolean,
    /** So many lines are new. */
    val added: Long,
    /** So many lines went. */
    val removed: Long,
)

/** What was done to a file. */
enum class Changed {
    /** Some of it was changed. */
    Changed,

    /** It was written as a whole. The call doesn't say whether there was one before. */
    Written,

    /** It's gone. */
    Deleted,
}

/** What a person copies. */
sealed interface Copied {
    /** The text. */
    data class Text(
        /** All that is held of it. */
        val text: String,
        /** So many bytes were printed before it and aren't in it. */
        val missing: Long,
    ) : Copied

    /** It's too large for the clipboard, and has so many bytes. It can be shared as a file. */
    data class TooLarge(val bytes: Long) : Copied
}
