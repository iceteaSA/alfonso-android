// Made by rust/phone-mirror from alfonso-rules/crates/phone-merge/src/ids.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/**
 * A computer's public key. This is what a computer *is*: it stays when the computer gets another name, and one that was
 * set up anew has a new key and is a new computer.
 */
@JvmInline
value class ComputerKey(val text: String)

/** A Fonso's id, the same on every computer. */
@JvmInline
value class FonsoId(val text: String)

/** A room's id, the same on every computer that lists the room. */
@JvmInline
value class RoomId(val text: String)

/**
 * A question's id. It stays the same when the question moves to another computer with its Fonso, so a half-written
 * answer is kept under it.
 */
@JvmInline
value class QuestionId(val text: String)

/**
 * An approval's id on **one** computer. Each computer counts its cards from 1, so it means nothing without the
 * computer; see [ApprovalKey].
 */
@JvmInline
value class ApprovalId(val text: String)

/**
 * What an approval is known by: its computer and its id there. Two computers' `el_1` are two cards.
 *
 * A notification names the computer that sent it, so a tap on it makes the key from these two parts. Never search the
 * list for the number alone: it may find the card of another computer.
 */
data class ApprovalKey(
    /** The computer that asks, and the only one that can take the answer. */
    val computer: ComputerKey,
    /** The card's id on that computer. */
    val id: ApprovalId,
)
