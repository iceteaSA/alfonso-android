// Made by rust/phone-mirror from rust/phone-run/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.run

import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.details.ModelName
import io.cortexkit.alfonso.bridge.details.Transcript
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** What was asked for: the whole run. */
sealed interface RunKind {
    /** Several models were asked the same. */
    data object Consult : RunKind

    /** Work was planned and given to several workers. */
    data object Campaign : RunKind

    /** Something that this version of the app has no name for, in the computer's word. */
    data class Other(val word: String) : RunKind
}

/**
 * How the run or one step of it stands.
 *
 * The computer has said each of them. Nothing here is concluded from something else, such as a time or a step below.
 */
enum class State {
    /** It hasn't begun. */
    NotStarted,

    /** It's at work. */
    Running,

    /** It has begun, isn't finished and isn't at work: it's between two turns, or looks something up. */
    Waiting,

    /** It has asked something and waits for the answer. */
    WaitsForAnswer,

    /** It's paused. */
    Paused,

    /** It has delivered, and nobody has looked at that yet. It isn't done. */
    WaitsForReview,

    /** It's done. */
    Done,

    /** It has failed. */
    Failed,

    /** Somebody has cancelled it. */
    Cancelled,

    /** It never ran, because the run was over before. */
    Skipped,

    /** The computer says something that this version of the app doesn't know, or that can't be read. */
    Unknown,
}

/** The line about the whole run. */
data class Whole(
    /** How the run stands. That is the computer's word for it, whatever its steps say. */
    val state: State,
    /**
     * Its time. It comes only with [State.Running], [State.Done], [State.Failed] and [State.Cancelled], and never for a
     * run that is over and [cut off][Whole.ofAll].
     */
    val time: WorkTime,
    /** How many of the steps that are here are done. */
    val done: Long,
    /** How many of them are paused. */
    val paused: Long,
    /** How many steps are here. */
    val steps: Long,
    /** The computer has left steps out, because there are too many. */
    val isCut: Boolean,
    /** How many there are then, if it says so and that is more than are here. */
    val ofAll: Long?,
)

/** What a step is. */
sealed interface StepKind {
    data object Classify : StepKind
    data object Gather : StepKind
    data object Seat : StepKind
    data object Reader : StepKind
    data object Increment : StepKind
    data object Synthesis : StepKind
    data object Partition : StepKind
    data object Clarify : StepKind
    data object Plan : StepKind
    data object Round : StepKind
    data object Discussion : StepKind
    data object Aggregate : StepKind
    data object Decision : StepKind
    data object Mint : StepKind
    data object Slice : StepKind
    data object Verify : StepKind
    data object Execution : StepKind

    /** Something that this version of the app has no name for, in the computer's word. */
    data class Other(val word: String) : StepKind
}

/** One step, as a card. */
data class Card(
    /** What it's known by, in every answer about this run. No other card has the same. */
    val id: String,
    /** What it is. */
    val kind: StepKind,
    /** Its name. */
    val name: OwnWords,
    /** The model that does it. */
    val model: ModelName?,
    /** How much effort the model was told to make, in the computer's word. */
    val effort: String?,
    /** How it stands. */
    val state: State,
    /** Its time. For a step that waits or is paused, that is how long it does so. */
    val time: WorkTime,
    /** Why it's paused, in the words of whoever did it. */
    val pausedReason: OwnWords?,
    /** What the computer says went wrong, only for a failed step. */
    val failure: OwnWords?,
    /** What went wrong, in the app's language for TalkBack, when the cause is known. */
    val cause: Sentence?,
    /** The short word at the end. A paused step has none. */
    val detail: Detail?,
    /** The chat that a tap opens, with [Card.name] as its title. Without one, the card can't be tapped. */
    val opens: Transcript?,
    /** The steps that it needed, as far as a line leads from them: the places in [Picture.cards]. */
    val after: List<Long>,
    /** The ground that it stands on: the place in [Picture.grounds]. */
    val ground: Long?,
    /** Where it stands. */
    val place: Rect,
)

/** The short word about a step. */
sealed interface Detail {
    /** Another attempt has taken its place. */
    data class Replaced(val why: Why) : Detail

    /** Words of the computer, such as "2 of 2 seats". */
    data class Words(val words: OwnWords) : Detail
}

/** Why an attempt was replaced. The computer's own code for it is never shown. */
enum class Why {
    /** The model's runner started anew during the attempt. */
    RunnerRestarted,

    /** It had used up its time while it was still writing, and was stopped. */
    HitItsTimeLimit,

    /** It ended without a result that could be used. */
    NoResult,

    /** It was still at work when its time was over. */
    RanOutOfTime,

    /** The runner knew nothing of it. */
    NoRecord,

    /** The runner couldn't be asked about it. */
    RunnerNotReached,

    /** Something else. */
    Other,
}
