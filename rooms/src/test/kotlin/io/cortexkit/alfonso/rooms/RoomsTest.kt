package io.cortexkit.alfonso.rooms

import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.RoomEntry
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.RoomLine
import io.cortexkit.alfonso.bridge.RoomPart
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.outbox.Command
import io.cortexkit.alfonso.bridge.rooms.Count
import io.cortexkit.alfonso.bridge.rooms.HubTrouble
import io.cortexkit.alfonso.bridge.rooms.Making
import io.cortexkit.alfonso.bridge.rooms.MakingState
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.RoomState
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class RoomsTest : ScreenTest() {
    private fun looks(name: String, page: RoomsShown?, on: List<Display> = listOf(Display.Light)) = looks(name, on) { RoomsScreen(page, {}) {} }

    @Test
    fun `the rooms`() = looks("36-rooms", list(), Display.all)

    @Test
    fun `nothing has come, and it's still being read`() = looks("36-reading", list(emptyList(), isRead = false, isWhole = false))

    /** No computer has ever said its rooms, and none can now. A wheel would turn until one comes back. */
    @Test
    fun `nothing has come, and nothing is on its way`() = looks("36-nothing-comes", list(emptyList(), isRead = false, isWhole = false, mayCome = false))

    @Test
    fun `no rooms`() = looks("36-none", list(emptyList()))

    @Test
    fun `none, and not everybody has answered`() = looks("36-not-whole", list(emptyList(), isWhole = false))

    private val stopped = waits(
        "p1", "Yes, 2 km is right for a sign.", standing(MessageLook.Stopped, "May not have arrived", "studio may already have this message. It disappears from here when the computer shows it arrived.", Command.SendAgain, Command.Edit, Command.Delete), at(13, 0),
    ).post

    @Test
    fun `rooms of several computers, and posts that wait`() {
        val laptop = ComputerName("old laptop", null)
        val rooms = listOf(
            making("rm_a", "Winter hours", MakingState.OnItsWay(null)), making("rm_b", "Boat trips", MakingState.OnItsWay(HubTrouble.Unreachable)),
            making("rm_c", "Lost and found", MakingState.Refused("already_exists")), making("rm_d", null, MakingState.Unknown),
            line(listed("rm_harbour_walk", "Harbour walk", names = 12, unread = Count.Over99, silentSince = at(12, 6)), computer = laptop),
            line(listed("rm_x", null, kind = RoomKind.Unknown), computer = ComputerName("studio", null)),
            line(listed("rm_later", "Which path for the winter?", kind = RoomKind.Meeting, state = RoomState.Convened), RoomPart.Meetings, ComputerName("studio", null)),
        )
        looks("36-several", list(rooms, posts = listOf(stopped)))
    }

    private fun making(id: String, title: String?, state: MakingState) =
        RoomLine(RoomPart.Making, RoomEntry.Making(Making(RoomId(id), studio, title, RoomKind.Channel, state, "s_$id")), null)

    @Test
    fun `posts of a room that nobody lists, and one that can't be read`() =
        looks("36-posts", list(lines.take(1), posts = listOf(stopped.copy(room = RoomId("rm_gone"))), unreadable = listOf(MessageId("p9"))))

    @Test
    fun `a tap on a room opens it, and the ended ones unfold`() {
        val heard = ArrayList<ToRooms>()
        screen({ RoomsScreen(list(), {}) { heard += it } }) {
            onNodeWithText("Signs and printing").performTouchInput { click() }
            onNodeWithContentDescription("New room").performTouchInput { click() }
            onNodeWithText("Show 8 ended rooms").performScrollTo().performTouchInput { click() }
            onNodeWithText("Hide ended rooms").performScrollTo()
            onNodeWithText("Harbour walk, part 1").performScrollTo().performTouchInput { click() }
            assertEquals(listOf(ToRooms.Room(RoomId("rm_signs")), ToRooms.NewRoom, ToRooms.Room(RoomId("rm_over_0"))), heard)
        }
    }

    @Test
    fun `what waits can be deleted`() {
        val heard = ArrayList<OnPost>()
        val page = list(emptyList(), posts = listOf(stopped), unreadable = emptyList())
        screen({ RoomsScreen(page, { heard += it }) {} }) {
            onNodeWithText("Delete").performTouchInput { click() }
            onNodeWithText("Send again").performTouchInput { click() }
            assertEquals(listOf(OnPost(MessageId("p1"), OnMessage.Delete), OnPost(MessageId("p1"), OnMessage.SendAgain)), heard)
        }
    }

    /** The hues come from the iPhone's own code (`RoomStyle.tint(for:)`), run with these ids. */
    @Test
    fun `a room has the iPhone's color`() {
        val iphone = mapOf("rm_desktop_channel" to 359, "rm_shared_release" to 18, "rm_harbour_walk" to 200, "rm_hafen_ü" to 199)
        for ((id, hue) in iphone) assertEquals(id, hue / 360f, markOf(RoomId(id)).hue)
    }
}
