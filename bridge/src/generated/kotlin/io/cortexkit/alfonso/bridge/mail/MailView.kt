// Made by rust/phone-mirror from rust/phone-mail/src/view.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.mail

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.mailrules.AccessLimit
import io.cortexkit.alfonso.bridge.mailrules.Assignment
import io.cortexkit.alfonso.bridge.mailrules.Computer
import io.cortexkit.alfonso.bridge.mailrules.Field
import io.cortexkit.alfonso.bridge.mailrules.Fonso
import io.cortexkit.alfonso.bridge.mailrules.FromField
import io.cortexkit.alfonso.bridge.mailrules.Limit
import io.cortexkit.alfonso.bridge.mailrules.Mailbox
import io.cortexkit.alfonso.bridge.mailrules.NotCounted
import io.cortexkit.alfonso.bridge.mailrules.Note
import io.cortexkit.alfonso.bridge.mailrules.PageWords
import io.cortexkit.alfonso.bridge.mailrules.Press
import io.cortexkit.alfonso.bridge.mailrules.Private
import io.cortexkit.alfonso.bridge.mailrules.Reading
import io.cortexkit.alfonso.bridge.mailrules.Revision
import io.cortexkit.alfonso.bridge.mailrules.Row
import io.cortexkit.alfonso.bridge.mailrules.RowWords
import io.cortexkit.alfonso.bridge.mailrules.SubjectField
import io.cortexkit.alfonso.bridge.mailrules.Twice
import io.cortexkit.alfonso.bridge.mailrules.WhyNot
import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * What the page tells the core. Text is private even before it becomes part of a rule.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnMail {
    /** Go back within Mail, or leave its list. */
    data object Back : OnMail

    /** The button under the finger when it touched down. */
    data class Pressed(val key: Long) : OnMail {
        override fun toString() = "Pressed(..)"
    }

    /** The address under the finger when it touched down. */
    data class Picked(val key: Long) : OnMail {
        override fun toString() = "Picked(..)"
    }

    /** The new text in the search field. */
    data class Searched(val text: Private) : OnMail {
        override fun toString() = "Searched(..)"
    }

    /** Whether a finger is down or the list is moving. */
    data class Touching(val touches: Boolean) : OnMail {
        override fun toString() = "Touching(..)"
    }

    /** Add this field to a rule. */
    data class AddRule(val field: Field) : OnMail {
        override fun toString() = "AddRule(..)"
    }

    /** Take this field out of a rule. */
    data class RemoveRule(val field: Field) : OnMail {
        override fun toString() = "RemoveRule(..)"
    }

    /** The new text in the From field. */
    data class TypedFrom(val text: Private) : OnMail {
        override fun toString() = "TypedFrom(..)"
    }

    /** Left the From field or pressed Enter. */
    data object EndedFrom : OnMail

    /** Take a sender out of the rule. */
    data class RemoveFrom(val address: Private) : OnMail {
        override fun toString() = "RemoveFrom(..)"
    }

    /** The new text in the subject field. */
    data class TypedSubject(val text: Private) : OnMail {
        override fun toString() = "TypedSubject(..)"
    }

    /** The end of these boxes was in sight. */
    data class SawEnd(val key: Long) : OnMail {
        override fun toString() = "SawEnd(..)"
    }

    /** The screen handled this navigation once. */
    data class Handled(val number: Long) : OnMail {
        override fun toString() = "Handled(..)"
    }
}

/**
 * The latest row or page of Mail, always with its finished words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class MailContent(
    /** Whether the row is shown, and its count if known. */
    val row: Row,
    /** The label and count as they appear on the row. */
    val rowWords: RowWords,
    /** The open page; absent for a visit of the row alone. */
    val page: Content?,
    /** The sentences for the open page, in the same row and button order. */
    val words: PageWords?,
    /** An action to take on Android, kept until the screen handles it. */
    val effect: Pair<Long, SideEffect>?,
) {
    override fun toString() = "MailContent(..)"
}

/**
 * What the core cannot open itself.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface SideEffect {
    /** Show these paragraphs on the help sheet. */
    data class Help(val paragraphs: kotlin.collections.List<Sentence>) : SideEffect {
        override fun toString() = "Help(..)"
    }

    /** Open the intended account in Gmail, or this URL in the browser. */
    data class Gmail(
        /** The account to select in the Gmail app. */
        val address: Private,
        /** The fixed-host browser fallback. */
        val url: Private,
    ) : SideEffect {
        override fun toString() = "Gmail(..)"
    }

    /** Open Sign-ins & keys, at the sign-in or at the place to connect Google. */
    data class SignIns(
        /** The paired computer on which the action belongs. */
        val computer: ComputerKey,
        /** The credential's id, or no id when connecting an account. */
        val credential: Private?,
    ) : SideEffect {
        override fun toString() = "SignIns(..)"
    }
}

/**
 * The original page, with only its private keys replaced by Android handles.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Content {
    /** The assigned addresses. */
    data class List(val list: io.cortexkit.alfonso.bridge.mail.List) : Content {
        override fun toString() = "List(..)"
    }

    /** Addresses that could be picked. */
    data class Pick(val pick: io.cortexkit.alfonso.bridge.mail.Pick) : Content {
        override fun toString() = "Pick(..)"
    }

    /** An address's rule. */
    data class Rule(val rule: io.cortexkit.alfonso.bridge.mail.Rule) : Content {
        override fun toString() = "Rule(..)"
    }

    /** The question before unassigning an address. */
    data class Unassign(val unassign: io.cortexkit.alfonso.bridge.mail.Unassign) : Content {
        override fun toString() = "Unassign(..)"
    }
}

/**
 * A control with the key that the screen can hand back.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Button(
    /** The handle, valid only while the original key still stands. */
    val key: Long,
    /** The look and purpose of the button. */
    val press: Press,
    /** Whether the button can be pressed. */
    val works: Boolean,
    /** Whether a press is under way. */
    val waits: Boolean,
    /** Whether the button shows the sign of the check. */
    val checks: Boolean,
) {
    override fun toString() = "Button(..)"
}

/**
 * What the Fonso has.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class List(
    /** Whose list it is. */
    val fonso: Fonso,
    /** How current the assignments are. */
    val reading: Reading,
    /** Which computers have confirmed the limit on wider access. */
    val limit: Limit,
    /** The assignments, or no rows before the first answer. */
    val rows: kotlin.collections.List<AssignedRow>?,
    /** What became of the most recent change. */
    val note: Note?,
    /** The maximum when there's no room for more addresses. */
    val full: Long?,
    /** Ask again what became of a change. */
    val checkAgain: Button?,
    /** Read the list again. */
    val tryAgain: Button?,
    /** Open the picker. */
    val assign: Button,
) {
    override fun toString() = "List(..)"
}

/**
 * One assigned address and its controls.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AssignedRow(
    /** The address and how it stands. */
    val assignment: Assignment,
    /** Open its rule. */
    val open: Button,
    /** Respond to the address's current problems. */
    val actions: kotlin.collections.List<Button>,
) {
    override fun toString() = "AssignedRow(..)"
}

/**
 * The list of addresses to pick from.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Pick(
    /** Who will receive the chosen address. */
    val fonso: Fonso,
    /** The search field's current text. */
    val query: Private,
    /** The rows that match that text. */
    val rows: kotlin.collections.List<PickRow>,
    /** Whether there are rows even without a match. */
    val hasAny: Boolean,
    /** More computers can still answer. */
    val isReading: Boolean,
    /** No computer has said where this Fonso lives. */
    val isHomeUnknown: Boolean,
    /** The computers that don't answer now. */
    val notAnswering: kotlin.collections.List<Computer>,
    /** The computers where Mail has to open first. */
    val mailClosed: kotlin.collections.List<Computer>,
    /** The computers that couldn't read their mailboxes without permission. */
    val notAllowed: kotlin.collections.List<Computer>,
    /** The computers that could not give all their addresses. */
    val incomplete: kotlin.collections.List<Computer>,
    /** Mail accounts that could not be told apart. */
    val twice: kotlin.collections.List<Twice>,
    /** Connect another account. */
    val connect: Button,
    /** Where another Apple Mail account can be added. */
    val addThere: Computer?,
) {
    override fun toString() = "Pick(..)"
}

/**
 * One address in the picker.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PickRow(
    /** The handle to hand back when picking the address. */
    val key: Long,
    /** The source and address being offered. */
    val mailbox: Mailbox,
    /** The account name, where needed to tell two mailboxes apart. */
    val account: Private?,
    /** Who has the address now. */
    val owner: Fonso?,
    /** Why the address cannot be assigned here. */
    val whyNot: WhyNot?,
) {
    override fun toString() = "PickRow(..)"
}

/**
 * The rule of an address, including the boxes and the person's current edits.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Rule(
    /** The Fonso receiving the mail. */
    val fonso: Fonso,
    /** The address the rule is for. */
    val mailbox: Mailbox,
    /** The revision of the assignment being edited. */
    val key: Revision?,
    /** The address is not yet assigned to this Fonso. */
    val isNew: Boolean,
    /** Why consent on this device would not count. */
    val notCounted: NotCounted?,
    /** Who would lose the address. */
    val movesFrom: Fonso?,
    /** What wider access would end. */
    val limit: AccessLimit?,
    /** What to hand back after the end of the boxes was in sight. */
    val boxes: Long?,
    /** The current assignment when it is not being edited. */
    val assignment: Assignment?,
    /** Which computers are still confirming the limit. */
    val confirmation: Limit,
    /** What can be done about the assignment's problems. */
    val actions: kotlin.collections.List<Button>,
    /** Whether the rule's fields can be edited now. */
    val edits: Boolean,
    /** The sender field and its chips. */
    val from: FromField?,
    /** The subject field. */
    val subject: SubjectField?,
    /** The fields that can be added. */
    val missing: kotlin.collections.List<Field>,
    /** The rule as it stands. */
    val rule: io.cortexkit.alfonso.bridge.mailrules.Rule,
    /** Where Mail needs to stay open. */
    val onlyWhileOpen: Computer?,
    /** Where else access would change. */
    val alsoOn: kotlin.collections.List<Computer>,
    /** The new rule admits more mail. */
    val isWider: Boolean,
    /** What is happening or has happened with the edit. */
    val note: Note?,
    /** Ask again for the outcome of a change. */
    val checkAgain: Button?,
    /** Open the explanation of which mail counts. */
    val whatCounts: Button,
    /** Assign, move or save the rule. */
    val main: Button?,
    /** Open the question that asks whether to unassign. */
    val unassign: Button?,
) {
    override fun toString() = "Rule(..)"
}

/**
 * The sheet that asks before unassigning an address.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Unassign(
    /** Who would lose the address. */
    val fonso: Fonso,
    /** The address to unassign. */
    val mailbox: Mailbox,
    /** Which computer would hear about the removal later. */
    val hearsLater: Computer?,
    /** Why consent on this device would not count. */
    val notCounted: NotCounted?,
    /** What is happening or has happened with the change. */
    val note: Note?,
    /** Ask again for the outcome of the change. */
    val checkAgain: Button?,
    /** Confirm removal. */
    val unassign: Button?,
    /** Leave the question without removing the assignment. */
    val cancel: Button,
) {
    override fun toString() = "Unassign(..)"
}
