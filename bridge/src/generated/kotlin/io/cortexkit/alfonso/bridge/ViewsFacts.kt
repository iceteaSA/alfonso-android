// Made by rust/phone-mirror from rust/phone-views/src/facts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approval.GlanceAsker
import io.cortexkit.alfonso.bridge.approval.GlanceLine
import io.cortexkit.alfonso.bridge.words.StyledText

/** What a Fonso waits for that takes no turns. */
enum class HeldBack {
    /** The chat waits for the Spending Tracker to answer. */
    SpendCheck,

    /** The person has to allow something that it needs, or has refused it. */
    NeedsPermission,

    /** Its chat is starting, or waits for something else before it can. */
    Starting,

    /** Its chat couldn't start. Its computer tries that again by itself. */
    CouldntStart,
}

/** Why nothing reaches a Fonso at the moment, or only quietly. */
enum class Quiet {
    /** It's asleep. */
    Asleep,

    /** It's asleep because its computer restarts something that it needs. */
    AsleepForRestart,

    /** Do not disturb is on. */
    DoNotDisturb,
}

/** The line that a Fonso wrote about itself, or why there is none. */
sealed interface Speech {
    /** Its words, with the links in them. */
    data class Words(val styledText: StyledText) : Speech

    /** It hasn't written anything. */
    data object NothingPosted : Speech

    /** No computer has said yet what is on its board. */
    data object NotReadYet : Speech

    /**
     * Its computer couldn't read its board, or this version of the app can't read the row, and there is no earlier
     * line.
     */
    data object CouldntBeRead : Speech
}

/** The lanes of a Fonso's board, or why there are none. */
sealed interface Lanes {
    /** The lanes in the order of the board. Empty if the board has none. */
    data class Listed(
        /** The lanes. */
        val lanes: List<Lane>,
        /** The board has more of them than these. */
        val more: Boolean,
    ) : Lanes

    /** There is no board. */
    data object NoBoard : Lanes

    /** No computer has said yet what is on its board, or it has a board and the computer doesn't tell its lanes. */
    data object NotReadYet : Lanes

    /** As in [Speech.CouldntBeRead]. */
    data object CouldntBeRead : Lanes
}

/** One lane, with the number of its items in each state. An item is counted once. */
data class Lane(
    /** The lane's id. */
    val id: String,
    /** Its title. */
    val title: String,
    /** Finished. */
    val done: Long,
    /** In work. */
    val active: Long,
    /** Waiting for something or somebody else than the person. */
    val waitingForOthers: Long,
    /** Waiting for the person. */
    val waitingForPerson: Long,
    /** Not begun. */
    val pending: Long,
)

/** A part of what a computer says about a Fonso, which it reads as one and can fail to read. */
enum class RowPart {
    /** The board: what the Fonso wrote about itself, and its lanes. */
    Board,

    /** How many questions wait. */
    Questions,

    /** The work it has given to others. */
    Work,
}

/** The words of a row in the bell. */
sealed interface Words {
    /** The question, or the title of an approval. */
    data class Text(val text: String) : Words

    /** A typed approval headline, with its own source for the byline. */
    data class Approval(
        /** The main line. Nothing drawn from an unsigned part of a signed card can get here. */
        val line: GlanceLine,
        /** Who asks, as the card can safely say. */
        val asker: GlanceAsker,
    ) : Words

    /** It came without words, or this version of the app can't read it. */
    data object Missing : Words
}
