package io.cortexkit.alfonso.chat

import androidx.activity.ComponentActivity
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher.Companion.expectValue
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.causes.MessageStanding
import io.cortexkit.alfonso.bridge.chat.Shows
import io.cortexkit.alfonso.bridge.chat.Why
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/**
 * A chat whose computer is being brought back from a backup, and a message that waits for that. The core brings all of these words, as the rules that all
 * apps share have them, so the app has none of its own for it.
 */
@OptIn(ExperimentalTestApi::class)
class RestoringTest : ScreenTest() {
    private val line = "Bringing studio back. You can go on writing when it’s done."
    private val title = "studio is being brought back from a backup"
    private val text = "Your message goes out when that’s done."
    private val restored = standing(MessageLook.Waiting, title, text)
    private val away = standing(MessageLook.Waiting, "Can’t reach studio", "This phone can’t connect to studio right now. It keeps trying, and the message sends when it gets through.")
    private val printer = "The printer called. They need the size of the back page."

    private fun waitingFor(standing: MessageStanding, shows: Shows) = Shown(
        listOf(
            me("m1", "Which path do we recommend?"), said("m2", written("The **upper path**. It’s level apart from one short ramp, and it stays dry at every tide.", "I’ve drawn it on the map and put the times beside it."), bubble = false),
            me("m3", "Good. Is the handout ready?"), said("m4", "Yes, both pages are done. I’ve put it into the folder print.", bubble = false),
            mine("o1", printer, standing, retry),
        ),
        facts.copy(shows = shows),
    )
    private val page = waitingFor(restored, Shows.Trouble(Why.Restoring(line)))
    private val offline = waitingFor(away, Shows.Trouble(Why.Unreachable))

    @Before
    fun beginsAnew() = LastChat.forget()

    @Test
    fun `the line, the mark and the card`() {
        looks("304-restoring", Display.all + Display.LargeDark) { Chat(page) }
        looks("304-restoring-card", Display.all + Display.LargeDark, before = { onNodeWithContentDescription(title).performTouchInput { click() } }) { Chat(page) }
    }

    @Test
    fun `an empty chat says it, too, and a computer that is only out of reach does not`() {
        screen({ Chat(Shown(emptyList(), facts.copy(shows = Shows.Trouble(Why.Restoring(line))))) }) { onNodeWithText(line).assertExists() }
        LastChat.forget()
        screen({ Chat(offline) }) {
            onNodeWithText(line).assertDoesNotExist()
            onNodeWithContentDescription(title).assertDoesNotExist()
            onNodeWithContentDescription("Can’t reach studio").assertExists()
        }
    }

    @Test
    fun `the card offers what every wait offers, and each tap closes it`() {
        for ((label, what) in listOf("Try now" to OnMessage.TryNow, "Edit" to OnMessage.Edit, "Delete" to OnMessage.Delete)) {
            LastChat.forget()
            val heard = ArrayList<OnChatPage>()
            screen({ Chat(page, does = { if (it !is OnChatPage.Chat || it.what !is OnChat.Sees && it.what !is OnChat.Near) heard += it }) }) {
                onNodeWithContentDescription(title).assertHasClickAction().performTouchInput { click() }
                onNodeWithText(text).assertExists()
                onNodeWithText("Details").assertDoesNotExist()
                onNodeWithText(label).performTouchInput { click() }
                waitForIdle()
                onNodeWithText(text).assertDoesNotExist()
            }
            assertEquals(listOf(OnChatPage.Message(MessageId("o1"), what)), heard)
        }
    }

    /** In dp. */
    private class Places(val line: Rect, val menu: Rect, val message: Rect, val mark: Rect, val field: Rect, val card: Rect)

    private fun places(display: Display, page: ChatShown, line: String?, title: String): Places {
        lateinit var places: Places
        LastChat.forget()
        screen({ Chat(page) }, display) {
            fun at(node: SemanticsNodeInteraction) = node.fetchSemanticsNode().boundsInRoot.let { Rect(it.left / DENSITY, it.top / DENSITY, it.right / DENSITY, it.bottom / DENSITY) }
            val before = listOf(if (line == null) Rect.Zero else at(onNodeWithText(line)), at(onNodeWithContentDescription("Menu")), at(onNodeWithText(printer)), at(onNodeWithContentDescription(title)), at(onNode(hasSetTextAction())))
            onNodeWithContentDescription(title).performTouchInput { click() }
            waitForIdle()
            val (its, menu, message, mark, field) = before
            places = Places(its, menu, message, mark, field, at(card(title)))
        }
        return places
    }

    private fun AndroidComposeUiTest<ComponentActivity>.card(title: String) = onNode(expectValue(SemanticsProperties.PaneTitle, title))

    @Test
    fun `nothing lies over the field, and the card keeps its distance from the mark and the edges`() {
        for (display in Display.all + Display.Keyboard) {
            val its = places(display, page, line, title)
            val end = display.height - maxOf(display.bottom, display.keyboard)
            assertTrue("$display: the line is below the bar", its.line.top >= its.menu.bottom)
            assertTrue("$display: the message ends above the field", its.message.bottom <= its.field.top)
            assertTrue("$display: so does its mark", its.mark.bottom <= its.field.top)
            assertTrue("$display: the field ends above what Android has below", its.field.bottom <= end)
            assertTrue("$display: the card is whole", its.card.top >= display.top && its.card.bottom <= end && its.card.left >= SIDE)
            assertEquals("$display: beside the edge", display.width - SIDE, its.card.right, 0.5f)

            // The same place as for a computer that can't be reached: only the words differ.
            val ordinary = places(display, offline, null, "Can’t reach studio")
            assertEquals("$display: the mark", ordinary.mark, its.mark)
            assertEquals("$display: the field", ordinary.field, its.field)
            assertEquals("$display: the card's right edge", ordinary.card.right, its.card.right, 0.5f)
            if (display != Display.Keyboard) for (one in listOf(its, ordinary)) assertEquals("$display: right above the mark", one.mark.center.y - FINGER / 2 - GAP, one.card.bottom, 1f)
        }
    }

    private companion object {
        /** So many pixels are one dp on each of the displays. */
        const val DENSITY = 3f
        const val SIDE = 16f

        /** The room that a finger has at the mark. It's larger than the mark, and the card stands this far above it. */
        const val FINGER = 48f
        const val GAP = 2f
    }
}
