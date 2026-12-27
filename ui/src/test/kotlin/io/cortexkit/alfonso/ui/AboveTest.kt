package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.Dp
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The bar of a call above every page. */
@OptIn(ExperimentalTestApi::class)
class AboveTest : ScreenTest() {
    private var hasCall by mutableStateOf(true)
    private var isSheetOpen by mutableStateOf(false)
    private val heard = ArrayList<String>()

    private val moments = Moments({ now }, { steady })

    private fun looksAt(does: suspend AndroidComposeUiTest<ComponentActivity>.() -> Unit) = screen({
        val faces = faces
        Box(Modifier.fillMaxSize()) {
            AlfonsoLook(
                moments, faces,
                above = {
                    if (hasCall) BarOfCall(
                        FaceOf("juniper.png"), "juniper", own("Juniper · 1:24"), null, isHeard = true, isOver = false, { heard += "back" }, own("End call"), { heard += "end" },
                    )
                },
            ) {
                var taps by rememberSaveable { mutableStateOf(0) }
                Page(own("Rooms"), {}, own("Back")) { item("one") { MainButton(own("Pressed $taps"), { taps++ }) } }
                if (isSheetOpen) Sheet({ isSheetOpen = false }, own("Mute notices?"))
            }
        }
    }, does = does)

    @Test
    fun `a call can be ended while a sheet lies over the page`() = looksAt {
        isSheetOpen = true
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
        onNodeWithText("Mute notices?").assertExists()
        onNodeWithContentDescription("End call").performTouchInput { click() }
        assertEquals(listOf("end"), heard)
        assertTrue("the sheet stays", isSheetOpen)
        onNodeWithText("Juniper · 1:24").performTouchInput { click() }
        assertEquals(listOf("end", "back"), heard)
    }

    @Composable
    private fun Asks(words: String) = Sheet({}, own("Mute notices?"), foot = { MainButton(own(words), {}) })

    /** The page of a pager is composed apart from what lies over it, and what it says can change in the very frame in which the sheet comes. */
    @Test
    fun `a sheet over the page of a pager shows what has changed while it came`() {
        for (frames in 0..6) {
            var isOpen by mutableStateOf(false)
            var words by mutableStateOf("Wait")
            // This clock only goes on when it's told to, so Compose has to hear of each change by itself.
            fun changes(what: () -> Unit) {
                what()
                Snapshot.sendApplyNotifications()
            }
            screen({ HorizontalPager(rememberPagerState { 1 }) { Box(Modifier.fillMaxSize()) { if (isOpen) Asks(words) } } }, isMoving = true) {
                mainClock.advanceTimeBy(500)
                changes { isOpen = true }
                repeat(frames) { mainClock.advanceTimeByFrame() }
                for (next in listOf("Pause", "Resume")) {
                    changes { words = next }
                    mainClock.advanceTimeBy(1_000)
                    assertEquals("$next, first changed after $frames frames", 1, onAllNodesWithText(next).fetchSemanticsNodes().size)
                }
            }
        }
    }

    /** Otherwise the last picture of the sheet would still be seen for a quarter of a second on a phone that has just been locked. */
    @Test
    fun `a sheet that goes with the lock isn't seen moving away`() {
        var isLocked by mutableStateOf(false)
        lateinit var overlays: Overlays
        screen({
            overlays = LocalOverlays.current
            if (isLocked) NothingLeaves() else Sheet({}, own("Mute notices?"))
        }) {
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertEquals("the sheet is open", 1, overlays.open.size)
            // From here on only the test moves the time, so the sheet can't have moved away by itself.
            mainClock.autoAdvance = false
            isLocked = true
            waitForIdle()
            repeat(3) { mainClock.advanceTimeByFrame() }
            waitForIdle()
            assertEquals("a few frames later", emptyList<Over>(), overlays.open.toList())
        }
    }

    /** The status bar of these tests is 32 high, and both the bar of the call and the page keep clear of it by themselves. */
    @Test
    fun `the page keeps what it had when a call comes and goes, and leaves the room above it only once`() = looksAt {
        val title = { onNodeWithText("Rooms").getUnclippedBoundsInRoot().top }
        onNodeWithText("Pressed 0").performTouchInput { click() }
        val below: Dp = title()
        hasCall = false
        waitForIdle()
        onNodeWithText("Pressed 1").assertExists()
        assertEquals("the page has only gone up by the height of the bar", 52f, (below - title()).value, 0.5f)
        hasCall = true
        waitForIdle()
        onNodeWithText("Pressed 1").assertExists()
        assertEquals(below.value, title().value, 0.5f)
    }
}
