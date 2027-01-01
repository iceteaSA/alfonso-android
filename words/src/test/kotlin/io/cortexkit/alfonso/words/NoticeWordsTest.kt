package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Paragraph
import io.cortexkit.alfonso.bridge.changes.MuteScope
import io.cortexkit.alfonso.bridge.changes.MuteTime
import io.cortexkit.alfonso.bridge.notices.Attachment
import io.cortexkit.alfonso.bridge.notices.Full
import io.cortexkit.alfonso.bridge.notices.LeadsTo
import io.cortexkit.alfonso.bridge.notices.MuteKey
import io.cortexkit.alfonso.bridge.notices.Muted
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.bridge.notices.NoticeKind
import io.cortexkit.alfonso.bridge.notices.Resolved
import io.cortexkit.alfonso.bridge.notices.Row
import io.cortexkit.alfonso.bridge.notices.Told
import io.cortexkit.alfonso.bridge.notices.Who
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import org.junit.Assert.assertEquals
import org.junit.Test
import java.time.Instant

class NoticeWordsTest {
    private val now = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
    private val moss = Who.Fonso(FonsoId("moss"), "Moss")
    private val stuck = NoticeKind("stuck work")
    private val nameless = NoticeKind(null)

    private fun text(sentence: Sentence) = Finished.text(sentence)
    private fun text(timed: Timed) = Finished.text(timed)

    @Test
    fun `who has sent it, and which notices are like it`() {
        assertEquals("Moss", text(NoticeWords.who(moss)))
        assertEquals("Morning round", text(NoticeWords.who(Who.Automation("Morning round", FonsoId("moss")))))
        assertEquals("the computer speaks as the app", "Alfonso", text(NoticeWords.who(Who.App)))
        assertEquals("From Moss about stuck work", text(NoticeWords.like(moss, stuck)))
        assertEquals("nobody sees the computer's own key for a kind", "Some notices from Moss", text(NoticeWords.like(moss, nameless)))
        assertEquals("All notices from Alfonso", text(NoticeWords.like(Who.App, null)))
        assertEquals("Notices about stuck work from Moss", text(NoticeWords.choice(moss, stuck, MuteScope.Kind)))
        assertEquals("Some notices from Moss", text(NoticeWords.choice(moss, nameless, MuteScope.Kind)))
        assertEquals("All notices from Moss", text(NoticeWords.choice(moss, stuck, MuteScope.Sender)))
        assertEquals("a name can't break a sentence", "All notices from A B", text(NoticeWords.like(Who.Other("A\nB"), null)))
    }

    @Test
    fun `a notice can arrive before the phone knows the Fonso who sent it`() {
        val who = Who.Fonso(FonsoId("moss"), "\n")
        assertEquals("Fonso", text(NoticeWords.who(who)))
        assertEquals("From a Fonso about stuck work", text(NoticeWords.like(who, stuck)))
        assertEquals("Some notices from a Fonso", text(NoticeWords.choice(who, nameless, MuteScope.Kind)))
        assertEquals("Notices about stuck work from a Fonso", text(NoticeWords.choice(who, stuck, MuteScope.Kind)))
        assertEquals("All notices from a Fonso", text(NoticeWords.choice(who, stuck, MuteScope.Sender)))
        assertEquals("notices_about_unknown", Finished.keyOf(NoticeWords.choice(who, stuck, MuteScope.Kind)))
    }

    @Test
    fun `how long ago, and when that changes`() {
        fun age(ago: Long) = Ages.worded(now - ago, now)
        assertEquals(listOf("just now", "5 min ago", "1 hr ago", "23 hr ago", "1 day ago", "9 days ago"), listOf(30 * SECOND, 5 * MINUTE, HOUR, 23 * HOUR, DAY, 9 * DAY).map { text(age(it)) })
        for (ago in listOf(30 * SECOND, 5 * MINUTE + 3, HOUR + 7, DAY + HOUR)) {
            val changesAt = age(ago).changesAt!!
            assertEquals("until then it's the same", text(age(ago)), text(Ages.worded(now - ago, changesAt - 1)))
            assertEquals("and from then on another one", false, text(age(ago)) == text(Ages.worded(now - ago, changesAt)))
        }
    }

    @Test
    fun `what stands below an open notice`() {
        val row = Row(NoticeKey(ComputerKey("k"), 1), moss, "A price", null, read = null, filedInEnglish = false,
            isSaid = false, isUrgent = false, isUnread = false, resolved = null, attachments = emptyList(), updatedAt = now - 2 * HOUR)
        val full = Full(row, null, now - 3 * HOUR, null)
        assertEquals("Created 3 hr ago · Updated 2 hr ago", text(NoticeWords.times(full, now)))
        assertEquals("the first of the two that changes", now + HOUR, NoticeWords.times(full, now).changesAt)
        assertEquals("Updated 2 hr ago", text(NoticeWords.times(full.copy(createdAt = null), now)))
        assertEquals("✓ Resolved · It answers again", text(NoticeWords.resolved(Resolved("It answers again", null), now, utc)))
        assertEquals("✓ Resolved", text(NoticeWords.resolved(Resolved(null, null), now, utc)))
        val ours = listOf(Paragraph(listOf(SharedSentence(Language.German, listOf(Piece.Words("Sie antwortet wieder."))))))
        assertEquals("✓ Resolved · Sie antwortet wieder.", text(NoticeWords.resolved(Resolved("It answers again", ours), now, utc)))
        // A time in the service's sentence stays in it, and the line changes when that reads differently.
        val until = listOf(Paragraph(listOf(SharedSentence(Language.English, listOf(Piece.Words("Paused until "), Piece.Time(now + HOUR, TimeForm.Moment), Piece.Words("."))))))
        val paused = NoticeWords.resolved(Resolved(null, until), now, utc)
        assertEquals("✓ Resolved · Paused until ${utc.time(now + HOUR)}.", text(paused))
        assertEquals(Piece.Time(now + HOUR, TimeForm.Moment).words(utc, now, isAlone = false).changesAt, paused.changesAt)
        assertEquals("Attachment", text(NoticeWords.attachment(Attachment(null, LeadsTo.Nowhere, null))))
        assertEquals("Offer", text(NoticeWords.attachment(Attachment("Offer", LeadsTo.Nowhere, null))))
    }

    @Test
    fun `what is muted, and what couldn't be done`() {
        val muted = Muted(MuteKey(ComputerKey("k"), 1), moss, stuck, now + 2 * DAY, isEnding = false)
        assertEquals("Notices about stuck work from Moss", text(NoticeWords.muted(muted)))
        assertEquals("Until Fri 14:06", text(NoticeWords.until(muted, now, utc)))
        assertEquals("Until you turn it off", text(NoticeWords.until(muted.copy(until = null), now, utc)))
        assertEquals("Muted (3)", text(NoticeWords.mutedCount(3)))
        assertEquals(listOf("For a day", "For a week", "Until I turn notices back on"), MuteTime.entries.map { text(NoticeWords.time(it)) })
        val studio = ComputerName("studio", null)
        assertEquals("Couldn’t read notices from studio. Trying again.", text(NoticeWords.unread(studio)))
        assertEquals(
            listOf(
                "This notice is no longer available.", "These notices can’t be muted with that choice.", "The computer didn’t make the change.",
                "The phone couldn’t reach studio, so nothing was changed.",
            ),
            listOf(Told.NotThere, Told.NotMuted, Told.NotChanged, Told.NotSent(studio)).map { text(NoticeWords.told(it)) },
        )
    }
}
