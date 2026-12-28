// Made by rust/phone-mirror from rust/phone-all/src/history.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.CauseOn
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.history.Answer
import io.cortexkit.alfonso.bridge.history.Question
import io.cortexkit.alfonso.bridge.history.QuestionId
import io.cortexkit.alfonso.bridge.history.Whose
import io.cortexkit.alfonso.bridge.permissions.RowKey

/** Opens the page "History". */
data class OpenHistory(
    /** The Fonso whose page it is, or `null` for that of all. */
    val fonso: FonsoId?,
)

/** What the person does on the page. */
sealed interface OnHistory {
    /** They pull the page down to read everything anew. */
    data object Refresh : OnHistory

    /**
     * They are at the end of the list or close to it. **The screen says it again after each new page while they are
     * there.**
     */
    data object More : OnHistory

    /** "Answered by". */
    data class ChooseBy(val whose: Whose) : OnHistory

    /** One Fonso, or `null` for all of them. On the page of one Fonso it changes nothing. */
    data class ChooseFonso(val fonso: FonsoId?) : OnHistory

    /** "Show all". */
    data object ShowAll : OnHistory

    /** They tap a row, and its answer opens over the list. */
    data class Open(val row: RowKey) : OnHistory

    /** They leave that answer. */
    data object Close : OnHistory

    /** "Delete history…" for this computer. The question about it is in the next page. */
    data class PressDelete(val computer: ComputerKey) : OnHistory

    /** They say yes to this question. Android checks who they are then, and **the page has to stay open meanwhile.** */
    data class Delete(val question: QuestionId) : OnHistory

    /** They say no to it. */
    data object Dismiss : OnHistory

    /** They have read what became of deleting on this computer. */
    data class PutAway(val computer: ComputerKey) : OnHistory
}

/** The page. */
data class HistoryPage(
    /** The list and everything around it. */
    val its: io.cortexkit.alfonso.bridge.history.Page,
    /** The answer that lies open over the list. */
    val answer: OpenAnswer?,
    /** "Delete the history on studio?" */
    val question: Question?,
    /**
     * The faces of all Fonsos that the page names, in the size of a row, each once. For the list, the answer and the
     * choice above the list.
     */
    val faces: List<FaceOf>,
    /**
     * More about the notes that a computer's answers can't be reached or shown, where the computer has said why. By the
     * same names.
     */
    val troubles: List<CauseOn>,
)

/** One answer in full. */
data class OpenAnswer(
    /** The answer. */
    val its: Answer,
    /** The face of the Fonso that asked, or whose worker did, in the size of a head. `null` when no Fonso asked. */
    val face: Face?,
)
