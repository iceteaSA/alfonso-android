// Made by rust/phone-mirror from alfonso-rules/crates/chat-outbox/src/shown.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.outbox

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.programs.Program

/** A message as a page shows it. */
data class Message(
    /** Its id. */
    val id: MessageId,
    /**
     * The id under which the person has sent it. It stays when "Send again" or the way of its files gives the message
     * another one, so the page can tell that it's the same message.
     */
    val firstId: MessageId,
    /** Whom it's for. */
    val to: To,
    /**
     * The chat that has it or may have it, for a message that was [State.Taken] or has [State.Stopped] after that. Only
     * this one can be asked for it by its id: that another computer has never seen it proves nothing. `null` while it's
     * on its way, and for one that surely never left.
     */
    val wentTo: Address?,
    /**
     * The chat that has refused it, for a message that has [State.Stopped] because of that. What is missing, such as a
     * program, is missing on this computer, also when the Fonso lives on another one by now. `null` when nobody has
     * refused it, and for one that was refused before this was kept.
     */
    val refusedBy: Address?,
    /** The words. They can always be copied. */
    val text: String,
    /** Its files, in their order. */
    val files: List<FileId>,
    /** When it was written, in Unix milliseconds. */
    val written: Long,
    /** How it stands. */
    val state: State,
    /**
     * It still waits at its computer, and the person has asked for it back. It's not known yet whether that has worked,
     * and until then nothing else is offered. **Say only that it's being taken back.** It can go on after a start of
     * the app.
     */
    val takingBack: TakingBack?,
    /** What the person can do about it now. */
    val offers: Offers,
)

/** How a message stands. */
sealed interface State {
    /** It's on its way, or has waited for less than six seconds. */
    data object OnItsWay : State

    /** It waits. It stays like this while the app tries again by itself. */
    data class Waiting(
        /** What for. */
        val what: WaitsFor,
        /** Since when, in Unix milliseconds. */
        val since: Long,
        /**
         * An earlier try may have arrived. The computer recognizes the next one, so the Fonso gets the message once.
         */
        val mayHaveArrived: Boolean,
    ) : State

    /** The computer has it. The page takes the message away when the chat shows it. */
    data class Taken(
        /** What the computer itself says that the message waits for there. */
        val awaits: Awaits?,
    ) : State

    /** It doesn't go by itself any more. */
    data class Stopped(
        /** Why. */
        val why: Why,
        /** The computer's code for it, for the details. It's no text for a person. */
        val code: String?,
        /** Since when, in Unix milliseconds. */
        val since: Long,
    ) : State
}

/** What a message waits for. */
sealed interface WaitsFor {
    /** A session with this computer. */
    data class Computer(val computer: ComputerKey) : WaitsFor

    /** The service on this computer. The computer itself is there. */
    data class Service(val computer: ComputerKey) : WaitsFor

    /** This computer is being brought back from a backup, which can take hours, and takes messages when that's done. */
    data class Restore(val computer: ComputerKey) : WaitsFor

    /** The answer of this computer was lost, and it's asked again. */
    data class Answer(val computer: ComputerKey) : WaitsFor

    /** The app has to find out where the Fonso is. */
    data object Place : WaitsFor

    /** The end of the Fonso's move. */
    data object Move : WaitsFor

    /**
     * The Fonso lives on this computer now, and the message was written for another one. The app has to agree. It's
     * only asked for when the app said so at its start.
     */
    data class Agreement(val computer: ComputerKey) : WaitsFor

    /** The computer has refused it for now. */
    data class Refusal(
        /** Why. */
        val by: ForNow,
        /** When it goes again, if the computer has named a time. In Unix milliseconds. */
        val next: Long?,
        /**
         * Until when the app goes on trying, in Unix milliseconds. `null` when that isn't sure, because a try may have
         * arrived, and when it goes on until the [reason][ForNow] is over.
         */
        val until: Long?,
    ) : WaitsFor

    /** Its files are on their way to the computer. How far they are is known to whoever brings them. */
    data object Files : WaitsFor

    /** This device can't write at the moment, so the message can't leave. */
    data object Storage : WaitsFor
}

/**
 * Why a computer has refused a message for now.
 *
 * Mostly the app tries for ten minutes. Some reasons last until somebody does something, which can take hours, and ten
 * minutes of tries never help there: a locked vault, a chat that comes back from the backup, and most of what
 * [pauses][PausedBy] a reply. For those the app goes on until it's over.
 */
sealed interface ForNow {
    /** The Fonso's account is at its limit. */
    data object AccountLimit : ForNow

    /** No account could be chosen just now. */
    data object NoAccountNow : ForNow

    /** The Fonso's account is busy with other answers. */
    data object AccountBusy : ForNow

    /** Spending could not be checked before the message was taken. */
    data object SpendCheck : ForNow

    /** Something is wrong with the list of models. */
    data class ModelList(val modelList: io.cortexkit.alfonso.bridge.outbox.ModelList) : ForNow

    /** The computer's Credential Vault is locked or still starting, and without its key the chat can't be opened. */
    data object VaultNotOpen : ForNow

    /** The chat isn't back from the backup yet on this computer. */
    data class Restoring(
        /** What it waits for. */
        val reason: NotBack,
        /**
         * The folder that it worked in where the backup is from, when the computer names it. For [NotBack.NeedsFolder].
         */
        val path: String?,
    ) : ForNow

    /**
     * The Fonso's last reply is paused, and as long as it is, the chat takes no message. Another model or account of
     * the Fonso changes nothing about it: a paused reply keeps its own.
     */
    data class ReplyPaused(val by: PausedBy) : ForNow

    /** Something on the computer is starting or busy. */
    data object Busy : ForNow
}

/** What a chat waits for that isn't back from the backup yet. */
enum class NotBack {
    /**
     * It's being brought back, or waits for its turn. Also when the computer names no reason, or one that this version
     * doesn't know.
     */
    Underway,

    /** The person has to choose its folder on this computer. */
    NeedsFolder,

    /** The computer that the backup is from still uses it. */
    StillUsed,

    /** It couldn't be brought back yet, and the computer keeps trying. */
    Failing,

    /** It can be read here, but nobody on this computer answers for its account. */
    NeedsOwner,
}

/** What a paused reply waits for. */
sealed interface PausedBy {
    /**
     * The person has to sign in to the model's provider, or to replace a key that it has refused. The computer gives
     * the same cause for both, so words for it have to be true for both.
     */
    data object SignIn : PausedBy

    /** The account that it runs on is at its limit. */
    data object AccountLimit : PausedBy

    /** A spending limit holds it. */
    data object SpendLimit : PausedBy

    /** It waits for the runner to be able to check spending. */
    data object SpendCheck : PausedBy

    /** A tool waits for the person's yes. */
    data object HeldTool : PausedBy

    /** The program that runs the Fonso restarts. */
    data object Restart : PausedBy

    /** The computer's word for a cause that this version doesn't know, or none. */
    data class Other(val word: String?) : PausedBy
}

/** What is wrong with the list of models. */
enum class ModelList {
    /** It isn't trusted any more. */
    Withdrawn,

    /** It can't be checked at the moment. */
    Unchecked,

    /** It has been replaced by another one. */
    Replaced,

    /** The computer names a cause that this version doesn't know. */
    Other,
}

/** Why a message has stopped. */
sealed interface Why {
    /**
     * It may have arrived. It isn't sent again, not even by the person, unless its computer says that it has never seen
     * it.
     */
    data object MayHaveArrived : Why

    /** It was refused for now, for ten minutes or at its turn in the chat, or until a time that is too far away. */
    data class Refused(
        /** Why. */
        val by: ForNow,
        /** The time that the computer has named, if it's still to come. In Unix milliseconds. */
        val until: Long?,
    ) : Why

    /**
     * The person has taken it back with `Event::Edit` while it waited at its computer. It surely never reaches the
     * Fonso, and its words and files are still here.
     *
     * **Whoever draws the chat gives the same `Edit` once more, by itself:** as soon as the first one is answered with
     * `Answer::Done`, and also when a chat is opened that has a message like this. Only that puts the words into the
     * field. Minutes can lie between the two, and in them the field belongs to what the person writes by then: words
     * that came there unasked would be overwritten by the next letter.
     */
    data object TakenBack : Why

    /** It couldn't leave for seven days. */
    data object TooLong : Why

    /**
     * The Fonso is out of reach, or its new address didn't become known in time. Or a chat with a fixed address isn't
     * there any more.
     */
    data object Moved : Why

    /** Its computer isn't paired any more. */
    data object NotPaired : Why

    /** The chat isn't running. */
    data object ChatNotRunning : Why

    /** The Fonso is paused. */
    data object Paused : Why

    /** No account may be used for this Fonso. */
    data object NoAccount : Why

    /** An earlier spending check does not cover this key or cost. A new message id starts a new check. */
    data object SpendingPlacementChanged : Why

    /** Spending could not be checked, so the message was not delivered. */
    data object SpendCheckUnavailable : Why

    /**
     * The Fonso's program isn't on this computer, or the only copy of it doesn't run. The computer has recorded
     * nothing, so the same message goes through once the program is installed.
     */
    data class NoProgram(
        /**
         * The program by the computer's name for it, for example `claude-code`. Without it, it's the one that the chat
         * runs on.
         */
        val harness: Program?,
        /** There is a copy, and it's known not to work. */
        val isBroken: Boolean,
    ) : Why

    /**
     * The program is switched off in the computer's settings. Turning it back on, not installing it, makes retry
     * possible.
     */
    data class ProgramSwitchedOff(
        /** The computer's name for the program, if it named one. */
        val harness: Program?,
    ) : Why

    /**
     * The folder that the chat works in isn't there any more. The computer has recorded nothing, so the same message
     * goes through once the folder is back.
     */
    data class NoFolder(
        /**
         * The folder, when the refusal names it. A message that the computer had kept for a while comes back without
         * it.
         */
        val path: String?,
    ) : Why

    /**
     * The chat isn't back from the backup on this computer, and trying again by itself doesn't help. The computer has
     * recorded nothing, so the same message goes through once that is settled.
     */
    data class NotRestored(
        /** What the chat waits for. Mostly [NotBack.NeedsOwner]. */
        val reason: NotBack,
        /** The folder that it worked in where the backup is from, when the computer names it. */
        val path: String?,
    ) : Why

    /**
     * The messages of the chat are missing on this computer, and the backup doesn't hold them. That never changes by
     * itself.
     */
    data object NotBackedUp : Why

    /**
     * The Fonso was moving to another computer or another program for as long as its computer had kept the message. It
     * surely never reached the Fonso.
     */
    data object WasMoving : Why

    /**
     * The model that the Fonso is set to can't answer any more. The person can choose another one, and then send the
     * message again.
     */
    data class ModelGone(
        /** What has become of it. */
        val end: ModelEnd,
        /**
         * The provider's id, when the computer has named the model whole. The Fonso can be set to another one by now.
         */
        val provider: String?,
        /** The model's own id. It's there exactly when the provider's is. */
        val model: String?,
    ) : Why

    /**
     * It surely never reached the Fonso. This is the computer's word for the reason, for example `runner_unavailable`.
     * New words can come at any time.
     */
    data class NotDelivered(val reason: String?) : Why

    /** The Fonso's program has refused it for good. This is the computer's word for the cause. */
    data class HostRefused(val cause: String?) : Why

    /** The Fonso is archived. */
    data object Archived : Why

    /** The chat ends and takes nothing any more. */
    data class Released(
        /** When it's deleted, in Unix milliseconds. */
        val deletedAt: Long?,
    ) : Why

    /** This device may not send this to this Fonso or room. */
    data object NotAllowed : Why

    /** The Fonso's runner has refused it for good. */
    data object RunnerRefused : Why

    /**
     * A part of CortexKit has to check each message before the Fonso gets it, and couldn't. It surely never reached the
     * Fonso. The computer doesn't say which part it is or why, so don't say that it has stopped.
     */
    data object NotChecked : Why

    /** The computer can't take these words. */
    data object Invalid : Why

    /** It's too large. */
    data object TooLarge : Why

    /** Its JSON request was too long for the computer. */
    data class RequestTooLong(val size: io.cortexkit.alfonso.bridge.outbox.RequestTooLong) : Why

    /** Another message has gone under this id. */
    data object IdConflict : Why

    /** It was refused because of its files. */
    data object Files : Why

    /** One of its files can't go, or all of them together can't. */
    data class File(val why: FileTrouble) : Why

    /** The room has ended. */
    data object RoomEnded : Why

    /** The person isn't in the room any more. */
    data object NotInRoom : Why

    /** The computer has refused it with a code that this version doesn't know. */
    data object Unknown : Why
}

/** Why the model of a Fonso can't answer any more. */
enum class ModelEnd {
    /** No key or sign-in is left that it could run on. */
    NotSignedIn,

    /** The model itself is gone, for example because its provider has retired it. */
    Unknown,
}

/** Why a message has stopped because of a file. */
sealed interface FileTrouble {
    /** The computer takes no file of this size. */
    data class TooLarge(
        /** The largest that it takes, in bytes. */
        val limit: Long?,
    ) : FileTrouble

    /** The computer has too little space. */
    data object NoSpace : FileTrouble

    /** The Fonso's model can't take a file of this type, and the chat has no project to put it in. */
    data object NotTaken : FileTrouble

    /** It arrived with other bytes, again and again. */
    data object Damaged : FileTrouble

    /** The computer didn't have the finished uploads any more when the message came, again and again. */
    data object Lost : FileTrouble

    /** The computer's owner has to allow it first that files are written into the project's folder. */
    data object NotPermitted : FileTrouble

    /** The chat's project has another folder now. */
    data object FolderChanged : FileTrouble

    /** The computer doesn't write into the project's folder, because the folder isn't safe. */
    data object FolderUnsafe : FileTrouble

    /** It can't be read on this device any more. */
    data object NotOnThisDevice : FileTrouble

    /** The message has more files than the chat takes. */
    data object TooMany : FileTrouble

    /** The files are too large together. */
    data class TooLargeTogether(
        /** How much they may have together, in bytes. */
        val limit: Long?,
    ) : FileTrouble
}

/** What the person wants with a message that they take back from its computer. */
enum class TakingBack {
    /** Its words and files, by `Event::Edit`. */
    Edit,

    /** That it ends, by `Event::Delete`. */
    Delete,

    /**
     * That its words go again as a new message of this device, by `Event::TakeOver`. Only for one that another device
     * has sent.
     */
    SendAgain,
}

/** What the person can do about a message now. A command that isn't offered is answered with `Answer::NotNow`. */
data class Offers(
    /** `Event::TryNow`. Behind another message it tries that one. */
    val tryNow: Boolean,
    /** `Event::SendAgain`. */
    val sendAgain: Boolean,
    /** `Event::Edit`. */
    val edit: Boolean,
    /** `Event::Delete`. */
    val delete: Boolean,
    /** `Event::Agree`. */
    val agree: Boolean,
)
