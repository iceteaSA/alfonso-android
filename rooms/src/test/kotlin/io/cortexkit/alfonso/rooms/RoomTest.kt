package io.cortexkit.alfonso.rooms

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.Goal
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.OwnAgreement
import io.cortexkit.alfonso.bridge.PostLinks
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.RoomPageRow
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.members.Act
import io.cortexkit.alfonso.bridge.members.Did
import io.cortexkit.alfonso.bridge.members.Look
import io.cortexkit.alfonso.bridge.members.Refusal
import io.cortexkit.alfonso.bridge.members.Repair
import io.cortexkit.alfonso.bridge.members.RepairEnd
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.outbox.Command
import io.cortexkit.alfonso.bridge.outboxwords.Help
import io.cortexkit.alfonso.bridge.outboxwords.Step
import io.cortexkit.alfonso.bridge.rooms.Agreement
import io.cortexkit.alfonso.bridge.rooms.Answered
import io.cortexkit.alfonso.bridge.rooms.Answers
import io.cortexkit.alfonso.bridge.rooms.Author
import io.cortexkit.alfonso.bridge.rooms.Channel
import io.cortexkit.alfonso.bridge.rooms.Fault
import io.cortexkit.alfonso.bridge.rooms.FormAnswer
import io.cortexkit.alfonso.bridge.rooms.Happened
import io.cortexkit.alfonso.bridge.rooms.HubTrouble
import io.cortexkit.alfonso.bridge.rooms.Quote
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.RoomState
import io.cortexkit.alfonso.bridge.rooms.RowKey
import io.cortexkit.alfonso.bridge.rooms.Shown
import io.cortexkit.alfonso.bridge.rooms.Way
import io.cortexkit.alfonso.bridge.rooms.Who
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.OutboxActions
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class RoomTest : ScreenTest() {
    @After
    fun countsNothing() {
        Counts.now = null
    }

    @Composable
    private fun Room(
        page: RoomShown?, remark: Sentence? = null, offered: Offered = all, typed: String = "", answers: Pair<String, String>? = null, members: MembersPage? = membersPage(),
        does: (OnRoomPage) -> Unit = {}, changes: (Did) -> Unit = {}, goes: (ToRoom) -> Unit = {}, looksFor: Long? = null, outboxActions: OutboxActions? = null,
    ) = InBar(typed, answers, canPost = page?.facts?.canPost != false) { RoomScreen(harbour, page, known, offered, remark, it, members, does, changes, goes, looksFor, outboxActions) }

    private fun looks(name: String, rows: List<RoomPageRow> = harbourRows, facts: RoomPageFacts = harbourFacts, on: List<Display> = listOf(Display.Light), remark: Sentence? = null) =
        looks(name, on) { Room(RoomShown(rows, facts), remark) }

    // How it looks

    @Test
    fun `one room`() = looks("37-room", on = Display.all)

    @Test
    fun `a long press on a post`() = looks("38-menu", listOf(Display.Light, Display.Dark), before = {
        onNodeWithText("do we round", substring = true).performTouchInput { longClick() }
    }) { Room(RoomShown(harbourRows, harbourFacts)) }

    @Test
    fun `answering it`() = looks("39-answer", listOf(Display.Light, Display.Small)) {
        Room(RoomShown(harbourRows, harbourFacts), typed = "Yes, 2 km is right for a sign.", answers = "Juniper" to beginning(map))
    }

    @Test
    fun `still being read`() = looks("37-reading", emptyList())

    @Test
    fun `nobody has written anything`() = looks("37-empty", emptyList(), harbourFacts.copy(isEmpty = true))

    @Test
    fun `can't be read, and nothing is on the phone`() = looks("37-cant-read", emptyList(), harbourFacts.copy(trouble = BoardTrouble.CantBeRead))

    @Test
    fun `nothing new comes, and what was read before is there`() = looks("37-no-news", facts = harbourFacts.copy(trouble = BoardTrouble.Fails))

    @Test
    fun `the computer is away`() = looks("37-away", facts = harbourFacts.copy(reach = Reach.Silent(at(12, 6), SilentReason.NoAnswer)))

    @Test
    fun `it doesn't come together with the other computers, and can't be repaired from here`() = looks("37-fault", facts = harbourFacts.copy(fault = Fault.Collided, canPost = false))

    /** As in every recorded room of this sort, nobody can post in it before it's repaired. */
    private fun repairs(name: String, repair: Repair, on: List<Display> = listOf(Display.Light), fault: Fault? = Fault.Collided) = looks(name, on) {
        Room(RoomShown(harbourRows, harbourFacts.copy(fault = fault, canPost = fault == null)), members = membersPage(roomPage(repair = repair)))
    }

    @Test
    fun `a room to repair`() = repairs("256-repair", Repair(Act.Offered, isRebuilding = false, null), Display.all)

    @Test
    fun `how a repair goes`() {
        repairs("256-under-way", Repair(Act.UnderWay, isRebuilding = false, null))
        repairs("256-copying", Repair(Act.No, isRebuilding = true, null))
        repairs("256-repaired", Repair(Act.No, isRebuilding = false, RepairEnd.KeptLocal), fault = null)
        repairs("256-not-sent", Repair(Act.Offered, isRebuilding = false, RepairEnd.Refused(Refusal.NotSent)))
    }

    @Test
    fun `a repair is asked for first`() {
        val wanted = ArrayList<Did>()
        screen({ Room(RoomShown(harbourRows, harbourFacts.copy(fault = Fault.Collided, canPost = false)), members = membersPage(roomPage(repair = Repair(Act.Offered, isRebuilding = false, null))), changes = { wanted += it }) }) {
            onNodeWithText("Repair").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            onNodeWithText("Repair this room?").assertDoesNotExist()
            onNodeWithText("Repair").performTouchInput { click() }
            onNodeWithText("studio chooses how. It can keep the room on studio only, for good, or copy the room again.").assertExists()
            onNodeWithText("Repair").performTouchInput { click() }
            assertEquals(listOf<Did>(Did.Repair), wanted)
        }
    }

    @Test
    fun `it says which posts are in sight`() {
        val heard = ArrayList<OnRoomPage>()
        screen({ Room(RoomShown(many(80), harbourFacts), does = { heard += it }) }) {
            waitForIdle()
            assertEquals(80L, (heard.last { it is OnRoomPage.Sees } as OnRoomPage.Sees).posts?.last)
            drags(400f)
            waitForIdle()
            assertTrue((heard.last { it is OnRoomPage.Sees } as OnRoomPage.Sees).posts!!.last < 80)
        }
    }

    @Test
    fun `the hub is away, and a post waits for it`() = looks(
        "37-hub", harbourRows + waits("p1", "Yes, 2 km is right for a sign.", standing(MessageLook.Taken, "Waiting for the shared room’s computer")),
        harbourFacts.copy(hub = HubTrouble.Unreachable),
    )

    @Test
    fun `an agreement that was refused`() = looks("37-refused", remark = Sentence(R.string.refused_code, null, emptyList()))

    @Test
    fun `a meeting that is over`() = looks("37-over", facts = harbourFacts.copy(kind = RoomKind.Meeting, state = RoomState.Adjourned, canPost = false))

    @Test
    fun `the person's own posts, on their way and stopped`() = looks(
        "37-own",
        listOf(
            post(8, you, "Can somebody check the tide tables?", at(13, 50), ends = false), post(9, you, "The one for Friday looks wrong.", at(13, 51), begins = false),
            waits("p1", "Yes, 2 km is right for a sign.", sending),
            waits("p2", "And the wide one for the pier.", away(Command.TryNow, Command.Edit, Command.Delete)),
            waits("p3", "Please order both.", standing(MessageLook.Stopped, "Couldn’t be sent", "Harbour walk has closed.", Command.Edit, Command.Delete)),
        ),
    )

    @Test
    fun `room post help is visible and only a shared diagnostic exposes the code`() {
        val stopped = standing(MessageLook.Stopped, "Couldn’t be sent", "Chat Views is missing a permission.", Command.Delete)
        val diagnostic = "occipital: moon_is_full (permission)"
        val page = RoomShown(listOf(
            waits("p1", "Please check the map.", stopped.copy(code = "quiet_code")),
            waits("p2", "And the estimate.", stopped.copy(code = "refusal_code", says = stopped.says!!.copy(
                helps = Help.Step(Step.OpenPermissions), details = diagnostic,
            ))),
        ), harbourFacts)
        val heard = mutableListOf<String>()
        val routes = OutboxActions({ help, on ->
            if (help == Help.Step(Step.OpenPermissions) && on == studio) ({ heard += "permissions" }) else null
        }, { heard.add(it) })
        looks("outbox-room-details") { Room(page, outboxActions = routes) }
        screen({ Room(page, outboxActions = routes) }) {
            onNodeWithContentDescription("quiet_code").assertDoesNotExist()
            onNodeWithContentDescription("refusal_code").assertExists()
            onNodeWithContentDescription(diagnostic).assertDoesNotExist()
            onNodeWithText("Open Permissions", ignoreCase = true).performTouchInput { click() }
            onNodeWithText("Copy details").performTouchInput { click() }
            assertEquals(listOf("permissions", "refusal_code\n$diagnostic"), heard)
        }
    }

    @Test
    fun `everything that a post can have`() = looks(
        "37-posts",
        listOf(
            there(RowKey.Gap(0), null, Shown.Gap(isComing = false), null),
            post(20, fonso("Tally"), "Low water is at 15:40.", at(21, 5, daysBefore = 1), isUrgent = true, answers = Answers(3, Answered.NotHere), agreement = OwnAgreement.UnderWay),
            post(
                21, Author(Who.Member(null), null), "The survey goes on.", at(9, 0), answers = Answers(4, Answered.Gone), isCut = true, unreadableQuotes = 2,
                agreed = listOf(Agreement(you, "Only until spring.", null)), agreement = OwnAgreement.Stands,
                quotes = listOf(
                    Quote.Answer(null, null, "Both.", listOf(FormAnswer("Which days?", null, listOf("Friday", "Saturday")), FormAnswer("Who comes?", null, null)), null, Channel.Desktop),
                    Quote.Clarification(QuestionId("ask_2"), "Which pier?", "The old one.", null, null), Quote.Message("I’m there at nine."),
                ),
            ),
            there(RowKey.Event(22), at(9, 5), Shown.Unreadable(fonso("Moss"))),
        ),
    )

    @Test
    fun `what happens between the posts`() = looks(
        "37-quiet",
        listOf(
            there(RowKey.Gap(0), null, Shown.Gap(isComing = true), null),
            happened(1, at(9, 0, daysBefore = 6), Happened.Invited(you, names("Moss", "Juniper", others = 4))), happened(2, at(9, 1, daysBefore = 6), Happened.Came(names("Moss", "Juniper"))),
            happened(3, at(9, 2, daysBefore = 1), Happened.Left(names("Tally"))), happened(4, at(9, 3), Happened.Removed(names("Harbour"))),
            happened(5, at(9, 4), Happened.Agreed(Agreement(fonso("Moss"), "The wide sign it is.", null))), happened(6, at(9, 5), Happened.Began), happened(7, at(9, 6), Happened.Cancelled(fonso("Moss"))),
            happened(8, at(9, 7), Happened.Ended(fonso("Moss"))),
        ),
    )

    @Test
    fun `scrolled up in a long room`() = looks("37-long", before = { drags(400f) }) { Room(RoomShown(many(200), harbourFacts)) }

    @Test
    fun `files in posts`() = looks("37-files", Display.all) { Room(RoomShown(naming, harbourFacts, namingLinks)) }

    /** The room itself is up to date, and the post of an alert isn't there yet. */
    @Test
    fun `a post is still to come`() {
        looks("37-awaited", Display.all) { Room(RoomShown(harbourRows, harbourFacts.copy(goal = Goal(1, 9, Way.Coming))), looksFor = 9) }
        looks("37-awaited-first") { Room(RoomShown(emptyList(), harbourFacts.copy(isEmpty = true)), looksFor = 1) }
    }

    // The place

    /** Where a text stands on the screen, or null when it's out of sight. */
    private fun AndroidComposeUiTest<ComponentActivity>.top(text: String): Float? {
        val all = onRoot().fetchSemanticsNode()
        fun find(node: androidx.compose.ui.semantics.SemanticsNode): Float? =
            if (node.config.getOrNull(SemanticsProperties.Text)?.any { it.text == text } == true && node.layoutInfo.isPlaced) node.boundsInRoot.takeUnless { it.isEmpty }?.top
            else node.children.firstNotNullOfOrNull(::find)
        return find(all)
    }

    /** With a finger that rests before it's lifted, so that nothing goes on by itself. */
    private fun AndroidComposeUiTest<ComponentActivity>.drags(by: Float) {
        onRoot().performTouchInput {
            down(Offset(center.x, if (by > 0) 450f else 1_950f))
            repeat(20) { moveBy(Offset(0f, by * Display.PIXELS / 20)) }
            advanceEventTime(500)
            up()
        }
        waitForIdle()
    }

    private fun reading(rows: List<RoomPageRow>, next: (List<RoomPageRow>) -> List<RoomPageRow>, text: String, drag: Float = 300f) {
        var page by mutableStateOf(RoomShown(rows, harbourFacts))
        screen({ Room(page) }) {
            drags(drag)
            val before = checkNotNull(top(text)) { "$text isn't in sight" }
            page = RoomShown(next(rows), harbourFacts)
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertEquals(before, top(text) ?: -1f, 1f)
        }
    }

    @Test
    fun `older posts above move nothing`() = reading(many(80, first = 100), { many(50, first = 50) + it }, "Post 170 of the harbour walk.")

    @Test
    fun `new posts below move nothing`() = reading(many(80), { it + many(3, first = 81) }, "Post 70 of the harbour walk.")

    @Test
    fun `three hundred new posts below move nothing`() = reading(many(80), { it + many(300, first = 81) }, "Post 70 of the harbour walk.")

    @Test
    fun `an agreement below moves nothing`() = reading(
        many(80), { rows -> rows.map { if (it.key == RowKey.Event(80)) post(80, fonso("Moss"), "Post 80 of the harbour walk.", at(13, 59), agreed = listOf(Agreement(fonso("Tally"), null, null))) else it } },
        "Post 70 of the harbour walk.",
    )

    /** The row at the lower edge is the one that the list holds, and it goes with five others. */
    @Test
    fun `rows that go move nothing above them`() = reading(many(80), { rows -> rows.filterNot { (it.key as RowKey.Event).seq in 61..66 } }, "Post 57 of the harbour walk.", drag = 850f)

    /** The gap stands at the top and stays there, and the posts come in between. */
    @Test
    fun `posts that fill a gap in sight move nothing`() {
        val gap = there(RowKey.Gap(0), null, Shown.Gap(isComing = true), null)
        var page by mutableStateOf(RoomShown(listOf<RoomPageRow>(gap) + many(12, first = 100), harbourFacts))
        screen({ Room(page) }) {
            drags(600f)
            val before = checkNotNull(top("Post 103 of the harbour walk."))
            page = RoomShown(listOf<RoomPageRow>(gap) + many(62, first = 50), harbourFacts)
            waitForIdle()
            assertEquals(before, top("Post 103 of the harbour walk.") ?: -1f, 1f)
        }
    }

    @Test
    fun `whoever is at the newest post stays there`() {
        var page by mutableStateOf(RoomShown(many(80), harbourFacts))
        screen({ Room(page) }) {
            val before = checkNotNull(top("Post 80 of the harbour walk."))
            page = RoomShown(many(80) + many(1, first = 81), harbourFacts)
            waitForIdle()
            assertEquals(before, top("Post 81 of the harbour walk.") ?: -1f, 1f)
            page = RoomShown(many(150), harbourFacts)
            waitForIdle()
            assertTrue(top("Post 150 of the harbour walk.") != null)
        }
    }

    @Test
    fun `the person's own post is seen at once, and the button leads back to the newest`() {
        var page by mutableStateOf(RoomShown(many(80), harbourFacts))
        screen({ Room(page) }) {
            drags(400f)
            page = RoomShown(many(80) + waits("p1", "Yes, 2 km.", sending), harbourFacts)
            waitForIdle()
            assertTrue(top("Yes, 2 km.") != null)
            drags(400f)
            assertEquals(null, top("Yes, 2 km."))
            onNodeWithContentDescription("Jump to newest post").performTouchInput { click() }
            waitForIdle()
            assertTrue(top("Yes, 2 km.") != null)
            onNodeWithContentDescription("Jump to newest post").assertDoesNotExist()
        }
    }

    @Test
    fun `a tap on what a post answers leads there once`() {
        val heard = ArrayList<OnRoomPage>()
        val rows = many(80) + post(81, fonso("Tally"), "That one.", at(14, 0), answers = Answers(30, Answered.Here(fonso("Moss"), "Post 30")))
        var page by mutableStateOf(RoomShown(rows, harbourFacts))
        screen({ Room(page, does = { heard += it }) }) {
            onNodeWithText("Post 30").performTouchInput { click() }
            assertEquals(listOf<OnRoomPage>(OnRoomPage.LooksFor(30)), heard.filterIsInstance<OnRoomPage.LooksFor>())
            page = RoomShown(rows, harbourFacts.copy(goal = Goal(1, 30, Way.Coming)))
            waitForIdle()
            onNodeWithText("Looking for the post…").assertExists()
            page = RoomShown(rows, harbourFacts.copy(goal = Goal(1, 30, Way.Here(RowKey.Event(30)))))
            waitForIdle()
            assertTrue((top("Post 30 of the harbour walk.") ?: Float.MAX_VALUE) < 200 * 3)
            drags(-600f)
            val before = top("Post 45 of the harbour walk.")
            page = RoomShown(rows, harbourFacts.copy(isBehind = false, goal = Goal(1, 30, Way.Here(RowKey.Event(30)))))
            waitForIdle()
            assertEquals(before, top("Post 45 of the harbour walk."))
            page = RoomShown(rows, harbourFacts.copy(goal = Goal(2, 4, Way.Gone)))
            waitForIdle()
            onNodeWithText("This post is no longer in the room.").assertExists()
        }
    }

    // The way to the post of an alert

    private fun coming(number: Long, seq: Long) = harbourFacts.copy(goal = Goal(number, seq, Way.Coming))
    private fun here(number: Long, seq: Long) = harbourFacts.copy(goal = Goal(number, seq, Way.Here(RowKey.Event(seq))))
    private val wheel = "Looking for the post…"

    /** Longer than the screen, so that its beginning is only seen when the page has really gone there. */
    private fun long(seq: Long) = post(seq, fonso("Tally"), "long", at(14, 0), written = written("It begins here.", *Array(60) { "Line $it." }))

    @Test
    fun `whoever waits at the foot for the post of an alert is led to its beginning`() {
        var page by mutableStateOf(RoomShown(many(80), harbourFacts))
        screen({ Room(page, looksFor = 81) }) {
            onNodeWithText(wheel).assertExists()
            val before = checkNotNull(top("Post 80 of the harbour walk."))
            page = RoomShown(many(80), coming(1, 81))
            waitForIdle()
            assertEquals("the wheel was there from the beginning, so nothing moves", before, top("Post 80 of the harbour walk."))
            onNodeWithText("This post is no longer in the room.").assertDoesNotExist()
            page = RoomShown(many(80) + long(81), here(1, 81))
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertTrue("${top("It begins here.")}", (top("It begins here.") ?: -1f) in 0f..200f * 3)
            onNodeWithText(wheel).assertDoesNotExist()
        }
    }

    @Test
    fun `whoever has gone on is said so once, and nothing takes them away`() {
        val heard = ArrayList<OnRoomPage>()
        fun moved() = heard.count { it == OnRoomPage.Moved }
        var page by mutableStateOf(RoomShown(many(80), coming(1, 81)))
        screen({ Room(page, does = { heard += it }) }) {
            assertEquals(0, moved())
            drags(300f)
            drags(-100f)
            assertEquals(1, moved())
            val before = checkNotNull(top("Post 70 of the harbour walk."))
            // It was found while the core hadn't heard of the finger yet.
            page = RoomShown(many(80) + long(81), here(1, 81))
            waitForIdle()
            assertEquals(before, top("Post 70 of the harbour walk.") ?: -1f, 1f)
            page = RoomShown(many(80) + long(81), harbourFacts)
            waitForIdle()
            drags(100f)
            assertEquals("the core has let go of the goal, and that's no new one", 1, moved())
            page = RoomShown(many(80) + long(81), coming(1, 90))
            waitForIdle()
            onNodeWithContentDescription("Jump to newest post").performTouchInput { click() }
            waitForIdle()
            assertEquals("the way to the newest post counts, too", 2, moved())
            page = RoomShown(many(80) + long(81), harbourFacts)
            waitForIdle()
            page = RoomShown(many(80) + long(81), coming(1, 90))
            waitForIdle()
            page = RoomShown(many(80) + long(81) + waits("p1", "Yes, 2 km.", sending), coming(1, 90))
            waitForIdle()
            assertEquals("and so does a post of their own", 3, moved())
            onNodeWithText("Yes, 2 km.").assertExists()
        }
    }

    /** They move the page without a finger on it. */
    @Test
    fun `TalkBack's way to scroll counts as going on, and the page's own way doesn't`() {
        val heard = ArrayList<OnRoomPage>()
        var page by mutableStateOf(RoomShown(many(80), coming(1, 82)))
        screen({ Room(page, does = { heard += it }) }) {
            page = RoomShown(many(81), coming(1, 82))
            waitForIdle()
            page = RoomShown(many(81), here(2, 40))
            waitForIdle()
            assertTrue(top("Post 40 of the harbour walk.") != null)
            assertEquals(0, heard.count { it == OnRoomPage.Moved })
            val list = onNode(androidx.compose.ui.test.hasScrollToIndexAction()).fetchSemanticsNode()
            runOnUiThread { list.config[SemanticsActions.ScrollBy].action!!(0f, -600f) }
            waitForIdle()
            assertEquals(1, heard.count { it == OnRoomPage.Moved })
        }
    }

    @Test
    fun `the wheel leaves its place empty under the finger`() {
        var page by mutableStateOf(RoomShown(many(80), coming(1, 81)))
        screen({ Room(page) }) {
            drags(30f)
            val before = checkNotNull(top("Post 78 of the harbour walk."))
            page = RoomShown(many(80), harbourFacts)
            waitForIdle()
            onNodeWithText(wheel).assertDoesNotExist()
            assertEquals(before, top("Post 78 of the harbour walk."))
        }
    }

    // Links

    @Test
    fun `a file is a link only once the core has said so, and leads where the post was written`() {
        val led = ArrayList<ToRoom>()
        var page by mutableStateOf(RoomShown(naming, harbourFacts))
        screen({ Room(page, goes = { led += it }) }) {
            tapsWords("sizes.md")
            assertEquals(emptyList<ToRoom>(), led)
            tapsWords("Tide tables")
            assertEquals("the web always opens", listOf<ToRoom>(ToRoom.Web(Target.Web("https://tides.example/harbour", null))), led)
            led.clear()
            page = RoomShown(naming, harbourFacts, namingLinks)
            waitForIdle()
            listOf("sizes.md", "old.md", "planks.csv").forEach { tapsWords(it) }
            assertEquals(listOf<ToRoom>(ToRoom.Link(sizesOpen, inMossChat)), led)
            onNodeWithText("The file is on a computer that isn’t paired with this phone.").assertExists()
        }
    }

    /** After another page was shown the core says everything about the links anew. */
    @Test
    fun `the sentence below a post stays while the core says it once more`() {
        var page by mutableStateOf(RoomShown(naming, harbourFacts, namingLinks))
        screen({ Room(page) }) {
            page = RoomShown(naming, harbourFacts)
            waitForIdle()
            onNodeWithText("The file is on a computer that isn’t paired with this phone.").assertExists()
            page = RoomShown(naming, harbourFacts, namingLinks + (RowKey.Event(3) to PostLinks(RowKey.Event(3), LinkIn.Elsewhere, emptyList(), emptyList())))
            waitForIdle()
            onNodeWithText("The file is on a computer that isn’t paired with this phone.").assertDoesNotExist()
        }
    }

    @Test
    fun `it says which posts are near, and only when they are others`() {
        val heard = ArrayList<OnRoomPage>()
        fun near() = heard.filterIsInstance<OnRoomPage.Near>()
        var page by mutableStateOf(RoomShown(many(80), harbourFacts))
        screen({ Room(page, does = { heard += it }) }) {
            // The first word comes before the height of the bar is known, and then a post less is on the screen.
            assertEquals("never the same twice", near().distinct(), near())
            val first = near().last()
            heard.clear()
            assertEquals(RowKey.Event(80), first.onScreen.last())
            assertEquals("the nearest first", RowKey.Event((first.onScreen.first() as RowKey.Event).seq - 1), first.beside.first())
            assertEquals("a screen above, and below there's nothing", first.onScreen.size, first.beside.size)
            page = RoomShown(many(80), harbourFacts.copy(isBehind = true), namingLinks)
            waitForIdle()
            assertEquals("the same posts", 0, near().size)
            // A finger that moves over much less than a screen.
            onRoot().performTouchInput {
                down(center)
                repeat(10) { moveBy(Offset(0f, 30f)) }
            }
            waitForIdle()
            assertEquals("the page still moves", 0, near().size)
            onRoot().performTouchInput {
                advanceEventTime(500)
                up()
            }
            waitForIdle()
            assertEquals(1, near().size)
            page = RoomShown(many(80), harbourFacts)
            waitForIdle()
            assertEquals("the core has begun the room anew and has forgotten it", near()[0], near()[1])
            page = RoomShown(many(80), harbourFacts, core = 1)
            waitForIdle()
            assertEquals("another core has never heard it", 3, near().size)
        }
    }

    @Test
    fun `all of a long piece of code is a tap away`() {
        val led = ArrayList<ToRoom>()
        screen({ Room(RoomShown(listOf(post(5, fonso("Moss"), "log", at(13, 50), written = longCode)), harbourFacts), goes = { led += it }) }) {
            onNodeWithText("Code, log, 1240 lines", substring = true).performTouchInput { click(Offset(60.dp.toPx(), bottom - 20.dp.toPx())) }
            assertEquals(listOf<ToRoom>(ToRoom.Whole(5, 2, emptyList())), led)
        }
    }

    private val pendingLog = waits("local-post", "The log of the gate.", away()).let { row ->
        val (intro, code) = longCode.blocks
        row.copy(post = row.post.copy(id = MessageId("send-log")), written = longCode.copy(blocks = listOf(Numbered(7, Block.Quote(listOf(intro.block, code.block))))))
    }

    @Test
    fun `a long waiting post`() = looks("37-waiting-show-all", listOf(pendingLog), on = Display.all)

    @Test
    fun `show all opens the nested block by the waiting post command`() {
        val led = ArrayList<ToRoom>()
        screen({ Room(RoomShown(listOf(pendingLog), harbourFacts), goes = { led += it }) }) {
            val log = onNodeWithText("Code, log, 1240 lines", substring = true)
            val showAll = log.fetchSemanticsNode().config[SemanticsActions.CustomActions].single { it.label.startsWith("Show all") }
            runOnIdle { showAll.action() }
            assertEquals(listOf<ToRoom>(ToRoom.SentWhole(MessageId("send-log"), 7, listOf(1L))), led)
        }
    }

    // Work

    @Test
    fun `one new post composes one row, among ten thousand`() {
        var page by mutableStateOf(RoomShown(many(10_000), harbourFacts))
        val counts = Counts()
        Counts.now = counts
        val nothing: (OnRoomPage) -> Unit = {}
        val nowhere: (ToRoom) -> Unit = {}
        screen({ Room(page, does = nothing, goes = nowhere) }) {
            assertTrue("${counts.rows} rows for one screen", counts.rows in 5..40)
            drags(300f)
            counts.rows = 0
            page = RoomShown(page.rows + many(1, first = 10_001), harbourFacts)
            waitForIdle()
            assertTrue("${counts.rows} rows out of sight", counts.rows <= 1)
            onNodeWithContentDescription("Jump to newest post").performTouchInput { click() }
            waitForIdle()
            counts.rows = 0
            page = RoomShown(page.rows + many(1, first = 10_002), harbourFacts)
            waitForIdle()
            assertEquals(1, counts.rows)
            page = RoomShown(page.rows.toList(), harbourFacts)
            waitForIdle()
            assertEquals(1, counts.rows)
        }
    }

    // What it says to the core

    @Test
    fun `posts that are missing are asked for before they're reached, and once`() {
        val heard = ArrayList<OnRoomPage>()
        val gap = there(RowKey.Gap(0), null, Shown.Gap(isComing = false), null)
        var page by mutableStateOf(RoomShown(listOf<RoomPageRow>(gap) + many(40, first = 100), harbourFacts))
        screen({ Room(page, does = { heard += it }) }) {
            assertEquals(emptyList<OnRoomPage>(), heard.filterIsInstance<OnRoomPage.Older>())
            drags(500f)
            drags(500f)
            drags(500f)
            page = RoomShown(page.rows.toList(), harbourFacts)
            waitForIdle()
            assertEquals(listOf(OnRoomPage.Older(0)), heard.filterIsInstance<OnRoomPage.Older>())
        }
    }

    @Test
    fun `what is read is said after a second of rest`() {
        val heard = ArrayList<OnRoomPage>()
        screen({ Room(RoomShown(many(80), harbourFacts), does = { heard += it }) }) {
            mainClock.advanceTimeBy(1_100)
            waitForIdle()
            assertEquals(listOf<OnRoomPage>(OnRoomPage.HasRead(80)), heard.filterIsInstance<OnRoomPage.HasRead>())
            drags(300f)
            mainClock.advanceTimeBy(1_100)
            assertEquals(listOf<OnRoomPage>(OnRoomPage.HasRead(80)), heard.filterIsInstance<OnRoomPage.HasRead>())
        }
    }

    // What the person does

    private fun menu(offered: Offered = all, facts: RoomPageFacts = harbourFacts, does: AndroidComposeUiTest<ComponentActivity>.(ArrayList<OnRoomPage>, ArrayList<ToRoom>) -> Unit) {
        val heard = ArrayList<OnRoomPage>()
        val led = ArrayList<ToRoom>()
        screen({ Room(RoomShown(harbourRows, facts), offered = offered, does = { heard += it }, goes = { led += it }) }) {
            onNodeWithText("do we round", substring = true).performTouchInput { longClick() }
            waitForIdle()
            does(heard, led)
        }
    }

    @Test
    fun `reply, agree and copy`() {
        menu { _, led ->
            onNodeWithText("Reply").performTouchInput { click() }
            assertEquals(listOf<ToRoom>(ToRoom.Answer(4, "Juniper", map)), led)
        }
        menu { heard, _ ->
            onNodeWithText("Agree").performTouchInput { click() }
            assertEquals(listOf<OnRoomPage>(OnRoomPage.Agrees(4)), heard.filterIsInstance<OnRoomPage.Agrees>())
        }
        menu { _, led ->
            onNodeWithText("Copy").performTouchInput { click() }
            assertEquals(listOf<ToRoom>(ToRoom.Copy(map)), led)
        }
    }

    @Test
    fun `what can't be done isn't offered`() {
        menu(all.copy(answers = false)) { _, _ ->
            onNodeWithText("Reply").assertDoesNotExist()
            onNodeWithText("Agree").assertExists()
        }
        menu(facts = harbourFacts.copy(canPost = false)) { _, _ ->
            onNodeWithText("Reply").assertDoesNotExist()
            onNodeWithText("Agree").assertDoesNotExist()
            onNodeWithText("Copy").assertExists()
        }
    }

    private val mayReport = all.copy(reports = true)

    @Test
    fun `a long press on a post that can be reported`() = looks("report-room-menu", listOf(Display.Light, Display.Small, Display.Large), before = {
        onNodeWithText("do we round", substring = true).performTouchInput { longClick() }
    }) { Room(RoomShown(harbourRows, harbourFacts), offered = mayReport) }

    private fun AndroidComposeUiTest<ComponentActivity>.offersOf(text: String) =
        onNodeWithText(text, substring = true).fetchSemanticsNode().config.getOrNull(SemanticsActions.CustomActions).orEmpty().map { it.label }

    @Test
    fun `a post of a Fonso can be reported, last and with nothing but its own words`() {
        menu(mayReport) { _, led ->
            onNodeWithText("Report…").performTouchInput { click() }
            assertEquals(listOf<ToRoom>(ToRoom.Report(map)), led)
            assertEquals("Report(..)", led.single().toString())
        }
        menu(mayReport, harbourFacts.copy(canPost = false)) { _, _ -> onNodeWithText("Report…").assertExists() }
        // One that has left the room, so that nobody knows which Fonso it was.
        val gone = post(5, Author(Who.Member(null), "Bramble"), "The wide one is gone.", at(14, 0))
        val unknown = post(6, Author(Who.Unknown, null), "Who has the key?", at(14, 1))
        val own = post(7, you, "I have the key.", at(14, 2))
        val rows = harbourRows + listOf(gone, unknown, own) + waits("p1", "And the wide one.", sending)
        val led = ArrayList<ToRoom>()
        screen({ Room(RoomShown(rows, harbourFacts), offered = mayReport, goes = { led += it }) }) {
            assertEquals(listOf("Reply", "Agree", "Copy", "Report…"), offersOf("The wide one is gone."))
            for (text in listOf("Who has the key?", "I have the key.", "And the wide one.")) assertFalse(text, "Report…" in offersOf(text))
        }
        // The person's own words that a post quotes stay out of it.
        screen({ Room(RoomShown(harbourRows.take(2), harbourFacts), offered = mayReport, goes = { led += it }) }) {
            val report = onNodeWithText("Then I order it now.").fetchSemanticsNode().config[SemanticsActions.CustomActions].last()
            runOnUiThread { report.action() }
            assertEquals(listOf<ToRoom>(ToRoom.Report("Then I order it now.")), led)
        }
        menu { _, _ -> onNodeWithText("Report…").assertDoesNotExist() }
    }

    /** Nobody who hears the page can hold a finger on a post. */
    @Test
    fun `TalkBack offers the same with each part of a post`() {
        val heard = ArrayList<OnRoomPage>()
        screen({ Room(RoomShown(harbourRows, harbourFacts), does = { heard += it }) }) {
            val actions = onNodeWithText("do we round", substring = true).fetchSemanticsNode().config[SemanticsActions.CustomActions]
            assertEquals(listOf("Reply", "Agree", "Copy"), actions.map { it.label })
            runOnUiThread { actions[1].action() }
            assertEquals(listOf<OnRoomPage>(OnRoomPage.Agrees(4)), heard.filterIsInstance<OnRoomPage.Agrees>())
        }
    }

    @Test
    fun `the members, the way back, and the question that was answered`() {
        val led = ArrayList<ToRoom>()
        val wanted = ArrayList<Did>()
        screen({ Room(RoomShown(harbourRows, harbourFacts), changes = { wanted += it }, goes = { led += it }) }) {
            onNodeWithContentDescription("Members").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            onNodeWithText("The wider one is fine.", useUnmergedTree = false).performTouchInput { click() }
            assertEquals(listOf<Did>(Did.Look(Look.Members)), wanted)
            assertEquals(listOf(ToRoom.Back, ToRoom.Question(QuestionId("ask_sign"))), led)
        }
    }

    @Test
    fun `earlier posts, a post that waits, and a remark that was read`() {
        val heard = ArrayList<OnRoomPage>()
        val gap = there(RowKey.Gap(7), null, Shown.Gap(isComing = false), null)
        val rows = listOf<RoomPageRow>(gap) + waits("p2", "And the wide one.", away(Command.TryNow, Command.Edit, Command.Delete))
        screen({ Room(RoomShown(rows, harbourFacts), remark = Sentence(R.string.refused_code, null, emptyList()), does = { heard += it }) }) {
            heard.clear()
            onNodeWithText("Show earlier posts").performTouchInput { click() }
            onNodeWithText("Try now").performTouchInput { click() }
            onNodeWithText("Edit").performTouchInput { click() }
            onNodeWithText("Delete").performTouchInput { click() }
            onNodeWithContentDescription("Dismiss").performTouchInput { click() }
            fun post(what: OnMessage) = OnRoomPage.WithPost(OnPost(MessageId("p2"), what))
            assertEquals(listOf(OnRoomPage.Older(7), post(OnMessage.TryNow), post(OnMessage.Edit), post(OnMessage.Delete), OnRoomPage.HasReadRemark), heard)
        }
    }

    // Small rules

    @Test
    fun `a day is named where it begins, and again below a gap`() {
        val rows = listOf(
            post(1, fonso("Moss"), "a", at(9, 0, 1)), there(RowKey.New, at(9, 1), Shown.New), post(2, fonso("Moss"), "b", at(9, 1)), there(RowKey.Gap(2), null, Shown.Gap(false), null),
            post(9, fonso("Moss"), "c", at(9, 2)),
        )
        val day: (Long, Long) -> Boolean = { one, other -> one / 86_400_000 == other / 86_400_000 }
        assertEquals(listOf(at(9, 0, 1), at(9, 1), null, null, at(9, 2)), rows.indices.map { beginsDay(rows, it, day) })
    }

    @Test
    fun `the beginning of a post stands on one line`() {
        assertEquals("a b c", beginning(" a\n\nb\tc "))
        assertEquals("x".repeat(90) + "…", beginning("x".repeat(200)))
    }
}
