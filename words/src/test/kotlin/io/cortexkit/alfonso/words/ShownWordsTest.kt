package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.chat.Finding
import io.cortexkit.alfonso.bridge.chat.Shows
import io.cortexkit.alfonso.bridge.chat.Why
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.RoomState
import io.cortexkit.alfonso.bridge.threads.Group
import io.cortexkit.alfonso.bridge.threads.Phase
import io.cortexkit.alfonso.bridge.threads.Side
import io.cortexkit.alfonso.bridge.threads.ThreadPage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test

/** What a sentence may say depends on what stands beside it: messages that somebody reads, or a reason. */
class ShownWordsTest {
    private val studio = ComputerName("studio", null)
    private val noNews = "studio can’t be reached right now. New messages come when it answers again."

    private fun chat(shows: Shows, hasRows: Boolean) = Finished.text(ChatWords.shows(shows, "Juniper", studio, hasRows)!!)

    @Test
    fun `a chat that is there is never called one that can't be read`() {
        assertEquals(noNews, chat(Shows.Trouble(Why.Unreachable), hasRows = true))
        assertEquals("studio can’t be reached right now, so this chat can’t be read. It tries again by itself.", chat(Shows.Trouble(Why.Unreachable), hasRows = false))
        val every = listOf(
            Why.Private, Why.Archived, Why.LivesElsewhere, Why.TooOld, Why.Unlocking, Why.NotBackedUp, Why.NoLongerKept, Why.NotAllowed, Why.ProgramIsOff("Model Runner"), Why.Busy,
            Why.NotRunning, Why.Unreachable, Why.RefusesPhone, Why.Failed,
        )
        for (why in every) for (shows in listOf(Shows.Trouble(why), Shows.Closed(why))) {
            val says = chat(shows, hasRows = true)
            assertFalse("$shows: $says", says.startsWith("This chat can’t be") || listOf("so this chat can’t be", "so its chat can’t be", "read this chat", "read this conversation").any { it in says })
        }
        assertEquals("New messages of this chat can’t be read from studio with this version of Alfonso.", chat(Shows.Closed(Why.Unreachable), hasRows = true))
        assertEquals("This chat can’t be read from studio with this version of Alfonso.", chat(Shows.Closed(Why.Unreachable), hasRows = false))
    }

    @Test
    fun `the same in a room, in a conversation and in the search`() {
        fun room(trouble: BoardTrouble, hasRows: Boolean) = Finished.text(RoomWords.above(roomWith(trouble), now, hasRows)!!.words)
        assertEquals(noNews, room(BoardTrouble.Fails, hasRows = true))
        assertEquals("This room couldn’t be read just now. It fills in by itself.", room(BoardTrouble.Fails, hasRows = false))
        assertEquals("This version of Alfonso can’t read new posts in this room.", room(BoardTrouble.CantBeRead, hasRows = true))
        assertEquals("This version of Alfonso can’t read this room.", room(BoardTrouble.CantBeRead, hasRows = false))

        fun thread(phase: Phase, groups: List<Group>, computer: ComputerName? = studio) =
            Finished.text(ThreadWords.trouble(ThreadPage(phase, null, null, groups, moreOlder = false, moreNewer = false, olderFailed = false), computer)!!)
        val some = listOf(Group(Side.Chat, emptyList(), now))
        assertEquals(noNews, thread(Phase.Failed, some))
        assertEquals("The computer can’t be reached right now. New messages come when it answers again.", thread(Phase.Failed, some, computer = null))
        assertEquals("Couldn’t load the conversation.", thread(Phase.Failed, emptyList()))
        assertEquals("The computer doesn’t let this phone read new messages of this conversation.", thread(Phase.Refused, some))
        assertEquals("The computer didn’t allow this conversation to open.", thread(Phase.Refused, emptyList()))

        fun search(hasHits: Boolean) = Finished.text(ChatWords.finding(Finding.Failed, hasHits, studio)!!)
        assertEquals("studio can’t be reached right now, so older messages aren’t searched.", search(hasHits = true))
        assertEquals("Couldn’t search this chat.", search(hasHits = false))
    }

    @Test
    fun `a gap takes the place of no results but not a retry message`() {
        assertEquals("No results", Finished.text(ChatWords.finding(Finding.Found, hasHits = false, studio)!!))
        assertNull(ChatWords.finding(Finding.Found, hasHits = false, studio, hasGap = true))
        val failed = ChatWords.finding(Finding.Failed, hasHits = true, studio, hasGap = true)!!
        assertEquals("studio can’t be reached right now, so older messages aren’t searched.", Finished.text(failed))
    }

    private fun roomWith(trouble: BoardTrouble) = RoomPageFacts(
        title = "Harbour walk", RoomKind.Channel, RoomState.Active, fault = null, hub = null, person = null, canPost = true, isEmpty = false, isBehind = false, computer = null, computerName = studio,
        reach = Reach.Answering, trouble = trouble, goal = null, answers = null, names = emptyList(), offersAll = false,
    )

    /** Below the first sentence stands why. Where that says what still works, or that nobody knows yet, the first one can't say that nothing does. */
    @Test
    fun `only a phone that can't use its Fonsos is told so`() {
        val ends = "So you can’t use your Fonsos from here."
        val without = ProofReason.entries.filterNot { reason ->
            val after = Finished.text(JoinWords.page(Page.Paired("studio", Proof.NotAccepted(reason)))!!.text!!)
            assertEquals("the same on the home page", after, Finished.text(JoinWords.notConfirmed(reason, studio)))
            after.endsWith(ends)
        }
        assertEquals(setOf(ProofReason.RevokedLater, ProofReason.ListTooOld, ProofReason.Invalid), without.toSet())
        assertEquals("The phone is paired, but studio couldn’t confirm that this is the real Alfonso app.", Finished.text(JoinWords.notConfirmed(ProofReason.RevokedLater, studio)))
    }

    private companion object {
        const val now = 1_800_000_000_000
    }
}
