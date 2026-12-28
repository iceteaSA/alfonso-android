package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import org.junit.Assert.assertEquals
import org.junit.Test

class TroubleWordsTest {
    @Test fun `a length of time is written in at most two units and is never nothing`() {
        val samples = listOf(0L to "1 second", 750L to "1 second", 2_000L to "2 seconds", 59_999L to "59 seconds", 60_000L to "1 minute", 90_000L to "1 minute, 30 seconds",
            10_800_000L to "3 hours", 11_100_500L to "3 hours, 5 minutes", 691_200_000L to "8 days")
        for ((millis, expected) in samples) assertEquals(expected, Finished.text(Spans.length(millis)))
    }

    @Test fun `cause pieces preserve the approval isolation and format quantities in place`() {
        val sentence = Sentence(Language.English, listOf(Piece.Words("On "), Piece.Name("مرسى", Of.Computer, null), Piece.Words(": "),
            Piece.Size(4_000L), Piece.Words(" · "), Piece.Money(14_200_000_000L, "USD")))
        assertEquals("On \u2068مرسى\u2069: 4 KB · $14.20", Finished.text(sentence.applicationSentence { error("not a deadline") }))
    }

    @Test fun `money keeps nonzero digits below a cent`() {
        val sentence = Sentence(Language.English, listOf(Piece.Money(1_020_000L, "USD")))
        assertEquals("$0.00102", Finished.text(sentence.applicationSentence()))
    }
}
