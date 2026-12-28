// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/media.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** What a media spending card says. Its question is in [Shown.question], and the two buttons are in [Shown.options]. */
data class MediaWords(
    /** What sort of thing is made, in the app's own word. */
    val kind: Sentence,
    /** The model and the provider that makes it. */
    val model: LabelledWords,
    /** The cost. When it can turn out higher, it's called an estimate and names the amount that is held for it, too. */
    val cost: LabelledWords,
    /** The project that it's for, if the request names one. */
    val project: LabelledWords?,
    /** The rule that made it ask, as it was then. */
    val askedBy: LabelledWords,
    /** How many allowances and limits it would cross, above [MediaWords.crossed]. `null` if it's none. */
    val crossedTitle: Sentence?,
    /** Each allowance that it would cross, then each spending limit. */
    val crossed: List<CrossedRow>,
    /**
     * That the provider may charge more than the amount that is held. Above the buttons, and only as long as there's a
     * yes.
     */
    val mayCostMore: Sentence?,
    /** That the yes counts for this request alone. Below the buttons, and only as long as there's a yes. */
    val onlyThisOne: Sentence?,
)

/** A label and what stands beside or below it. */
data class LabelledWords(
    /** What it is. */
    val label: Sentence,
    /** What it says. */
    val value: Sentence,
)

/** One allowance or spending limit that the request would cross. */
data class CrossedRow(
    /** Whom it covers, for the face or the symbol of the row. */
    val covers: Covers,
    /** Whom and what it covers. */
    val title: Sentence,
    /** How much it allows in which time, and what was left when the request came. */
    val amounts: Sentence,
)

/** One line about for whom an ordinary spending limit would be crossed. */
data class SpendsFor(
    /** Whom it covers, for the face or the symbol of the line. */
    val covers: Covers,
    /** “For Ada”, the project, or “OpenRouter · work”. */
    val title: Sentence,
)

/** Whom an allowance or a limit covers. The ids only find a picture and are never shown. */
sealed interface Covers {
    /** One Fonso. */
    data class Fonso(val id: String?) : Covers

    /** Everyone in a project. */
    data class Project(val id: String?) : Covers

    /** Everyone in a workspace. */
    data class Workspace(val id: String?) : Covers

    /** Everything that one sign-in pays for. It has no id here, because nobody may show it. */
    data object SignIn : Covers

    /** All Fonsos. */
    data object Everyone : Covers
}
