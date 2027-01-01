// Made by rust/phone-mirror from rust/phone-alerts/src/target.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.alerts

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId

/**
 * What a tap on a notification opens. All of it comes from a sealed text, or from this app itself.
 *
 * Look for the thing on the computer that has sent it. Only a question and a Fonso's message may be found on another
 * one, because they move with their Fonso.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Target {
    /** A question or a form. */
    data class Question(
        /** The computer that has sent it. */
        val computer: ComputerKey,
        /** Its id. */
        val id: QuestionId,
    ) : Target {
        override fun toString() = "Question(..)"
    }

    /** An approval. */
    data class Approval(
        /** The only computer that can take the answer. */
        val computer: ComputerKey,
        /** The card on that computer. */
        val id: ApprovalId,
        /** How often the card was opened again. 0 at first. */
        val round: Long,
    ) : Target {
        override fun toString() = "Approval(..)"
    }

    /** A review. */
    data class Review(
        /** The computer that has it. */
        val computer: ComputerKey,
        /** Its id. */
        val id: String,
    ) : Target {
        override fun toString() = "Review(..)"
    }

    /** A room at one of its posts. */
    data class Room(
        /** The computer that has sent it. */
        val computer: ComputerKey,
        /** The room. */
        val id: RoomId,
        /** The number of the post. */
        val post: Long,
    ) : Target {
        override fun toString() = "Room(..)"
    }

    /** A Fonso's chat at one message. */
    data class Message(
        /** The computer that has sent it. */
        val computer: ComputerKey,
        /** The Fonso. */
        val fonso: FonsoId,
        /** The chat, as its program there calls it. */
        val chat: String,
        /** The message in the chat. */
        val call: String,
        /**
         * When the computer sent it, from the authenticated notification payload. The chat can tell whether a missing
         * message is still coming.
         */
        val eventAtMs: Long,
        /** The part of the computer that runs the chat. */
        val runner: String,
        /** The program that the Fonso works in. */
        val harness: String,
    ) : Target {
        override fun toString() = "Message(..)"
    }

    /** A Fonso's chat where it was, wherever the Fonso is now. A message to it has stopped there. */
    data class Chat(
        /** The Fonso. */
        val fonso: FonsoId,
    ) : Target {
        override fun toString() = "Chat(..)"
    }

    /** No page, only the prompt for "Verify it's you", and only while this computer still asks for the same. */
    data class Confirmation(
        /** The computer that asks. */
        val computer: ComputerKey,
        /** What it calls the request. */
        val reference: String,
        /** Until when. */
        val expiresAt: Long,
    ) : Target {
        override fun toString() = "Confirmation(..)"
    }

    /** A notice. */
    data class Notice(
        /** The only computer that has it. Two computers can have the same number for two of them. */
        val computer: ComputerKey,
        /** Its number there. */
        val id: Long,
    ) : Target {
        override fun toString() = "Notice(..)"
    }

    /** The bell at its notices. An alert that sums up several of them leads there. */
    data object Notices : Target

    /**
     * The bell. It's for everything of which nobody can say what it is or which computer has sent it. **The alerts
     * about notices that an earlier version of the app has shown lead here as well.**
     */
    data object Bell : Target

    /** The page of the account. */
    data object Account : Target

    /** The computers that other devices have added: the card if there's one, otherwise the bell. */
    data object Additions : Target
}

/**
 * A random number that stands for a [Target]. It's all that a notification carries, because any app on the phone can
 * start a page of this one with whatever it likes.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Ticket(val text: String) {
    override fun toString() = "Ticket(..)"
}
