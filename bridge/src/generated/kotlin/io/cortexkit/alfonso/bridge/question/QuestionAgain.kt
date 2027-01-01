// Made by rust/phone-mirror from rust/phone-question/src/again.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.question

/** What to do with a closed question. */
enum class AgainAction {
    /** Ask for a new answer now. */
    Open,

    /** Reopen and put aside for later, together. */
    Park,
}

/** What the page offers below the outcome. */
sealed interface ClosedActions {
    /** Why the question cannot be opened again. */
    data class Blocked(val reason: AgainBlocked) : ClosedActions

    /** The actions supported by the computer. Only the chosen action shows the optional note field. */
    data class Offered(
        /** It can be opened again. */
        val open: Boolean,
        /** It can be opened again and parked. */
        val park: Boolean,
        /** Whether another tap can be taken now. */
        val ready: Boolean,
        /** Whether the note fits in a request. */
        val noteFits: Boolean,
        /** The row whose note field is open. */
        val editing: AgainAction?,
        /** The note being edited. */
        val note: TextField?,
    ) : ClosedActions
}

/** Why an ended question cannot be opened again. */
enum class AgainBlocked {
    /** A decision about a Fonso. */
    Fonso,

    /** A decision about planned work. */
    Work,

    /** A permission decision. */
    Permission,

    /** A verdict on a review. */
    Review,

    /** The asker is no longer there. */
    AskerGone,

    /** Another reason, including a reason this version does not know. */
    Other,
}

/** What an open question says about the last time it ended. */
data class Previous(
    /** Who brought the question back, if the record says so. */
    val by: ReopenedBy?,
    /** When it was brought back, not when the earlier outcome happened. */
    val at: Long?,
    /** What was said on bringing it back. */
    val note: String?,
    /** How it had ended. */
    val outcome: EarlierOutcome,
)

/** Who brought back a question. */
enum class ReopenedBy {
    /** The person did. */
    Person,

    /** The one that had asked did. */
    Asker,
}

/** The earlier outcome, using the same presentation values as a closed question. */
sealed interface EarlierOutcome {
    /** The person answered it. */
    data class Answered(val answer: RecordedWhole?) : EarlierOutcome

    /** The Fonso went ahead without an answer. */
    data class Defaulted(val answer: RecordedWhole?) : EarlierOutcome

    /** It ended without an answer or default. */
    data object Dismissed : EarlierOutcome

    /** The computer did not say how it ended in a form this phone knows. */
    data object Unknown : EarlierOutcome
}
