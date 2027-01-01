// Made by rust/phone-mirror from rust/phone-panel/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.panel

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The line of the model with what stands below it, and the list behind it. */
data class Page(
    /** The line of the model. */
    val line: Line,
    /**
     * For now another model answers in place of the chosen one. It stands right below the line, beside everything else.
     */
    val standsIn: StandsIn?,
    /** The one quiet line below that. */
    val below: Below,
    /** A waiting change, in the place of the quiet line. */
    val change: ChangeRow?,
    /** The open question about changing the model. */
    val sheet: ChangeSheet?,
    /** The list, also while it isn't open, so that it's there at once. */
    val list: List,
    /**
     * The computer has said all of this since the panel was opened, and nothing more is asked. Names of models can
     * still come. **The screen shows nothing for it.** It's for whoever has to know that this isn't what was known
     * before.
     */
    val isCurrent: Boolean,
)

/** Identifies what the person saw, not just which button they pressed. */
@JvmInline
value class DecisionId internal constructor(val number: Long)

/** An accepted change that has not taken effect. */
data class ChangeRow(
    /** What this row was made from. */
    val seen: DecisionId,
    /** What it says when read or spoken. */
    val text: Sentence,
    /** The change was tried and didn't happen. */
    val problem: Boolean,
    /** The direct action for a screen reader. */
    val keep: Sentence,
)

/** The words and actions of the open question. */
data class ChangeSheet(
    /** The version of the question that was drawn, including its costs. */
    val seen: DecisionId,
    /** The question or the state of a waiting change. */
    val title: Sentence,
    /** Lines shared by the offered actions. */
    val lines: kotlin.collections.List<ChangeLine>,
    /** The actions in the order they are shown. */
    val buttons: kotlin.collections.List<ChangeButton>,
)

/** A line in the model change sheet. */
data class ChangeLine(
    /** What the person reads or hears. */
    val says: Sentence,
    /** How to mark the line. */
    val kind: ChangeLineKind,
)

/** The mark beside a line. */
enum class ChangeLineKind {
    /** A reading is in progress. */
    Reading,

    /** The current model is held by a limit. */
    Holds,

    /** A model or the reading is unavailable, or a change failed. */
    Problem,

    /** A consequence of applying the change. */
    Cost,
}

/** One action in the open question. */
data class ChangeButton(
    /** The id the screen gives back. */
    val id: String,
    /** What the button says. */
    val title: Sentence,
    /** The consequences or explanations for this action alone. */
    val below: kotlin.collections.List<Sentence>,
    /** Whether this action is filled. */
    val filled: Boolean,
)

/** The line of the model. */
sealed interface Line {
    /** Nobody has said anything yet. The line keeps its room. */
    data object NotKnown : Line

    /**
     * The Fonso's program chooses its model itself, so a tap does nothing. `null` when nobody has said which one it is.
     */
    data class Fixed(val shown: Shown?) : Line

    /** A tap opens the list. */
    data class Chosen(val shown: Shown) : Line
}

/** A model on the line. */
data class Shown(
    /** The id of who offers it, for its mark. */
    val provider: String,
    /** The model by its id there. */
    val model: String,
    /** What the model is called, or its whole id when nobody has a name for it. */
    val name: String,
    /** The effort, also one that nobody has chosen and that is sent anyway. */
    val effort: String?,
    /** The speed. `null` for the standard one, which nobody mentions. */
    val speed: Speed?,
)

/** One model answers for another one. Both by their names, or by their ids when nobody has a name. */
data class StandsIn(
    /** The one that was chosen. */
    val requested: String,
    /** The one that answers. */
    val answered: String,
)

/** The quiet line below the model. */
sealed interface Below {
    /** Nothing, and nothing will come by itself. */
    data object Nothing : Below

    /** What tells the model apart isn't known yet. The line keeps its room. */
    data object Room : Below

    /** A change is on its way. */
    data object Changing : Below

    /** The answer to a change was lost, and it's being read what the Fonso runs with. */
    data object Checking : Below

    /** It wasn't changed. */
    data class NotChanged(val why: io.cortexkit.alfonso.bridge.panel.NotChanged) : Below

    /** The model of the line applies from the next message. */
    data object FromTheNextMessage : Below

    /** What tells the model apart from others in the list. */
    data class Apart(val apart: io.cortexkit.alfonso.bridge.panel.Apart) : Below
}

/** What tells a model apart. At least one of the two is there. */
data class Apart(
    /** Who offers it, when another model in the list has the same name. */
    val provider: Provider?,
    /** Each use of it costs money. */
    val perToken: Boolean,
)

/** Who offers a model. */
data class Provider(
    /** Its id. */
    val id: String,
    /** What it's called. */
    val name: String,
    /** The catalog has that name. Otherwise it's made out of the id, and somebody else may have a better one. */
    val isNamed: Boolean,
)

/** The list of models. */
data class List(
    /** It's open. A tap on a row closes it by itself, and one on a chip doesn't. */
    val isOpen: Boolean,
    /** What there is to see. */
    val `is`: ListIs,
    /** The models in the computer's order, as far as the search finds them. */
    val rows: kotlin.collections.List<Row>,
)

/** What there is to see in the place of the list. */
sealed interface ListIs {
    /** No list has ever come, and one is being read. */
    data object Reading : ListIs

    /** No list has ever come, and the last try has failed. */
    data object Failed : ListIs

    /** The computer has no model to choose from, and says why if it knows it. */
    data class NothingToChoose(val empty: Empty?) : ListIs

    /** The search finds nothing for these words. */
    data class NothingFound(val search: String) : ListIs

    /** Rows. */
    data object Here : ListIs
}

/** A model in the list. */
data class Row(
    /** The id of who offers it, for its mark and for a tap. */
    val provider: String,
    /** The model by its id there, for a tap. */
    val model: String,
    /** What it's called, or its whole id when nobody has a name for it. */
    val name: String,
    /** What tells it apart. Its line has its room in every row. */
    val apart: Apart?,
    /** It's the current one, or the one that the person has just chosen. The list opens here. */
    val isCurrent: Boolean,
    /** Its efforts, from none to the most. */
    val efforts: kotlin.collections.List<EffortChip>,
    /** Its speeds. None when there's only the standard one. */
    val speeds: kotlin.collections.List<SpeedChip>,
)

/** An effort of a model. */
data class EffortChip(
    /** The computer's word for it, which is what the chip says, too. */
    val effort: String,
    /** It's sent when nobody chooses one. */
    val isDefault: Boolean,
    /** It's the choice of the current model. */
    val isChosen: Boolean,
)

/** A speed of a model. */
data class SpeedChip(
    /** Which one. */
    val speed: Speed,
    /** It's the choice of the current model. */
    val isChosen: Boolean,
)

/** How fast a model answers. */
sealed interface Speed {
    /** "Standard" */
    data object Standard : Speed

    /** "Fast" */
    data object Fast : Speed

    /** "Ultrafast" */
    data object Ultrafast : Speed

    /** One that this version doesn't know. */
    data class Other(
        /** The computer's word for it. */
        val word: String,
        /** The same with a capital first letter, to be shown. */
        val name: String,
    ) : Speed
}
