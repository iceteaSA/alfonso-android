package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToKey
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.dp
import androidx.core.graphics.createBitmap
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.fonsoName
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The parts for something that somebody has published and that can be installed. */
class PackagesTest : ScreenTest() {
    private val displays = listOf(Display.Light, Display.Dark, Display.Large)
    private val seal get() = own("Verified first-party version")
    private val ours get() = Publisher(own("CortexKit"), seal)

    private fun chip(name: String, apart: String? = null) = ChipOf(name, Named.Fonso(fonsoName(name), FaceOf("$name.png"), apart))
    private val some = listOf("Juniper", "Wren", "Moss", "Tally").map { chip(it) }

    @Test
    fun packages() = looks("packages", displays) {
        Page(own("Catalog"), {}, say(R.string.page_back)) {
            item("list") {
                // A green square stands for the picture that a publisher has made.
                val picture = remember { mutableStateOf<androidx.compose.ui.graphics.ImageBitmap?>(createBitmap(8, 4).apply { eraseColor(0xff4f9c8a.toInt()) }.asImageBitmap()) }
                RowsCard {
                    PackageRow(PackageSign(Sign.Flow), own("Tidy the board"), {}, ours, own("Keeps a Fonso’s board true: finds forgotten work."), own("Automation · Used by 4 Fonsos"), own("Update available"))
                    PackageRow(PackageSign(Sign.Plug, picture), own("Tide tables"), {}, Publisher(own("@samira-k")), own("Looks up the tides of any harbour."), own("Plugin · Not installed"))
                    PackageRow(PackageSign(Sign.Box, remember { mutableStateOf(null) }), own("@samira-k/something-with-a-long-name"), {})
                }
            }
            item("card") {
                RowsCard {
                    Box(Modifier.padding(horizontal = 16.dp, vertical = 13.dp)) {
                        PackageWords(PackageSign(Sign.Flow), own("Tidy the board"), Publisher(own("CortexKit · 5.0.0"), seal), exact("@cortexkit/flow-board-tidy"), revealed("Reminds this Fonso about overdue work."), CardMark(own("Will install"), Tone.Moss))
                    }
                    MayRow(own("Can read"), listOf(own("Board, waits and unfinished work. No private text.")), Sign.Eye)
                    MayRow(own("Notifies"), listOf(own("Wakes this Fonso"), own("Posts to one room")))
                    Row(own("General memory"), own("CortexKit · Version 1.4.0"), Start.AChoice(true), onTap = {}, seal = seal)
                    Row(own("Details"), end = End.Arrow, onTap = {})
                }
            }
        }
    }

    @Test
    fun head() = looks("package-head", displays) {
        Page(own("Calendar"), {}, say(R.string.page_back)) {
            item("head") {
                PackageHead(
                    PackageSign(Sign.Spark), own("Calendar"), Publisher(own("CortexKit · Version 1.0.0"), seal), exact("@cortexkit/ability-calendar"), own("Ability"),
                    revealed("Reads your calendars and adds events to them, in the calendar app this computer has."),
                )
            }
            item("in a sheet") { PackageHead(PackageSign(Sign.Person), own("Technical lead"), Publisher(own("CortexKit · 1.0.0"), seal), exact("@cortexkit/persona-cto")) }
            section(own("Used by 6 Fonsos"))
            item("chips") { FonsoChips(some + chip("Moss", "agent_7f1c"), {}, own("Show all 44")) }
            item("only read") { FonsoChips(some, null, own("Show all 44")) }
        }
    }

    @Test
    fun `a sheet with a long list and buttons`() = looks("sheet-foot", displays) {
        Page(own("Tidy the board"), {}, say(R.string.page_back)) {}
        ListSheet({}, own("Update this automation?"), isAboutOne = true, foot = {
            MainButton(own("Update"), {}, check = Means.Fingerprint)
            MainButton(own("Cancel"), {}, look = ButtonLook.Plain)
        }) {
            item("head") { PackageHead(PackageSign(Sign.Flow), own("Tidy the board"), Publisher(own("CortexKit · 4.8.0 → 5.0.0"), seal), null) }
            for (at in 1..8) item(at) { Card { Paragraph(own("A package that comes along")) } }
        }
    }

    @Test
    fun `a tap on a chip leads to its Fonso, and on the last one to the rest`() {
        val heard = ArrayList<String>()
        screen({ FonsoChips(some, { heard += it }, own("Show all 44")) { heard += "all" } }) {
            onNodeWithText("Moss").performClick()
            onNodeWithText("Show all 44").performClick()
            assertEquals(listOf("Moss", "all"), heard)
        }
    }

    @Test
    fun `a sheet says that a piece was read to its end only when it was in sight`() {
        var reads = 0
        screen({
            Page(own("Notion"), {}, say(R.string.page_back)) {}
            ListSheet({}, own("Install this plugin?"), foot = { MainButton(own("Install"), {}) }, watches = Watched("last") { reads++ }) {
                for (at in 1..30) item(at) { Card { Paragraph(own("A package that comes along")) } }
                item("last") { Card { Paragraph(own("Cedar may use Notion.")) } }
                item("behind") { Box(Modifier.height(40.dp)) }
            }
        }) {
            mainClock.advanceTimeBy(1_000)
            draw()
            assertEquals(0, reads)
            repeat(12) { onRoot().performTouchInput { swipeUp(startY = height * 0.7f, endY = height * 0.3f) } }
            waitForIdle()
            draw()
            assertEquals(1, reads)
        }
    }

    @Test
    fun `a page says what is in sight when it has come to rest`() {
        val heard = ArrayList<List<Any>>()
        screen({
            val state = rememberPage()
            InSight(state) { heard += it }
            Page(own("Catalog"), {}, say(R.string.page_back), state = state) { for (at in 1..40) item(at) { Card { Paragraph(own("A package")) } } }
        }) {
            assertEquals(1, heard.last().first())
            assertTrue(20 !in heard.last())
            onNode(hasScrollToKeyAction()).performScrollToKey(20)
            waitForIdle()
            assertEquals(20, heard.last().first())
        }
    }
}
