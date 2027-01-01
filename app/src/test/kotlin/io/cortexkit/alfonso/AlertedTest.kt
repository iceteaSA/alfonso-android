package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.AddingFacts
import io.cortexkit.alfonso.bridge.AllTold
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.alerts.Ticket
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Kind as CardKind
import io.cortexkit.alfonso.bridge.devices.Place
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.navigation.Target as Outside
import io.cortexkit.alfonso.navigation.Where
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import io.cortexkit.alfonso.bridge.join.Page as JoinPage

class AlertedTest {
    private val studio = ComputerKey("studio")
    private val homePc = ComputerKey("home-pc")
    private val question = Target.Question(studio, QuestionId("q1"))
    private val approval = Target.Approval(studio, ApprovalId("1"), 0)

    @Test
    fun `a tapped alert leads to the page of what it's about`() {
        assertEquals(Outside.Page(Destination.Question(QuestionId("q1"), studio)), placeOf(question))
        assertEquals("two computers can have the same number", Outside.Page(Destination.Approval(studio, ApprovalId("1"))), placeOf(approval))
        assertEquals(Outside.Message(FonsoId("juniper"), "call 7", sent = 5), placeOf(Target.Message(studio, FonsoId("juniper"), "s", "call 7", eventAtMs = 5, "broca", "opencode")))
        assertEquals("what nobody can name leads to the bell", Outside.Bell, placeOf(Target.Bell))
        assertEquals("a computer that was added has its row there", Outside.Bell, placeOf(Target.Additions))
        assertEquals("two computers count their notices from 1", Outside.Notices(NoticeKey(studio, 7)), placeOf(Target.Notice(studio, 7)))
        assertEquals("one alert for several of them", Outside.Notices(null), placeOf(Target.Notices))
        assertNull("the sheet opens itself", placeOf(Target.Confirmation(studio, "r", 0)))
    }

    /** Of the core only this rule: whatever page is shown but the account's, it forgets that an alert was tapped. */
    private class ForgetfulCore : Sends {
        val heard = ArrayList<Kind>()
        var looks = 0
        var isLooking = false

        override fun send(kind: Kind): Long {
            heard += kind
            if (kind == Kind.Account(OnAccount.AlertTapped)) {
                isLooking = true
                looks++
            }
            if (kind is Kind.Show && kind.view != View.Account || kind is Kind.Open && kind.page !is OpenPage.Card) isLooking = false
            return heard.size.toLong()
        }
    }

    @Test
    fun `an alert of the account waits on its own page until the core knows where it leads`() {
        val core = ForgetfulCore()
        val pages = OpenPages(core, { error("no chat is opened here") }, ::needsAtHome, ::needs)
        val navigator = Navigator {}
        // As in the app: what is open goes to the core a moment after the navigator has moved.
        fun follows() = pages.follows(navigator.where.value, null)
        follows()

        navigator.taps(Target.Account, core, ticket = Ticket("first"))
        follows()
        assertTrue("the core still looks for what the alert was about", core.isLooking)
        assertEquals(listOf(Destination.Arrived), navigator.where.value.above)
        assertEquals(1, core.looks)

        navigator.taps(Target.Account, core, ticket = Ticket("first"))
        assertEquals("the same intent doesn't tell the core again", 1, core.looks)
        navigator.taps(Target.Account, core, ticket = Ticket("second"))
        follows()
        assertEquals("the page is there already, and it's another alert", 2, core.looks)

        navigator.open(Sheet.Bell)
        follows()
        navigator.back()
        follows()
        assertTrue("the bell was open over it", core.isLooking)

        val card = CardId(CardKind.Device, "d1")
        navigator.goesTo(Place.Page(card))
        follows()
        assertEquals("back leads home and not to a page that waits for nothing", listOf(Destination.Device(card)), navigator.where.value.above)
        assertEquals(Kind.Open(OpenPage.Card(card)), core.heard.last())
    }

    @Test
    fun `an alert that a computer was added opens the bell, and the core hears of each tap once`() {
        val core = ForgetfulCore()
        val navigator = Navigator {}
        val tapped = Kind.Account(OnAccount.AdditionTapped)
        navigator.taps(Target.Additions, core, Ticket("first"))
        navigator.taps(Target.Additions, core, Ticket("first"))
        assertEquals(Where(sheet = Sheet.Bell), navigator.where.value)
        assertEquals("the same intent comes again with each new activity", listOf<Kind>(tapped), core.heard)
        navigator.taps(Target.Additions, core, Ticket("second"))
        assertEquals("the bell is open already, and it's another alert", listOf<Kind>(tapped, tapped), core.heard)
    }

    @Test
    fun `several cards and a deletion of the account lead to the bell`() {
        for (place in listOf(Place.Bell, Place.Page(CardId(CardKind.Deletion, "x")))) {
            val navigator = Navigator {}
            navigator.taps(Target.Account, ForgetfulCore())
            navigator.goesTo(place)
            assertEquals("$place", Where(sheet = Sheet.Bell), navigator.where.value)
        }
    }

    @Test
    fun `the account alert opens and queries the request before the first pairing`() {
        val core = ForgetfulCore()
        val navigator = Navigator {}
        val pages = OpenPages(core, { error("no chat is opened here") }, ::needsAtHome, ::needs)
        navigator.stands(readyApp.copy(stage = Stage.NoComputer, joining = JoinPage.NoComputer(false)), isAsked = false)
        navigator.setupWaits(true)
        navigator.goesTo(Ticket("a"), Target.Account, core)
        pages.follows(navigator.where.value, null)
        assertEquals(listOf(Kind.Show(View.Account), Kind.Account(OnAccount.SetupAlertTapped)), core.heard.takeLast(2))

        val card = CardId(CardKind.Device, "first")
        navigator.goesTo(Place.SetupRequest(card))
        pages.follows(navigator.where.value, null)
        assertEquals(listOf(Destination.Device(card, overSetup = true)), navigator.where.value.above)
        assertEquals(Kind.Open(OpenPage.Card(card)), core.heard.last())
        assertTrue(navigator.back())
        navigator.goesTo(Place.SetupRequest(card))
        assertEquals(Where(), navigator.where.value)
    }

    private val readyApp = AppFacts(
        Stage.Ready, computers = emptyList(), storageFull = false, lost = null, joining = null, offersDemo = false, leaving = null, removal = noRemoval, adding = AddingFacts(false, null, null, emptyList(), emptyList(), null, before = null), accountTrouble = null, signedOut = null,
        alertsCantReach = false, untold = emptyList(), waits = null, departureWork = null, settled = emptyList(), done = emptyList(), told = AllTold(technical = null, asks = emptyList(), personas = emptyList()),
        ownDevice = null, ownName = null, accountAddress = null, accountComputers = null, unfinished = emptyList(), offer = null, lacks = emptyList(), hasVaultHold = false,
    )

    private fun Navigator.taps(alert: Target, core: Sends, ticket: Ticket = Ticket("a")) {
        stands(readyApp, isAsked = false)
        goesTo(ticket, alert, core)
    }

    @Test
    fun `no alert for what the person is looking at`() {
        fun at(vararg above: Destination, sheet: Sheet? = null) = Where(above = above.toList(), sheet = sheet)
        assertTrue("also when it was opened from the bell, which names no computer", isInFront(question, at(Destination.Question(QuestionId("q1"), null)), null, null))
        assertFalse(isInFront(question, at(Destination.Question(QuestionId("q2"), null)), null, null))
        assertTrue(isInFront(approval, at(Destination.Approval(studio, ApprovalId("1"))), null, null))
        assertFalse("the same number on another computer", isInFront(approval, at(Destination.Approval(homePc, ApprovalId("1"))), null, null))
        assertFalse("something lies over it", isInFront(question, at(Destination.Question(QuestionId("q1"), null), Destination.Computers), null, null))
        assertFalse("the bell lies over it", isInFront(question, at(Destination.Question(QuestionId("q1"), null), sheet = Sheet.Bell), null, null))
        assertFalse(isInFront(Target.Bell, at(), null, null))
        val room = RoomId("r")
        val post = Target.Room(studio, room, 4)
        assertTrue(isInFront(post, at(Destination.Room(room)), SeenPosts(room, 2L..4L), null))
        assertFalse("the post is out of sight", isInFront(post, at(Destination.Room(room)), SeenPosts(room, 1L..3L), null))
        assertFalse("nobody knows what is in sight", isInFront(post, at(Destination.Room(room)), null, null))
        assertFalse("those are the posts of the room before", isInFront(post, at(Destination.Room(room)), SeenPosts(RoomId("r2"), 2L..4L), null))
        assertFalse("something lies over it", isInFront(post, at(Destination.Room(room), Destination.Computers), SeenPosts(room, 2L..4L), null))
    }

    @Test
    fun `a question below the page of a call still gets its alerts`() {
        val underCall = Where(above = listOf(Destination.Question(QuestionId("q1"), null)))
        assertTrue(isInFront(question, underCall, null, null, isCovered = false))
        assertFalse("nobody sees the question", isInFront(question, underCall, null, null, isCovered = true))
    }

    @Test
    fun `no alert for what a chat has just shown`() {
        val juniper = FonsoId("juniper")
        val message = Target.Message(studio, juniper, "s", "call 7", eventAtMs = 5, "broca", "opencode")
        val chat = Where(Pane.Chat)
        for (alert in listOf(message, Target.Chat(juniper))) {
            assertTrue("$alert", isInFront(alert, chat, null, reads = juniper))
            assertFalse("they have scrolled up, or nobody knows", isInFront(alert, chat, null, reads = null))
            assertFalse("another one's chat is in front", isInFront(alert, chat, null, reads = FonsoId("moss")))
            for (pane in listOf(Pane.Board, Pane.Details)) assertFalse("the chat is ready beside the board, and nobody sees it", isInFront(alert, Where(pane), null, reads = juniper))
            assertFalse("a sheet lies over it", isInFront(alert, chat.copy(sheet = Sheet.Bell), null, reads = juniper))
            assertFalse("a page lies over it", isInFront(alert, chat.copy(above = listOf(Destination.Computers)), null, reads = juniper))
        }
        assertFalse("a question of the same Fonso isn't in its chat", isInFront(question, chat, null, reads = juniper))
    }
}
