// Made by rust/phone-mirror from rust/phone-core/src/permissions.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.causes.Paragraph
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Found
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Page
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.permissions.Said

/**
 * The form in which the page of the permissions is shown. Only this one is made.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface PermissionsForm {
    /** Who has something. */
    data object Holders : PermissionsForm

    /** What one holder may do. It can be opened for each Fonso, also for one that has nothing. */
    data class Holder(val holder: HolderKey) : PermissionsForm {
        override fun toString() = "Holder(..)"
    }

    /** The search, with the whole text of its field. */
    data class Search(val text: String) : PermissionsForm {
        override fun toString() = "Search(..)"
    }

    /**
     * Only the question before one row is removed, which another page has named. It's a sheet over that page. **When
     * [PermissionsFacts.asking] is `null`, the sheet closes by itself:** the answer is on its way, or there's nothing
     * to ask any more, and the page below says what became of it.
     */
    data class Removal(
        /** The computer that has the row. */
        val computer: ComputerKey,
        /** The module that keeps it. */
        val module: String,
        /** Its id there. */
        val id: String,
    ) : PermissionsForm {
        override fun toString() = "Removal(..)"
    }
}

/**
 * What the person does on the page of the permissions.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnPermissions {
    /** They look at it in another form. For the search after each letter. Nothing is read for it. */
    data class Look(val form: PermissionsForm) : OnPermissions {
        override fun toString() = "Look(..)"
    }

    /** "Revoke" or "Allow again" on a row. Nothing changes yet: [PermissionsFacts.asking] leads to the question. */
    data class Press(val row: RowKey) : OnPermissions {
        override fun toString() = "Press(..)"
    }

    /** "Confirm…" at this computer of a row, with the same way on. */
    data class PressConfirm(val row: RowKey, val computer: ComputerKey) : OnPermissions {
        override fun toString() = "PressConfirm(..)"
    }

    /** "Confirm all…" at this computer above the rows of a holder. */
    data class PressConfirmAll(val holder: HolderKey, val computer: ComputerKey) : OnPermissions {
        override fun toString() = "PressConfirmAll(..)"
    }

    /** "Try again" in the place of a question that came to nothing. */
    data object Again : OnPermissions

    /**
     * They have said yes to this question: on this one of its computers, or with `null` on several, as far as the
     * question offers that.
     */
    data class Confirm(
        val question: io.cortexkit.alfonso.bridge.permissions.QuestionId,
        val computer: ComputerKey?,
    ) : OnPermissions {
        override fun toString() = "Confirm(..)"
    }

    /**
     * They have said yes to this [Sheet][io.cortexkit.alfonso.bridge.permissions.Sheet], and Android asks who they are.
     * Nothing happens as long as [PermissionsFacts.cannotSign] has a reason.
     */
    data class Sign(val question: io.cortexkit.alfonso.bridge.permissions.QuestionId) : OnPermissions {
        override fun toString() = "Sign(..)"
    }

    /** They have closed the question, or what stands in its place. */
    data object Dismiss : OnPermissions

    /** They have read this [sentence of a module][Said] and put it away. */
    data class PutAway(val said: Long) : OnPermissions {
        override fun toString() = "PutAway(..)"
    }

    /** They dismissed the restored permissions notice that showed this number. */
    data class DismissWentBack(val computer: ComputerKey, val number: Long) : OnPermissions {
        override fun toString() = "DismissWentBack(..)"
    }
}

/**
 * The content of [View.Permissions]. Always whole.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PermissionsFacts(
    /** The page in the form that the person looks at. */
    val shown: PermissionsShown,
    /** What the app says on it, in the person's language. */
    val words: PermissionsWords,
    /**
     * Where the question before a permission or a refusal is removed stands, over whichever form. `null` when nothing
     * is asked.
     */
    val asking: Asking?,
    /**
     * Why this phone can't sign what stands in [Asking.Sign][io.cortexkit.alfonso.bridge.permissions.Asking.Sign] at
     * the moment, with the same sentences as on a signed card. Then the sheet has no button. `null` when it can, and
     * when nothing is to be signed.
     */
    val cannotSign: NotHere?,
    /**
     * Why some of this is so, where a computer has said it. Only what has a reason is here, and each at most once. **A
     * reason explains and decides nothing:** what is allowed, and what can be done, stands in the other members alone.
     */
    val troubles: List<PermissionTrouble>,
    /**
     * The words above the permissions that end with another one on this page, once for each such [parent][Row.parent].
     */
    val headings: List<LinkedHeading>,
    /**
     * What a yes to the question in [PermissionsFacts.asking] ends beside what it's about. `null` when that's nothing.
     * **It only says so:** the computer does it by itself, and nothing more is sent for it.
     */
    val alsoEnds: AlsoEnds?,
    /** What could not be read on computers where the displayed sheet lifts a refusal. */
    val warnings: List<PermissionWarning>,
) {
    override fun toString() = "PermissionsFacts(..)"
}

/**
 * Words to read before lifting a refusal, separate from what is signed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PermissionWarning(
    /** What the phone has not been able to read. */
    val heading: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** Further explanation when the shared words have one. */
    val text: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** The computers' own explanations of why, translated where possible. */
    val reasons: List<Trouble>,
) {
    override fun toString() = "PermissionWarning(..)"
}

/**
 * The words between a permission and those that end with it.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class LinkedHeading(
    /** The permission that the others stand below. */
    val parent: RowKey,
    /** What stands above the first of them. */
    val heading: io.cortexkit.alfonso.bridge.sentences.Sentence,
) {
    override fun toString() = "LinkedHeading(..)"
}

/**
 * The other permissions that a yes to a question ends.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AlsoEnds(
    /** The question that they belong to. Beside another one they mustn't be shown. */
    val question: io.cortexkit.alfonso.bridge.permissions.QuestionId,
    /** What stands above them. */
    val heading: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** For each of the [choices][Question.choices] of the question, in the same order. */
    val choices: List<EndsWithChoice>,
) {
    override fun toString() = "AlsoEnds(..)"
}

/**
 * What ends with one choice of a question.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class EndsWithChoice(
    /** Each of these permissions, in the order of the page. Empty if this choice ends none. */
    val ends: List<AlsoEnding>,
) {
    override fun toString() = "EndsWithChoice(..)"
}

/**
 * A permission that ends with a choice.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AlsoEnding(
    /** What it allows. */
    val words: AlsoEndingWords,
    /** The computers on which it ends. `null` when it ends wherever the choice reaches. */
    val places: io.cortexkit.alfonso.bridge.sentences.Sentence?,
) {
    override fun toString() = "AlsoEnding(..)"
}

/**
 * Who has written what a permission allows.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface AlsoEndingWords {
    /** The app, in the person's language: a whole rule about mail. */
    data class Ours(
        /** All of its lines. */
        val paragraphs: List<Paragraph>,
    ) : AlsoEndingWords {
        override fun toString() = "Ours(..)"
    }

    /** The computer. It's shown as it is, and nobody knows its language. */
    data class AsWritten(
        /** Its words. */
        val text: String,
    ) : AlsoEndingWords {
        override fun toString() = "AsWritten(..)"
    }
}

/**
 * A reason that a computer gave.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PermissionTrouble(
    /** What it's about. */
    val about: AboutPermission,
    /**
     * The reason. **It stands below the words about the same thing,** because they say what happened. Where it has no
     * [Trouble.code][io.cortexkit.alfonso.bridge.causes.Trouble.code], it takes the place of a sentence of the module,
     * and of a general one in the place of a question.
     */
    val trouble: Trouble,
) {
    override fun toString() = "PermissionTrouble(..)"
}

/**
 * What a reason is about. It's always on the same page.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface AboutPermission {
    /** The note that this computer is [silent][Note.Silent], or [doesn't show][Note.NotAllowed] its permissions. */
    data class List(
        /** The computer. */
        val computer: ComputerKey,
    ) : AboutPermission {
        override fun toString() = "List(..)"
    }

    /** The note that this module of the computer is [off][Note.ModuleOff], or [couldn't be read][Note.ModuleUnread]. */
    data class Module(
        /** The computer. */
        val computer: ComputerKey,
        /** The id of the module. */
        val module: String,
    ) : AboutPermission {
        override fun toString() = "Module(..)"
    }

    /** What became of ending this permission on this computer. */
    data class Place(
        /** The permission. */
        val row: RowKey,
        /** The computer. */
        val computer: ComputerKey,
    ) : AboutPermission {
        override fun toString() = "Place(..)"
    }

    /** What a [module said][Said] after a revoke. */
    data class Said(
        /** Which of them. */
        val id: Long,
    ) : AboutPermission {
        override fun toString() = "Said(..)"
    }

    /** What stands in the place of the [question][PermissionsFacts.asking], because it can't be asked. */
    data object Question : AboutPermission
}

/**
 * One form of the page.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface PermissionsShown {
    /** For [PermissionsForm.Holders]. */
    data class Holders(val page: Page) : PermissionsShown {
        override fun toString() = "Holders(..)"
    }

    /** For [PermissionsForm.Holder]. */
    data class Holder(val page: HolderPage) : PermissionsShown {
        override fun toString() = "Holder(..)"
    }

    /** For [PermissionsForm.Search]. */
    data class Search(val found: PermissionsFound) : PermissionsShown {
        override fun toString() = "Search(..)"
    }

    /** For [PermissionsForm.Removal]: nothing beside [PermissionsFacts.asking]. */
    data object Question : PermissionsShown
}

/**
 * What a search has found, with what isn't known: without that, an empty result would say too much.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PermissionsFound(
    /** The text that it's for. */
    val text: String,
    /** What was found. */
    val found: List<Found>,
    /** As in [Page.checkedAt][io.cortexkit.alfonso.bridge.permissions.Page.checkedAt]. */
    val checkedAt: Long?,
    /** As in [Page.notes][io.cortexkit.alfonso.bridge.permissions.Page.notes]. */
    val notes: List<Note>,
    /** As in [Page.said][io.cortexkit.alfonso.bridge.permissions.Page.said]. */
    val said: List<Said>,
) {
    override fun toString() = "PermissionsFound(..)"
}
