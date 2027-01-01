// Made by rust/phone-mirror from rust/phone-details/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.details

import io.cortexkit.alfonso.bridge.Bead
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** What kind of work was given away. In the order in which the kinds are offered as a choice. */
sealed interface WorkKind {
    /** Work for a worker that changes something. */
    data object Mason : WorkKind

    /** A look at something, by a worker that only reads. */
    data object Sidekick : WorkKind

    /** A consult. */
    data object Consult : WorkKind

    /** A plan with several steps. */
    data object Campaign : WorkKind

    /** Something that this version of the app has no name for, in the computer's word. */
    data class Other(val word: String) : WorkKind
}

/** What a piece of work is known by. Two kinds can use the same id, so neither says it alone. */
data class WorkKey(
    /** Its kind. */
    val kind: WorkKind,
    /** Its id within the kind. */
    val id: String,
)

/** One kind of work to choose. */
data class KindChoice(
    /** The kind. */
    val kind: WorkKind,
    /** How much of it runs or waits to start. Work from the past only decides which kinds there are to choose. */
    val active: Long?,
)

/** How the newest page of a list stands. */
enum class First {
    /** It was read. Without rows, there is nothing. */
    Read,

    /**
     * It's on its way for the first time, or for the first time since another kind of work was chosen. The rows are
     * what is known already, and that can be a part.
     */
    Reading,

    /** As [First.Reading], but nothing is on its way. */
    NotRead,
}

/** Whether a list goes on below its last row. */
enum class Older {
    /** That was the whole history. */
    Nothing,

    /** There is more, and `Details::older` gets it. */
    More,

    /** More is on its way. */
    Reading,

    /** Nobody knows until the newest page was read. */
    Unknown,
}

/** One piece of work, for a list. */
data class WorkRow(
    /** What it's known by. No other row of the page has the same. */
    val key: WorkKey,
    /** Its title. `null` if it has none; the screen then names its kind. */
    val title: OwnWords?,
    /** How it stands. */
    val doing: Doing,
    /** What the computer says went wrong, only for failed work. */
    val failure: OwnWords?,
    /** What went wrong in the app's language, when it knows the cause of the failure. */
    val trouble: Trouble?,
    /** The one time that is said about it. */
    val time: WorkTime,
    /** The model that does it. */
    val model: ModelName?,
    /** How well it was done. */
    val score: Score?,
    /** How far it's moved in below the work that started it: 0, 1 or 2. */
    val below: Long,
    /** The title of the work that started it, if that one isn't the row above it. */
    val of: OwnWords?,
    /** The work's own transcript, which can be opened directly from the row. */
    val transcript: Transcript?,
    /** Whether the [card][Card] offers any transcript, including one for an individual execution. */
    val canOpen: Boolean,
    /**
     * The moment under whose day it stands in `others`. It's never later than that of the row above, so that each day
     * comes once. `null` in the other two lists, and at the end of this one for work that never got a time.
     *
     * It's the beginning, by which the computer orders its pages, and all rows of one tree have that of the row which
     * has brought the tree to this place. A work that has begun yesterday and ended today stands under yesterday.
     */
    val day: Long?,
    /** The explanation for work in the Waiting section. Legacy work that only says it's waiting has none. */
    val launchWait: WaitingForLaunch?,
)

/** What the app can say about a task that has not started yet. */
data class WaitingForLaunch(
    /** The known causes, in order, without raw codes. */
    val reasons: List<Sentence>,
    /** Its next attempt, if one is due in the future. */
    val nextTry: WaitRetry?,
)

/** A next attempt, not a promise that the task will be able to start then. */
data class WaitRetry(
    /** When to stop showing the sentence, in Unix milliseconds. */
    val at: Long,
    /** The shared words with a time for the device to format. */
    val words: Sentence,
)

/** How a piece of work stands. */
sealed interface Doing {
    /** It's at work now. */
    data object Running : Doing

    /** It has asked the Fonso something and waits for the answer. */
    data object WaitsForAnswer : Doing

    /** It waits for a look at something that it has asked for itself. */
    data object WaitsForResearch : Doing

    /** It has used up what it may spend, and goes on when there is more. */
    data class WaitsForMoney(
        /** When the limit begins anew. */
        val resetsAt: Long?,
    ) : Doing

    /**
     * It isn't at work, and not finished either: it waits for its turn, for its Fonso, or for something without a name.
     */
    data object Waiting : Doing

    /** Somebody has paused it. */
    data class Paused(
        /** Why, in the words of whoever did it. */
        val reason: OwnWords?,
    ) : Doing

    /** It's over. */
    data class Ended(val how: How) : Doing

    /** Not known to be over, in the computer's own word, for which this version of the app has none. */
    data class Other(val word: String) : Doing

    /**
     * Nobody can say. So it is with a work that ran when it was read, and that the computer doesn't count among the
     * running ones any more: `Details::next_check` finds out.
     */
    data object Unknown : Doing
}

/** How a piece of work has ended. */
sealed interface How {
    /** It's done. */
    data object Done : How

    /** It has failed. */
    data object Failed : How

    /** It was stopped, or nobody needs it any more. */
    data object Stopped : How

    /** It's over, and only the computer's word says how. */
    data class Other(val word: String) : How
}

/** The time that is said about a piece of work. */
sealed interface WorkTime {
    /** It's at work: the time from `since` until now, less `paused_for`. It counts up by itself. */
    data class Since(
        /** When it began. */
        val since: Long,
        /** How long it has stood still in between, in milliseconds. */
        val pausedFor: Long,
    ) : WorkTime

    /** It waits or is paused: the time from this moment until now. It says nothing about how long it was at work. */
    data class InState(val since: Long) : WorkTime

    /** It's over, and the computer recorded both moments. */
    data class Took(
        /** How long it was at work, in milliseconds, not counting pauses. */
        val time: Long,
        /** When it began, as recorded by the computer. */
        val began: Long,
        /** When it ended, as recorded by the computer. */
        val ended: Long,
    ) : WorkTime

    /** Nothing can be said. */
    data object Unknown : WorkTime
}

/** How well work was done, as the computer has recorded it. */
data class Score(
    /** The score in tenths, so 45 is 4.5. */
    val tenths: Long,
)

/** Everything about one piece of work. See `Details::card`. */
data class Card(
    /** The same as in its list, with the title of the work that started it, wherever that one stands. */
    val row: WorkRow,
    /** What it was asked to do. */
    val request: WholeRequest,
    /** How much effort the model was told to make, in the computer's word. */
    val effort: String?,
    /** The transcript that "Transcript" opens. `null` when it has several ones or none. */
    val transcript: Transcript?,
    /** The sessions that have worked on it, in the order of the computer. */
    val sessions: List<Session>,
    /** The last execution that can be asked about, if this work has not ended. */
    val execution: String?,
    /** Whether this work is a step of a campaign. */
    val campaignStep: Boolean,
)

/** The whole text with which a piece of work was given away. */
sealed interface WholeRequest {
    /** This text. */
    data class Words(val words: OwnWords) : WholeRequest

    /** There is none, or it says no more than the title. */
    data object Nothing : WholeRequest

    /** It isn't here yet, and `Details::whole_request` gets it. */
    data object NotRead : WholeRequest

    /** It's on its way. */
    data object Reading : WholeRequest
}

/** One session that has worked on something: an attempt, or one of several tasks. */
data class Session(
    /** Its task, if it had one of its own. */
    val name: OwnWords?,
    /** The model, if it's known for this session alone. */
    val model: ModelName?,
    /** As in [Card.effort]. */
    val effort: String?,
    /** Its transcript, if that can be read. */
    val transcript: Transcript?,
)

/** What a transcript is opened with. For the computers; nothing of it is ever shown. */
data class Transcript(
    /** The service in which the session runs. */
    val runner: String,
    /** The program under whose name the session is known. */
    val harness: String,
    /** The session. */
    val session: String,
)

/** A question to the person that is closed. */
data class ClosedAsk(
    /** Its id. No other row has the same. */
    val id: QuestionId,
    /** The whole question. */
    val question: OwnWords,
    /** What has become of it. */
    val outcome: Outcome,
    /**
     * The answer that was given: the name of an option, or the person's own text. `null` if the computer has none. That
     * is never made up for, not even for a question that was answered.
     */
    val answer: String?,
    /** When it was closed. */
    val closedAt: Long?,
)

/** What has become of a question. */
sealed interface Outcome {
    /** It was answered. */
    data object Answered : Outcome

    /** It was put away without an answer. */
    data object Dismissed : Outcome

    /** Its time was over. */
    data object Expired : Outcome

    /** Something that this version of the app has no name for, in the computer's word. */
    data class Other(val word: String) : Outcome
}

/** Something that has happened on the board. */
data class Event(
    /** Its id. No other row has the same. */
    val id: String,
    /** When it happened. */
    val at: Long,
    /** What happened. */
    val what: Happened,
)

/** What has happened. */
sealed interface Happened {
    /** The Fonso has said where it stands. */
    data class Said(val words: OwnWords) : Happened

    /** Something about one item. */
    data class Item(
        /** The item. */
        val text: OwnWords?,
        /** The lane in which it is. */
        val lane: OwnWords?,
        /** What has changed. */
        val change: ItemChange,
        /** How it has stood since then, as the board draws it. */
        val bead: Bead,
    ) : Happened

    /** A lane was put on the board. */
    data class LaneAdded(
        /** Its title. */
        val title: OwnWords?,
        /** With how many items. */
        val items: Long?,
    ) : Happened

    /** A lane was taken off the board. */
    data class LaneRetired(
        /** Its title. */
        val title: OwnWords?,
    ) : Happened
}

/** What has changed about an item. */
sealed interface ItemChange {
    /** It's new. */
    data object Added : ItemChange

    /** It was taken away. */
    data object Removed : ItemChange

    /** Work on it has begun. */
    data object Started : ItemChange

    /** It's finished. */
    data object Done : ItemChange

    /** It was finished and isn't any more. */
    data object Reopened : ItemChange

    /** It waits, or waits for something else than before. */
    data class Waits(val target: Target?) : ItemChange

    /** It's put back among those that haven't begun. */
    data object PutBack : ItemChange

    /** It stands in a way for which this version of the app has no name, in the computer's word. */
    data class Other(val word: String) : ItemChange

    /** Something has changed, and the event doesn't say what. */
    data object Changed : ItemChange
}
