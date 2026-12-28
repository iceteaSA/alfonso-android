// Made by rust/phone-mirror from rust/phone-bytes/src/shown.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.display.Piece
import io.cortexkit.alfonso.bridge.question.NoPhoto
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.words.Styled

/** Whether more photos can stand beside a field. */
sealed interface CanAdd {
    /** So many more. */
    data class More(val count: Long) : CanAdd

    /** None, for this reason. */
    data class No(val why: NoPhoto) : CanAdd
}

/** The kind that a project had when its computer last said it. */
sealed interface LastKind {
    /** It had none. */
    data object NoKind : LastKind

    /** This one. */
    data class Is(val kind: io.cortexkit.alfonso.bridge.project.Kind) : LastKind
}

/** A computer that doesn't have a saved key yet, because CortexKit there is too old. */
sealed interface WaitingOn {
    /** One that isn't paired with this phone. */
    data object NotPaired : WaitingOn

    /** This one. */
    data class Computer(val at: At) : WaitingOn
}

/**
 * What the person has typed into a sealed field, whole, in UTF-8. Whoever has made the bytes wipes them once the
 * command is given.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class TypedSecret(val bytes: Bytes) {
    override fun toString() = "TypedSecret(..)"
}

/**
 * Bytes of which nothing may stay in memory: a whole file, or what a passkey has given. Whoever is done with them wipes
 * them.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class WipedBytes(val bytes: Bytes) {
    override fun toString() = "WipedBytes(..)"
}

/**
 * The form of a hire, to be given to Android's saved state as it is. It holds the person's words.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class SavedForm(val bytes: Bytes) {
    override fun toString() = "SavedForm(..)"
}

/**
 * The 24 recovery words in their order, in UTF-8, with one space between two of them. They're bytes and no texts,
 * because a text can't be wiped. **Whoever has drawn them wipes them when their page goes.**
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class RecoveryWords(val bytes: Bytes) {
    override fun toString() = "RecoveryWords(..)"
}

/** A row of a table on a card of the chat. */
data class CardRow(
    /** As many as the table has columns. */
    val cells: List<CardCell>,
)

/** A cell of such a row. */
data class CardCell(
    /** What stands in it, one behind the other. */
    val pieces: List<Piece>,
)

/** The colors of one line of code. */
data class LineColors(
    /** What lies over it. The places are those in the line. */
    val styles: List<Styled>,
)

/** A place in a list that may have no app sentence. A row is retained even when its sentence isn't there. */
data class ApprovalSentenceSlot(
    /** What an approval says at this place, when it has something to say. */
    val sentence: io.cortexkit.alfonso.bridge.sentences.Sentence?,
)
