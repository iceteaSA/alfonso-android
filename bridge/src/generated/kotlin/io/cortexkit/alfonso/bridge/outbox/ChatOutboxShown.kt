// Made by rust/phone-mirror from alfonso-rules/crates/chat-outbox/src/shown.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.outbox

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
}
