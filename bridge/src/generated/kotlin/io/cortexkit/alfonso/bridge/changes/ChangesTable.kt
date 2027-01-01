// Made by rust/phone-mirror from rust/phone-changes/src/table.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

/** A kind of tap, without what it holds. */
enum class Kind {
    /** Answers a question: with one answer, or with the answers of a form. */
    Answer,

    /** Asks the Fonso something about its question, which stays open. */
    Clarify,

    /** Puts a question aside for later, or takes that back. */
    KeepForLater,

    /** Closes a question without an answer. */
    Dismiss,

    /** Answers an approval, with a yes or a no. */
    Approve,

    /** Stops the reply that a Fonso is writing. */
    Stop,

    /** Turns on do not disturb, or puts a Fonso to sleep. */
    SetDnd,

    /** Turns off do not disturb, or wakes a Fonso. */
    ClearDnd,

    /** Creates a room. */
    CreateRoom,

    /** Invites a Fonso into a room. */
    Invite,

    /** Removes a Fonso from a room. */
    Remove,

    /** Leaves a room. */
    Leave,

    /** Ends a room for everybody. It can still be read. */
    EndRoom,

    /** Agrees to a post in a room. */
    AgreeToPost,

    /** Runs a command in a chat. */
    RunCommand,

    /** Lets notices through again that were muted. */
    Unmute,

    /** Ends a permission. */
    Revoke,

    /** Uses a saved reset of a subscription. */
    UseSavedReset,

    /** Has a Fonso take over the plan that waits for it. */
    ApplyPlan,

    /** Moves a Fonso to another harness. */
    StartMove,

    /** Stops the move of a Fonso to another harness. */
    StopMove,

    /** Changes something for a feature of the app, which this crate doesn't know. */
    OfAFeature,

    /** Publishes signed permission records without starting another approval. */
    PublishPermission,

    /** Opens a closed question again. */
    OpenAgain,

    /** Opens a closed question again and parks it, in one change. */
    ParkClosed,
}

/**
 * What the person has tapped.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Tap {
    /** Answers a question: with one answer, or with the answers of a form. */
    data class Answer(val answerQuestion: AnswerQuestion) : Tap {
        override fun toString() = "Answer(..)"
    }

    /** Asks the Fonso something about its question, which stays open. */
    data class Clarify(val clarify: io.cortexkit.alfonso.bridge.changes.Clarify) : Tap {
        override fun toString() = "Clarify(..)"
    }

    /** Puts a question aside for later, or takes that back. */
    data class KeepForLater(val keepForLater: io.cortexkit.alfonso.bridge.changes.KeepForLater) : Tap {
        override fun toString() = "KeepForLater(..)"
    }

    /** Closes a question without an answer. */
    data class Dismiss(val dismiss: io.cortexkit.alfonso.bridge.changes.Dismiss) : Tap {
        override fun toString() = "Dismiss(..)"
    }

    /** Answers an approval, with a yes or a no. */
    data class Approve(val approve: io.cortexkit.alfonso.bridge.changes.Approve) : Tap {
        override fun toString() = "Approve(..)"
    }

    /** Stops the reply that a Fonso is writing. */
    data class Stop(val stop: io.cortexkit.alfonso.bridge.changes.Stop) : Tap {
        override fun toString() = "Stop(..)"
    }

    /** Turns on do not disturb, or puts a Fonso to sleep. */
    data class SetDnd(val setDnd: io.cortexkit.alfonso.bridge.changes.SetDnd) : Tap {
        override fun toString() = "SetDnd(..)"
    }

    /** Turns off do not disturb, or wakes a Fonso. */
    data class ClearDnd(val clearDnd: io.cortexkit.alfonso.bridge.changes.ClearDnd) : Tap {
        override fun toString() = "ClearDnd(..)"
    }

    /** Creates a room. */
    data class CreateRoom(val createRoom: io.cortexkit.alfonso.bridge.changes.CreateRoom) : Tap {
        override fun toString() = "CreateRoom(..)"
    }

    /** Invites a Fonso into a room. */
    data class Invite(val invite: io.cortexkit.alfonso.bridge.changes.Invite) : Tap {
        override fun toString() = "Invite(..)"
    }

    /** Removes a Fonso from a room. */
    data class Remove(val remove: io.cortexkit.alfonso.bridge.changes.Remove) : Tap {
        override fun toString() = "Remove(..)"
    }

    /** Leaves a room. */
    data class Leave(val leave: io.cortexkit.alfonso.bridge.changes.Leave) : Tap {
        override fun toString() = "Leave(..)"
    }

    /** Ends a room for everybody. It can still be read. */
    data class EndRoom(val endRoom: io.cortexkit.alfonso.bridge.changes.EndRoom) : Tap {
        override fun toString() = "EndRoom(..)"
    }

    /** Agrees to a post in a room. */
    data class AgreeToPost(val agreeToPost: io.cortexkit.alfonso.bridge.changes.AgreeToPost) : Tap {
        override fun toString() = "AgreeToPost(..)"
    }

    /** Runs a command in a chat. */
    data class RunCommand(val runCommand: io.cortexkit.alfonso.bridge.changes.RunCommand) : Tap {
        override fun toString() = "RunCommand(..)"
    }

    /** Lets notices through again that were muted. */
    data class Unmute(val unmute: io.cortexkit.alfonso.bridge.changes.Unmute) : Tap {
        override fun toString() = "Unmute(..)"
    }

    /** Ends a permission. */
    data class Revoke(val revoke: io.cortexkit.alfonso.bridge.changes.Revoke) : Tap {
        override fun toString() = "Revoke(..)"
    }
}
