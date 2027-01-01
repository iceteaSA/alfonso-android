// Made by rust/phone-mirror from rust/phone-core/src/permissions/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.RowKey

/**
 * The words for one [PermissionsFacts].
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PermissionsWords(
    /**
     * Around the list of everybody who has something, and around a search. `null` on the page of one holder and for a
     * question alone.
     */
    val list: ListWords?,
    /** Those of a page about one holder. */
    val holder: HolderPageWords?,
    /**
     * What isn't known, one for each note of the page, in the same order. What stands in the place of an empty list
     * isn't among them, and not among the notes of the page either.
     */
    val notes: List<PermissionLines>,
    /** The name of the computer of each sentence that a module has said after a revoke, in the same order. */
    val said: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
    /** One for each permission on the page. */
    val rows: List<PermissionWords>,
    /** In the place of a list or a question that isn't there yet. */
    val reading: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** What [PermissionsFacts.asking] says. */
    val asking: AskingWords?,
) {
    override fun toString() = "PermissionsWords(..)"
}

/**
 * The words around the first level of the page.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ListWords(
    /** The title of the page. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** What the page is about. */
    val intro: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** How old the list is, as a line of its own. `null` as long as no computer has answered. */
    val checked: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** In the empty field of the search. */
    val search: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** Above the Fonsos. */
    val fonsos: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** Above everybody else. */
    val others: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /**
     * What stands in the place of a list without anybody, or of a search that has found nothing. `null` also as long as
     * nothing can be said about such a list, because the first answers are still on their way or none has come.
     */
    val empty: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** One for each list that a computer took from a backup, in the order of the page. */
    val wentBack: List<WentBackWords>,
    /** One for each holder on the page, in the same order. */
    val holders: List<HolderWords>,
) {
    override fun toString() = "ListWords(..)"
}

/**
 * That a computer has an older list again.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class WentBackWords(
    /** What has happened, and what can follow from it. */
    val notice: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** The button that puts it away. `null` when this computer doesn't take that. */
    val dismiss: io.cortexkit.alfonso.bridge.sentences.Sentence?,
) {
    override fun toString() = "WentBackWords(..)"
}

/**
 * The words of one holder.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class HolderWords(
    /** Who it is. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** How many permissions that are. */
    val count: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** That it's a plugin which calls itself so. `null` for all others. */
    val note: io.cortexkit.alfonso.bridge.sentences.Sentence?,
) {
    override fun toString() = "HolderWords(..)"
}

/**
 * The words around the permissions of one holder.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class HolderPageWords(
    /** Whose page it is. */
    val holder: HolderWords,
    /**
     * What stands in the place of the permissions when there are none. When a computer is still starting, it's that.
     */
    val empty: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** One for each computer on which several of them wait for the person, in the order of the page. */
    val confirmAll: List<ConfirmAllWords>,
) {
    override fun toString() = "HolderPageWords(..)"
}

/**
 * That several permissions wait for the person on one computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ConfirmAllWords(
    /** What they wait for, and on which computer. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** How many they are. */
    val count: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** The button for all of them. */
    val button: io.cortexkit.alfonso.bridge.sentences.Sentence,
) {
    override fun toString() = "ConfirmAllWords(..)"
}

/**
 * A line, and what stands below it.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PermissionLines(
    /** What stands first. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** What stands below it. */
    val text: io.cortexkit.alfonso.bridge.sentences.Sentence?,
) {
    override fun toString() = "PermissionLines(..)"
}

/**
 * What the app says about one permission or refusal, in the order in which it stands on its card.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PermissionWords(
    /** The permission. */
    val row: RowKey,
    /**
     * What has to be known before anything else: that it allows a lot, that it's a refusal, or that nobody can say what
     * it allows.
     */
    val mark: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** That a worker of the Fonso has it, and not the Fonso itself. */
    val worker: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** Whom a rule about mail is about, one line for each thing. */
    val mail: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
    /** The kinds of requests that it's limited to. */
    val methods: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** On which computers it simply counts, and when it ends by itself. */
    val reach: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
    /** That its Fonso has moved away and left it behind. */
    val left: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** That it allows nothing at the moment. */
    val doesntCount: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** How old the word of a computer is that hasn't answered. */
    val old: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
    /** What is going on with it. */
    val states: List<StateWords>,
    /**
     * What else has to be known about its computers: where it waits, where it still counts, and where else it's known.
     */
    val also: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
    /** That it can only be changed on a computer. */
    val onComputer: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** What keeps it from counting. */
    val stopped: List<StoppedWords>,
    /** Where the person can confirm it. */
    val confirms: List<ConfirmWords>,
    /**
     * One for each computer that has a problem with it, in the order of
     * [Row.places][io.cortexkit.alfonso.bridge.permissions.Row.places].
     */
    val problems: List<ProblemWords>,
    /** The button that ends it, or that takes the refusal away. */
    val button: io.cortexkit.alfonso.bridge.sentences.Sentence?,
) {
    override fun toString() = "PermissionWords(..)"
}

/**
 * Something that is going on with a permission.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class StateWords(
    /** What it is. */
    val words: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /**
     * The computer whose [state][Place.state] it says. `null` for a line that says how far a removal is somewhere else.
     */
    val computer: ComputerKey?,
) {
    override fun toString() = "StateWords(..)"
}

/**
 * What keeps a permission from counting.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class StoppedWords(
    /** What it is. */
    val words: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** The refusal, if it's on the page, too. */
    val leadsTo: OtherRow?,
) {
    override fun toString() = "StoppedWords(..)"
}

/**
 * Where the person can confirm a permission.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ConfirmWords(
    /** The computer. */
    val computer: ComputerKey,
    /** What it waits for there. */
    val waits: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** The button. */
    val button: io.cortexkit.alfonso.bridge.sentences.Sentence,
) {
    override fun toString() = "ConfirmWords(..)"
}

/**
 * What stands in front of a problem in the words of its computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ProblemWords(
    /** The name of the computer. `null` where the card has it already. */
    val from: io.cortexkit.alfonso.bridge.sentences.Sentence?,
) {
    override fun toString() = "ProblemWords(..)"
}

/**
 * What a question says, or what stands in its place.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface AskingWords {
    /** Before something is taken back. */
    data class Question(val words: QuestionWords) : AskingWords {
        override fun toString() = "Question(..)"
    }

    /** Before something is signed. */
    data class Sheet(val words: SheetWords) : AskingWords {
        override fun toString() = "Sheet(..)"
    }

    /** There's nothing to ask, or not yet. */
    data class Instead(val words: InsteadWords) : AskingWords {
        override fun toString() = "Instead(..)"
    }
}

/**
 * The words of a question.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class QuestionWords(
    /** What the person is about to do. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** Who has it. */
    val whom: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /**
     * The question's own [sentence][Question.sentence] in the person's language. It's there when that only names what a
     * signed permission allows, such as "Read, Send", and all of the names are known. Otherwise the screen shows the
     * computer's words.
     */
    val sentence: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /**
     * Whom a rule about mail is about, one line for each thing. A computer that isn't paired has its id beside its name
     * here.
     */
    val mail: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
    /** What a yes leads to, and where it doesn't reach. */
    val afterwards: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
    /** One for each of the [choices][Question.choices], in the same order. */
    val choices: List<ChoiceWords>,
) {
    override fun toString() = "QuestionWords(..)"
}

/**
 * The words of one choice.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ChoiceWords(
    /** Where it would happen. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** Which computers that are, or what stays as it is on the others. */
    val text: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** The button for the yes. It always says where. */
    val button: io.cortexkit.alfonso.bridge.sentences.Sentence,
) {
    override fun toString() = "ChoiceWords(..)"
}

/**
 * The words around what is signed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class SheetWords(
    /** What the person is about to do. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** How many of those that wait are on this sheet, when it's not all of them. */
    val some: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** One for each of [Sheet.parts][io.cortexkit.alfonso.bridge.permissions.Sheet.parts], in the same order. */
    val parts: List<PartWords>,
    /** One for each of [Sheet.leftOut][io.cortexkit.alfonso.bridge.permissions.Sheet.leftOut], in the same order. */
    val leftOut: List<LeftOutWords>,
    /** What a yes leads to. */
    val afterwards: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
    /** The button that signs, or that Android is asking the person. `null` when this phone can't sign. */
    val button: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** The button until the end of the sheet was in sight. */
    val scroll: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** Why this phone can't sign. */
    val blocked: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** Why nothing was signed. */
    val notSigned: io.cortexkit.alfonso.bridge.sentences.Sentence?,
) {
    override fun toString() = "SheetWords(..)"
}

/**
 * Below the lines of one part that is signed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PartWords(
    /** On which computers it counts then, and when it ends. */
    val reach: List<io.cortexkit.alfonso.bridge.sentences.Sentence>,
) {
    override fun toString() = "PartWords(..)"
}

/**
 * What stands in the place of a question.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class InsteadWords(
    /** Why there's nothing to ask. `null` when each row has a reason of its own. */
    val title: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** One for each row that was left out, in the order of the rows. Empty when one reason holds for all of them. */
    val leftOut: List<LeftOutWords>,
) {
    override fun toString() = "InsteadWords(..)"
}

/**
 * A permission that can't be signed together with the others.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class LeftOutWords(
    /**
     * Its [words][OtherRow.words] in the person's language, when they only name what a signed permission allows and all
     * of the names are known. Otherwise the screen shows the computer's words.
     */
    val name: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** Why it's left out. */
    val reason: io.cortexkit.alfonso.bridge.sentences.Sentence,
) {
    override fun toString() = "LeftOutWords(..)"
}
