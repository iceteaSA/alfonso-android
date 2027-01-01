@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.keys

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.KeysReminder
import io.cortexkit.alfonso.bridge.KeysToChange
import io.cortexkit.alfonso.bridge.removecomputer.KeyPage
import io.cortexkit.alfonso.bridge.removecomputer.KeyRow
import io.cortexkit.alfonso.bridge.removecomputer.KeysLeft
import io.cortexkit.alfonso.bridge.RemovalInWords
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The keys and passwords that a removed computer had: the list to tick off, and the way to it from the page of the sign-ins and keys. */
class KeysToChangeTest : ScreenTest() {
    private val all by lazy { SignIns(now) }
    private fun line(words: String) = Sentence(Language.English, listOf(Piece.Words(words)))

    private val keys = listOf(
        "OpenAI" to "API key", "Google" to "Sign-in", "sudo" to "Password on Studio", "build-key" to "API key for Fonsos", "Stripe" to "API key", "shop.example.com" to "Website login",
        "deploy-key" to null,
    )

    /** @param ticked so many of the first ones. @param numbers from the first row on, and none while a tick is being written. */
    private fun list(ticked: Int, isWritten: Boolean = true) = KeysToChange(
        KeyPage(
            line("Keys and passwords to change"),
            line("Anna’s laptop had these. Whoever has the computer may be able to use them. Change each one at the company that gave it to you, then save the new one in Sign-ins & keys."),
            keys.mapIndexed { at, (name, kind) -> KeyRow(name, kind?.let(::line), at < ticked, line(if (at < ticked) "Changed" else "Not changed yet")) },
            line("This list may be incomplete. Check your other computers, too."), line("Delete this list"),
        ),
        rows = if (isWritten) List(keys.size) { 60L + it } else emptyList(), delete = if (isWritten) 80 else null, close = 81,
    )

    private val reminders = listOf(
        KeysReminder(KeysLeft(line("5 keys and passwords to change"), line("Anna’s laptop had them.")), open = 91), KeysReminder(KeysLeft(line("1 key or password to change"), line("Office PC had it.")), open = 92),
    )

    private val end: AndroidComposeUiTest<ComponentActivity>.() -> Unit = { onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Delete this list")) }

    @Test
    fun `the list`() {
        looks("111-keys-to-change", Display.all) {
            val language = androidx.compose.ui.platform.LocalConfiguration.current.locales[0].toLanguageTag()
            val page = androidx.compose.runtime.remember(language) {
                val base = list(ticked = 2)
                if (System.getProperty("alfonso.language").isNullOrEmpty()) base else {
                    val words = RemovalInWords.keys(language)
                    base.copy(words = words, rows = List(words.rows.size) { 60L + it })
                }
            }
            KeysToChangeScreen(page) {}
        }
        looks("111-keys-to-change-end", listOf(Display.Large, Display.Small), before = end) { KeysToChangeScreen(list(ticked = 2)) {} }
        looks("111-keys-to-change-all-ticked") { KeysToChangeScreen(list(ticked = keys.size)) {} }
        looks("111-keys-to-change-being-written") { KeysToChangeScreen(list(ticked = 2, isWritten = false)) {} }
    }

    @Test
    fun `the way to it`() {
        looks("111-keys-reminder", Display.all) { SignInsScreen(signIns(all.list), {}, {}, reminders = reminders.take(1)) }
        looks("111-keys-reminders") { SignInsScreen(signIns(all.list), {}, {}, hasSecrets = false, reminders = reminders) }
    }

    @Test
    fun `a tick is a box with its state, and sends the number of its row once`() {
        val heard = ArrayList<Long>()
        screen({ KeysToChangeScreen(list(ticked = 2)) { heard += it } }) {
            fun box(name: String, state: ToggleableState, says: String) = onNode(isToggleable() and SemanticsMatcher("$name at its beginning") {
                it.config[SemanticsProperties.ContentDescription].first().startsWith(name)
            }).assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Checkbox)).assert(SemanticsMatcher.expectValue(SemanticsProperties.ToggleableState, state))
                .assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, says))
            box("Google", ToggleableState.On, "Changed").performTouchInput { doubleClick() }
            waitForIdle()
            assertEquals(listOf(61L), heard)
            mainClock.advanceTimeBy(1_100)
            waitForIdle()
            box("sudo", ToggleableState.Off, "Not changed yet").performTouchInput { click() }
            assertEquals(listOf(61L, 62L), heard)
        }
    }

    @Test
    fun `while a tick is being written nothing can be tapped, and nothing moves or turns pale`() {
        var shown by mutableStateOf(list(ticked = 2))
        val heard = ArrayList<Long>()
        val page: @Composable () -> Unit = { KeysToChangeScreen(shown) { heard += it } }
        screen(page) {
            fun places() = keys.map { (name) -> onNode(isToggleable() and SemanticsMatcher(name) { it.config[SemanticsProperties.ContentDescription].first().startsWith(name) }) }
            val before = places().map { it.getUnclippedBoundsInRoot() }
            val ink = colorAt(35, 330)
            shown = list(ticked = 2, isWritten = false)
            waitForIdle()
            assertEquals(before, places().map { it.getUnclippedBoundsInRoot() })
            assertEquals(ink, colorAt(35, 330))
            for (box in places()) box.assertIsNotEnabled().performTouchInput { click() }
            onNodeWithText("Delete this list").performTouchInput { click() }
            waitForIdle()
            assertEquals(emptyList<Long>(), heard)
            // Going back is still possible: the core writes the last tick by itself.
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf(81L), heard)
        }
    }

    @Test
    fun `deleting and going back send their numbers`() {
        for ((words, number) in listOf("Delete this list" to 80L, null to 81L)) {
            val heard = ArrayList<Long>()
            screen({ KeysToChangeScreen(list(ticked = 0)) { heard += it } }) {
                if (words == null) onNodeWithContentDescription("Back").performTouchInput { doubleClick() }
                else {
                    end()
                    onNodeWithText(words).performTouchInput { doubleClick() }
                }
                waitForIdle()
                assertEquals(listOf(number), heard)
            }
        }
    }

    @Test
    fun `with the largest letters every row and the button can be seen as a whole`() = screen({ KeysToChangeScreen(list(ticked = 2)) {} }, Display.Large) {
        for (at in keys.indices) {
            onNode(hasScrollToNodeAction()).performScrollToNode(isToggleable() and SemanticsMatcher(keys[at].first) { it.config[SemanticsProperties.ContentDescription].first().startsWith(keys[at].first) })
        }
        end()
        val button = onNodeWithText("Delete this list").assertIsDisplayed()
        assertEquals(button.getUnclippedBoundsInRoot(), button.getBoundsInRoot())
    }

    @Test
    fun `each reminder opens its own list, below the search and above everything else`() {
        val heard = ArrayList<Long>()
        screen({ SignInsScreen(signIns(all.list), {}, {}, reminders = reminders, opensToChange = { heard += it }) }) {
            val search = onNodeWithText("Search sign-ins and keys", useUnmergedTree = true).getUnclippedBoundsInRoot()
            val first = onNodeWithText("5 keys and passwords to change").getUnclippedBoundsInRoot()
            val section = onAllNodesWithText("AI models", ignoreCase = true)[0].getUnclippedBoundsInRoot()
            assertTrue("$search, $first, $section", search.bottom <= first.top && first.bottom <= section.top)
            onNodeWithText("5 keys and passwords to change").performTouchInput { doubleClick() }
            onNodeWithText("1 key or password to change").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(91L, 92L), heard)
        }
        screen({ SignInsScreen(signIns(all.list), {}, {}) }) { onNodeWithText("Anna’s laptop had them.").assertDoesNotExist() }
    }

    @Test
    fun `a sign-in that somebody comes for is in sight below the reminders`() {
        val rows = List(12) { at -> row("Claude $at", "anthropic", line(home, "other-$at", account)) }
        val list = all.list.copy(groups = listOf(all.list.groups.first().copy(rows = rows), all.list.groups.last()))
        screen({ SignInsScreen(signIns(list).copy(focus = all.mail.place), {}, {}, reminders = reminders) }, Display.Small) { onNodeWithText("Mail for Mila").assertIsDisplayed() }
    }
}
