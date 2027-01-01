// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/approval.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.ApprovalCard
import io.cortexkit.alfonso.bridge.ApprovalSentenceSlot
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The words that go beside the facts and card text in an approval page. */
data class Shown(
    /** The card's own displayed texts. `null` leaves them as filed, with English for the screen reader. */
    val card: ApprovalCard?,
    /** The requester and the scope of the answer. */
    val head: Head,
    /** How the request stands, when there's something to say. */
    val state: Heading?,
    /** What accompanies the final state, when the request is settled. */
    val settled: SettledWords?,
    /** What just happened. Not repeated if it's already the state title. */
    val line: Sentence?,
    /** The app's question and warning, if the card's own don't stand there. */
    val question: Heading?,
    /** What no text names. Draw these bare values below the question. */
    val leftOut: LeftOut,
    /** When the request ends, if the page says that it can end by itself. */
    val end: Sentence?,
    /** How long the requester waits to continue at once. */
    val continueUntil: Sentence?,
    /** What an unanswered card does. The card's own wording, if any, stays in `Page::silence`. */
    val silence: Sentence?,
    /** The text above or beside an ordinary card's notes, command, source, and trial. */
    val details: Details,
    /** Everything about a request to spend on generated media, but its question and its buttons. */
    val media: MediaWords?,
    /**
     * For whom an ordinary spending limit would be crossed, right below the question. Empty when the app knows none of
     * the names.
     */
    val spendsFor: List<SpendsFor>,
    /**
     * What the underlined characters of a command are. It stands below the command and names the buttons that are
     * there.
     */
    val lookalikes: Sentence?,
    /** The words around the field for a text to type. */
    val field: FieldWords?,
    /** How much to choose and what is missing, in the order of the sections. */
    val sections: List<SectionWords>,
    /** The permissions behind the selected items or why the app can't say what they are. */
    val ticks: TicksWords?,
    /** The words around the text that must be read before a yes. */
    val toRead: TextWords?,
    /** What the program options mean. */
    val programs: ProgramWords?,
    /** Each option's app text, in the same order as `Page::options`. */
    val options: List<OptionWords>,
    /** The group to draw in place of its ordinary options, if there is a readable choice. */
    val folderChoice: FolderWords?,
    /** Why an ordinary card offers only a no. */
    val onlyDecline: Sentence?,
    /** The words above options that reach much further than the request. */
    val danger: Heading?,
    /** The signed part of the card, if there is one. */
    val signed: SignedWords?,
    /**
     * What the person has to know about this device before they answer a change of settings. It stands above the
     * buttons.
     */
    val keyNote: NoteWords?,
    /** What to put on a button to read the card again, when there's such a button. */
    val tryAgain: Sentence?,
    /**
     * What to put on a button that brings a yes to the card's computer again, after the vault has allowed it and that
     * computer couldn't be told. Only on a computer, because a phone does it by itself.
     */
    val sendAgain: Sentence?,
    /** What to put on a button going to Permissions, if the app offers one. */
    val openPermissions: Sentence?,
)

/** The app's title and any lines or accessibility override that go with it. */
data class Heading(
    /** The main line. */
    val title: Sentence,
    /** The line immediately below it. */
    val line: Sentence?,
    /** An alternative to the title for a screen reader, only when different. */
    val spoken: Sentence?,
)

/** The sentences at the top of the card. */
data class Head(
    /** Who asks. */
    val title: Sentence,
    /** What a worker works on or the project of a quick session. */
    val work: Sentence?,
    /** Where the answer counts. */
    val place: Sentence,
    /** Where the card was asked, when that isn't the scope of the answer. */
    val askedOn: Sentence?,
    /** The part of CortexKit that has filed a Fonso's request. */
    val filedBy: Sentence?,
)

/** Words around a settled request. The permissions themselves stay in `State::Settled`. */
data class SettledWords(
    /** When the computer says it ended. */
    val at: Sentence?,
    /** Heading over permissions granted for good, if any. */
    val alwaysAllowed: Sentence?,
    /** That this card has been replaced. */
    val replaced: Sentence?,
    /** The button for the replacement the page names, if there is one. */
    val openNewer: Sentence?,
)

/** App words beside an ordinary card's own details. */
data class Details(
    /** A heading above a Fonso's own command reason or note. */
    val inTheirWords: Sentence?,
    /** That a command continues after the answer. */
    val keepsRunning: Sentence?,
    /** The heading above the program source. */
    val source: Sentence?,
    /** The heading above the results of a trial. */
    val trial: Sentence?,
    /**
     * The button to sign in on the computer, and the line that says where that button is. The computer takes the button
     * away when the request ends, so an ended one has no such words.
     */
    val signIn: Heading?,
    /** The words around what an automation could do until now and what is different. */
    val comparison: ComparisonWords?,
    /** The heading above what an automation can do. */
    val capabilities: Sentence?,
)

/** App words around the changes in a new version of an automation. The changes themselves are the service's words. */
data class ComparisonWords(
    /** The heading above the changes. */
    val title: Sentence,
    /**
     * What has happened to each thing, in the order of `Comparison::rows`. `null` for a sort of change that this
     * version doesn't know. Then only the texts themselves stand there.
     */
    val rows: List<ApprovalSentenceSlot>,
    /** That nothing else is different, and from what. Below the changes. */
    val rest: Sentence,
)

/** App words around the field for a text to type. Its label is the card's own. */
data class FieldWords(
    /** What stands in the field as long as it's empty. */
    val hint: Sentence,
    /** Who can open what is typed. Below the field. */
    val sealed: Sentence,
    /** Why the text can't go as it is, or that it has to be typed once more. Below the field, too. */
    val note: Sentence?,
)

/** The words on an ordinary selection section. */
data class SectionWords(
    /** How much can be chosen. */
    val limit: Sentence,
    /** What must be chosen first, when the current selection doesn't fit. */
    val missing: Sentence?,
    /** Why some rows can't be ticked now: the list allows no more. */
    val full: Sentence?,
    /** What stands in each row below its name and its own second line, in the order of the section's things. */
    val rows: List<RowWords>,
)

/** The words in one row of a selection section. Every one of them can be missing. */
data class RowWords(
    /**
     * A tick on the thing that it lies in doesn't mean this one. It stands there with and without a tick, so that a tap
     * doesn't change how high the row is.
     */
    val staysOut: Sentence?,
    /** How many things in it aren't in the list. */
    val more: Sentence?,
    /** That it no longer stands for everything in it, after one thing was taken out. */
    val noLongerFollows: Sentence?,
)

/** How the permissions behind the selected items stand. */
data class TicksWords(
    /** The heading above the permissions, when they could be read. */
    val title: Sentence?,
    /** Why the permissions aren't shown, if they aren't. */
    val reason: Sentence?,
    /** App words beside each permission. Its lines are still in `Page::ticks_allow`. */
    val permissions: List<PermissionWords>,
)

/** App words accompanying a permission that an option or selected items give. */
data class PermissionWords(
    /** Where the permission counts. */
    val computers: Sentence?,
    /** That this permission replaces earlier ones. */
    val replaces: Sentence?,
)

/** App words around a text the person must read. */
data class TextWords(
    /** The heading above the text. */
    val label: Sentence,
    /** What stands in its place or in the button until it is read. */
    val status: Sentence?,
    /**
     * Sentences of the service that asks about the text, such as what a lasting yes allows from then on, or that a
     * deletion can't be undone. **All of them have to stand above the text,** each as a paragraph of its own. The text
     * itself stays in English and has them, too, so there are none when the card is shown in English.
     */
    val notes: List<Sentence>,
)

/** App words around the project and programs on a command card. */
data class ProgramWords(
    /** Heading over the whole section. */
    val title: Sentence,
    /** Label beside the project name. */
    val project: Sentence,
    /** Label beside the programs. */
    val programs: Sentence,
    /** Label beside a choice about worktrees. */
    val worktrees: Sentence?,
    /** What an answer means or why this answer can't be given. */
    val note: Sentence?,
)

/** App words around one answer numbered by its position in `Page::options`. */
data class OptionWords(
    /** Draw this option through the folder group, not as a separate button. */
    val inFolderChoice: Boolean,
    /** The button label, if it isn't the card's own. */
    val title: Sentence?,
    /** What a press does or that there is a check. */
    val hint: Sentence?,
    /** Why the option can't be tapped, if the words stand with the option itself. */
    val pale: Sentence?,
    /** The line about later yeses needing only a tap. */
    val thenATap: Sentence?,
    /**
     * What to do before this answer can be tapped, when only that is missing: read a text or the permissions to the
     * end, or type something. It takes the place of the button's own words or stands above it.
     */
    val waits: Sentence?,
    /** The app's words beside what stands behind the option. */
    val permission: PermissionWords?,
)

/** The two lines of the system prompt. */
data class CheckWords(
    /** The card's question or the app's own title. */
    val title: CheckTitle,
    /** Who asks, what was chosen, and where it counts. */
    val line: Sentence,
)

/** Where the title of a check came from. */
sealed interface CheckTitle {
    /** The card's own question as it came, in English. */
    data class Card(val title: CardText) : CheckTitle

    /**
     * What is being confirmed, in the person's language: the app's explanation, or the card's question if it can be
     * read in that language.
     */
    data class App(val sentence: Sentence) : CheckTitle
}
