// Made by rust/phone-mirror from rust/phone-views/src/room.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.causes.MessageStanding
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.rooms.Answers
import io.cortexkit.alfonso.bridge.rooms.Fault
import io.cortexkit.alfonso.bridge.rooms.HubTrouble
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.RoomState
import io.cortexkit.alfonso.bridge.rooms.Row
import io.cortexkit.alfonso.bridge.rooms.RowKey
import io.cortexkit.alfonso.bridge.rooms.Way
import io.cortexkit.alfonso.bridge.words.Written

/** What is new in a room. */
data class RoomNews(
    /** The rows, the oldest first. The person's posts that aren't in the room yet are below all others. */
    val rows: ListChange<RoomPageRow>,
    /** What stands beside them. */
    val facts: RoomPageFacts,
)

/** One row of a room. */
sealed interface RoomPageRow : Keyed {
    override val key: RowKey get() = when (this) {
        is There -> row.key
        is Waits -> place
    }

    /** Something that the room has. */
    data class There(
        /** The row. */
        val row: Row,
        /** For a post, whether the person agrees to it. */
        val agreement: OwnAgreement,
    ) : RoomPageRow

    /** A post of the person that the room doesn't show yet. */
    data class Waits(
        /** Its key in the room. */
        val place: RowKey,
        /** The post. */
        val post: RoomPost,
        /** Its words as they are drawn, the same as when the room has it. */
        val written: Written,
        /** The post that it answers, by the same rule as when the room has it. */
        val answers: Answers?,
    ) : RoomPageRow
}

/** A pending post as it appears in its room and below its room in the list. */
data class RoomPost(
    /** The post, for its buttons and links. */
    val id: MessageId,
    /** The room that the post is for. */
    val room: RoomId,
    /** The words, which can still be copied. */
    val text: String,
    /** When it was written. */
    val written: Long,
    /** What it says and the actions that it offers now. */
    val standing: MessageStanding,
    /** The computer where the reason's action would be taken. */
    val helpOn: ComputerKey?,
)

/** Whether the person agrees to a post. */
enum class OwnAgreement {
    /** They haven't said so. */
    None,

    /** They have tapped it, and the room doesn't show it yet. After a refusal it's [OwnAgreement.None] again. */
    UnderWay,

    /** The room has it. */
    Stands,
}

/** Somebody whom a post in the room can call with an `@`. */
data class NameInRoom(
    /** The name that is offered, and that stands behind the `@` in the post. The computer finds them by it. */
    val name: String,
    /** The Fonso, if the room says which one it is. */
    val fonso: FonsoId?,
    /** How they look in the row of a list. Without a file it's the quiet circle. */
    val face: Face,
)

/** What stands beside the rows of a room. */
data class RoomPageFacts(
    /** Its title. */
    val title: String?,
    /** What kind of room it is. */
    val kind: RoomKind,
    /** How it stands. */
    val state: RoomState,
    /** Why it doesn't come together with its copies on the other computers. */
    val fault: Fault?,
    /** Why the hub can't be reached for the moment. */
    val hub: HubTrouble?,
    /** The name that the room has for the person. */
    val person: String?,
    /** Whether the person may post now, and agree to a post. `null` while no computer has said it. */
    val canPost: Boolean?,
    /**
     * A reading has said that there is nothing to show. Without rows and without this, the room is still being read.
     */
    val isEmpty: Boolean,
    /** The computer has newer events than the last row, and they are on their way. */
    val isBehind: Boolean,
    /**
     * The computer that the room is read from. **Posts and agreements from this page name it.** `null` while no paired
     * computer is known to have the room.
     */
    val computer: ComputerKey?,
    /** Its name. */
    val computerName: ComputerName?,
    /** Whether it answers. While it doesn't, the rows are as old as its last answer. */
    val reach: Reach?,
    /** Why nothing newer comes although it answers. */
    val trouble: BoardTrouble?,
    /** Where the last tap on a post that another one names leads. */
    val goal: Goal?,
    /**
     * What stands above the field: the post that the person answers there. It belongs to the draft of the room, so it's
     * there after a start as soon as the draft was read, and it goes with the post.
     */
    val answers: Answers?,
    /**
     * Whom an `@` in the field offers, in the order of the alphabet, without the person. As long as the room wasn't
     * read, only those of whom the phone knows.
     */
    val names: List<NameInRoom>,
    /** `@all` is offered, too: somebody else is in the room. */
    val offersAll: Boolean,
)

/** Where a tap leads. See [OnRoom.GoTo]. */
data class Goal(
    /**
     * Which tap it was since the room was opened. A second one on the same post has another number, so the screen goes
     * there once for each number.
     */
    val number: Long,
    /** The post's number. */
    val seq: Long,
    /** The way. */
    val way: Way,
)

/** What the person does in a room. */
sealed interface OnRoom {
    /**
     * They come close to the row [RowKey.Gap][io.cortexkit.alfonso.bridge.rooms.RowKey.Gap] with this number, or tap
     * it.
     */
    data class Older(val gap: Long) : OnRoom

    /** They tap a post that another one names, by its number. The answer is [RoomPageFacts.goal]. */
    data class GoTo(val post: Long) : OnRoom

    /** The person has moved the page themselves since it was opened or sent somewhere. A pending goal goes away. */
    data object Moved : OnRoom

    /**
     * The newest row on the screen has been there for a second, with the app in front and no finger moving. This is its
     * [Row.seq][io.cortexkit.alfonso.bridge.rooms.Row.seq].
     */
    data class Read(val seq: Long) : OnRoom

    /**
     * These rows are near, for the links in them: always both lists whole. To be said when the page comes to rest and
     * once for each screen that is scrolled, and again when the screen has got other rows. Nobody is asked whether a
     * file is there that a post further away names. It changes nothing about the room itself.
     */
    data class Near(
        /** The rows of which some is on the screen, from the top to the bottom. */
        val onScreen: List<RowKey>,
        /** Those up to a screen away, the nearest first. */
        val beside: List<RowKey>,
    ) : OnRoom
}
