// Made by rust/phone-mirror from rust/phone-changes/src/ends.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

import io.cortexkit.alfonso.bridge.Json

/**
 * What was done.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Done {
    /** There is nothing more to say about it. */
    data object Plain : Done

    /** A reply was stopped, or it had ended already. */
    data class Stopped(
        /** It was still being written. */
        val wasRunning: Boolean,
    ) : Done {
        override fun toString() = "Stopped(..)"
    }

    /** The computer has a wish about a room. */
    data class Room(
        /** The room. For one that was just created, the id is new. */
        val room: String,
        /** Everybody in the room can see it. If not, the computer holds the wish and does it by itself. */
        val finished: Boolean,
    ) : Done {
        override fun toString() = "Room(..)"
    }

    /** A `VaultYes` is on the storage, and goes its way from there. What becomes of it is an `Action::Vault`. */
    data object Kept : Done

    /** A Fonso moves to another harness. How that goes on, only the move itself says. */
    data class Moves(
        /** The computer's id of the move, which names it from then on. */
        val switch: String,
    ) : Done {
        override fun toString() = "Moves(..)"
    }

    /** A command has run. */
    data class Ran(
        /** How far it is. */
        val how: RunState,
        /** The whole answer, with the facts to show. */
        val answer: Json,
    ) : Done {
        override fun toString() = "Ran(..)"
    }
}

/** How far a command is that has run. */
enum class RunState {
    /** It's finished. */
    Applied,

    /** It takes effect later, for example with the next message. */
    Scheduled,

    /** It works now. */
    Started,

    /** It was to stop things, and something may still be running. */
    StopIncomplete,
}
