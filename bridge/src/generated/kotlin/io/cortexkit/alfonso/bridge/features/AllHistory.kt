// Made by rust/phone-mirror from rust/phone-all/src/history.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.history.Answer
import io.cortexkit.alfonso.bridge.history.Question
import io.cortexkit.alfonso.bridge.history.QuestionId
import io.cortexkit.alfonso.bridge.history.Whose
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.sentences.Sentence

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
    /** What the app says around it, in the person's language. */
    val words: HistoryWords,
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
     * Why answers are missing or a delete was refused, where a computer has said it. Only what has a reason is here,
     * and each at most once. **It explains and decides nothing.**
     */
    val troubles: List<HistoryTrouble>,
)

/** A reason that a computer gave. */
data class HistoryTrouble(
    /** What it's about. */
    val about: AboutHistory,
    /** The computer. */
    val computer: ComputerKey,
    /** The reason, below the words about the same thing. */
    val trouble: Trouble,
)

/** What on the page a reason is about. */
enum class AboutHistory {
    /**
     * The note that the answers of the computer [can't be reached][Missing.Unreached], or [can't be
     * shown][Missing.Refused].
     */
    Note,

    /** What became of [deleting][Deleting.Refused] there. */
    Deletion,
}

/** One answer in full. */
data class OpenAnswer(
    /** The answer. */
    val its: Answer,
    /** The face of the Fonso that asked, or whose worker did, in the size of a head. `null` when no Fonso asked. */
    val face: Face?,
    /** What the app says on this page. */
    val words: AnswerWords,
)

/** A line that says who asked, or whom something was for. */
sealed interface AnswerByline {
    /** A sentence the app can draw in its own language. */
    data class Words(
        /** The words with any names kept separate. */
        val sentence: Sentence,
    ) : AnswerByline

    /** The computer's label, when it has no words the app can read. */
    data class AsWritten(
        /** The label as filed. */
        val text: String,
    ) : AnswerByline
}

/**
 * The app's own words around the list. **What was asked for and what was answered are the computer's words as long as
 * it has some,** and the screen draws them from the [Page][io.cortexkit.alfonso.bridge.history.Page]. Here stands only
 * what the app says itself.
 */
data class HistoryWords(
    /** The name of the page. */
    val title: Sentence,
    /** Above the choice of who answered. */
    val answeredBy: Sentence,
    /** What there is to choose there. */
    val by: List<Pair<Whose, Sentence>>,
    /** The Fonso that is chosen, or all of them. */
    val fonso: Sentence,
    /** All of them, as the first choice. */
    val allFonsos: Sentence,
    /** The name of each of [Page.fonsos][io.cortexkit.alfonso.bridge.history.Page.fonsos], in the same order. */
    val fonsos: List<Sentence>,
    /** What stands in the place of the rows. `null` when there are some. */
    val empty: Sentence?,
    /** The button beside it that takes the choices back, where that helps. */
    val showAll: Sentence?,
    /** Below the last row, while older answers are read. */
    val older: Sentence?,
    /** One for each of [Page.notes][io.cortexkit.alfonso.bridge.history.Page.notes], in the same order. */
    val notes: List<HistoryLines>,
    /** How everything is read once more, below notes with which that can help. */
    val pull: Sentence?,
    /**
     * "Delete history on studio…", one for each of
     * [Page.canDelete][io.cortexkit.alfonso.bridge.history.Page.canDelete], in the same order.
     */
    val delete: List<Sentence>,
    /** One for each of [Page.deletions][io.cortexkit.alfonso.bridge.history.Page.deletions], in the same order. */
    val deletions: List<HistoryLines>,
    /** One for each of [Page.rows][io.cortexkit.alfonso.bridge.history.Page.rows], in the same order. */
    val rows: List<HistoryRowWords>,
    /** Those of [HistoryPage.question]. */
    val question: HistoryQuestionWords?,
)

/** A line, and what stands below it. */
data class HistoryLines(
    /** What stands first. */
    val title: Sentence,
    /** What stands below it. */
    val text: Sentence?,
)

/** What the app says in one row. */
data class HistoryRowWords(
    /** What was asked for, when the computer has no words for it. */
    val title: Sentence?,
    /** Who asked and whom it's for, side by side. Empty when it's about no Fonso. */
    val asker: List<AnswerByline>,
    /** What was answered, when the computer has no words for it. **It never says "allowed" when nobody knows that.** */
    val answer: Sentence?,
    /** Who answered or from where, and on which computer where two rows would read the same without it. */
    val by: Sentence,
)

/** The question before a history is deleted. */
data class HistoryQuestionWords(
    /** "Delete the history on studio?" */
    val title: Sentence,
    /** What goes and what stays, one paragraph for each. */
    val paragraphs: List<Sentence>,
    /** The button for the yes. It says how this phone checks the person. */
    val button: Sentence,
)

/** The app's own words on the page of one answer. */
data class AnswerWords(
    /** The title of the page. */
    val page: Sentence,
    /** What was asked for, when the computer has no words for it. */
    val title: Sentence?,
    /** Who asked and where, and whom it was for. A change that the person made has no asker. */
    val byline: List<AnswerByline>,
    /** What stands above the allowed part of an answer that also refused something. */
    val allowedHeading: Sentence?,
    /** What stands above the refused part, when there is one. */
    val refusedHeading: Sentence?,
    /** Above the answer: whose it is. */
    val heading: Sentence,
    /** What was answered, when the computer has no words for it. */
    val answer: Sentence?,
    /** Beside the moment of the answer. */
    val moment: Sentence,
    /** Where it came from. */
    val from: AnswerFact,
    /** That the person was checked. `null` when nothing is known of it. */
    val verified: AnswerFact?,
    /** That this isn't all of it, one line for each reason. */
    val notes: List<Sentence>,
    /**
     * The way to what each of [Answer.permissionsOf][io.cortexkit.alfonso.bridge.history.Answer.permissionsOf] may do
     * now, in the same order.
     */
    val permissions: List<Sentence>,
)

/** What it is, and beside it how it is. */
data class AnswerFact(
    /** What it is. */
    val label: Sentence,
    /** How it is. */
    val value: Sentence,
)
