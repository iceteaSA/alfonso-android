// Made by rust/phone-mirror from rust/phone-secrets/src/editing.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.secrets

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The page of one saved key. */
data class EditPage(
    /** What the person has in front of them. It goes back with everything that they do. */
    val seen: SeenEdit,
    /** The computer whose vault keeps the key. */
    val computer: At,
    /** The websites of the [page][EditPage.page], each in its field. */
    val fields: List<WebsiteField>,
    /** Something stands in the field for the new value. */
    val isFilled: Boolean,
    /** Closing the page would throw away something that the person has typed. */
    val hasTyped: Boolean,
    /** What the shared rules say. */
    val page: io.cortexkit.alfonso.bridge.keyedit.Page,
)

/** Which state of which page something is about. */
@ConsistentCopyVisibility
data class SeenEdit internal constructor(
    /** The page. */
    val sheet: SheetId,
    /** Counts what has changed on it without the person. A "Save" on an earlier state does nothing. */
    val state: Long,
)

/** One website of a key, as it can be changed. */
data class WebsiteField(
    /** For what the person does in it. */
    val id: FieldId,
    /** What stands in it, with the path if there's one. */
    val text: String,
    /** What is wrong with it. */
    val problem: Sentence?,
)

/**
 * One of the website fields of the open page. It keeps its number while others come and go, and one whose text became
 * another without the person is a new field. What's done in a field that isn't there any more goes nowhere.
 */
@JvmInline
value class FieldId internal constructor(val number: Long)

/** What the person does on the page. What stands in the sealed field comes in another way. */
sealed interface OnEdit {
    /** This stands in this website field now. */
    data class Website(val field: FieldId, val text: String) : OnEdit

    /** They have left it. */
    data class Left(val field: FieldId) : OnEdit

    /** They want one more. */
    data object Add : OnEdit

    /** They remove this one. */
    data class Remove(val field: FieldId) : OnEdit

    /** They want the websites back as they are saved. */
    data object CancelWebsites : OnEdit

    /** They want to replace the key. */
    data object Replace : OnEdit

    /** They don't any more. */
    data object CancelReplace : OnEdit

    /** They tap "Save websites". */
    data object SaveWebsites : OnEdit

    /** They tap "Replace key". */
    data object ReplaceKey : OnEdit
}
