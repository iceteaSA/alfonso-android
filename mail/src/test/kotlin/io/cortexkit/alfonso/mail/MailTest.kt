@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.mail

import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.LocalSaveableStateRegistry
import androidx.compose.runtime.saveable.SaveableStateRegistry
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.mail.Button
import io.cortexkit.alfonso.bridge.mail.Content
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.bridge.mail.OnMail
import io.cortexkit.alfonso.bridge.mail.SideEffect
import io.cortexkit.alfonso.bridge.mailrules.Field
import io.cortexkit.alfonso.bridge.mailrules.PageWords
import io.cortexkit.alfonso.bridge.mailrules.Private
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What a finger and a keyboard do on the pages of Mail, and what the core hears of it. */
class MailTest : ScreenTest() {
    private val heard = ArrayList<Any>()
    private var content by mutableStateOf<MailContent?>(null)
    private val kept = MailKept()

    private fun mail(first: MailContent?, display: Display = Display.Light, does: suspend AndroidComposeUiTest<ComponentActivity>.() -> Unit) {
        content = first
        heard.clear()
        screen({ MailScreen(content, 1, Means.Fingerprint, kept, isInFront = true, { heard += it }, { heard += it }) }, display, does = does)
    }

    private val rule get() = (content!!.page as Content.Rule).rule
    private val list get() = (content!!.page as Content.List).list
    private fun pressed(button: Button?) = OnMail.Pressed(button!!.key)

    /** The other page is there, and the thumb can press again. */
    private fun AndroidComposeUiTest<ComponentActivity>.shows(next: MailContent?) {
        content = next
        waitForIdle()
        mainClock.advanceTimeBy(1_500)
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.press(words: String) = onNode(called(words)).performTouchInput { click() }

    /** TalkBack doesn't get the signs for the line breaks of an address, and for a check it gets one more word. */
    private fun called(words: String) = hasText(words) or hasContentDescription(words)

    // ---- Every control says its own number ----

    @Test
    fun `the list`() = mail(InventedMail.page("mail may have been missed")) {
        press("billing@example.com")
        onNodeWithContentDescription("Open Gmail, billing@example.com").performTouchInput { click() }
        onNodeWithContentDescription("I’ve checked, repairs@example.com").performTouchInput { click() }
        press("Assign an address…")
        val (billing, repairs) = list.rows!!
        assertEquals(listOf<Any>(pressed(billing.open), pressed(billing.actions[0]), pressed(repairs.actions[0]), pressed(list.assign)), heard)
        assertEquals("all four are different", 4, heard.toSet().size)
        shows(InventedMail.page("no computer could say it", number = 30))
        heard.clear()
        press("Try again")
        press("Assign an address…")
        assertEquals("the other one can't be pressed", listOf<Any>(pressed(list.tryAgain)), heard)
    }

    @Test
    fun `the list to pick from`() = mail(InventedMail.approvedPick()) {
        val pick = (content!!.page as Content.Pick).pick
        press("orders@example.com")
        assertEquals(OnMail.Picked(90), heard.single { it is OnMail.Picked })
        heard.clear()
        press("Use the one from Gmail")
        assertFalse("one that can't be taken", heard.any { it is OnMail.Picked })
        heard.clear()
        press("Connect a mail account…")
        assertTrue(pressed(pick.connect) in heard)
        heard.clear()
        onNode(hasSetTextAction()).performTextInput("stu")
        waitForIdle()
        assertEquals(OnMail.Searched(Private("stu")), heard.last())
    }

    @Test
    fun `the page of an address`() = mail(InventedMail.page("an assigned address")) {
        press("What counts?")
        press("Unassign…")
        assertEquals(listOf<Any>(pressed(rule.whatCounts), pressed(rule.unassign)), heard)
        heard.clear()
        onNodeWithContentDescription("Remove ada@example.org").performTouchInput { click() }
        onNodeWithContentDescription("Remove this rule, From").performTouchInput { click() }
        onNodeWithContentDescription("Remove this rule, Subject contains").performTouchInput { click() }
        assertEquals(listOf<Any>(OnMail.RemoveFrom(Private("ada@example.org")), OnMail.RemoveRule(Field.From), OnMail.RemoveRule(Field.Subject)), heard)
        shows(InventedMail.page("a new address of Apple Mail, and the access is limited already", number = 30))
        heard.clear()
        onNodeWithContentDescription("From, Add a rule").performTouchInput { click() }
        onNodeWithContentDescription("Subject contains, Add a rule").performTouchInput { click() }
        press("Assign")
        assertEquals(listOf<Any>(OnMail.AddRule(Field.From), OnMail.AddRule(Field.Subject), pressed(rule.main)), heard)
        shows(InventedMail.page("nobody could say what became of it", number = 40))
        heard.clear()
        press("Check again")
        assertEquals(listOf<Any>(pressed(rule.checkAgain)), heard)
    }

    @Test
    fun `the question before an address is taken away`() = mail(InventedMail.page("an assigned address", number = 21)) {
        shows(InventedMail.page("unassign"))
        val page = (content!!.page as Content.Unassign).unassign
        press("Unassign")
        press("Cancel")
        assertEquals(listOf<Any>(pressed(page.unassign), pressed(page.cancel)), heard)
    }

    // ---- A press that has begun on another page ----

    @Test
    fun `a press counts for the page on which the finger came down`() = mail(InventedMail.page("the list", number = 1)) {
        val before = list.assign
        onNodeWithText("Assign an address…").performTouchInput { down(center) }
        content = InventedMail.page("the list", number = 50)
        waitForIdle()
        onRoot().performTouchInput { up() }
        waitForIdle()
        assertEquals("the core has thrown this number away", listOf<Any>(pressed(before)), heard)
    }

    @Test
    fun `a press leads to nothing when its button has gone`() = mail(InventedMail.page("the list")) {
        onNodeWithText("Assign an address…").performTouchInput { down(center) }
        content = InventedMail.page("an assigned address", number = 50)
        waitForIdle()
        onRoot().performTouchInput { up() }
        waitForIdle()
        assertEquals(emptyList<Any>(), heard)
    }

    // ---- The field for senders ----

    /** What the rules of the core do with the letters, as far as the field can see it. The answers come when the test wants them. */
    private inner class Rules {
        private val before = InventedMail.page("a narrower rule")
        private val events = ArrayDeque<OnMail>()
        private var chips = emptyList<String>()
        private var typed = ""
        val first = made()

        fun take(all: List<Any>) = events.addAll(all.filterIsInstance<OnMail>())

        private fun ends() {
            val parts = typed.split(",", "\n").map(String::trim).filter(String::isNotEmpty)
            chips = (chips + parts.filter { "@" in it }).distinct()
            typed = parts.filter { "@" !in it }.joinToString(", ")
        }

        fun answersOne(): Boolean {
            when (val event = events.removeFirstOrNull() ?: return false) {
                is OnMail.TypedFrom -> {
                    typed = event.text.text
                    if (typed.any { it == ',' || it == '\n' }) ends()
                }
                OnMail.EndedFrom -> ends()
                is OnMail.RemoveFrom -> chips = chips - event.address.text
                else -> Unit
            }
            content = made()
            return true
        }

        private fun made(): MailContent {
            val page = before.page as Content.Rule
            val words = (before.words as PageWords.Rule).ruleWords
            val main = page.rule.main!!.copy(works = typed.isBlank() || Regex("\\S+@\\S+").matches(typed))
            return before.copy(
                page = Content.Rule(page.rule.copy(from = page.rule.from!!.copy(addresses = chips.map(::Private), typed = Private(typed)), main = main)),
                words = PageWords.Rule(words.copy(removeAddresses = chips.map { words.receiving.copy(pieces = listOf(io.cortexkit.alfonso.bridge.sentences.Piece.Words("Remove $it"))) })),
            )
        }

        val addresses get() = chips
    }

    private fun field() = hasSetTextAction() and hasContentDescription("From")
    private fun AndroidComposeUiTest<ComponentActivity>.typed() = onNode(field()).fetchSemanticsNode().config[SemanticsProperties.EditableText].text

    private fun AndroidComposeUiTest<ComponentActivity>.answers(rules: Rules) {
        waitForIdle()
        rules.take(heard)
        heard.clear()
        while (rules.answersOne()) waitForIdle()
    }

    private fun findsEditor(view: View): InputConnection? =
        (if (view.onCheckIsTextEditor()) view.onCreateInputConnection(EditorInfo()) else null) ?: (view as? ViewGroup)?.let { group -> (0 until group.childCount).firstNotNullOfOrNull { findsEditor(group.getChildAt(it)) } }

    @Test
    fun `a keyboard that puts a word together keeps its letters while late answers come`() {
        val rules = Rules()
        mail(rules.first) {
            onNode(field()).performTouchInput { click() }
            waitForIdle()
            val keyboard = runOnUiThread { findsEditor(activity!!.window.decorView) }
            assertNotNull("the field has asked for a keyboard", keyboard)
            fun composes(letters: String) {
                runOnUiThread { keyboard!!.setComposingText(letters, 1) }
                waitForIdle()
                rules.take(heard)
                heard.clear()
            }
            for (letters in listOf("a", "ad", "ada", "ada@example.org")) composes(letters)
            // The first two answers come after all four were typed.
            repeat(2) {
                rules.answersOne()
                waitForIdle()
                assertEquals("ada@example.org", typed())
            }
            composes("ada@example.org.")
            while (rules.answersOne()) waitForIdle()
            assertEquals("ada@example.org.", typed())
            assertEquals("the word is still the same one for the keyboard", "ada@example.org.", runOnUiThread { keyboard!!.getTextBeforeCursor(99, 0) }.toString())
            assertEquals("nothing was finished", emptyList<String>(), rules.addresses)
        }
    }

    @Test
    fun `a comma makes a chip and leaves the field empty`() {
        val rules = Rules()
        mail(rules.first) {
            onNode(field()).performTextInput("ada@example.org")
            answers(rules)
            assertEquals("ada@example.org", typed())
            onNode(field()).performTextInput(",")
            answers(rules)
            assertEquals("", typed())
            assertEquals(listOf("ada@example.org"), rules.addresses)
            onNode(field()).performTextInput("bo")
            answers(rules)
            assertEquals("the next one begins", "bo", typed())
        }
    }

    @Test
    fun `several addresses are pasted at once`() {
        val rules = Rules()
        mail(rules.first) {
            onNode(field()).performTextInput("ada@example.org, bo@example.net,\nnobody")
            answers(rules)
            assertEquals(listOf("ada@example.org", "bo@example.net"), rules.addresses)
            assertEquals("what isn't an address stays to be corrected", "nobody", typed())
            onNodeWithContentDescription("Remove ada@example.org").performTouchInput { click() }
            answers(rules)
            assertEquals(listOf("bo@example.net"), rules.addresses)
            assertEquals("nobody", typed())
        }
    }

    @Test
    fun `an address that is there already goes from the field after a moment`() {
        val rules = Rules()
        mail(rules.first) {
            onNode(field()).performTextInput("ada@example.org,")
            answers(rules)
            onNode(field()).performTextInput("ada@example.org,")
            answers(rules)
            assertEquals("the page says nothing new", "ada@example.org,", typed())
            mainClock.advanceTimeBy(3_500)
            waitForIdle()
            assertEquals("", typed())
        }
    }

    @Test
    fun `enter, another field and a button finish what was typed`() {
        val rules = Rules()
        mail(rules.first) {
            onNode(field()).performTextInput("ada@example.org")
            onNode(field()).performImeAction()
            assertEquals(listOf<Any>(OnMail.TypedFrom(Private("ada@example.org")), OnMail.EndedFrom), heard)
            answers(rules)
            assertEquals("", typed())

            onNode(field()).performTextInput("bo@example.net")
            answers(rules)
            onNode(hasSetTextAction() and hasContentDescription("Subject contains")).performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf<Any>(OnMail.EndedFrom), heard)
            answers(rules)

            onNode(field()).performTextInput("cy@example.com")
            answers(rules)
            press("Save")
            assertEquals(listOf<Any>(OnMail.EndedFrom, pressed(rule.main)), heard)
        }
    }

    @Test
    fun `the subject keeps its letters, too`() = mail(InventedMail.page("a new address with a rule, its end seen")) {
        val field = hasSetTextAction() and hasContentDescription("Subject contains")
        onNode(field).performTextClearance()
        onNode(field).performTextInput("Receipt")
        waitForIdle()
        assertEquals(OnMail.TypedSubject(Private("Receipt")), heard.last())
    }

    @Test
    fun `nothing can be typed while the change is under way`() = mail(InventedMail.page("the answer got lost")) {
        onNodeWithText("Limit access and assign").assertIsNotEnabled()
    }

    // ---- The end of the boxes ----

    @Test
    fun `boxes that are seen as a whole are said once`() = mail(InventedMail.page("a new address")) {
        draw()
        assertEquals(listOf<Any>(OnMail.SawEnd(7)), heard)
        onNodeWithText("Limit access and assign").assertIsNotEnabled()
        shows(content!!.copy(page = Content.Rule(rule.copy(boxes = null, main = rule.main!!.copy(works = true)))))
        draw()
        press("Limit access and assign")
        assertEquals(listOf(OnMail.SawEnd(7), pressed(rule.main)), heard)
    }

    /** With two boxes and large letters on the smallest phone, the end of the second one lies below the edge. */
    private val MOVE_IT = Sentence(Language.English, listOf(Piece.Words("Scroll down to move it")))

    private fun long(): MailContent {
        val page = InventedMail.page("a new address that another Fonso has, and the access gets limited")
        val rule = (page.page as Content.Rule).rule
        val words = (page.words as PageWords.Rule).ruleWords.copy(scroll = MOVE_IT)
        return page.copy(page = Content.Rule(rule.copy(boxes = 9, main = rule.main!!.copy(works = false))), words = PageWords.Rule(words))
    }

    @Test
    fun `a button leads on to boxes that go on below the edge`() = mail(long(), Display.KeyboardLarge) {
        draw()
        assertEquals("nobody has seen their end", emptyList<Any>(), heard)
        onNodeWithText("Move to Mira").assertDoesNotExist()
        onNodeWithText("Scroll down to move it").assertIsEnabled()
        repeat(20) {
            if (heard.isNotEmpty()) return@repeat
            onNodeWithText("Scroll down to move it").performTouchInput { click() }
            waitForIdle()
            draw()
        }
        assertEquals("it has led there and did nothing else", listOf<Any>(OnMail.SawEnd(9)), heard)
        onNodeWithText("Move to Mira").assertIsNotEnabled()
    }

    /** Somebody types a sender, and the core finds that the address would change more than it did a moment ago. */
    @Test
    fun `a box that comes above what is in sight is led to and counts only then`() {
        val later = InventedMail.page("a new address with a rule, its end seen")
        val rule = (later.page as Content.Rule).rule
        val words = (later.words as PageWords.Rule).ruleWords
        val before = later.copy(words = PageWords.Rule(words.copy(limit = null)))
        val after = later.copy(
            page = Content.Rule(rule.copy(boxes = 8, main = rule.main!!.copy(works = false))),
            words = PageWords.Rule(words.copy(scroll = Sentence(Language.English, listOf(Piece.Words(InventedMail.SCROLL))))),
        )
        mail(before, Display.Keyboard) {
            onNode(hasScrollToIndexAction()).performScrollToIndex(3)
            draw()
            shows(after)
            draw()
            onNodeWithText("This limits", substring = true).assertDoesNotExist()
            assertEquals("its end lies above the edge, and nobody has seen it", emptyList<Any>(), heard)
            onNodeWithText("Limit access and assign").assertIsEnabled()
            press("Limit access and assign")
            waitForIdle()
            draw()
            onNodeWithText("This limits", substring = true).assertIsDisplayed()
            repeat(4) {
                if (heard.isNotEmpty()) return@repeat
                // The way goes down now, and the button says so.
                press(InventedMail.SCROLL)
                waitForIdle()
                draw()
            }
            assertEquals("the button has led there and did nothing else", listOf<Any>(OnMail.SawEnd(8)), heard)
            onNodeWithText("Limit access and assign").assertIsNotEnabled()
        }
    }

    @Test
    fun `boxes that only fly past were not seen`() = mail(long(), Display.KeyboardLarge) {
        draw()
        mainClock.autoAdvance = false
        onNode(hasScrollToIndexAction()).performTouchInput {
            down(Offset(centerX, bottom - 5))
            repeat(8) { moveBy(Offset(0f, -height / 2f)) }
        }
        mainClock.advanceTimeByFrame()
        draw()
        assertEquals("a finger still moves the page", emptyList<Any>(), heard)
    }

    // ---- Touching ----

    @Test
    fun `the core hears when a finger is on the list to pick from`() = mail(InventedMail.page("the list to pick from")) {
        onNodeWithText("Use the one on Birch").performTouchInput { down(center) }
        waitForIdle()
        assertEquals(listOf<Any>(OnMail.Touching(true)), heard)
        onRoot().performTouchInput { moveBy(Offset(0f, -400f)); moveBy(Offset(0f, -400f)) }
        waitForIdle()
        assertEquals("still the same finger", listOf<Any>(OnMail.Touching(true)), heard)
        onRoot().performTouchInput { up() }
        waitForIdle()
        assertEquals(listOf<Any>(OnMail.Touching(true), OnMail.Touching(false)), heard)
    }

    @Test
    fun `a list that goes away under the finger lets it go`() = mail(InventedMail.page("the list to pick from")) {
        onNodeWithText("Use the one on Birch").performTouchInput { down(center) }
        waitForIdle()
        shows(InventedMail.page("a new address", number = 50))
        assertEquals(listOf<Any>(OnMail.Touching(true), OnMail.Touching(false)), heard.filterIsInstance<OnMail.Touching>())
    }

    // ---- Back ----

    private fun AndroidComposeUiTest<ComponentActivity>.back() {
        runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
    }

    @Test
    fun `back goes to the core, and only the list is left`() = mail(InventedMail.page("the list to pick from")) {
        back()
        assertEquals(listOf<Any>(OnMail.Back), heard)
        shows(InventedMail.page("an assigned address", number = 30))
        back()
        shows(InventedMail.page("unassign", number = 60))
        back()
        assertEquals(List(3) { OnMail.Back }, heard)
        shows(InventedMail.page("the list", number = 80))
        heard.clear()
        onNodeWithContentDescription("Back").performTouchInput { click() }
        onNodeWithContentDescription("Back").performTouchInput { click() }
        assertEquals("the second tap of one hand does nothing", listOf<Any>(ToMail.Back), heard)
    }

    @Test
    fun `Mail can be left before the core has said anything`() = mail(null) {
        onNodeWithContentDescription("Back").performTouchInput { click() }
        assertEquals(listOf<Any>(ToMail.Back), heard)
    }

    // ---- What only Android can do ----

    @Test
    fun `each way out is gone once`() {
        val gmail = SideEffect.Gmail(Private("billing@example.com"), Private("https://mail.google.com/mail/?authuser=billing%40example.com"))
        mail(InventedMail.page("the list")) {
            shows(InventedMail.page("the list", effect = 4L to gmail))
            val way = ToMail.Mailbox(gmail.address, gmail.url)
            assertEquals(listOf(way, OnMail.Handled(4)), heard)
            // The core has come anew with something else before it has heard of that.
            shows(InventedMail.page("mail may have been missed", effect = 4L to gmail))
            assertEquals(listOf(way, OnMail.Handled(4)), heard)
            shows(InventedMail.page("the list", effect = 5L to SideEffect.SignIns(InventedMail.computer, null)))
            assertEquals(listOf(ToMail.SignInsOf(InventedMail.computer, null), OnMail.Handled(5)), heard.drop(2))
        }
        // Android has made the screen anew, and the core still says the last one.
        mail(content) { assertEquals(emptyList<Any>(), heard) }
    }

    @Test
    fun `the help stays until somebody closes it`() = mail(InventedMail.page("an assigned address")) {
        shows(InventedMail.page("an assigned address", effect = 3L to InventedMail.help()))
        onNodeWithText("This address has to be in To or Cc.").assertExists()
        assertEquals(emptyList<Any>(), heard)
        back()
        mainClock.advanceTimeBy(1_000)
        assertEquals(listOf<Any>(OnMail.Handled(3)), heard)
        onNodeWithText("This address has to be in To or Cc.").assertDoesNotExist()
    }

    // ---- Nothing stays on the phone ----

    /** Each single value of what would be saved, in the form in which it would be. */
    private fun everythingIn(saved: Any?): String = when (saved) {
        null -> ""
        is Map<*, *> -> saved.entries.joinToString(" ") { everythingIn(it.key) + " " + everythingIn(it.value) }
        is Iterable<*> -> saved.joinToString(" ", transform = ::everythingIn)
        is Array<*> -> saved.joinToString(" ", transform = ::everythingIn)
        is State<*> -> everythingIn(saved.value)
        is CharSequence, is Number, is Boolean -> saved.toString()
        else -> "${saved.javaClass.simpleName} $saved"
    }

    /** Otherwise the next test could look at the wrong place and find nothing for that reason. */
    @Test
    fun `an ordinary field would be found in what Android saves`() {
        val saves = SaveableStateRegistry(null) { true }
        screen({ CompositionLocalProvider(LocalSaveableStateRegistry provides saves) { SearchField(own("Search"), "", {}) } }) {
            onNode(hasSetTextAction()).performTextInput("somebody@example.net")
            waitForIdle()
            assertTrue("somebody@example.net" in runOnUiThread { everythingIn(saves.performSave()) })
        }
    }

    @Test
    fun `Android saves no address and nothing that was typed`() {
        val states = listOf("the list", "the list to pick from", "a new address with a rule, its end seen")
        for (state in states) {
            val saves = SaveableStateRegistry(null) { true }
            content = InventedMail.page(state)
            screen({ CompositionLocalProvider(LocalSaveableStateRegistry provides saves) { MailScreen(content, 1, Means.Fingerprint, kept, isInFront = true, {}, {}) } }) {
                if (state != "the list") onNode(if (state == "the list to pick from") hasSetTextAction() else field()).performTextInput("somebody@example.net")
                waitForIdle()
                val saved = runOnUiThread { everythingIn(saves.performSave()) }
                assertFalse("$state: $saved", "@example" in saved || "Invoice" in saved || "Mira" in saved)
            }
        }
        assertEquals("MailContent(..)", content.toString())
        assertEquals("Mailbox(..)", ToMail.Mailbox(Private("a@example.com"), Private("https://example.com")).toString())
    }
}
