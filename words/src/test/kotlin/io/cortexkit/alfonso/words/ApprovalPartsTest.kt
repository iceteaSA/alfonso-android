package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import org.junit.Assert.assertEquals
import org.junit.Test
import java.time.Instant
import java.util.Locale

class ApprovalPartsTest {
    @Test fun `preserves the table's spaces money and quotes and localizes the whole number`() {
        val french = object : Texts() {
            override val languageLocale = Locale.FRANCE
            override fun string(resource: Int) = "%1\$s"
            override fun plural(resource: Int, count: Int) = error("not a plural")
            override fun decimal(number: Double) = error("not a decimal")
            override fun amount(amount: java.math.BigDecimal) = amountIn(languageLocale, amount)
        }
        val parts = SharedSentence(Language.French, listOf(Piece.Name("\u2068مريم\u2069", Of.Fonso, "fonso-private"), Piece.Words(":  “"),
            Piece.Quote("clip", null), Piece.Words("” #"), Piece.Count(1234), Piece.Words(" · "), Piece.Money(1_123_456_789L, "USD")))
        val phrase = parts.copy(pieces = parts.pieces.dropLast(2))
        assertEquals("\u2068مريم\u2069:  “clip” #1\u202f234", french.write(phrase.applicationSentence()))
        assertEquals("\u2068مريم\u2069:  “clip” #1,234 · $1.123456789", Finished.write(parts.applicationSentence()))
        assertEquals("fonso-private", parts.namedFonso())
    }

    @Test fun `Android isolates a right-to-left name not isolated by the table`() {
        val name = SharedSentence(Language.English, listOf(Piece.Words("By "), Piece.Name("مريم", Of.Other, null), Piece.Words(".")))
        assertEquals("By \u2068مريم\u2069.", Finished.write(name.applicationSentence()))
    }

    @Test fun `standalone refusal knows whether the vault was identified`() {
        val why = NotHere.VaultIsAway
        assertEquals("The computer can’t be reached.", Finished.text(OutsideApprovalWords.notHere(why, null, null)))
        assertEquals("Unnamed computer can’t be reached.", Finished.text(OutsideApprovalWords.notHere(why, ComputerName("", null), null)))
    }

    @Test fun `the two clock parts keep their own next change`() {
        val at = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
        val now = Instant.parse("2026-12-23T13:00:00Z").toEpochMilli()
        val real = Piece.Time(at, TimeForm.Moment).words(utc, now, isAlone = true)
        assertEquals("14:06", Finished.write(real.words))
        assertEquals(Instant.parse("2026-12-24T00:00:00Z").toEpochMilli(), real.changesAt)
        val left = Piece.Countdown(5_000).words(0)
        assertEquals("5 s", Finished.write(left.words))
        assertEquals(1_000L, left.changesAt)
    }
}
