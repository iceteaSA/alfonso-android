// Made by rust/phone-mirror from rust/phone-shells/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.shells

/** One command, for the list. Two rows that are equal look the same. */
data class ShellRow(
    /** Its name. No other row has the same. */
    val task: String,
    /** What the Fonso says that it's for. None when it has said nothing: then the command stands in its place. */
    val title: String?,
    /**
     * The command on one line. Its secrets are masked, and one that Agent Foundational Toolkit has cut ends with "…".
     */
    val command: String,
    /** Who has started it. */
    val who: Who,
    /** Where it runs. */
    val place: Place,
    /** How it stands. */
    val how: How,
    /** When it began, in milliseconds since 1970. */
    val began: Long,
    /** When it ended, if it's over and Agent Foundational Toolkit knows it. */
    val ended: Long?,
)

/** Who has started a command. */
sealed interface Who {
    /** The Fonso itself. */
    data object Fonso : Who

    /** One of its workers. What the work is called is known where the work is listed, by one of these. */
    data class Worker(
        /** The work. */
        val execution: String?,
        /** The session of the worker. */
        val session: String?,
    ) : Who
}

/** Where a command runs. */
sealed interface Place {
    /** On the computer itself. */
    data object Computer : Place

    /** On a build server. None for a phase that this version doesn't know. */
    data class BuildServer(val phase: Phase?) : Place
}

/** How far a command is on its way through a build server. */
enum class Phase {
    /** It's being sent there. */
    Sending,

    /** No server is free yet. */
    WaitsForServer,

    /** It's in the line. */
    Queued,

    /** It runs. */
    Running,

    /** It's done. */
    Done,
}

/** How a command stands. All moments are in milliseconds since 1970, and the screen counts from them. */
sealed interface How {
    /** It runs, and has printed something in the last minute. */
    data class Running(
        /** Since when it runs. */
        val since: Long,
    ) : How

    /** It runs, and has printed nothing for a minute or longer. */
    data class Quiet(
        /** When it has last printed something. When it never has, its beginning. */
        val since: Long,
    ) : How

    /** "Waiting to start". */
    data object Waiting : How

    /** It isn't over, and this version has no word for how it stands. */
    data object Open : How

    /** It has ended with this code. Everything but zero is red. */
    data class Exit(val number: Long) : How

    /** A signal has ended it. */
    data class Signal(val number: Long) : How

    /** It has ended by itself, and nobody knows with which code. */
    data object Finished : How

    /** Its time was over. */
    data object TimedOut : How

    /** Somebody has stopped it who isn't the person. */
    data object Stopped : How

    /** The person has stopped it, on this device or on another one. */
    data object StoppedByYou : How

    /** Nobody knows what became of it. */
    data object Lost : How

    /** It's over, and this version has no word for how. */
    data object Ended : How
}
