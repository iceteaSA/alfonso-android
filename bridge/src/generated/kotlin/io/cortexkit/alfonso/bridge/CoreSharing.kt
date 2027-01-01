// Made by rust/phone-mirror from rust/phone-core/src/sharing.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.outbox.FileId

/** To whom something is shared, as the rows of the sheet name them. */
sealed interface ShareTo {
    /** A Fonso, wherever it lives. */
    data class Fonso(val fonso: FonsoId) : ShareTo

    /** A room. */
    data class Room(
        /** The room. */
        val room: RoomId,
        /** The computer of its row. If another one serves the room by now, the post goes there. */
        val on: ComputerKey,
    ) : ShareTo
}

/**
 * What the other app has given, as Android names it.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Shared(
    /** `EXTRA_SUBJECT`: the title of a web page, most of the time. */
    val title: String?,
    /** Every text, in the order given. One that is only a web address becomes a link. */
    val texts: List<String>,
    /**
     * The files, by the ids with which [Kind.Stage] has told of them, in their order. **All of them,** so that a share
     * whose files are gone never goes as words alone.
     */
    val files: List<FileId>,
) {
    override fun toString() = "Shared(..)"
}

/**
 * The person has tapped "Send" in the sheet.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ToShare(
    /** The share. */
    val staged: Long,
    /** What the person has written to it. */
    val note: String,
    /** What the other app has given. */
    val given: Shared,
    /** To whom, one to eight, in the order in which they were chosen. */
    val to: List<ShareTo>,
) {
    override fun toString() = "ToShare(..)"
}

/** What stands in a share, the answer to [Kind.ReadStaged]. */
data class InShare(
    /**
     * Its files in their order, with the names under which they are sent. Empty for one that nobody has staged anything
     * for, that was thrown away, or that has lain here for more than a day.
     */
    val files: List<File>,
    /**
     * It was sent already, and [ShareFacts.sent] says what became of it. Nothing of it can be changed or sent again.
     */
    val wasSent: Boolean,
)

/** The content of [View.Share]. */
data class ShareFacts(
    /** The Fonsos that can be written to and fit the search, those to whom the person has last written first. */
    val fonsos: List<ShareFonso>,
    /** The same for the rooms. They take words only. */
    val rooms: List<ShareRoom>,
    /**
     * What became of the share that was sent from the sheet. `null` before that. It names its share, because a second
     * sheet can follow the first one without any other page between them.
     */
    val sent: SentShare?,
)

/** What became of a share. */
data class SentShare(
    /** The share. */
    val staged: Long,
    /** Each target, in the order in which they were chosen. */
    val to: List<Pair<ShareTo, Became>>,
)

/** What became of the message to one target. It's on the disk in any case. */
sealed interface Became {
    /** It's on its way. */
    data object Sending : Became

    /**
     * It waits, and goes by itself as soon as this computer can be reached. Also said when a computer hasn't answered
     * within three seconds, because nobody has to wait for a slow network.
     */
    data class Later(
        /** The computer. `null` while nobody knows where the Fonso is. */
        val computer: ComputerName?,
    ) : Became

    /** The computer has taken it. */
    data object Sent : Became

    /**
     * It was refused, or it can't go. It stands in the chat with its reason and its files, and never goes again by
     * itself.
     */
    data class Refused(
        /** The reason only: the person can act on it in the chat or room, not in this sheet. */
        val why: io.cortexkit.alfonso.bridge.sentences.Sentence?,
        /** A room that has ended can't take the post again. */
        val roomHasEnded: Boolean,
    ) : Became

    /** Nobody can find out whether it has arrived. */
    data object MayHaveArrived : Became

    /**
     * It isn't on the phone any more: it has arrived long ago, or the person has thrown it away in the chat. Only for a
     * share that was sent a while ago.
     */
    data object Gone : Became
}

/** A Fonso for Android's own share sheet. */
data class Shortcut(
    /** The Fonso. The sheet opens with it chosen. */
    val fonso: FonsoId,
    /** Its name. */
    val name: String,
    /** Its picture, for the icon. */
    val face: Face,
)
