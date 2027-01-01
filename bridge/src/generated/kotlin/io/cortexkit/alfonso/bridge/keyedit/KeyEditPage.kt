// Made by rust/phone-mirror from alfonso-rules/crates/key-edit/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.keyedit

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** What a website field needs. */
sealed interface FieldTrouble {
    /** There is no address in the field. */
    data object Empty : FieldTrouble

    /** This address is a duplicate or cannot be used. */
    data class Address(val addressTrouble: AddressTrouble) : FieldTrouble
}

/**
 * One plain website field.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Field(
    /** The text in the field, including the path if there is one. */
    val text: String,
    /** The problem below this field, if any. */
    val trouble: FieldTrouble?,
) {
    override fun toString() = "Field(..)"
}

/**
 * A permission that allows less than this key does.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Coverage(
    /** The permission id from the list. */
    val permission: String,
    /** The websites that are still covered; empty means none. */
    val websites: List<String>,
) {
    override fun toString() = "Coverage(..)"
}

/** The last attempt at saving this part. */
enum class Said {
    /** Nothing attempted yet. */
    None,

    /** It was saved. No notice is needed. */
    Done,

    /** The vault reports a change; the draft stayed if there was one. */
    Changed,

    /** The list no longer shows this key. */
    Missing,

    /** The person said no; no red line is needed. */
    Declined,

    /** The question was not answered. */
    NotAnswered,

    /** The vault refused; this attempt made no change. */
    Refused,

    /** It did not reach the vault. */
    NotReached,

    /** It might have been saved. */
    Unclear,

    /** The page closed without knowing whether a save succeeded. */
    LeftUnclear,
}

/**
 * The state and words of a save button, kept separately for each part.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Button(
    /** Why the button cannot be pressed now, or `null` when it can. */
    val blocked: Blocked?,
    /** It has been pressed, and the request or the reading that follows a refusal is still out. */
    val underWay: Boolean,
    /** What came of the last attempt. */
    val lastTry: Said,
    /** A sentence about the disabled button, when one is useful. */
    val why: Sentence?,
    /** One or more lines about the last attempt. No line for success or a decline. */
    val lines: List<Sentence>,
) {
    override fun toString() = "Button(..)"
}

/**
 * Shared labels for the list card and the edit page.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Labels(
    /** The button on the saved key card that opens this page. */
    val edit: Sentence,
    /** The websites heading. */
    val websites: Sentence,
    /** The heading above the saved value: “Key”, or “Password” for a login. */
    val key: Sentence,
    /** Add a website field. */
    val add: Sentence,
    /** Remove one website field. */
    val remove: Sentence,
    /** Leave without changing this part. */
    val cancel: Sentence,
    /** Save the websites. */
    val saveWebsites: Sentence,
    /** Open the replacement field. */
    val replace: Sentence,
    /** Save the replacement value: “Replace key”, or “Replace password” for a login. */
    val replaceKey: Sentence,
    /** The old value is already saved. */
    val saved: Sentence,
    /** The old value is never shown. */
    val neverShown: Sentence,
    /** The title of the list beside a draft when the saved sites moved underneath it. */
    val currentWebsites: Sentence,
) {
    override fun toString() = "Labels(..)"
}

/**
 * The page and the information the app can also show on the list card.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Page(
    /** The kind of the saved key, if readable. */
    val kind: Kind?,
    /** The edit-page title, including the saved key's name. */
    val title: Sentence,
    /** Labels that do not depend on the current draft. */
    val labels: Labels,
    /** Whether to offer Edit on the list card. */
    val offerEdit: Boolean,
    /** Whether to offer Replace on this page. */
    val offerReplace: Boolean,
    /** The website fields, in display order. */
    val websites: List<Field>,
    /** Whether Add a website is enabled. */
    val canAdd: Boolean,
    /** Whether to show Remove by the fields. Never for the last field. */
    val canRemove: Boolean,
    /** Whether the editable fields and cancel buttons can be used. */
    val canType: Boolean,
    /** The current saved websites to show beside a draft when they differ from its starting point. */
    val currentWebsites: List<String>?,
    /** Effects of adding or removing sites, and the warning for a long question. */
    val websiteHints: List<Sentence>,
    /** How to draw and enable Save websites. */
    val saveWebsites: Button,
    /** Whether the replacement field is open. */
    val replaceOpen: Boolean,
    /** The heading of that field, “New key” or “New password”. */
    val newValue: Sentence,
    /** The title of the replacement sheet, with the saved key's name. */
    val replaceTitle: Sentence,
    /** Where the new value will be used. */
    val replacementGoes: Sentence,
    /** Which permissions and automations stay, if any. */
    val replacementKeeps: Sentence?,
    /** What is wrong with the new key, if anything. */
    val keyProblem: Sentence?,
    /** How to draw and enable `labels.replace_key`. */
    val replaceKey: Button,
    /** The list line for a key waiting for a replacement. */
    val awaits: Sentence?,
    /** The list line for computers that still have the older key. */
    val behind: Sentence?,
    /** Permission lines when a permission only covers part of the key's websites. */
    val coverage: List<Coverage>,
    /** This key no longer appears in the list, if the vault's list proved it. */
    val missing: Sentence?,
    /** The whole page has ended. */
    val closed: Boolean,
) {
    override fun toString() = "Page(..)"
}
