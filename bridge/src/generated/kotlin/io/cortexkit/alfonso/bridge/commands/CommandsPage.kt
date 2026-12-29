// Made by rust/phone-mirror from rust/phone-commands/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.commands

/** Everything about commands in the open chat. An empty one shows nothing. */
data class Page(
    /** The list above the field. It's open as long as it has a row. */
    val list: List<ListRow>,
    /** The command that stands in the field, and its card. */
    val card: Card?,
    /** How the last run has ended, until the person has read it or chooses the next command. */
    val end: Ended?,
    /**
     * A line at the end of the chat: this run was out when the app has ended, and nobody knows yet what became of it.
     */
    val openRun: OpenRun?,
    /** The other line there: how far a summary is that still goes on. It isn't there while the card shows the same. */
    val summary: Summary?,
)

/** A command in the list. */
data class ListRow(
    /** The command. */
    val key: CommandKey,
    /** What it's called. */
    val title: String,
    /** What it does. */
    val summary: String,
)

/** A run from before the start. */
data class OpenRun(
    /** The command. */
    val key: CommandKey,
    /** What it's called. */
    val title: String,
)

/** The card of the command in the field. */
data class Card(
    /** The command. */
    val key: CommandKey,
    /** What it's called. */
    val title: String,
    /** Its values, in the order of the service. */
    val rows: List<Row>,
    /** They can be changed. Not while something is under way. */
    val canBeChanged: Boolean,
    /** What it would do. */
    val preview: Preview,
    /** The button in the place of "send". `null` if there's nothing to run, and the preview is the answer. */
    val run: RunButton?,
    /** What is under way. */
    val doing: Doing?,
    /** A line about the last press. It goes with the next change or press. */
    val notice: Notice?,
    /**
     * Magic Context is already summarizing this chat by itself, and a run now would join that. Not when the command
     * can't run now.
     */
    val joinsSummary: Boolean,
    /** The person can take the command out of the field. */
    val canBeDropped: Boolean,
)

/** One value. */
data class Row(
    /** Its name in `Event::Set`. */
    val key: String,
    /** What it's called. */
    val label: String,
    /** What stands there. */
    val field: Field,
    /** The value isn't one that the command takes. */
    val isNotTaken: Boolean,
)

/**
 * What stands in the place of a value, and how it's changed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Field {
    /** A line of text. */
    data class Text(val text: String) : Field {
        override fun toString() = "Text(..)"
    }

    /** A number, as the person has typed it. */
    data class Number(val text: String) : Field {
        override fun toString() = "Number(..)"
    }

    /** The name of a Fonso. */
    data class Fonso(val name: String) : Field {
        override fun toString() = "Fonso(..)"
    }

    /** One of several. */
    data class Choice(
        /** All of them. */
        val options: List<ChoiceOption>,
        /** The value of the chosen one. */
        val chosen: String?,
    ) : Field {
        override fun toString() = "Choice(..)"
    }

    /** On or off. */
    data class Switch(val isOn: Boolean) : Field {
        override fun toString() = "Switch(..)"
    }

    /** It can't be changed in this version, and the service's own value stands. */
    data object Fixed : Field
}

/** One of several. */
data class ChoiceOption(
    /** Its value. */
    val value: String,
    /** What it's called. */
    val label: String,
)

/** What a command would do, and whether that's up to date. */
data class Preview(
    /** Whether something is to come. */
    val state: PreviewState,
    /**
     * What is known. While it's being read once more for the same values, the last one stays. It never belongs to other
     * values than those in the rows.
     */
    val shown: Shown?,
)

/** How it stands with a preview. */
enum class PreviewState {
    /** A value is missing or isn't taken, so nothing can be read. */
    NeedsValues,

    /** It's on its way. */
    Reads,

    /**
     * It couldn't be read. It's tried again when the connection or the person comes back, and after the next change.
     */
    Failed,

    /** It's there. */
    IsThere,
}

/** A preview on the screen. */
data class Shown(
    /** A press names it. */
    val id: PreviewId,
    /** How old it is: when it was asked for, on the steady clock. */
    val asked: Long,
    /** The command can run now. */
    val isPossible: Boolean,
    /** The service's code for why it can't. */
    val reason: String?,
    /** What it would do, in one line of the service. */
    val effect: String?,
    /** The facts, in their order. */
    val facts: List<Fact>,
    /** The number that it would change. */
    val figure: Figure?,
    /** More, for whoever opens it. */
    val table: Table?,
)

/** The button that runs a command. */
data class RunButton(
    /** How it's pressed. */
    val press: HowPressed,
    /** It can be pressed now. */
    val isOn: Boolean,
)

/** What is under way. */
sealed interface Doing {
    /** The preview was older than a minute, and it's read once more before anything runs. */
    data object ReadsFirst : Doing

    /** Android checks that it's the person. */
    data object Checks : Doing

    /** The run is out. */
    data object Runs : Doing

    /** The run is out, and its computer waits for the person to approve it there. */
    data object WaitsForApproval : Doing

    /** The answer was lost, and it's being found out what became of the run. */
    data object LooksWhatHappened : Doing

    /**
     * Magic Context has taken the wish for a summary. This is how far it is, or `null` as long as nothing was heard of
     * it.
     */
    data class Summarizes(val summary: Summary?) : Doing
}

/** Why nothing has run, or something else that the person has to know before the next press. */
sealed interface Notice {
    /** The last press has run nothing. */
    data class NothingRan(val why: WhyNothing) : Notice

    /** The button has to be held for its whole time. */
    data object Hold : Notice

    /** The check has found nobody, so nothing has run. */
    data object NotChecked : Notice

    /** This phone can't check anybody, so nothing has run. */
    data object CheckNotPossible : Notice

    /** The run was to stop everything, and the Fonso's reply hasn't ended yet. Another run can end it. */
    data object ReplyNotEnded : Notice

    /** The preview was old, and what it says now is something else. It stands there now, and nothing has run. */
    data object HasChanged : Notice
}

/** Why nothing has run. */
sealed interface WhyNothing {
    /** Things have changed since the preview. */
    data object Stale : WhyNothing

    /** The service can't do it yet, and that passes. */
    data object NotReady : WhyNothing

    /** The service couldn't be reached, or it couldn't take the run. */
    data object NotReached : WhyNothing

    /** The phone's storage couldn't take it. */
    data object NotStored : WhyNothing

    /** This phone may not run commands on that computer. */
    data object NotAllowed : WhyNothing

    /** One of the values isn't one that the command takes. */
    data object ValueNotTaken : WhyNothing

    /** The service has ended it with this known word, for example because the person has declined it. */
    data class Said(val word: String) : WhyNothing

    /** The service has refused it with this code. It's for a log, and not for the screen. */
    data class Refused(val code: String) : WhyNothing
}

/** How a run has ended. */
data class Ended(
    /** The command. */
    val key: CommandKey,
    /** What it's called. */
    val title: String,
    /** What the service has said. */
    val how: How,
    /** More about it. */
    val facts: List<Fact>,
    /** Something to open. */
    val opens: Opens?,
)

/**
 * What a service has said about the end of a run. Each word here stands for one that has come. Nothing is ever
 * concluded.
 */
sealed interface How {
    /** It's done. */
    data object Applied : How

    /** It was taken, and takes effect with the Fonso's next request. */
    data object Scheduled : How

    /** It works now. */
    data object Started : How

    /**
     * It was to stop things, and has stopped what it could. Something may still be running, and the facts say how much.
     */
    data object StopIncomplete : How

    /**
     * It was to stop everything, and the Fonso's reply hasn't ended yet. Another run can end it. The open card says it
     * as a [Notice.ReplyNotEnded], and here it only stands when that card is gone.
     */
    data object ReplyNotEnded : How

    /** Nothing has run. */
    data class NothingRan(val why: WhyNothing) : How

    /** It has ended with a word that this version doesn't know. That can mean everything. */
    data class OtherWord(val word: String) : How

    /** Nobody knows whether it ran. */
    data object Open : How
}

/** Something that a run has made. */
data class Opens(
    /** What it is. */
    val kind: OpensKind,
    /** Its id. */
    val id: String,
)

/** What can be opened after a run. For another kind there's no button. */
enum class OpensKind {
    /** A question. */
    Question,

    /** An artifact. */
    Artifact,
}
