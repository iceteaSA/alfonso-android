// Made by rust/phone-mirror from rust/phone-question/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.question

/** What stands between a number and its decimals. */
enum class DecimalMark {
    /** 0.5 */
    Point,

    /** 0,5 */
    Comma,
}

/** A field in which a person types. */
sealed interface Field {
    /** The answer to a plain question. */
    data object Words : Field

    /** The answer to a question of a form, by its id. */
    data class Question(val question: String) : Field

    /** The own words beside the options of a form's question, by its id. */
    data class Own(val question: String) : Field

    /** What the person says about a no to a proposal. */
    data object Reply : Field

    /** The question back. */
    data object Back : Field

    /** The note of a question that is kept for later. */
    data object Note : Field

    /** The note of an action on a closed question. */
    data object AgainNote : Field
}
