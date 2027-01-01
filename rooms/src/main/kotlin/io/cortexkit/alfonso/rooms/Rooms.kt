package io.cortexkit.alfonso.rooms

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.PostLinks
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.RoomLine
import io.cortexkit.alfonso.bridge.RoomListFacts
import io.cortexkit.alfonso.bridge.RoomPage
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.RoomPageRow
import io.cortexkit.alfonso.bridge.RoomsFacts
import io.cortexkit.alfonso.bridge.RoomsPage
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.rooms.RowKey
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.RoomMark

// What goes into the pages of the rooms and comes out of them.

/** The core's page with the list of all rooms, in a form that a test can make. Two of them are never compared by their rows. */
@Immutable
class RoomsShown(val rooms: List<RoomLine>, val facts: RoomListFacts, val posts: RoomsFacts)

/**
 * The core's page of one room, in the same way.
 *
 * @property links what the links in the posts open now, see [RoomPage.links]. The same object for a post as long as nothing about it is new.
 * @property core the core that has made the page. Another one knows nothing of what this page has said.
 */
@Immutable
class RoomShown(val rows: List<RoomPageRow>, val facts: RoomPageFacts, val links: Map<RowKey, PostLinks> = emptyMap(), val core: Int = 0)

fun RoomsPage.shown() = RoomsShown(rooms, facts, posts)
fun RoomPage.shown() = RoomShown(rows, facts, links, core)

/**
 * What the core says on other pages and these need, too. As long as nothing in it is new, it has to be the same object: every post is drawn
 * anew for another one.
 *
 * @property computers what the person calls a computer. Null when it isn't paired any more.
 * @property face how a Fonso looks. Null for one that this phone doesn't know.
 */
@Immutable
class Known(val computers: (ComputerKey) -> ComputerName?, val face: (FonsoId) -> FaceOf?)

/**
 * What the pages offer.
 *
 * @property answers a post can answer another one. Nobody is offered it as long as the field for a new post can't keep what is answered, because a post
 *   that has lost it would say something else.
 * @property reports a post of a Fonso can be reported to CortexKit.
 */
@Immutable
data class Offered(val answers: Boolean, val reports: Boolean = false)

/** Where the list leads. */
sealed interface ToRooms {
    data object Back : ToRooms
    data class Room(val room: RoomId) : ToRooms

    /** To the sheet that makes one. */
    data object NewRoom : ToRooms
}

/** What the person does with a post that hasn't arrived. */
data class OnPost(val post: MessageId, val what: OnMessage)

/** What the person does in a room. */
sealed interface OnRoomPage {
    /** They come near to posts that are missing, or tap them. [gap] is the one of `RowKey.Gap`. */
    data class Older(val gap: Long) : OnRoomPage

    /** They want to see the post that another one answers. */
    data class LooksFor(val seq: Long) : OnRoomPage

    /** They have read the room up to here. */
    data class HasRead(val seq: Long) : OnRoomPage
    data class Agrees(val seq: Long) : OnRoomPage
    data class WithPost(val what: OnPost) : OnRoomPage

    /** These posts are on the screen, from the top to the bottom, and [beside] are those up to a screen away, the nearest first. Both lists are whole. */
    data class Near(val onScreen: List<RowKey>, val beside: List<RowKey>) : OnRoomPage

    /**
     * They go on by themselves: they have moved the page, have tapped the way to the newest post, or have posted something. So no post that is still to come
     * may take them away any more. It's said once for each time that they were led somewhere.
     */
    data object Moved : OnRoomPage

    /** Other posts can be seen now: those with these numbers. Null when none can. */
    data class Sees(val posts: LongRange?) : OnRoomPage

    /** They have read what became of something that they wanted. */
    data object HasReadRemark : OnRoomPage
}

/** Where a room leads. */
sealed interface ToRoom {
    data object Back : ToRoom

    /** The next post answers this one. @property beginning its first words, for the line above the field. */
    data class Answer(val seq: Long, val name: String?, val beginning: String) : ToRoom

    /** Into Android's clipboard. */
    data class Copy(val text: String) : ToRoom

    /** To the form in which a Fonso's post is reported. @property words all that the post says, and nothing of what it quotes or answers. */
    data class Report(val words: String) : ToRoom {
        override fun toString() = "Report(..)"
    }
    data class Question(val question: QuestionId) : ToRoom

    /** What a link opens. @property from where it stands, which goes back to the core with a document. */
    data class Link(val opens: Opens, val from: LinkIn) : ToRoom

    /** A web link in a post's words, handed on whole so the door can ask. */
    data class Web(val target: Target.Web) : ToRoom
    data class Fonso(val fonso: FonsoId) : ToRoom

    /** A diagram or a long table or piece of code, to see all of it. @property block the number of its block in the post's words. */
    data class Whole(val seq: Long, val block: Long, val within: List<Long>) : ToRoom

    /** The same for a post that the room hasn't received. Its command identifies the copy the phone still has. */
    data class SentWhole(val command: MessageId, val block: Long, val within: List<Long>) : ToRoom
}

/**
 * The color of a room. **It's the iPhone's way (`RoomStyle.tint`):** FNV-1a over the bytes of the id, so that the same room has the same color on both
 * phones, today and after each start.
 */
internal fun markOf(room: RoomId, isOver: Boolean = false): RoomMark {
    var hash = 0xcbf29ce484222325uL
    for (byte in room.text.encodeToByteArray()) hash = (hash xor byte.toUByte().toULong()) * 0x100000001b3uL
    return RoomMark((hash % 360uL).toFloat() / 360, isOver)
}
