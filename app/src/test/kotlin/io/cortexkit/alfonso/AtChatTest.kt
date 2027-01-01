package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.OnRefused
import io.cortexkit.alfonso.bridge.chat.Own
import io.cortexkit.alfonso.bridge.chat.Person
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Stands
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.causes.MessageStanding
import org.junit.Assert.assertEquals
import org.junit.Test

class AtChatTest {
    private fun row(says: Says) = Row("r", language = "en", at = null, Above.Apart, under = null, isStopped = false, says)
    private fun own(look: MessageLook) = row(Says.Own(Own(
        id = MessageId("m"), text = "Hello", quote = null, files = emptyList(), standing = MessageStanding(look, null, emptyList(), null),
        helpOn = null, programCard = null, takingBack = null, showsState = true, accountWait = null, showsWaitStrip = false, showsWaitSummary = false,
        takeBackFirst = look == MessageLook.Taken, finishEdit = false, editFirst = false, warnTwoCopies = false, offersModels = false, time = "14:05",
    )))
    private val elsewhere = row(
        Says.Person(Person("Hello", null, null, emptyList(), Stands.Failed, null, null, showsStands = true, MessageId("m"), OnRefused.entries, offersDelete = false, isTakenBack = false, stays = null, "14:05")),
    )

    /** The first "Edit" only stops such a message at its computer, and without a second one the words would never come into the field. */
    @Test
    fun `a message that its computer has is edited with two commands, and every other one with one`() {
        fun twice(row: Row, what: OnMessage, id: String = "m") = isGivenTwice(listOf(row), MessageId(id), what)
        for (row in listOf(own(MessageLook.Taken), elsewhere)) {
            assertEquals(true, twice(row, OnMessage.Edit))
            assertEquals(false, twice(row, OnMessage.Edit, id = "another"))
            assertEquals("it would go out twice", false, twice(row, OnMessage.SendAgain))
        }
        assertEquals(true, twice(own(MessageLook.Taken), OnMessage.Delete))
        assertEquals("it's only on this phone", false, twice(own(MessageLook.OnItsWay), OnMessage.Edit))
    }
}
