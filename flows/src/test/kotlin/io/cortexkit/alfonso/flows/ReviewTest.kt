package io.cortexkit.alfonso.flows

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.automations.CameFrom
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.Details
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Fires
import io.cortexkit.alfonso.bridge.automations.FiresOn
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.Sheet
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.bridge.features.ReviewAction
import io.cortexkit.alfonso.bridge.features.ReviewDetail
import io.cortexkit.alfonso.bridge.features.ReviewNotice
import io.cortexkit.alfonso.bridge.features.ReviewNoticeKind
import io.cortexkit.alfonso.bridge.features.ReviewPage
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** After a computer was brought back: the card above the list, what is behind it, and the automations that wait for it. */
class ReviewTest : ScreenTest() {
    private val displays = Display.all + Display.LargeDark

    private fun AndroidComposeUiTest<ComponentActivity>.to(words: String) {
        mainClock.advanceTimeBy(500)
        onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words, substring = true))
    }

    private fun AndroidComposeUiTest<ComponentActivity>.press(words: String) {
        onNodeWithText(words, substring = true).performTouchInput { click() }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.back() {
        runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
    }

    /** The core opens a page behind the card only after a press, as this test plays it. */
    private fun opened(name: String, on: List<Display>, link: String, detail: ReviewDetail) {
        for (display in on) {
            var now by mutableStateOf(broughtBack())
            looks(name, listOf(display), before = {
                to(link)
                press(link)
                now = broughtBack(waiting(detail = detail))
                waitForIdle()
            }) { Area(now) }
        }
    }

    // How it looks

    @Test
    fun `a computer was brought back`() {
        looks("review", displays) { Area(broughtBack()) }
        looks("review-end", listOf(Display.Small, Display.Large, Display.LargeDark), { to("If you switch") }) { Area(broughtBack()) }
    }

    @Test
    fun `it changed while somebody looked`() {
        looks("review-changed", displays) { Area(broughtBack(waiting(4), changed)) }
        looks("review-changed-end", listOf(Display.Small, Display.Large), { to("If you switch") }) { Area(broughtBack(waiting(4), changed)) }
    }

    @Test
    fun `a choice on its way`() = looks("review-sending", displays) { Area(broughtBack(waiting().copy(canPress = false, canOpen = false, sending = ReviewAction.SwitchBackOn), underWay)) }

    @Test
    fun `other cards`() {
        looks("review-done") { Area(broughtBack(waiting(0))) }
        looks("review-only-looking") { Area(broughtBack(waiting().copy(buttons = emptyList(), canPress = false, intro = line("Its automations are off."), advice = null))) }
        looks("review-lost", listOf(Display.Light, Display.Dark)) { Area(broughtBack(waiting().copy(canPress = false, canOpen = false))) }
        looks("review-refused") { Area(broughtBack(notice = attention("The computer didn’t accept your choice.", listOf(cause("This phone may not change automations.", "Allow it on the computer."))))) }
        looks("review-unconfirmed", listOf(Display.Light, Display.Large)) {
            Area(broughtBack(waiting().copy(canPress = false, canOpen = false, intro = null), attention("Couldn’t confirm which choice was recorded.", checkAgain = true)))
        }
    }

    @Test
    fun `without a card`() {
        looks("review-recorded", listOf(Display.Light, Display.Large)) { Area(broughtBack(null, ReviewNotice(ReviewNoticeKind.Recorded, line("Choice recorded: Keep all off."), emptyList(), null))) }
        looks("review-unconfirmed-alone") { Area(broughtBack(null, attention("Couldn’t confirm which choice was recorded.", checkAgain = true))) }
    }

    @Test
    fun `what can go on`() = opened("can-go-on", displays, "Automations that can go on", canGoOn())

    @Test
    fun `reminders to check`() {
        opened("reminders-to-check", displays, "Reminders to check", toCheck())
        opened("reminders-more", listOf(Display.Light), "Reminders to check", toCheck(due.take(1) + due.take(1) + unreadable, canReadMore = true, isWhole = false))
        opened("reminders-reading", listOf(Display.Light), "Reminders to check", toCheck(emptyList(), isReading = true, isWhole = false))
        opened("reminders-unread", listOf(Display.Light), "Reminders to check", toCheck(emptyList(), canReadMore = true, isWhole = false))
    }

    private fun sheet(card: Card) = Sheet(card, onStudio, CameFrom.NotKnown, Fires(FiresOn.Event("plexus", "issues"), null), false, null, emptyList(), null, null, Details.NotYet, null)

    private fun withSheet(isOnCard: Boolean, page: AutomationsPage = broughtBack()) =
        page.copy(sheet = sheet(offIssues), held = listOf(held(offIssues, isOnCard, listOf(cause("A permission is missing.", "Allow it on the computer.")))))

    @Test
    fun `the sheet of one that waits leads to the review`() = looks("sheet-held", listOf(Display.Light, Display.Dark, Display.Large), { to("Off since") }) { Area(withSheet(true)) }

    // What a tap does

    private fun does(page: AutomationsPage, goes: MutableList<ToFlows> = ArrayList(), tap: AndroidComposeUiTest<ComponentActivity>.() -> Unit): List<OnAutomations> {
        val heard = ArrayList<OnAutomations>()
        screen({ Area(page, { heard += it }, { goes += it }) }) {
            mainClock.advanceTimeBy(500)
            heard.clear()
            tap()
            waitForIdle()
        }
        return heard
    }

    private fun on(action: ReviewAction) = listOf(OnAutomations.Review(studio, SEEN, action))

    @Test
    fun `each press goes with the review that was seen`() {
        assertEquals(on(ReviewAction.SwitchBackOn), does(broughtBack()) { press("Switch 5 back on") })
        assertEquals(on(ReviewAction.SwitchBackOn), does(broughtBack(waiting(1))) { press("Switch 1 back on") })
        assertEquals(on(ReviewAction.KeepOff), does(broughtBack()) { press("Keep all off") })
        assertEquals(on(ReviewAction.KeepOff), does(broughtBack(waiting(0))) { press("Done") })
        assertEquals(on(ReviewAction.CanGoOn), does(broughtBack()) { press("Automations that can go on") })
        assertEquals(on(ReviewAction.Reminders), does(broughtBack()) { press("Reminders to check") })
        val unconfirmed = broughtBack(waiting().copy(canPress = false), attention("Couldn’t confirm which choice was recorded.", checkAgain = true))
        assertEquals(on(ReviewAction.Check), does(unconfirmed) { press("Check again") })
    }

    @Test
    fun `the buttons stay where they are while none can be pressed`() {
        var now by mutableStateOf(broughtBack())
        screen({ Area(now) }) {
            val places = { listOf("Switch 5 back on", "Keep all off").map { onNodeWithText(it).fetchSemanticsNode().boundsInRoot } }
            onNodeWithText("Switch 5 back on").assertIsEnabled()
            val before = places()
            now = broughtBack(waiting().copy(canPress = false, canOpen = false))
            waitForIdle()
            assertEquals(before, places())
            now = broughtBack(waiting().copy(canPress = false, canOpen = false, sending = ReviewAction.KeepOff), underWay)
            waitForIdle()
            assertEquals(before, places())
            onNodeWithText("Switch 5 back on").assertIsNotEnabled()
            onNodeWithText("Keep all off").assertIsNotEnabled()
            onNodeWithText("Reminders to check", substring = true).assertIsNotEnabled()
        }
        assertEquals(emptyList<OnAutomations>(), does(now) { press("Keep all off") })
    }

    @Test
    fun `nothing can be pressed before the computer has answered`() {
        val page = broughtBack().let { it.copy(reviews = listOf(it.reviews.single().copy(seen = null))) }
        assertEquals(emptyList<OnAutomations>(), does(page) { press("Keep all off") })
    }

    @Test
    fun `each computer has a card of its own, also when nothing is found`() {
        val two = listOf(ReviewPage(studio, SEEN, null, waiting()), ReviewPage(pc, 7, null, waiting(2, 0).copy(heading = line("home-pc was brought back"))))
        val none = page(View.All("lighthouse", noFilter), emptyList(), Head.All(null), empty = Empty.NoHits).copy(reviews = two)
        assertEquals(
            listOf(OnAutomations.Review(pc, 7, ReviewAction.SwitchBackOn)),
            does(none) {
                onNodeWithText("studio was brought back").assertExists()
                to("home-pc was brought back")
                to("Switch 2 back on")
                press("Switch 2 back on")
            },
        )
    }

    @Test
    fun `back leads from a page of the review to the list as it was`() {
        val heard = ArrayList<OnAutomations>()
        val left = ArrayList<ToFlows>()
        var now by mutableStateOf(broughtBack())
        screen({ FlowsArea(allFlows, now, LastFlows(), true, 1, ::computers, { heard += it }, goes = { left += it }) }) {
            onNode(hasSetTextAction()).performTextInput("board")
            now = broughtBack(on = now.copy(view = View.All("board", noFilter)))
            waitForIdle()
            press("Automations that can go on")
            onNodeWithText("Can go on").assertDoesNotExist()
            now = broughtBack(waiting(detail = canGoOn()), on = now)
            waitForIdle()
            onNodeWithText("Can go on").assertExists()
            onNode(hasSetTextAction()).assertDoesNotExist()
            press("Tidy Moss’s board")
            assertEquals(OnAutomations.OpenSheet(canGoOn[2].key), heard.last())
            back()
            onNode(hasSetTextAction() and hasText("board")).assertExists()
            // The core still has it, and it's there at once.
            press("Automations that can go on")
            onNodeWithText("Can go on").assertExists()
            onNodeWithContentDescription("Back").performTouchInput { click() }
            waitForIdle()
            onNode(hasSetTextAction() and hasText("board")).assertExists()
            assertEquals("nobody has left the area", emptyList<ToFlows>(), left)
        }
    }

    @Test
    fun `another review closes the page, and it doesn't come back by itself`() {
        var now by mutableStateOf(broughtBack())
        screen({ Area(now, view = allFlows) }) {
            press("Reminders to check")
            now = broughtBack(waiting(detail = toCheck()))
            waitForIdle()
            onNode(hasSetTextAction()).assertDoesNotExist()
            now = broughtBack(waiting(4), changed)
            waitForIdle()
            onNodeWithText("This has changed since you looked", substring = true).assertExists()
            now = broughtBack(waiting(4, detail = toCheck()))
            waitForIdle()
            onNode(hasSetTextAction()).assertExists()
        }
    }

    @Test
    fun `more reminders are read only on a press`() {
        val heard = ArrayList<OnAutomations>()
        var now by mutableStateOf(broughtBack())
        screen({ Area(now, { heard += it }, view = allFlows) }) {
            press("Reminders to check")
            now = broughtBack(waiting(detail = toCheck(due.take(1) + due.take(1), canReadMore = true, isWhole = false)))
            waitForIdle()
            onAllNodesWithText("Ask the printer", substring = true).assertCountEquals(2)
            heard.clear()
            mainClock.advanceTimeBy(60_000)
            waitForIdle()
            assertEquals(emptyList<OnAutomations>(), heard)
            press("Show more")
            assertEquals(on(ReviewAction.MoreReminders), heard)
        }
    }

    @Test
    fun `one that waits leads to its review, and is never resumed`() {
        val here = does(withSheet(true)) {
            to("Off since")
            onNodeWithText("Resume").assertDoesNotExist()
            onAllNodesWithText("Off since", substring = true).fetchSemanticsNodes()
            pressesHeldRow()
        }
        assertEquals(listOf(OnAutomations.CloseSheet), here)
        val unread = broughtBack(card = null)
        assertEquals(listOf(OnAutomations.CloseSheet) + on(ReviewAction.Refresh), does(withSheet(false, unread)) { pressesHeldRow() })
        val goes = ArrayList<ToFlows>()
        val group = broughtBack(on = page(View.Kind("github-watch", noFilter), listOf(line(offIssues)), Head.Kind(null)))
        assertEquals(listOf(OnAutomations.CloseSheet), does(withSheet(true, group), goes) { pressesHeldRow() })
        assertEquals(listOf(ToFlows.Deeper(allFlows)), goes)
    }

    /** The one on the sheet. The card below it says the same. */
    private fun AndroidComposeUiTest<ComponentActivity>.pressesHeldRow() {
        to("Remove…")
        val nodes = onAllNodesWithText("Off since studio was brought back")
        nodes[nodes.fetchSemanticsNodes().size - 1].performTouchInput { click() }
        waitForIdle()
    }
}
