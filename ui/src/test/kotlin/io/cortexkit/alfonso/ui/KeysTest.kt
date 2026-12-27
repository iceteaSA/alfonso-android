@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.withKeyDown
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.robolectric.shadows.ShadowInstrumentation

/** The focus of a real keyboard while something lies over the page. */
class KeysTest : ScreenTest() {
    private enum class What { Sheet, Side, Menu, Card }

    private var isOpen by mutableStateOf(false)
    private var isBelow = false
    private var pressed = 0

    /** Android knows a finger and keys, and a button only gets the focus with keys. */
    private fun touches(isFinger: Boolean) = ShadowInstrumentation.getInstrumentation().setInTouchMode(isFinger)

    @Before
    fun comesWithKeys() = touches(isFinger = false)

    /** What is covered says nothing to TalkBack, and so not to a test either. So it's asked in another way whether the focus is there. */
    @Composable
    private fun Below(content: @Composable () -> Unit) = Box(Modifier.fillMaxSize().onFocusChanged { isBelow = it.hasFocus }) { content() }

    @Composable
    private fun Rooms() = Below {
        Page(own("Rooms"), { pressed++ }, own("Back")) {
            item("open") { MainButton(own("Open"), { pressed++; isOpen = true }) }
            item("other") { MainButton(own("Other"), { pressed++ }) }
        }
    }

    @Composable
    private fun Lies(what: What, closes: () -> Unit) {
        val both = @Composable {
            MainButton(own("First"), {})
            MainButton(own("Second"), {})
        }
        when (what) {
            What.Sheet -> Sheet(closes, own("Mute notices?")) { both() }
            What.Side -> SideSheet(own("Details"), closes) { Column { both() } }
            What.Menu -> Menu(listOf(MenuItem(own("First")) {}, MenuItem(own("Second")) {}), rememberMenuPlace(), closes)
            What.Card -> ProblemCard(own("Not sent"), null, listOf(ProblemButton(own("First")) {}, ProblemButton(own("Second")) {}), rememberMenuPlace(), closes)
        }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.press(key: Key, isBackward: Boolean = false) {
        onRoot().performKeyInput { if (isBackward) withKeyDown(Key.ShiftLeft) { pressKey(key) } else pressKey(key) }
        settles()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.settles() {
        waitForIdle()
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.goesBack() {
        runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
        settles()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.opens() {
        onNodeWithText("Open").requestFocus()
        settles()
        assertEquals("Open", focused())
        press(Key.Enter)
        assertTrue("Enter opens it", isOpen)
        pressed = 0
    }

    private fun AndroidComposeUiTest<ComponentActivity>.focused(): String? {
        val seen = onAllNodes(isFocused()).fetchSemanticsNodes().firstOrNull()?.config ?: return if (isBelow) "something below" else null
        return seen.getOrNull(SemanticsProperties.ContentDescription)?.firstOrNull() ?: seen.getOrNull(SemanticsProperties.Text)?.firstOrNull()?.text ?: "no name"
    }

    private fun opened(what: What, does: AndroidComposeUiTest<ComponentActivity>.() -> Unit) {
        isOpen = false
        screen({
            Rooms()
            if (isOpen) Lies(what) { isOpen = false }
        }) {
            opens()
            does()
        }
    }

    @Test
    fun `Tab goes round in what lies over the page`() {
        for (what in What.entries) opened(what) {
            assertEquals("$what, Tab", listOf("First", "Second", "First"), List(3) { press(Key.Tab); focused() })
            assertEquals("$what, Shift and Tab", listOf("Second", "First"), List(2) { press(Key.Tab, isBackward = true); focused() })
        }
    }

    @Test
    fun `Enter presses nothing on the page that is covered`() {
        for (what in What.entries) for (tabs in 0..3) opened(what) {
            repeat(tabs) { press(Key.Tab) }
            press(Key.Enter)
            assertEquals("$what, after $tabs times Tab", 0, pressed)
        }
    }

    @Test
    fun `the arrows stay in what lies over the page`() {
        val arrows = listOf(Key.DirectionDown, Key.DirectionUp, Key.DirectionLeft, Key.DirectionRight)
        for (what in What.entries) for (first in arrows.take(2)) opened(what) {
            for (key in listOf(first) + arrows + arrows) {
                press(key)
                assertTrue("$what, $key: ${focused()}", focused() in listOf("First", "Second"))
            }
        }
    }

    /** With the first key after a finger, Android looks by itself for something to focus. */
    @Test
    fun `the first focus that Android gives by itself is in what lies over the page`() {
        for (what in What.entries) opened(what) {
            runOnUiThread { checkNotNull(activity).window.decorView.restoreDefaultFocus() }
            settles()
            assertTrue("$what: ${focused()}", focused() in listOf("First", "Second"))
        }
    }

    @Test
    fun `the focus comes back to the button that has opened it`() {
        for (what in What.entries) for (tabs in 0..2) opened(what) {
            repeat(tabs) { press(Key.Tab) }
            goesBack()
            assertEquals("$what, after $tabs times Tab", "Open", focused())
        }
    }

    @Test
    fun `a sheet over a sheet has the focus for itself, and gives it back`() {
        for (closesBoth in listOf(false, true)) {
            isOpen = false
            var asks by mutableStateOf(false)
            screen({
                Rooms()
                if (isOpen) Sheet({ isOpen = false }, own("New room")) { Below { MainButton(own("Ask"), { asks = true }) } }
                if (asks) Sheet({ asks = false }, own("Discard your changes?")) {
                    MainButton(own("First"), {})
                    MainButton(own("Discard"), { asks = false; isOpen = false })
                }
            }) {
                opens()
                press(Key.Tab)
                press(Key.Enter)
                assertTrue("Enter opens the second one", asks)
                assertEquals(listOf("First", "Discard", "First", "Discard"), List(4) { press(Key.Tab); focused() })
                if (closesBoth) press(Key.Enter) else {
                    goesBack()
                    assertEquals("Ask", focused())
                    goesBack()
                }
                assertEquals("both are closed at once: $closesBoth", "Open", focused())
            }
        }
    }

    @Test
    fun `after a sheet from a menu the focus is at what has opened the menu`() {
        var isSheet by mutableStateOf(false)
        screen({
            Rooms()
            if (isOpen) Menu(listOf(MenuItem(own("Rename")) { isSheet = true }), rememberMenuPlace(), { isOpen = false })
            if (isSheet) Sheet({ isSheet = false }, own("Rename")) { MainButton(own("First"), {}) }
        }) {
            opens()
            press(Key.Tab)
            press(Key.Enter)
            assertTrue("Enter opens the sheet", isSheet)
            press(Key.Tab)
            assertEquals("First", focused())
            goesBack()
            assertEquals("Open", focused())
        }
    }

    @Test
    fun `what is only said takes no focus and closes nothing`() {
        var isSheet by mutableStateOf(false)
        var isSaid by mutableStateOf(false)
        screen({
            Rooms()
            if (isSheet) Lies(What.Sheet) { isSheet = false }
            if (isSaid) Said(own("Copied")) {}
        }) {
            onNodeWithText("Open").requestFocus()
            isSaid = true
            settles()
            assertEquals("Open", focused())
            press(Key.Tab)
            assertEquals("Other", focused())
            isSaid = false
            isSheet = true
            settles()
            press(Key.Tab)
            assertEquals("First", focused())
            isSaid = true
            settles()
            assertEquals("First", focused())
            press(Key.Tab)
            assertEquals("Second", focused())
            assertTrue(isSheet)
        }
    }

    /** With the focus in a field, the keyboard on the screen would come. */
    @Test
    fun `no field gets the focus only because its sheet has opened`() {
        screen({
            Rooms()
            if (isOpen) Sheet({ isOpen = false }, own("New room")) { Field(own("Name"), "", {}) }
        }) {
            opens()
            assertNull(focused())
        }
    }

    @Test
    fun `a sheet that a key has opened takes the cursor from the page and gives it back`() {
        screen({
            Below { Page(own("Rooms"), {}, own("Back")) { item("name") { Field(own("Name"), "", {}) } } }
            if (isOpen) Lies(What.Sheet) { isOpen = false }
        }) {
            onNode(hasSetTextAction()).requestFocus()
            settles()
            assertTrue("the cursor is in the field", isBelow)
            isOpen = true
            settles()
            assertFalse("the cursor is gone", isBelow)
            goesBack()
            assertTrue("the cursor is back", isBelow)
            onNode(hasSetTextAction() and isFocused()).assertExists()
        }
    }

    @Test
    fun `a sheet that a finger has opened leaves the cursor of the page where it is until a key is used`() {
        touches(isFinger = true)
        lateinit var input: InputModeManager
        screen({
            input = LocalInputModeManager.current
            Below { Page(own("Rooms"), {}, own("Back")) { item("name") { Field(own("Name"), "", {}) } } }
            if (isOpen) Lies(What.Sheet) { isOpen = false }
        }) {
            onNode(hasSetTextAction()).performTouchInput { click() }
            settles()
            assertTrue("the cursor is in the field", isBelow)
            isOpen = true
            settles()
            assertTrue("the cursor stays", isBelow)
            runOnUiThread { input.requestInputMode(InputMode.Keyboard) }
            settles()
            press(Key.Tab)
            assertEquals("First", focused())
        }
    }
}
