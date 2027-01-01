package io.cortexkit.alfonso

import io.cortexkit.alfonso.ui.ReportReason
import io.cortexkit.alfonso.ui.ReportStands
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

/** What becomes of a report between the form and whoever sends it. */
class ReportsTest {
    /** A service that answers when the test says so. */
    private class Service : SendsReport {
        val heard = ArrayList<ReportDraft>()
        lateinit var answers: (ReportEnd) -> Unit

        override fun send(draft: ReportDraft, then: (ReportEnd) -> Unit) {
            heard += draft
            answers = then
        }
    }

    private val service = Service()
    private val reports = Reports()

    private fun begun(words: String = "Dry until five", by: SendsReport = service): OpenReport {
        reports.begins(words, by)
        return checkNotNull(reports.open.value)
    }

    @Test
    fun `a report that arrives goes out once, with what was chosen and written`() {
        val report = begun()
        report.chooses(ReportReason.Deceptive)
        report.writes("It’s wet at noon.")
        report.sends()
        report.sends()
        assertEquals(ReportStands.UnderWay, report.stands)
        assertEquals(1, service.heard.size)
        val draft = service.heard.single()
        assertTrue(draft.id, Regex("[0-9a-f]{32}").matches(draft.id))
        assertEquals(ReportDraft(draft.id, ReportReason.Deceptive, "Dry until five", "It’s wet at noon."), draft)

        reports.closes(report)
        assertNotNull("nothing closes it while it's under way", reports.open.value)
        report.chooses(ReportReason.Other)
        report.writes("Something else")
        assertEquals("what is under way can't change", ReportReason.Deceptive to "It’s wet at noon.", report.reason to report.note)

        service.answers(ReportEnd.Sent)
        assertEquals(ReportStands.Sent, report.stands)
        service.answers(ReportEnd.Failed)
        assertEquals("only the first answer counts", ReportStands.Sent, report.stands)
        report.sends()
        assertEquals(1, service.heard.size)
        reports.closes(report)
        assertNull(reports.open.value)
    }

    @Test
    fun `nothing goes out without a reason`() {
        val report = begun()
        report.writes("It’s wet at noon.")
        report.sends()
        assertEquals(ReportStands.ToFillIn, report.stands)
        assertEquals(emptyList<ReportDraft>(), service.heard)
    }

    @Test
    fun `whatever goes wrong, everything stays, and nothing is tried again by itself`() {
        for ((end, stands) in listOf(ReportEnd.Failed to ReportStands.Failed, ReportEnd.Later to ReportStands.Later, ReportEnd.Limited to ReportStands.Limited)) {
            val report = begun()
            report.chooses(ReportReason.Hate)
            report.writes("The third word")
            val before = service.heard.size
            report.sends()
            service.answers(end)
            assertEquals(stands, report.stands)
            assertEquals(ReportReason.Hate to "The third word", report.reason to report.note)
            assertSame(report, reports.open.value)
            assertEquals(before + 1, service.heard.size)
            reports.closes(report)
        }
    }

    @Test
    fun `another try has the same id, and another content a new one`() {
        val report = begun()
        fun sent(): String {
            report.sends()
            service.answers(ReportEnd.Failed)
            return service.heard.last().id
        }
        report.chooses(ReportReason.Hate)
        val first = sent()
        assertEquals(first, sent())
        report.writes("The third word")
        val second = sent()
        assertNotEquals(first, second)
        assertEquals(second, sent())
        report.chooses(ReportReason.Violence)
        val third = sent()
        assertFalse(third in listOf(first, second))
        // Back to what was sent before the last try: the service has heard of another report since then.
        report.chooses(ReportReason.Hate)
        assertFalse(sent() in listOf(first, second, third))
    }

    @Test
    fun `in the demo nothing goes out, and the form says so`() {
        val report = begun(by = checkNotNull(sendsReport(isDebug = true, isTestWorld = false, isDemo = true)))
        report.chooses(ReportReason.Other)
        report.sends()
        assertEquals(ReportStands.InDemo, report.stands)
        assertEquals(ReportReason.Other, report.reason)
    }

    @Test
    fun `no released app offers it, and no app with a real computer`() {
        for (isTestWorld in listOf(false, true)) for (isDemo in listOf(false, true)) assertNull(sendsReport(isDebug = false, isTestWorld, isDemo))
        assertNull(sendsReport(isDebug = true, isTestWorld = false, isDemo = false))
        assertSame(InTheDemo, sendsReport(isDebug = true, isTestWorld = true, isDemo = false))
    }

    @Test
    fun `the words end after 2,000 letters and the note after 1,000, as people count them`() {
        val report = begun("🌊".repeat(2_001))
        assertEquals("🌊".repeat(2_000), report.words)
        report.writes("🌊".repeat(1_001))
        assertEquals("🌊".repeat(1_000), report.note)
        reports.closes(report)
        assertEquals("exactly as they were marked, with their blanks", " a\n\nb ", begun(" a\n\nb ").words)
    }

    @Test
    fun `there is one form at a time, and none about nothing`() {
        reports.begins(" \n", service)
        assertNull(reports.open.value)
        val first = begun("the first")
        reports.begins("the second", service)
        assertSame(first, reports.open.value)
    }

    @Test
    fun `an answer for the account before this one changes nothing`() {
        val before = begun()
        before.chooses(ReportReason.Hate)
        before.sends()
        reports.forget()
        val now = begun("the next")
        service.answers(ReportEnd.Sent)
        assertEquals(ReportStands.ToFillIn, now.stands)
        assertSame(now, reports.open.value)
    }

    @Test
    fun `a delayed tap from a discarded form cannot send through a new account`() {
        val old = begun("first account")
        old.chooses(ReportReason.Other)
        val tap = old::sends
        reports.forget()
        val current = begun("second account")
        reports.closes(old)
        assertSame(current, reports.open.value)
        tap()
        assertTrue("discarded report was sent", service.heard.isEmpty())
        current.chooses(ReportReason.Other)
        current.sends()
        assertEquals("second account", service.heard.single().words)
    }

    @Test
    fun `a delayed tap after cancelling an edited report cannot send it`() {
        val old = begun()
        old.chooses(ReportReason.Other)
        reports.closes(old)
        old.sends()
        assertTrue("cancelled report was sent", service.heard.isEmpty())
    }

    @Test
    fun `the preview and report exclude invalid characters before counting`() {
        val controls = (0..159).filter { Character.isISOControl(it) && it !in listOf(9, 10, 13) }.map { it.toChar() }.joinToString("")
        val invalid = "$controls\uD800\u0000\uDC00"
        reports.begins(invalid, service)
        assertNull(reports.open.value)
        val selected = " \t\r\n" + "🪁".repeat(1_996)
        val note = "🌊".repeat(1_000)
        val report = begun(invalid + selected + "!")
        report.writes(invalid + note + "!")
        assertEquals(selected, report.words)
        assertEquals(note, report.note)
        report.chooses(ReportReason.Other)
        report.sends()
        assertEquals(report.words, service.heard.single().words)
        assertEquals(report.note, service.heard.single().note)
    }

    @Test
    fun `a selection whose reportable prefix is only spaces cannot open an empty report`() {
        reports.begins(" ".repeat(2000) + "last", service)
        assertNull(reports.open.value)
    }

    @Test
    fun `no text for a record shows what was reported`() {
        val report = begun("secret words")
        report.chooses(ReportReason.Hate)
        report.writes("secret note")
        report.sends()
        for (text in listOf(report.toString(), service.heard.single().toString(), reports.toString())) {
            assertFalse(text, "secret" in text || "Hate" in text || service.heard.single().id in text)
        }
    }
}
