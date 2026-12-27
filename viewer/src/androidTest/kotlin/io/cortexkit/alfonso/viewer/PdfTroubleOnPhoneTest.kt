package io.cortexkit.alfonso.viewer

import android.content.Intent
import android.os.Process
import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.viewer.MisbehavingService.How
import io.cortexkit.alfonso.viewer.pdf.PdfPlace
import io.cortexkit.alfonso.viewer.pdf.PdfState
import io.cortexkit.alfonso.viewer.pdf.PdfView
import java.io.File
import java.util.concurrent.atomic.AtomicInteger
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** Whatever a PDF or its process does, the app stays and says what happened. */
@RunWith(AndroidJUnit4::class)
class PdfTroubleOnPhoneTest {
    private val states get() = ViewerPage.pdfStates
    private val processes = AtomicInteger()
    private val ourselves = Process.myPid()

    @Before
    fun start() {
        openPage()
    }

    @After
    fun nothingStaysBehind() {
        onMain { ViewerPage.page!!.pdf!!.close() }
        waitUntil("no process is left") { isolatedProcesses().isEmpty() }
        assertEquals("the app is still the same process", ourselves, Process.myPid())
        assertTrue("nothing lies over the page", ViewerPage.page!!.hasWindowFocus())
    }

    private fun show(file: File, place: PdfPlace = PdfPlace(), prepare: PdfView.() -> Unit = {}): PdfView = onMain { ViewerPage.page!!.showPdf(file, place, prepare) }

    /** The first process behaves like the first of these, the second one like the second. */
    private fun PdfView.behave(vararg how: How) {
        service = { Intent(context, MisbehavingService::class.java).putExtra("how", how[processes.getAndIncrement().coerceAtMost(how.size - 1)].name) }
    }

    private fun PdfView.settle(what: String, seconds: Int = 60) = waitUntil("$what, now $states", seconds) {
        val last = states.lastOrNull()
        last != PdfState.Opening && last != null && (last !is PdfState.Open || onMain { isComplete })
    }

    // Broken files

    @Test
    fun eachRefusalHasItsState() {
        val empty = File(context.cacheDir, "empty.pdf").apply { writeBytes(ByteArray(0)) }
        for ((file, state) in listOf(
            sample("password.pdf") to PdfState.NeedsPassword,
            sample("photo.pdf") to PdfState.NotAPdf,
            empty to PdfState.NotAPdf,
        )) {
            show(file).settle(file.name)
            assertEquals(file.name, listOf(PdfState.Opening, state), states)
        }
        show(sample("no-pages.pdf")).settle("no pages")
        note("no-pages.pdf: $states")
        assertTrue(states.last() == PdfState.NoPages || states.last() == PdfState.NotAPdf)
    }

    @Test
    fun aPdfThatWasCutInTheMiddle() {
        val view = show(sample("cut.pdf"))
        view.settle("cut")
        repeat(30) {
            onMain { view.scrollBy(0, view.height / 2) }
            view.settle("cut, further down")
        }
        note("cut.pdf: ${states.last()}")
        val last = states.last()
        assertTrue("$last", last == PdfState.NotAPdf || last is PdfState.Open && last.pages in 1..20)
    }

    @Test
    fun aListOfPagesThatContainsItself() {
        val view = show(sample("loop.pdf"))
        view.settle("loop")
        onMain { view.scrollBy(0, 100_000) }
        view.settle("loop, at the end")
        note("loop.pdf: ${states.last()}")
        assertTrue("${states.last()}", states.last() is PdfState.Open || states.last() == PdfState.NotAPdf || states.last() == PdfState.NoPages)
    }

    @Test
    fun tenThousandPages() {
        val start = SystemClock.uptimeMillis()
        val view = show(sample("10000-pages.pdf"), PdfPlace(9_990, zoom = 5f))
        view.settle("10,000 pages")
        note("10000-pages.pdf: page 9,990 after ${SystemClock.uptimeMillis() - start} ms")
        assertEquals(PdfState.Open(10_000, 0), states.last())
        assertTrue(9_990 in onMain { view.heldPages })
        onMain { view.scrollBy(0, Int.MAX_VALUE / 2) }
        view.settle("the last page")
        assertTrue(9_999 in onMain { view.heldPages })
        onMain { view.place = PdfPlace() }
        view.settle("the first page")
        assertTrue(0 in onMain { view.heldPages })
    }

    @Test
    fun aPageOf200Metres() {
        val view = show(sample("200-metres.pdf"))
        view.settle("200 metres")
        for (place in listOf(PdfPlace(0, 0.5f), PdfPlace(0, 0.9f, 0.5f, 5f), PdfPlace(1, 0f, 0.1f, 5f), PdfPlace(2))) {
            onMain { view.place = place }
            view.settle("200 metres at $place")
            assertTrue(onMain { view.heldBytes } <= view.mostBytes)
        }
        assertEquals(PdfState.Open(3, 0), states.last())
    }

    @Test
    fun aPictureBomb() {
        val start = SystemClock.uptimeMillis()
        val view = show(sample("picture-bomb.pdf"))
        view.settle("bomb")
        note("picture-bomb.pdf: ${states.last()} after ${SystemClock.uptimeMillis() - start} ms")
        assertTrue("${states.last()}", states.last() is PdfState.Open || states.last() == PdfState.Died || states.last() == PdfState.Hung)
    }

    @Test
    fun aPageThatNeverEnds() {
        val start = SystemClock.uptimeMillis()
        val view = show(sample("endless.pdf"))
        view.settle("endless", seconds = 90)
        note("endless.pdf: ${states.last()} after ${SystemClock.uptimeMillis() - start} ms")
        assertTrue("${states.last()}", states.last() is PdfState.Open || states.last() == PdfState.Died || states.last() == PdfState.Hung)
    }

    // A process that breaks

    @Test
    fun killedInTheMiddleOfDrawingOnceIsNotSeen() {
        val view = show(sample("300-pages.pdf")) { behave(How.DiesDrawing, How.Works) }
        view.settle("the second one draws")
        assertEquals(listOf(PdfState.Opening, PdfState.Open(300, 0)), states)
        assertEquals(2, processes.get())
    }

    @Test
    fun killedTwiceItSaysSo() {
        val view = show(sample("300-pages.pdf")) { behave(How.DiesDrawing) }
        view.settle("both have died")
        assertEquals(PdfState.Died, states.last())
        assertEquals("one new try and not more", 2, processes.get())
        assertEquals("nothing is held", 0, onMain { view.heldBytes })
    }

    @Test
    fun onePageThatKillsEndsIt() {
        val view = show(sample("300-pages.pdf")) { behave(How.DiesDrawingPage3) }
        view.settle("the first pages")
        assertTrue("${states.last()}", states.last() is PdfState.Open)
        onMain { view.place = PdfPlace(3) }
        waitUntil("it gives up") { states.last() == PdfState.Died }
        assertEquals("although the pages beside it can be drawn", 2, processes.get())
    }

    @Test
    fun aCrashShowsNoQuestionOfAndroid() {
        val view = show(sample("300-pages.pdf")) { behave(How.CrashesDrawing) }
        view.settle("both have crashed")
        assertEquals(PdfState.Died, states.last())
        SystemClock.sleep(1_000)
        // The page still has the focus: see nothingStaysBehind.
    }

    @Test
    fun hangingTakesTenSecondsAndOneNewTry() {
        for (how in listOf(How.HangsAtOpening, How.HangsDrawing)) {
            processes.set(0)
            val start = SystemClock.uptimeMillis()
            show(sample("300-pages.pdf")) { behave(how) }
            waitUntil("$how is told, now $states") { states.lastOrNull() == PdfState.Hung }
            val took = SystemClock.uptimeMillis() - start
            assertTrue("$how: $took ms", took in 20_000..30_000)
            assertEquals(2, processes.get())
            waitUntil("the hanging ones are gone") { isolatedProcesses().isEmpty() }
        }
    }

    @Test
    fun aProcessThatEndsWhileNothingIsToDoIsNoFailure() {
        val view = show(sample("300-pages.pdf")) { behave(How.DiesAfterDrawing) }
        // Each process ends a moment after its first picture. The person sees the next pages all the same.
        view.settle("the first pages")
        for (page in listOf(10, 20, 30, 40)) {
            waitUntil("the process has ended") { isolatedProcesses().isEmpty() }
            onMain { view.place = PdfPlace(page) }
            view.settle("page $page")
            assertEquals(PdfState.Open(300, 0), states.last())
        }
        assertTrue("${processes.get()}", processes.get() >= 5)
    }

    @Test
    fun dyingWhileMeasuringAheadCostsNothing() {
        val view = show(sample("300-pages.pdf")) { behave(How.DiesMeasuringPage5) }
        view.settle("the first pages")
        SystemClock.sleep(3_000)
        assertEquals(PdfState.Open(300, 0), states.last())
        assertEquals("the first one has died, and nobody needs another", 1, processes.get())
    }

    @Test
    fun aProcessThatLiesIsNotBelieved() {
        for (how in listOf(How.HasTooManyPages, How.Lies, How.SaysNothing)) {
            processes.set(0)
            val view = show(sample("300-pages.pdf")) { behave(how) }
            view.settle("$how")
            note("$how: ${states.last()}")
            assertTrue("$how: ${states.last()}", when (how) {
                How.HasTooManyPages -> states.last() == PdfState.NotAPdf
                How.Lies -> (states.last() as PdfState.Open).unreadable > 0
                else -> states.last() == PdfState.Died
            })
        }
    }

    @Test
    fun openedAndClosedQuickly() {
        repeat(20) { round ->
            val view = show(sample("300-pages.pdf"))
            SystemClock.sleep(20L * round)
            onMain { view.close() }
            assertEquals(0, onMain { view.heldBytes })
        }
        show(sample("300-pages.pdf")).settle("the last one")
        assertEquals(PdfState.Open(300, 0), states.last())
    }
}
