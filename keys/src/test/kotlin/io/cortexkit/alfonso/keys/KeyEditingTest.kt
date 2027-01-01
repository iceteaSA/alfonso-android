@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.keys

import android.view.View
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.features.OnSecrets
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.keyedit.Blocked
import io.cortexkit.alfonso.bridge.keyedit.Kind
import io.cortexkit.alfonso.bridge.keyedit.Said
import io.cortexkit.alfonso.bridge.secrets.EditPage
import io.cortexkit.alfonso.bridge.secrets.Ended
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.OnEdit
import io.cortexkit.alfonso.bridge.secrets.Said as SaidOnList
import io.cortexkit.alfonso.bridge.secrets.Sheet
import io.cortexkit.alfonso.bridge.secrets.Card
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Changing the websites of a saved key, and the key itself. */
class KeyEditingTest : ScreenTest() {
    private val every = Display.all + Display.LargeDark
    private val all by lazy { Secrets(now) }

    private fun cards(vararg cards: Card) = secrets(list(all.shown.copy(cards = cards.asList())))
    private val behind = shared("|Laptop| still has the old one.")
    private val awaits = shared("Changing… Waiting for |Laptop|.")

    private fun on(edit: EditPage) = cards(deployKey, studioLogin).copy(sheet = Sheet.Edit(edit))

    private fun looks(name: String, page: SecretsPage, on: List<Display> = listOf(Display.Light), before: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {}) =
        looks(name, on, before) { SecretsScreen(page, Means.Fingerprint, {}, {}) }

    /** Types into the sealed field, so that a picture shows its dots. */
    private val typed: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {
        mainClock.advanceTimeBy(1_000)
        onNode(hasSetTextAction() and hasContentDescription("New key")).performTextInput("sk-tides-0123456789")
    }

    @Test
    fun `the pages as they are most of the time`() {
        looks("190-edit-on-cards", cards(deployKey, studioLogin), every)
        looks("191-edit-websites", on(editing("api.example.com", "reports.example.com/v2", "old.example.com")), every)
        looks("192-edit-new-key", on(changed.replacing()), every, typed)
        looks("193-edit-waiting", waiting, every)
    }

    private val waiting get() = cards(deployKey.copy(onTheWay = listOf(behind)), buildKey.copy(onTheWay = listOf(awaits), edit = edit.copy(can = false, why = awaits)))

    @Test
    fun `what else the page can say`() {
        looks("191-edit-changed", on(changed), every)
        val wrong = changed.copy(fields = listOf(field(1, "api.example.com"), field(2, "http://reports.example.com", "Use an HTTPS address."), field(3, "")))
        looks("191-edit-wrong", on(wrong.copy(page = wrong.page.copy(websiteHints = emptyList(), saveWebsites = button(Blocked.SomethingWrong)))), every)
        looks("191-edit-unclear", on(changed.copy(page = changed.page.copy(saveWebsites = button(null, Said.Unclear, UNCLEAR)))), every)
        val moved = changed.page.copy(currentWebsites = listOf("api.example.com", "other.example.com/v3"), saveWebsites = button(null, Said.Changed, CHANGED, "Your website edits are still in the fields."))
        looks("191-edit-changed-elsewhere", on(changed.copy(page = moved)), every, scrolled)
        looks("191-edit-saving", on(changed.copy(hasTyped = false, page = changed.page.copy(canType = false, canAdd = false, offerReplace = false, saveWebsites = button(Blocked.UnderWay)))))
        looks("191-edit-no-connection", on(changed.copy(page = changed.page.copy(offerReplace = false, saveWebsites = button(Blocked.NoConnection, why = "No connection.")))))
        val gone = editing().let { it.copy(page = it.page.copy(kind = null, missing = shared("This key doesn’t exist any more."), offerReplace = false, saveWebsites = button(Blocked.Gone))) }
        looks("191-edit-gone", on(gone))
        val long = "a-very-long-name-of-a-service.and-of-its-department.in-the-region-north-east.example.com/v2/projects"
        looks("191-edit-long-name", on(editing("api.example.com", long)), every)
    }

    private val scrolled: AndroidComposeUiTest<ComponentActivity>.() -> Unit = { onRoot().performTouchInput { swipeUp() } }

    @Test
    fun `a new key and what can be said about it`() {
        val refused = changed.replacing(replace = button(null, Said.Refused, "This vault can’t read a change made on another computer.", "Update CortexKit on Studio."))
        looks("192-edit-key-refused", on(refused), every, typed)
        looks("192-edit-key-unclear", on(changed.replacing(replace = button(null, Said.Unclear, UNCLEAR))), every, typed)
        val short = changed.replacing(replace = button(Blocked.SomethingWrong))
        looks("192-edit-key-short", on(short.copy(page = short.page.copy(keyProblem = shared("This key is too short.")))), every, typed)
        var page by mutableStateOf(on(changed.replacing()))
        looks("192-edit-key-under-way", listOf(Display.Light), {
            typed()
            waitForIdle()
            page = on(changed.replacing(replace = button(Blocked.UnderWay)).let { it.copy(page = it.page.copy(canType = false)) })
        }) { SecretsScreen(page, Means.Fingerprint, {}, {}) }
        val alone = changed.replacing(isFilled = false)
        looks("192-edit-key-one-computer", on(alone.copy(page = alone.page.copy(replacementGoes = shared("It takes the place of the old one on |Studio|."), replacementKeeps = null))), every)
    }

    @Test
    fun `a login gets a new password`() {
        val login = editing("shop.example.com", name = "studio-login", kind = Kind.Login)
        looks("194-edit-login", on(login), every)
        val keeps = login.page.copy(replacementKeeps = shared("1 permission stays and uses the new key."))
        looks("194-edit-login-password", on(login.copy(page = keeps).replacing(isFilled = false)), every)
    }

    /** A Hebrew name must not turn the words around it. */
    @Test
    fun `a name that is read from the right`() {
        val name = "מפתח-פריסה"
        looks("195-edit-hebrew", on(editing("api.example.com", name = name)), every)
        looks("195-edit-hebrew-key", on(editing("api.example.com", name = name).replacing(isFilled = false)), every)
        val hebrew = shared("|מחשב נייד| still has the old one.")
        looks("195-edit-hebrew-card", cards(deployKey.copy(key = cardKey(name), onTheWay = listOf(hebrew))), every)
    }

    @Test
    fun `a permission names the websites that it still covers`() {
        val less = may("moss").copy(covers = shared("Only on |api.example.com|"))
        val none = may("tally").copy(covers = shared("On no website any more"))
        looks("190-edit-covers", cards(deployKey.copy(here = listOf(less, none, flow.copy(covers = less.covers)))), every)
    }

    @Test
    fun `the list says once what is unclear after its page was closed`() {
        val said = SaidOnList(4, "deploy-key", "home-pc", Ended.LeftUnclear(shared("It isn’t clear whether this was saved before you left.")))
        val page = cards(deployKey)
        looks("190-edit-left", page.copy(list = page.list!!.copy(said = listOf(said))))
    }

    // ---- What it does ----

    private inner class Core(start: SecretsPage) {
        var page by mutableStateOf(start)
        val heard = ArrayList<OnSecrets>()
        var bytes = ArrayList<ByteArray>()
        var key = ""

        fun does(what: OnSecrets) {
            if (what is OnSecrets.Types) {
                bytes += what.typed.bytes.array
                key = what.typed.bytes.array.decodeToString()
                assertEquals(Field.Key, what.field)
                shows { it.copy(isFilled = key.isNotEmpty()) }
            } else heard += what
        }

        val edit get() = (page.sheet as Sheet.Edit).editPage
        fun shows(change: (EditPage) -> EditPage) {
            page = page.copy(sheet = Sheet.Edit(change(edit)))
        }
    }

    private fun screen(core: Core, does: suspend AndroidComposeUiTest<ComponentActivity>.() -> Unit) = screen({ SecretsScreen(core.page, Means.Fingerprint, core::does, {}) }) {
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
        does()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.taps(words: String) {
        onNodeWithText(words).performTouchInput { click() }
        mainClock.advanceTimeBy(600)
        waitForIdle()
    }

    private fun did(vararg what: OnEdit, state: Long = 1) = what.map { OnSecrets.OnEdit(seenEdit(state), it) }

    @Test
    fun `each thing goes to the core with the page and the field that were seen`() {
        val core = Core(on(changed))
        screen(core) {
            onNodeWithContentDescription("Remove, reports.example.com/v2").performTouchInput { click() }
            taps("Add a website…")
            onNode(hasSetTextAction() and hasText("api.example.com")).performTextReplacement("b.example.com")
            waitForIdle()
            taps("Replace…")
            taps("Save websites")
            assertEquals(did(OnEdit.Remove(fieldId(2)), OnEdit.Add, OnEdit.Website(fieldId(1), "b.example.com"), OnEdit.Replace, OnEdit.SaveWebsites), core.heard)
        }
    }

    @Test
    fun `the button on a card is about its key, and a dim one does nothing`() {
        val core = Core(waiting)
        screen(core) {
            onNodeWithContentDescription("Edit…, build-key").assertIsNotEnabled()
            onNodeWithContentDescription("Edit…, deploy-key").assertIsEnabled().performTouchInput { click() }
            assertEquals(listOf<OnSecrets>(OnSecrets.Edit(cardKey("deploy-key"))), core.heard)
            // TalkBack says with it which key it is about.
            onNodeWithContentDescription("deploy-key, Laptop still has the old one.").assertExists()
            onNodeWithContentDescription("build-key, Changing… Waiting for Laptop.").assertExists()
        }
    }

    /** The page becomes another one while the finger is on the button. The core throws away what names the earlier one. */
    @Test
    fun `a press counts for the page that was there when the finger went down`() {
        for (isKey in listOf(false, true)) {
            val core = Core(on(if (isKey) changed.replacing() else changed))
            screen(core) {
                val button = onNodeWithText(if (isKey) "Replace key" else "Save websites")
                button.performTouchInput { down(center) }
                runOnIdle { core.shows { it.copy(seen = seenEdit(state = 2)) } }
                waitForIdle()
                button.performTouchInput { up() }
                assertEquals(did(if (isKey) OnEdit.ReplaceKey else OnEdit.SaveWebsites, state = 1), core.heard)
                core.heard.clear()
                button.performTouchInput { click() }
                assertEquals(did(if (isKey) OnEdit.ReplaceKey else OnEdit.SaveWebsites, state = 2), core.heard)
            }
        }
    }

    @Test
    fun `a field keeps its text and the cursor while its neighbours go, and a new one gets the cursor`() {
        val core = Core(on(editing("a.example.com", "b.example.com", "c.example.com")))
        screen(core) {
            onNode(hasSetTextAction() and hasText("b.example.com")).performTouchInput { click() }
            core.shows { it.copy(fields = it.fields.drop(1)) }
            waitForIdle()
            onNode(hasSetTextAction() and hasText("b.example.com")).assertIsFocused()
            onAllNodesWithText("a.example.com").fetchSemanticsNodes().let { assertEquals(0, it.size) }
            core.shows { it.copy(fields = it.fields + field(7, "")) }
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNode(hasSetTextAction() and hasContentDescription("Websites") and !hasText("example", substring = true)).assertIsFocused().performTextInput("d")
            waitForIdle()
            assertEquals(OnSecrets.OnEdit(seenEdit(), OnEdit.Website(fieldId(7), "d")), core.heard.last())
        }
    }

    /** Whoever pastes an address often gets the end of its line with it. */
    @Test
    fun `a line break never stands in a website`() {
        val core = Core(on(editing("api.example.com")))
        screen(core) {
            val field = onNode(hasSetTextAction() and hasText("api.example.com"))
            field.performTextInput("\n")
            waitForIdle()
            assertEquals(emptyList<OnSecrets>(), core.heard)
            field.performTextReplacement("a.example.com\nb.example.com")
            waitForIdle()
            assertEquals(did(OnEdit.Website(fieldId(1), "a.example.com b.example.com")), core.heard)
        }
    }

    @Test
    fun `leaving asks only about something typed`() {
        val core = Core(on(editing("api.example.com")))
        val leaves = OnSecrets.Dismiss(sheetId(9))
        screen(core) {
            fun back() {
                onNodeWithContentDescription("Back").performTouchInput { click() }
                mainClock.advanceTimeBy(600)
                waitForIdle()
            }
            back()
            assertEquals(listOf<OnSecrets>(leaves), core.heard)
            core.shows { changed }
            waitForIdle()
            back()
            assertEquals(1, core.heard.size)
            taps("Keep editing")
            // Android's own way back, too.
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            mainClock.advanceTimeBy(600)
            waitForIdle()
            assertEquals(1, core.heard.size)
            taps("Discard")
            assertEquals(listOf<OnSecrets>(leaves, leaves), core.heard)
        }
    }

    @Test
    fun `cancelling the sheet closes only the sheet, and leaving while it's under way closes the page`() {
        val core = Core(on(changed.replacing(isFilled = false)))
        screen(core) {
            taps("Cancel")
            assertEquals(did(OnEdit.CancelReplace), core.heard)
            core.heard.clear()
            core.shows { changed.replacing(replace = button(Blocked.UnderWay)) }
            waitForIdle()
            taps("Cancel")
            assertEquals(listOf<OnSecrets>(OnSecrets.Dismiss(sheetId(9))), core.heard)
        }
    }

    @Test
    fun `a new key is seen by nobody and goes with its field`() {
        val core = Core(on(changed.replacing(isFilled = false)))
        val secret = "sk-tides-0123456789"
        restoringScreen({ SecretsScreen(core.page, Means.Fingerprint, core::does, {}) }, Display.Light) { restore ->
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertTrue("no picture of the window", activity!!.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
            assertFalse("no password manager hears of it", activity!!.findViewById<View>(android.R.id.content).isImportantForAutofill)
            val key = onNode(hasSetTextAction() and hasContentDescription("New key"))
            key.performTextInput(secret)
            waitForIdle()
            assertEquals(secret, core.key)
            assertTrue("the bytes are overwritten once the core has them", core.bytes.all { bytes -> bytes.all { it == 0.toByte() } })
            assertFalse("the page has it", secret in core.page.toString() + core.heard)
            assertFalse("TalkBack says it", secret in everythingIn(onRoot().fetchSemanticsNode()))
            assertEquals(secret, typedKey())
            // What Android saves of the page doesn't have it either.
            restore()
            waitForIdle()
            assertEquals("", typedKey())
            onNode(hasSetTextAction() and hasContentDescription("New key")).performTextInput(secret)
            waitForIdle()
            // It was thrown away or locked away in the core, so the field lets go of it.
            core.shows { it.copy(isFilled = false) }
            mainClock.advanceTimeBy(4_000)
            waitForIdle()
            assertEquals("", typedKey())
        }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.typedKey() =
        onNode(hasSetTextAction() and hasContentDescription("New key")).fetchSemanticsNode().config[SemanticsProperties.InputText].text

    private fun everythingIn(node: SemanticsNode): String =
        node.config.filter { it.key != SemanticsProperties.InputText }.joinToString { "${it.value}" } + node.children.joinToString { everythingIn(it) }

    /** TalkBack says by itself what comes below a field and what has become of a saving. */
    @Test
    fun `troubles are said as soon as they come`() {
        val core = Core(on(changed))
        screen(core) {
            core.shows { it.copy(fields = listOf(field(1, "http://api.example.com", "Use an HTTPS address."), field(2, "reports.example.com/v2")), page = it.page.copy(saveWebsites = button(null, Said.Unclear, UNCLEAR))) }
            waitForIdle()
            for (words in listOf("Use an HTTPS address.", UNCLEAR)) {
                var node: SemanticsNode? = onNodeWithText(words, useUnmergedTree = true).fetchSemanticsNode()
                while (node != null && node.config.getOrNull(SemanticsProperties.LiveRegion) == null) node = node.parent
                assertEquals(words, LiveRegionMode.Polite, node?.config?.getOrNull(SemanticsProperties.LiveRegion))
            }
        }
    }

    /** The core has closed the page. While it slides away, it's a picture that nothing can be done on. */
    @Test
    fun `the list comes back when the page is closed`() {
        val core = Core(on(changed))
        screen(core) {
            core.page = cards(deployKey)
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText("Save websites").assertDoesNotExist()
            onNodeWithContentDescription("Edit…, deploy-key").assertExists()
        }
    }
}
