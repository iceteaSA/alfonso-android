package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import java.time.Instant
import java.time.ZoneId
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Test

/** A day above a list is "Today". Between other words it's a date. */
class DaysInSentencesTest {
    private val now = at("2025-12-24T12:00:00Z")
    private fun at(moment: String) = Instant.parse(moment).toEpochMilli()
    private fun day(at: Long) = Piece.Time(at, TimeForm.Day)
    private fun says(vararg pieces: Piece, clock: Clock = utc) = Finished.text(SharedSentence(Language.English, pieces.asList()).asOf(clock, now, steady = 0))

    @Test
    fun `a day alone has the name that people give it`() {
        assertEquals("Today", says(day(now)))
        assertEquals("Yesterday", says(day(now - DAY)))
        assertEquals("22 Dec", says(day(now - 2 * DAY)))
    }

    @Test
    fun `a day inside of a sentence is a date, with the year if that is another one`() {
        fun restored(at: Long, clock: Clock = utc) = says(Piece.Words("Restoring a backup from "), day(at), clock = clock)
        assertEquals("Restoring a backup from 24 Dec", restored(now))
        assertEquals("Restoring a backup from 23 Dec", restored(now - DAY))
        val newYear = at("2025-01-01T00:30:00Z")
        assertEquals("Restoring a backup from 1 Jan", restored(newYear))
        val west = Clock(ZoneId.of("America/Los_Angeles"), Locale.UK) { if (it == "dMMMyyyy") "d MMM yyyy" else "d MMM" }
        assertEquals("the year is that of the phone's time zone", "Restoring a backup from 31 Dec 2024", restored(newYear, west))
        assertEquals("It ends on 3 Jan 2027.", says(Piece.Words("It ends on "), day(at("2027-01-03T12:00:00Z")), Piece.Words(".")))
    }
}
