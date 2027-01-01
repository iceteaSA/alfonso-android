// Made by rust/phone-mirror from alfonso-rules/crates/mail-page/src/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.mailrules

import io.cortexkit.alfonso.bridge.approvalwords.Heading
import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * How a line looks.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Tone {
    /** As the other small text. */
    Quiet,

    /** In the color of a warning. */
    Warning,

    /** The same, for something that needs the person. */
    Stopped,
}

/**
 * A line with its look.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Line(
    /** The words. */
    val text: Sentence,
    /** The look. */
    val tone: Tone,
) {
    override fun toString() = "Line(..)"
}

/**
 * The row on the Fonso's page.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RowWords(
    /** Its label. */
    val label: Sentence,
    /** How many addresses. `null` as long as nobody knows. */
    val value: Sentence?,
) {
    override fun toString() = "RowWords(..)"
}

/**
 * A page in words, with the same parts as `Page`.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface PageWords {
    /** What the Fonso has. */
    data class List(val listWords: ListWords) : PageWords {
        override fun toString() = "List(..)"
    }

    /** The list to pick from. */
    data class Pick(val pickWords: PickWords) : PageWords {
        override fun toString() = "Pick(..)"
    }

    /** The rule of an address. */
    data class Rule(val ruleWords: RuleWords) : PageWords {
        override fun toString() = "Rule(..)"
    }

    /** The question before an address is taken away. */
    data class Unassign(val unassignWords: UnassignWords) : PageWords {
        override fun toString() = "Unassign(..)"
    }
}

/**
 * What the Fonso has, in words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ListWords(
    /** The title. */
    val title: Sentence,
    /** Above the rows. Missing without a row. */
    val told: Sentence?,
    /** In the amber box. */
    val limit: Sentence?,
    /** That it's being read, couldn't be read, or from when it is. */
    val reading: Sentence?,
    /** About a change. */
    val note: Sentence?,
    /** That no more addresses fit. */
    val full: Sentence?,
    /** The rows. */
    val rows: List<AssignedWords>,
    /** In the place of the rows, if there's none. */
    val empty: Sentence?,
    /** The words of `ListPage::check_again`. */
    val checkAgain: Sentence?,
    /** The words of `ListPage::try_again`. */
    val tryAgain: Sentence?,
    /** The words of `ListPage::assign`. */
    val assign: Sentence,
) {
    override fun toString() = "ListWords(..)"
}

/**
 * An address that the Fonso has, in words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AssignedWords(
    /** The address. */
    val address: Sentence,
    /** The rule, and then a problem or when somebody has looked the last time. */
    val lines: List<Line>,
    /** The words of `AssignedRow::actions`. */
    val actions: List<Sentence>,
) {
    override fun toString() = "AssignedWords(..)"
}

/**
 * The list to pick from, in words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PickWords(
    /** The title. */
    val title: Sentence,
    /** In the empty search field. */
    val search: Sentence,
    /** The rows. */
    val rows: List<PickRowWords>,
    /** In the place of the rows, if none has what the person is looking for. */
    val noMatch: Sentence?,
    /** Below the rows: what is missing and why. */
    val below: List<Sentence>,
    /** The words of `PickPage::connect`. */
    val connect: Sentence,
    /** Below that button. */
    val addThere: Sentence?,
) {
    override fun toString() = "PickWords(..)"
}

/**
 * An address to pick, in words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PickRowWords(
    /** The address. */
    val address: Sentence,
    /** Below it: why it can't be taken, who has it now, or where it is. */
    val line: Sentence?,
) {
    override fun toString() = "PickRowWords(..)"
}

/**
 * A field of the rule, in words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class FieldWords(
    /** Its label. */
    val label: Sentence,
    /** What is wrong, below it. */
    val issue: Sentence?,
    /** For a screen reader, on the button that takes it away. */
    val remove: Sentence,
) {
    override fun toString() = "FieldWords(..)"
}

/**
 * The rule of an address, in words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RuleWords(
    /** The title. */
    val title: Sentence,
    /** The address, below the title. */
    val address: Sentence,
    /** At the top of the page: a yes of this device doesn't count. */
    val notCounted: Heading?,
    /** How the address stands. */
    val status: List<Line>,
    /** The words of `RulePage::actions`. */
    val actions: List<Sentence>,
    /** The box about the Fonso that has the address now. */
    val movesFrom: Sentence?,
    /** The box about wider access: the sentence in bold, and the one below it. */
    val limit: Pair<Sentence, Sentence>?,
    /** The heading above the rule. */
    val receiving: Sentence,
    /** The words of `RulePage::what_counts`. */
    val whatCounts: Sentence,
    /** The field for senders. */
    val from: FieldWords?,
    /** In the empty text field behind the senders. */
    val addAddress: Sentence,
    /** For a screen reader, on the button that takes a sender away. In the order of [FromField.addresses]. */
    val removeAddresses: List<Sentence>,
    /** The field for the subject. */
    val subject: FieldWords?,
    /** Adds a field, if one is missing. */
    val addRule: Sentence?,
    /** What it can add. */
    val missing: List<Sentence>,
    /** What the rule means. */
    val means: Sentence,
    /** Below that, in small text. */
    val below: List<Sentence>,
    /** One line above the button. */
    val note: Sentence?,
    /** The words of `RulePage::check_again`. */
    val checkAgain: Sentence?,
    /** The words of `RulePage::main`. */
    val main: Sentence?,
    /**
     * What stands on that button in place of its words while the end of the boxes lies below the edge of the screen.
     * Such a press only scrolls on. `null` if there's no box, or once `RulePage::boxes` was handed back.
     *
     * Show it only after the page was drawn once: most pages fit, and their button must not change its words a moment
     * after opening.
     */
    val scroll: Sentence?,
    /** For a screen reader, if the button has the sign of the check. */
    val verify: Sentence?,
    /** The words of `RulePage::unassign`. */
    val unassign: Sentence?,
) {
    override fun toString() = "RuleWords(..)"
}

/**
 * The question before an address is taken away, in words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class UnassignWords(
    /** The title. */
    val title: Sentence,
    /** The paragraphs. */
    val texts: List<Sentence>,
    /** A yes of this device doesn't count, and this change needs one. */
    val notCounted: Heading?,
    /** One line above the buttons. */
    val note: Sentence?,
    /** The words of `UnassignPage::check_again`. */
    val checkAgain: Sentence?,
    /** The words of `UnassignPage::unassign`. */
    val unassign: Sentence?,
    /** The words of `UnassignPage::cancel`. */
    val cancel: Sentence,
) {
    override fun toString() = "UnassignWords(..)"
}
