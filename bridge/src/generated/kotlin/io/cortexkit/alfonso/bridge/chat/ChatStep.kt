// Made by rust/phone-mirror from rust/phone-chat/src/step/mod.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

import io.cortexkit.alfonso.bridge.shells.End
import io.cortexkit.alfonso.bridge.shells.Text

/** The page of a step, as it is now. Its long texts are asked for by their names, with `Chats::step_lines`. */
data class Step(
    /**
     * The call, by the name that its row had when the page came to it. While it's the same one, the page is the same,
     * and the person's place in its texts stays.
     */
    val call: String,
    /**
     * Which one of the chat's calls it is, counted from one, and how many there are. None when the chat doesn't hold it
     * any more.
     */
    val place: Pair<Long, Long>?,
    /** There is one before it. */
    val hasBefore: Boolean,
    /** There is one after it. */
    val hasNext: Boolean,
    /** The tool's own name. */
    val tool: String,
    /**
     * What its row says. A command that goes on in the background says so here and not in the chat, because only Code
     * Tools knows.
     */
    val row: Call,
    /** How the whole call stands. */
    val whole: Whole,
    /** What it was asked to do. */
    val first: First,
    /** Something of [Step.first] was shortened on its way to the phone. By how much isn't known. */
    val isShortened: Boolean,
    /** What came of it. */
    val output: Printing?,
    /** How large the output is, as long as it isn't here. */
    val size: Long?,
    /** How the command has ended, if Agent Foundational Toolkit has said it. */
    val end: End?,
    /** Pictures that the call has given back. `phone-documents` loads them by these names. */
    val pictures: List<io.cortexkit.alfonso.bridge.documents.Picture>,
    /** Everything else that it has given back. */
    val files: List<File>,
    /** What stands in the place of all this. For a message of a module, and for a voice call, there's little else. */
    val page: StepPage,
    /**
     * How the detail stands that the maker's page shows. The page comes without it when it takes long, and once more
     * with it.
     */
    val detail: DetailState,
    /** The Fonsos that the maker's page shows, each once. Each is drawn with its creature. */
    val fonsos: List<NamedFonso>,
)

/** How the whole call stands. */
enum class Whole {
    /** It's being read. The page shows what the chat holds. */
    Reading,

    /** This is it. */
    Here,

    /** Its result isn't stored, or not yet. It comes by itself. If the call has ended long ago, there will be none. */
    NotStored,

    /**
     * It couldn't be read, so this is what the chat holds. `StepAct::Again` tries it once more, and so does the page
     * itself when the computer is back or the chat's copy of the call changes.
     */
    Failed,
}

/** The output of a call. */
data class Printing(
    /** The text. */
    val text: Text,
    /** Where it's from. */
    val from: Origin,
    /** So many bytes were printed before the first line that is here. */
    val earlier: Long,
    /** The call failed, and this says why. */
    val hasFailed: Boolean,
    /**
     * The page has shown the output of the running command until now, and this is the stored one. What was line `n` is
     * line `n + shift` from here on. A list that holds a line in its place goes there.
     */
    val shift: Long,
)

/** Where an output is from. */
enum class Origin {
    /** It's stored with the call, as the Fonso has read it. */
    Stored,

    /** The command prints it, and Agent Foundational Toolkit tells it. */
    Running,

    /** The screen of a program that draws on a whole one. */
    Screen,
}
