@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.pairing

import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isHeading
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import io.cortexkit.alfonso.bridge.AddingPage
import io.cortexkit.alfonso.bridge.OnAdding
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.addcomputerpage.RowKey
import io.cortexkit.alfonso.bridge.addcomputerpage.RowWords
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Viewfinder
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The sheet on which a computer is added with one code. */
class AddingTest : ScreenTest() {
    private val scanned = "https://example.com/not-ours?a=1&b=2 "

    @Composable
    private fun Sheet(page: AddingPage, heard: MutableList<Any> = ArrayList()) {
        StageScreen(Stage.Ready, false, {}, {})
        AddingSheet(page, Means.Fingerprint, { heard += it }) { _, _ -> Viewfinder(ON_SHEET) {} }
    }

    /** With the words of the language in which the page is drawn. */
    private fun sheet(state: String, name: String? = null): @Composable () -> Unit = {
        val language = LocalConfiguration.current.locales[0].language
        Sheet(AddingPages.page(state, language.takeIf { it in AddingPages.languages } ?: "en", name = name))
    }

    // ---- How it looks ----

    private fun named(state: String) = "40-add-" + state.lowercase().replace(Regex("[^a-z0-9]+"), "-").trim('-')

    /** The others have only another sentence. */
    private val failures = listOf("NoMatch", "when to try again", "a full account", "signed out")
    private val inEveryWay = listOf("the same network", "another network", "the digits", "done")

    @Test
    fun `every page`() {
        val pages = AddingPages.states.takeWhile { it != "NoMatch" }.filterNot { it.endsWith("only the country") } + failures
        for (state in pages) looks(named(state), if (state in inEveryWay) Display.all + Display.LargeDark else listOf(Display.Light, Display.Dark), content = sheet(state))
    }

    @Test
    fun `the words of another language`() {
        for (state in inEveryWay + "another network, after the first press") looksInLanguage(named(state), "tr", listOf(Display.Light, Display.Small, Display.Large), sheet(state))
    }

    private fun removing(page: AddingPage) = page.copy(main = page.main?.copy(works = false))

    /** The card about a computer that another device has added. While it's taken back, only its button is another one. */
    @Test
    fun `a computer was added on another device`() {
        val card = "the card on another device"
        val whileItRemoves: @Composable () -> Unit = {
            Sheet(removing(AddingPages.page(card, LocalConfiguration.current.locales[0].language.takeIf { it in AddingPages.languages } ?: "en")))
        }
        looks("40-card", listOf(Display.Light, Display.Dark, Display.Small, Display.Large), content = sheet(card))
        looks("40-card-removing", listOf(Display.Light, Display.Dark), content = whileItRemoves)
        looks("40-card-not-removed", listOf(Display.Light, Display.Large), content = sheet("the card, nothing was sent"))
        looks("40-card-not-known", listOf(Display.Light), content = sheet("the card, the answer got lost"))
        looks("40-card-long-name", listOf(Display.Large), content = sheet(card, LONG))
        looksInLanguage("40-card", "tr", listOf(Display.Light, Display.Dark, Display.Large), sheet(card))
        looksInLanguage("40-card-removing", "tr", listOf(Display.Light, Display.Dark), whileItRemoves)
    }

    @Test
    fun `the card takes one press and nothing more while the computer is being removed`() {
        var page by mutableStateOf(AddingPages.page("the card on another device"))
        val heard = ArrayList<Any>()
        screen({ Sheet(page, heard) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("That wasn’t me: remove it").performTouchInput { click() }
            assertEquals(listOf<Any>(OnAdding.Press(7, 1)), heard)
            page = removing(page).let { now -> now.copy(main = now.main?.copy(number = 3), second = now.second?.copy(number = 4)) }
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("That wasn’t me: remove it").performTouchInput { click() }
            assertEquals("it's under way", 1, heard.size)
            onNodeWithText("Done").performTouchInput { click() }
            assertEquals(OnAdding.Press(7, 4), heard.last())
        }
    }

    @Test
    fun `other windows`() {
        looks("40-add-the-digits", listOf(Display.Keyboard, Display.KeyboardLarge), content = sheet("the digits"))
        looks("40-add-the-digits-typed", listOf(Display.Light, Display.Dark, Display.Large, Display.KeyboardLarge), before = { field().performTextInput("4711 8302 5519") }, content = sheet("the digits"))
        looks("40-add-another-network", listOf(Display.Side, Display.Tablet), content = sheet("another network"))
        looks("40-add-the-device-has-no-lock", listOf(Display.Small, Display.Large), content = sheet("the device has no lock"))
        looks("40-add-another-network-after-the-first-press", listOf(Display.Small, Display.Large), content = sheet("another network, after the first press"))
        looks("40-add-a-very-long-name", listOf(Display.Large), content = sheet("a very long name"))
        looks("40-add-done-long-name", listOf(Display.Light, Display.Large), content = sheet("done", LONG))
        looks("40-add-many") { Sheet(many()) }
    }

    private fun many(): AddingPage {
        val page = AddingPages.page("another network")
        val row = page.words.rows.first()
        val rows = List(50) { at -> RowWords(RowKey.Computer("$at"), Sentence(row.name.language, listOf(Piece.Words("studio · ${10_000_000 + at}"))), row.says) }
        return page.copy(words = page.words.copy(rows = rows + page.words.rows.last()))
    }

    // ---- Nothing moves ----

    private var shown by mutableStateOf(AddingPages.page("the same network"))
    private val whole = listOf("the same network", "adding", "done")

    @Test
    fun `the question, the waiting and the end beside each other`() = looksBesideEachOther(
        "40-add-whole-way", whole.map { state -> { shown = AddingPages.page(state) } },
    ) { Sheet(shown) }

    private val ways = listOf(
        listOf("the same network", "the check is open", "the check couldn’t reach the service", "the device has no lock", "adding", "done", "done, after “Continue”"),
        listOf("another network", "another network, after the first press", "adding, another network", "almost done", "done, another network", "removing"),
        listOf("only connect", "connecting", "can connect"),
        listOf("only connect, another network", "only connect, another network, after the first press"),
        listOf("the first computer of a phone, another network", "done, the first computer, another network", "removing, the first computer"),
    )

    /** The sample for the time after “Continue” has more computers than the others, and a real page keeps the ones that it had. */
    private fun step(state: String, language: String, name: String?): AddingPage {
        val page = AddingPages.page(state, language, name = name)
        val rows = page.words.rows
        return if (rows.size <= 3) page else page.copy(words = page.words.copy(rows = rows.take(2) + rows.last()))
    }

    /** The lower edge of the card, the rows by their names, and the two buttons, each where it stands on the screen. */
    private fun AndroidComposeUiTest<ComponentActivity>.places(page: AddingPage): Map<String, Rect> {
        val places = LinkedHashMap<String, Rect>()
        fun words(sentence: Sentence) = (sentence.pieces.single() as Piece.Words).text
        val rows = page.words.rows.map { words(it.name) }
        for (node in onAllNodes(SemanticsMatcher("anything") { true }).fetchSemanticsNodes()) {
            val text = node.config.getOrNull(SemanticsProperties.Text)?.firstOrNull()?.text
            val name = rows.firstOrNull { it == text } ?: if (text != null && page.words.heading != null && text.equals(words(page.words.heading!!), ignoreCase = true)) "heading" else null
            // What the list has cut off at its edge has another height.
            if (name != null && node.boundsInRoot.height >= node.size.height) places[name] = node.boundsInRoot
        }
        val buttons = onAllNodes(SemanticsMatcher("a button") { it.config.getOrNull(SemanticsProperties.Role) == Role.Button }).fetchSemanticsNodes()
        buttons.sortedBy { it.boundsInRoot.top }.forEachIndexed { at, node -> places["button ${at + 1}"] = node.boundsInRoot }
        return places
    }

    @Test
    fun `from the question to the end nothing moves, in no language and at no size`() {
        val moved = ArrayList<String>()
        for (language in AddingPages.languages.keys) for (display in listOf(Display.Light, Display.Small, Display.Large)) for (name in listOf(null, LONG)) {
            val qualifier = if (language == "zh") "zh-rCN" else language
            var way by mutableStateOf(ways.first())
            shown = step(way.first(), language, name)
            // There the card would push the rows out of sight before the yes, so it grows afterwards. The buttons stand still all the same.
            val mayGrow = display == Display.Large || display == Display.Small && name != null
            screen({ key(way) { Sheet(shown) } }, display, language = if (language == "en") "" else "$qualifier-") {
                for (next in ways) {
                    way = next
                    var before: Map<String, Rect>? = null
                    for (state in next) {
                        shown = step(state, language, name)
                        waitForIdle()
                        mainClock.advanceTimeBy(1_000)
                        waitForIdle()
                        val now = places(shown)
                        before?.forEach { (part, place) ->
                            val its = now[part]
                            if (its != null && its != place && !(mayGrow && !part.startsWith("button"))) moved += "$language${display.suffix}${if (name == null) "" else " long name"}, $state: $part was at $place and is at $its"
                        }
                        if (before == null) {
                            assertTrue("$language, $state has its buttons", "button 2" in now)
                            before = now
                        }
                    }
                }
            }
        }
        assertEquals("", moved.joinToString("\n"))
    }

    // ---- What goes back ----

    private fun AndroidComposeUiTest<ComponentActivity>.field() = onNode(hasSetTextAction())
    private fun AndroidComposeUiTest<ComponentActivity>.typed() = field().fetchSemanticsNode().config[SemanticsProperties.InputText].text
    private fun presses(vararg numbers: Long) = numbers.map { OnAdding.Press(7, it) }

    @Test
    fun `a press belongs to the page on which the finger came down`() {
        val heard = ArrayList<Any>()
        shown = AddingPages.page("another network", number = 1)
        screen({ Sheet(shown, heard) }) {
            onNodeWithText("Add it anyway").performTouchInput { down(center) }
            shown = AddingPages.page("another network, after the first press", number = 11)
            waitForIdle()
            onNodeWithText("Press again to add it").performTouchInput { up() }
            waitForIdle()
            assertEquals("the number of the page that the person saw", presses(1), heard)
            heard.clear()
            onNodeWithText("Press again to add it").performTouchInput { click() }
            waitForIdle()
            assertEquals(presses(11), heard)
        }
    }

    @Test
    fun `two quick taps are one press`() {
        val heard = ArrayList<Any>()
        screen({ Sheet(AddingPages.page("another network"), heard) }) {
            onNodeWithText("Add it anyway").performTouchInput { doubleClick() }
            waitForIdle()
            assertEquals(presses(1), heard)
        }
    }

    @Test
    fun `the last digit that is typed goes on, and a pasted code waits`() {
        val heard = ArrayList<Any>()
        shown = AddingPages.page("the digits")
        screen({ Sheet(shown, heard) }) {
            onNodeWithText("Continue").assertIsNotEnabled()
            field().performTextInput("Your code: 4711-8302 5519, good for ten minutes")
            waitForIdle()
            assertEquals("471183025519", typed())
            assertEquals("nobody has looked at it yet", emptyList<Any>(), heard)
            onNodeWithText("Continue").assertIsEnabled().performTouchInput { click() }
            waitForIdle()
            val whole = OnAdding.Typed(7, Secret("471183025519"))
            assertEquals(listOf<Any>(whole), heard)
            assertFalse("a digit in $whole", Regex("4711").containsMatchIn("$whole"))
            heard.clear()

            shown = AddingPages.page("the digits", number = 11)
            waitForIdle()
            assertEquals("a code that wasn't good is gone", "", typed())
            for (digit in "47118302551") field().performTextInput("$digit")
            waitForIdle()
            assertEquals(emptyList<Any>(), heard)
            field().performTextInput("9")
            waitForIdle()
            assertEquals(listOf<Any>(whole), heard)
            field().performTextInput("0")
            waitForIdle()
            assertEquals("a thirteenth has no place", "471183025519", typed())
            assertEquals(1, heard.size)
        }
    }

    @Test
    fun `a pasted code in the place of eleven typed digits waits, too`() {
        val heard = ArrayList<Any>()
        screen({ Sheet(AddingPages.page("the digits"), heard) }) {
            for (digit in "47118302551") field().performTextInput("$digit")
            field().performTextReplacement("471183025519")
            waitForIdle()
            assertEquals(emptyList<Any>(), heard)
        }
    }

    @Test
    fun `the pasted code of a computer that has Alfonso already goes on at once, and none of its digits stay`() {
        val heard = ArrayList<Any>()
        screen({ Sheet(AddingPages.page("the digits"), heard) }) {
            field().performTextInput("4711")
            field().performTextInput(" ckpair:AAQx4711-8302-5519_12\n")
            waitForIdle()
            assertEquals(listOf<Any>(OnAdding.Typed(7, Secret("ckpair:AAQx4711-8302-5519_12"))), heard)
            assertEquals("4711", typed())
        }
    }

    @Test
    fun `a press on Continue that began before the page changed hands nothing in`() {
        val heard = ArrayList<Any>()
        shown = AddingPages.page("the digits")
        screen({ Sheet(shown, heard) }) {
            field().performTextInput("471183025519")
            waitForIdle()
            onNodeWithText("Continue").performTouchInput { down(center) }
            shown = AddingPages.page("the digits", number = 11)
            waitForIdle()
            onNodeWithText("Continue").performTouchInput { up() }
            waitForIdle()
            assertEquals(emptyList<Any>(), heard)
        }
    }

    @Test
    fun `what the camera reads goes to the core as it is`() {
        val heard = ArrayList<Any>()
        lateinit var reads: (Secret) -> Unit
        lateinit var refused: () -> Unit
        screen({
            AddingSheet(AddingPages.page("the scanner"), Means.Fingerprint, { heard += it }) { onRead, isRefused ->
                reads = onRead
                refused = isRefused
            }
        }) {
            reads(Secret(scanned))
            refused()
            assertEquals(listOf(OnAdding.Scanned(7, Secret(scanned)), OnAdding.Camera(7, allowed = false)), heard)
        }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.leaves() {
        runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
        onRoot().performTouchInput { swipe(Offset(centerX, height * 0.09f), Offset(centerX, height * 0.8f)) }
        waitForIdle()
        mainClock.advanceTimeBy(1_000)
    }

    @Test
    fun `back and a pull close the sheet, but not while Android asks who is there`() {
        val heard = ArrayList<Any>()
        shown = AddingPages.page("the same network")
        screen({ Sheet(shown, heard) }) {
            mainClock.advanceTimeBy(1_000)
            leaves()
            assertEquals(listOf<Any>(OnAdding.Close(7), OnAdding.Close(7)), heard)
            heard.clear()
            shown = AddingPages.page("the check is open")
            waitForIdle()
            leaves()
            assertEquals(emptyList<Any>(), heard)
            shown = AddingPages.page("adding")
            waitForIdle()
            leaves()
            assertEquals("after the yes it goes on by itself", 2, heard.size)
        }
    }

    // ---- What nobody else sees or hears ----

    @Test
    fun `no picture of the window while a code can be seen, and no digits are kept`() {
        fun AndroidComposeUiTest<ComponentActivity>.isSecure() = checkNotNull(activity).window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0
        shown = AddingPages.page("the scanner")
        restoringScreen({ Sheet(shown) }, Display.Light) { restore ->
            assertTrue(isSecure())
            shown = AddingPages.page("the digits")
            waitForIdle()
            assertTrue(isSecure())
            field().performTextInput("4711")
            waitForIdle()
            restore()
            waitForIdle()
            assertEquals("Android has kept them", "", typed())
            shown = AddingPages.page("the same network")
            waitForIdle()
            assertFalse(isSecure())
        }
    }

    @Test
    fun `TalkBack reads the title of a new page, and then what has changed`() {
        shown = AddingPages.page("another network")
        fun AndroidComposeUiTest<ComponentActivity>.pane() =
            onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.PaneTitle)).fetchSemanticsNodes().map { it.config[SemanticsProperties.PaneTitle] }
        screen({ Sheet(shown) }) {
            assertEquals(listOf("Add “Test Mac” to your computers?"), pane())
            onNode(isHeading() and hasText("Add “Test Mac” to your computers?")).assertExists()
            shown = AddingPages.page("another network, after the first press")
            waitForIdle()
            assertEquals("the same page", listOf("Add “Test Mac” to your computers?"), pane())
            shown = AddingPages.page("done")
            waitForIdle()
            assertEquals(listOf("“Test Mac” is added"), pane())
        }
    }

    private companion object {
        const val LONG = "The big old computer from the office on the second floor by the…"
    }
}
