// Made by rust/phone-mirror from rust/phone-panel/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.panel

/** What the person does. */
sealed interface OnPanel {
    /** They tap the line of the model, and the list opens. */
    data object OpensList : OnPanel

    /** They go back to the panel. */
    data object ClosesList : OnPanel

    /** What stands in the search field now, all of it. */
    data class Searches(val text: String) : OnPanel

    /** They tap the row of a model. That closes the list. */
    data class TapsRow(
        /** See `Listed::provider`. */
        val provider: String,
        /** See `Listed::model`. */
        val model: String,
    ) : OnPanel

    /** They tap one of its efforts. The list stays, for a second tap. */
    data class TapsEffort(
        /** See `Listed::provider`. */
        val provider: String,
        /** See `Listed::model`. */
        val model: String,
        /** The effort of the chip. */
        val effort: String,
    ) : OnPanel

    /** They tap one of its speeds. The list stays. */
    data class TapsSpeed(
        /** See `Listed::provider`. */
        val provider: String,
        /** See `Listed::model`. */
        val model: String,
        /** The speed of the chip. */
        val speed: Speed,
    ) : OnPanel

    /** "Try again", below a list that couldn't be read. */
    data object TriesAgain : OnPanel

    /** Opens the sheet for the waiting change that was shown. */
    data class OpensChange(val seen: DecisionId) : OnPanel

    /** Takes back the waiting change that was shown, from its accessibility action. */
    data class KeepsModel(val seen: DecisionId) : OnPanel

    /** Presses a button on exactly the sheet that was shown. */
    data class PressesChange(
        /** Identifies the sheet and the costs that were shown on it. */
        val seen: DecisionId,
        /** The id of the button, as [ChangeButton] has it. It's the same in every language. */
        val button: String,
    ) : OnPanel

    /** Dismisses the sheet, or a read that has not opened it yet. */
    data object ClosesChange : OnPanel
}
