@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** The line above every page of the demo, and what is closed below it. */
class DemoLineTest : ScreenTest() {
    private var isDemo by mutableStateOf(true)
    private var left = 0
    private val moments = Moments({ now }, { steady })

    @After
    fun opens() = WaysOut.opens()

    @Composable
    private fun InDemo(content: @Composable () -> Unit) {
        val faces = faces
        Box(Modifier.fillMaxSize()) {
            AlfonsoLook(moments, faces, above = { if (isDemo) DemoLine(say(R.string.demo_notice), say(R.string.demo_leave), isLeaving = false) { left++ } }, content)
        }
    }

    @Composable
    private fun APage() = Page(own("Rooms"), {}, own("Back")) { item("one") { Card { Paragraph(own("Opening weekend")) } } }

    @Test
    fun `it lies above every kind of page`() {
        looks("demo-line", Display.all + Display.Side + Display.Tablet) { InDemo { APage() } }
        looks("demo-line-leaving") { Box(Modifier.fillMaxSize()) { DemoLine(say(R.string.demo_notice), say(R.string.demo_leave), isLeaving = true) {} } }
        looks("demo-line-sheet", listOf(Display.Light, Display.Small, Display.Side)) {
            InDemo {
                APage()
                Sheet({}, own("Mute notices?"), foot = { MainButton(own("Mute"), {}) }) { Box(Modifier.padding(horizontal = 22.dp)) { Paragraph(own("Cedar isn't heard for a day.")) } }
            }
        }
        val writes: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {
            // Without a finger, which would leave the handle of the cursor in the picture.
            val focus = onNode(hasSetTextAction()).performScrollTo().fetchSemanticsNode().config[SemanticsActions.RequestFocus].action!!
            runOnUiThread { focus() }
            waitForIdle()
        }
        // On its side a phone has only a few lines left above the keyboard, and the field that somebody writes in needs them more than the line.
        looks("demo-line-field", listOf(Display.Keyboard, Display.SideKeyboard), writes) {
            InDemo {
                APage()
                Sheet({}, own("Your answer"), foot = { MainButton(own("Send"), {}) }) { Field(own("Your answer"), "The later one", {}, isKept = true) }
            }
        }
        looks("demo-line-black") { InDemo { WholePageOver { BlackPage({ BlackButton(Sign.Close, own("Close"), {}) }, { BlackButton(Sign.Save, own("Save"), {}) }, {}) {} } } }
    }

    @Test
    fun `a sheet never covers the way out`() = screen({
        InDemo {
            APage()
            Sheet({}, own("Mute notices?"))
        }
    }) {
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
        onNodeWithText("Leave").performTouchInput { click() }
        assertEquals(1, left)
    }

    @Test
    fun `it makes room for the keyboard only where there is none`() {
        for ((display, isThere) in listOf(Display.Light to true, Display.Keyboard to true, Display.Side to true, Display.SideKeyboard to false)) {
            screen({ InDemo { APage() } }, display) { assertEquals("$display", isThere, onAllNodesWithText("Leave").fetchSemanticsNodes().isNotEmpty()) }
        }
    }

    /** The status bar of these tests is 32 high. The line keeps clear of it, and a page on black asks for its height itself. */
    @Test
    fun `a page on black begins right below the line`() = screen({
        InDemo { WholePageOver { BlackPage({ BlackButton(Sign.Close, own("Close"), {}) }, {}, {}) {} } }
    }) {
        val top = { onNodeWithContentDescription("Close").getUnclippedBoundsInRoot().top.value }
        val below = top()
        isDemo = false
        waitForIdle()
        assertEquals("the page has only gone up by the height of the line", 40f, below - top(), 0.5f)
    }

    @Test
    fun `nothing that is copied leaves the app, and the person hears why`() {
        val clipboard = RuntimeEnvironment.getApplication().getSystemService(ClipboardManager::class.java)
        clipboard.setPrimaryClip(ClipData.newPlainText(null, "before"))
        WaysOut.closes()
        assertFalse(WaysOut.copies(RuntimeEnvironment.getApplication(), ClipData.newPlainText(null, "of the demo")))
        assertTrue(WaysOut.says)
        assertEquals("before", "${clipboard.primaryClip?.getItemAt(0)?.text}")
        WaysOut.opens()
        assertFalse(WaysOut.says)
        assertTrue(WaysOut.copies(RuntimeEnvironment.getApplication(), ClipData.newPlainText(null, "of the app")))
        assertEquals("of the app", "${clipboard.primaryClip?.getItemAt(0)?.text}")
    }

    /** A page with a secret can come and go meanwhile, and both keep other apps from filling in fields. */
    @Test
    fun `no app that fills in fields sees the demo`() {
        var hasSecret by mutableStateOf(false)
        screen({
            if (isDemo) LeavesNoPicture()
            if (hasSecret) NoScreenshots()
        }) {
            fun AndroidComposeUiTest<ComponentActivity>.isHidden(): Boolean {
                waitForIdle()
                return checkNotNull(activity).window.decorView.importantForAutofill == View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
            }
            assertTrue(isHidden())
            hasSecret = true
            assertTrue(isHidden())
            hasSecret = false
            assertTrue(isHidden())
            isDemo = false
            assertFalse(isHidden())
        }
    }
}
