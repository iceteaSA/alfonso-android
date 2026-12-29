// Made by rust/phone-mirror from rust/phone-core/src/permissions.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approval.NotHere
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
) {
    override fun toString() = "PermissionsFacts(..)"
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
