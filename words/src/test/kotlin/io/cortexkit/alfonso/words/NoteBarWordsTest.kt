package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.notes.Bar
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.notes.SetNumber
import io.cortexkit.alfonso.bridge.notes.Way
import io.cortexkit.alfonso.bridge.notes.WayOut
import org.junit.Assert.assertEquals
import org.junit.Test

/** What the bar below a document says of notes that hang, beside the button that ends their waiting. */
class NoteBarWordsTest {
    private val studio = ComputerName("studio", null)

    /** Three notes are open, and the button deletes only what may have arrived. */
    @Test
    fun `whoever can delete what hangs reads what that is`() {
        val none = Count(0, 0, 0)
        fun says(end: WayOut, holds: Count, isMoving: Boolean): List<String> {
            val way = Way.Waits(SetNumber("s"), end, holds, isMoving)
            val bar = Bar(notes = 4, open = 3, newAnswers = 0, onTheirWay = holds, toSend = none, unfinished = none, way = way, notSent = null, isSent = false)
            return listOf(Finished.text(NoteWords.sending(bar, "Juniper", studio)!!), Finished.text(NoteWords.wayOut(way)))
        }
        val one = Count(1, 0, 0)
        assertEquals(listOf("Your last note may have arrived. Juniper is moving to another computer.", "Delete note"), says(WayOut.Delete, one, isMoving = true))
        assertEquals(listOf("Your last note may have arrived. Sends as soon as studio can be reached.", "Delete note"), says(WayOut.Delete, one, isMoving = false))
        assertEquals(
            listOf("What you sent last may have arrived: 2 notes and 1 reply. Juniper is moving to another computer.", "Delete them"), says(WayOut.Delete, Count(2, 1, 0), isMoving = true),
        )
        assertEquals(listOf("Juniper is moving to another computer.", "Edit"), says(WayOut.TakeBack, one, isMoving = true))
    }
}
