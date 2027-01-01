// Made by rust/phone-mirror from rust/phone-core/src/voicing/places.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.notes.Document

/** A field in which a person writes something that isn't sent yet, as a screen names it. */
sealed interface WritingField {
    /** A message to a Fonso or a room. */
    data class Message(val field: Field) : WritingField

    /** A field on the page of a question. */
    data class Question(val question: QuestionId, val field: io.cortexkit.alfonso.bridge.question.Field) : WritingField

    /** A field of a note or an answer on a document. */
    data class Note(val document: Document, val field: io.cortexkit.alfonso.bridge.notes.Field) : WritingField

    /** A named field on a form whose identity survives an Android restart. */
    data class Feature(
        /** The feature that owns the form. */
        val feature: String,
        /** The identity of this form in its restored state. */
        val form: String,
        /** The field's name within the form. */
        val name: String,
    ) : WritingField
}
