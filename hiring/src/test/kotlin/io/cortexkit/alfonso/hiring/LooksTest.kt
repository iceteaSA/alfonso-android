@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.RegisterWords
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class LooksTest : ScreenTest() {
    @Test
    fun picturesOfLooks() {
        val displays = Display.all + listOf(Display.LargeDark, Display.Side, Display.Tablet)
        looks("136-looks", displays) { Shown(form.picksLook()) }
        looksInLanguage("134-form", "tr", Display.all) { Shown(form) }
        looksInLanguage("136-looks", "tr", Display.all) { Shown(form.picksLook()) }
        looks("136-looks-drawing") { Shown(form.picksLook(face = Face(null, null))) }
        // A newer library has one more, for which the app has no word yet.
        looks("136-looks-more") { Shown(form.picksLook("creature.glass-beads", all = kinds + "creature.glass-beads")) }
    }

    @Test
    fun `the creature of the form opens the page, and each tap there counts at once`() {
        val heard = ArrayList<OnHiring>()
        var page by mutableStateOf(form)
        screen({ HiringWork(page, 19, emptyList(), emptyList(), { heard += it }, {}, {}, true) }) {
            onNodeWithContentDescription("Change the look").performTouchInput { click() }
            assertEquals(listOf<OnHiring>(OnHiring.Looks(true)), heard)
            page = form.picksLook()
            mainClock.advanceTimeBy(1_000)
            heard.clear()

            tile("Small robots").performTouchInput { click() }
            // The form below has these words, too.
            onAllNodesWithText("Another look").onLast().performTouchInput { click() }
            assertEquals(listOf(OnHiring.Kind("creature.small-robots"), OnHiring.Another), heard)
            page = form.picksLook("creature.small-robots")
            mainClock.advanceTimeBy(1_000)
            tile("Small robots").assertIsSelected()
            tile("Knitted toys").assertIsNotSelected()

            heard.clear()
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf<OnHiring>(OnHiring.Looks(false)), heard)
        }
    }

    @Test
    fun `Android's own way back leads to the form, and a picked kind is a change that isn't lost without a question`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf(form.picksLook())
        screen({ HiringWork(page, 19, emptyList(), emptyList(), { heard += it }, {}, { heard += "close" }, true) }) {
            mainClock.advanceTimeBy(1_000)
            tile("Sprouts").performTouchInput { click() }
            runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
            assertEquals(listOf<Any>(OnHiring.Kind("creature.sprouts"), OnHiring.Looks(false)), heard)
            page = form
            mainClock.advanceTimeBy(1_000)
            onNodeWithContentDescription("Close").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Discard your changes?").assertExists()
        }
    }

    @Test
    fun `a tap on the chosen kind leaves nothing to discard`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf(form.picksLook())
        screen({ HiringWork(page, 19, emptyList(), emptyList(), { heard += it }, {}, { heard += "close" }, true) }) {
            mainClock.advanceTimeBy(1_000)
            tile("Knitted toys").performTouchInput { click() }
            page = form
            mainClock.advanceTimeBy(1_000)
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf(OnHiring.Kind("creature.knitted-toys"), "close"), heard)
        }
    }

    @Test
    fun `while the form is on its way, the look can't be changed`() {
        val heard = ArrayList<OnHiring>()
        val making = form.copy(place = form.place.copy(register = RegisterWords.Making(words("Making the project…"))))
        // The core has closed the page by then. One that was still on its way changes nothing.
        screen({ Shown(making.copy(looks = form.picksLook().looks)) { heard += it } }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Small robots").assertDoesNotExist()
            onNodeWithContentDescription("Change the look").assertIsNotEnabled().performTouchInput { click() }
            assertEquals(emptyList<OnHiring>(), heard)
        }
        screen({ Shown(form) }) { onNodeWithContentDescription("Change the look").assertIsEnabled() }
    }

    /** Whoever only listens hears the creature first, then each kind in its order, and the button at the end. */
    @Test
    fun `all of it is said in order, and each kind is a button`() {
        screen({ Shown(form.picksLook()) }) {
            mainClock.advanceTimeBy(1_000)
            val large = onNode(hasContentDescription("Knitted toys") and hasRole(Role.Image)).fetchSemanticsNode().boundsInRoot
            val tiles = NAMES.map { tile(it).fetchSemanticsNode().boundsInRoot }
            val another = onAllNodesWithText("Another look").onLast().fetchSemanticsNode().boundsInRoot
            assertTrue(large.bottom <= tiles.minOf { it.top })
            assertTrue(tiles.zipWithNext().all { (one, next) -> next.top > one.top || next.top == one.top && next.left > one.left })
            assertTrue(tiles.maxOf { it.bottom } <= another.top)
            assertEquals("four stand in a row", 4, tiles.count { it.top == tiles.first().top })
        }
    }

    @Test
    fun `large letters leave fewer in a row and cut off no name`() {
        for ((display, most) in listOf(Display.Large to 3, Display.KeyboardLarge to 2)) screen({ Shown(form.picksLook()) }, display) {
            mainClock.advanceTimeBy(1_000)
            val tops = NAMES.take(3).map { tile(it).performScrollTo().fetchSemanticsNode().let { node -> node.positionInRoot.x } }
            assertTrue("$display: $tops", tops.toSet().size in 2..most)
        }
    }

    /** The pictures of the new creature aren't there yet, and nothing may look as if the old one were it. */
    @Test
    fun `no picture of the creature before stands beside a new one`() {
        var page by mutableStateOf(form.picksLook())
        screen({ Shown(page) }) {
            mainClock.advanceTimeBy(1_000)
            fun middleOf(name: String) = tile(name).fetchSemanticsNode().boundsInRoot.let { colorAt((it.center.x / 3).toInt(), (it.top / 3).toInt() + 37) }
            val ground = middleOfEmpty()
            assertNotEquals(ground, middleOf("Wild"))
            page = form.picksLook(genome = "two", face = Face(null, null))
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            for (name in NAMES) assertEquals(name, ground, middleOf(name))
        }
    }

    /** The color of a tile where no picture is. */
    private fun AndroidComposeUiTest<ComponentActivity>.middleOfEmpty() =
        tile("Wild").fetchSemanticsNode().boundsInRoot.let { colorAt((it.left / 3).toInt() + 6, (it.center.y / 3).toInt()) }

    private fun AndroidComposeUiTest<ComponentActivity>.tile(name: String) = onNode(hasText(name) and hasRole(Role.Button))

    private fun hasRole(role: Role) = SemanticsMatcher("is a $role") { it.config.getOrNull(SemanticsProperties.Role) == role }

    private companion object {
        val NAMES = listOf("Wild", "Wild++", "Sprouts", "Pixel critters", "Knitted toys", "Small robots", "Drawn heads", "Folded paper")
    }
}
