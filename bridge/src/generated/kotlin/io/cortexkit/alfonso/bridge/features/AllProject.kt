// Made by rust/phone-mirror from rust/phone-all/src/project.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Fonso
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.packagewords.ListSays
import io.cortexkit.alfonso.bridge.packagewords.ProjectSays
import io.cortexkit.alfonso.bridge.packagewords.SheetSays
import io.cortexkit.alfonso.bridge.project.QuestionId
import io.cortexkit.alfonso.bridge.project.Subject
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Which project, and on which computer. The same project on another computer is another page. */
data class OpenProject(
    /** The computer. */
    val computer: ComputerKey,
    /** The project's id there. */
    val project: String,
)

/** What the person does on the page. */
sealed interface OnProject {
    /**
     * They choose a line of the lists, want to go back, or want something to be checked again. The screen gives back
     * the subject that stands there. A question follows.
     */
    data class Choose(val subject: Subject) : OnProject

    /** They say yes to this question. */
    data class Confirm(val question: QuestionId) : OnProject

    /** They don't want to change it, or have read how it has ended. */
    data object Dismiss : OnProject

    /** They want to know what has become of a change without an answer. */
    data object CheckStatus : OnProject
}

/** The page as it is now. */
data class ProjectPage(
    /** What the rules make of it. */
    val page: io.cortexkit.alfonso.bridge.project.Page,
    /** What stands beside the computer's name when another one has the same. */
    val mark: String?,
    /** All Fonsos, with their names and faces. Those that work in the project stand in the page with their ids. */
    val fonsos: List<Fonso>,
    /** What is said beside the facts and choices, in the person's language. */
    val words: ProjectWords,
)

/** Words for the project and the sheets that can open over it. */
data class ProjectWords(
    /** The project itself. */
    val page: ProjectSays,
    /** The choices of kind. */
    val kinds: ListSays?,
    /** The choices of memory pack. */
    val packs: ListSays?,
    /** The sheet of a change. */
    val sheet: SheetSays?,
    /** The Fonsos with a named role, in the order of the page's members. */
    val roles: List<Pair<FonsoId, Sentence>>,
)
