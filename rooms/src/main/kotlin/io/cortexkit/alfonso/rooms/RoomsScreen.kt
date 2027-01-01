package io.cortexkit.alfonso.rooms

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.RoomEntry
import io.cortexkit.alfonso.bridge.RoomLine
import io.cortexkit.alfonso.bridge.RoomPart
import io.cortexkit.alfonso.bridge.RoomPost
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.rooms.ListedRoom
import io.cortexkit.alfonso.bridge.rooms.Making
import io.cortexkit.alfonso.bridge.rooms.MakingState
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.QuietButton
import io.cortexkit.alfonso.ui.RoomCard
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.things.OutboxActions
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.RoomWords

/**
 * All rooms of the person's computers: channels, meetings, and behind a tap those that have ended.
 *
 * @param page null while the core has said nothing.
 */
@Composable
fun RoomsScreen(page: RoomsShown?, does: (OnPost) -> Unit, outboxActions: OutboxActions? = null, goes: (ToRooms) -> Unit) {
    var showsEnded by rememberSaveable { mutableStateOf(false) }
    val rooms = page?.rooms.orEmpty()
    val hasCome = page != null && (page.facts.isRead || rooms.isNotEmpty() || !page.facts.mayCome)
    val unsent = remember(page?.posts) { page?.posts?.posts.orEmpty().groupBy { it.room } }
    // A room that no computer lists any more has no other place for them.
    val homeless = remember(page) { rooms.mapTo(HashSet()) { it.key }.let { listed -> unsent.filterKeys { it !in listed }.values.flatten() } }
    // The invented computer of the demo makes no rooms.
    val adds = WaysOut.areOpen
    Page(
        say(R.string.menu_rooms), { goes(ToRooms.Back) }, say(R.string.page_back), hasCome = hasCome,
        actions = { if (adds) RoundButton(Sign.Plus, say(R.string.new_room), { goes(ToRooms.NewRoom) }) },
    ) {
        fun part(part: RoomPart) = rooms.filter { it.part == part }
        fun cards(lines: List<RoomLine>) {
            for (line in lines) item("room ${line.key.text}", "room") { OneRoom(line, unsent[line.key].orEmpty(), goes) }
        }
        cards(part(RoomPart.Making))
        for (one in listOf(RoomPart.Channels, RoomPart.Meetings)) {
            val lines = part(one)
            if (lines.isEmpty()) continue
            section(say(RoomWords.part(one)!!), lines.size.toLong())
            cards(lines)
        }
        val ended = part(RoomPart.Ended)
        if (ended.isNotEmpty()) {
            item("ended", "ended") {
                Box(Modifier.fillMaxWidth(), Alignment.Center) { QuietButton(say(RoomWords.ended(ended.size.toLong(), showsEnded))) { showsEnded = !showsEnded } }
            }
            if (showsEnded) cards(ended)
        }
        for (post in homeless) item("post ${post.id.text}", "post") {
            Card {
                Paragraph(own(post.text), Letters.Body)
                HowItStands(post, outboxActions) { does(OnPost(post.id, it)) }
            }
        }
        for (post in page?.posts?.unreadable.orEmpty()) item("post ${post.text}", "unreadable") { UnreadablePost(post, does) }
        if (page != null && rooms.isEmpty() && homeless.isEmpty()) item("empty") {
            val empty = RoomWords.empty(page.facts)
            Empty(say(empty.title), Sign.Room, empty.text?.let { say(it) })
        }
    }
}

@Composable
private fun OneRoom(line: RoomLine, posts: List<RoomPost>, goes: (ToRooms) -> Unit) = when (val entry = line.room) {
    is RoomEntry.Making -> BeingMade(entry.making, line.computer)
    is RoomEntry.Room -> Listed(entry.room, line, posts, goes)
}

@Composable
private fun Listed(room: ListedRoom, line: RoomLine, posts: List<RoomPost>, goes: (ToRooms) -> Unit) {
    val about = timed { now -> RoomWords.about(room, line.computer, now) } ?: return
    // A post that is still being sent needs nothing from the person. One that has stopped waits for them, and they may not know in which room it was.
    val stopped = posts.find { it.standing.stands == MessageLook.Stopped }
    val note = room.fault?.let { say(RoomWords.fault(it)) } ?: stopped?.standing?.says?.title?.let { say(it) }
    val isOver = line.part == RoomPart.Ended
    RoomCard(
        remember(room.room, isOver) { markOf(room.room, isOver) }, say(RoomWords.title(room.title)), about, note,
        room.namesYou?.let { say(RoomWords.namesYou(it)) }, room.unread?.let { say(RoomWords.unread(it)) }, RoomWords.spoken(room.namesYou, room.unread)?.let { say(it) },
        { goes(ToRooms.Room(room.room)) },
    )
}

/** A room that the person has made and that isn't there yet, or never will be. It can't be opened. */
@Composable
private fun BeingMade(making: Making, computer: ComputerName?) {
    val words = RoomWords.making(making, computer)
    RoomCard(
        remember(making.room) { markOf(making.room) }, say(RoomWords.title(making.title)), say(words.title), words.text?.let { say(it) }, null, null, null, null,
        isUnderWay = making.state is MakingState.OnItsWay, noteTone = if (making.state is MakingState.OnItsWay) Tone.Soft else Tone.Brick,
    )
}

/** A post that another version of the app has written. Nobody can read it here, and it can only be deleted. */
@Composable
private fun UnreadablePost(post: MessageId, does: (OnPost) -> Unit) = Card {
    Paragraph(say(R.string.post_unreadable))
    SmallButton(say(R.string.delete), { does(OnPost(post, OnMessage.Delete)) }, look = ButtonLook.DangerPlain)
}
