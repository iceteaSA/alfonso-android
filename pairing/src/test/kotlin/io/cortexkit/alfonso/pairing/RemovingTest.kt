@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.pairing

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleRegistry
import io.cortexkit.alfonso.bridge.AccountComputers
import io.cortexkit.alfonso.bridge.AccountRow
import io.cortexkit.alfonso.bridge.Beginning
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Leaves
import io.cortexkit.alfonso.bridge.LeavingFacts
import io.cortexkit.alfonso.bridge.LeavingStep
import io.cortexkit.alfonso.bridge.LostChange
import io.cortexkit.alfonso.bridge.LostMessage
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.OnRemoval
import io.cortexkit.alfonso.bridge.RemovalInWords
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.WouldBeLost
import io.cortexkit.alfonso.bridge.changes.Kind
import io.cortexkit.alfonso.bridge.devices.Dismissal
import io.cortexkit.alfonso.bridge.devices.EffectiveAction
import io.cortexkit.alfonso.bridge.devices.LossFactsStatus
import io.cortexkit.alfonso.bridge.devices.RemovalSheet
import io.cortexkit.alfonso.bridge.removecomputer.Press
import io.cortexkit.alfonso.bridge.removecomputer.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** Removing a lost computer from the account: the question, its ends, and the line on the page of a computer that was never paired. */
class RemovingTest : ScreenTest() {
    private val laptop = ComputerKey("laptop-key")
    private val desk = ComputerKey("desk-key")
    private val cedar = FonsoId("cedar")
    private val nothing = WouldBeLost(emptyList(), emptyList(), emptyList(), 0, emptyList(), emptyList(), emptyList(), 0)
    private fun message(words: String, mayHaveArrived: Boolean = false) = LostMessage(laptop, cedar, Beginning(words), 0, mayHaveArrived)
    private val bridge = nothing.copy(messages = listOf(message("The bridge is closed until Friday, so please take the road along the river.")))
    private val much = bridge.copy(messages = bridge.messages + message("The wider sign is fine.") + message("On its way", true), recordings = 1, approvals = 2, changes = listOf(LostChange(laptop, Kind.Answer)))

    private val waits = question(works = false)
    private val lastApprover = question(listOf(LAST_APPROVER), loses = true)
    private val unread = question(loses = true, lossFacts = LossFactsStatus.Unreadable, primary = EffectiveAction.Disabled)
    private val busy = question(works = false, loses = true, dismissal = Dismissal.Busy, revision = 2)
    private val unreached = question(listOf(UNREACHED), Press.TryAgain)

    /** What the keys button does is told apart from the rest, because it also leads to another page. */
    private data class OpensKeys(val closes: OnRemoval)

    private fun sheet(sheet: RemovalSheet, lost: WouldBeLost = nothing, heard: MutableList<Any> = ArrayList(), hasComputer: Boolean = true): @Composable () -> Unit = {
        StageScreen(Stage.Ready, false, {}, {})
        RemovingSheet(sheet, lost, { if (it == cedar) "Cedar" else null }, { heard += it }, if (hasComputer) ({ heard += OpensKeys(it) }) else null)
    }

    private fun picture(base: RemovalSheet, lost: WouldBeLost = nothing, words: (String) -> Page): @Composable () -> Unit = {
        val language = LocalConfiguration.current.locales[0].toLanguageTag()
        val shown = remember(base, language) {
            if (System.getProperty("alfonso.language").isNullOrEmpty()) base
            else base.copy(rendered = base.rendered.copy(page = words(language)))
        }
        sheet(shown, lost)()
    }

    // ---- How it looks ----

    @Test
    fun `the question`() {
        looks("30-removing-waits", content = sheet(waits))
        looks("30-removing", Display.all, content = sheet(question()))
        looks("30-removing-lost", Display.all, content = picture(question(loses = true), bridge) { RemovalInWords.question(it, lastApprover = false) })
        looks("30-removing-lost-much", content = sheet(question(loses = true), much))
        looks("30-removing-lost-unread", listOf(Display.Light, Display.Large), content = sheet(unread))
        looks("30-removing-last-approver", Display.all, content = picture(lastApprover, bridge) { RemovalInWords.question(it, lastApprover = true) })
        looks("30-removing-changed", content = sheet(question(listOf(CHANGED, LAST_APPROVER))))
        looks("30-removing-unreached", content = sheet(unreached))
        looks("30-removing-busy", listOf(Display.Light, Display.Large), content = sheet(busy, bridge))
    }

    private val retiring = removed(text = "It has lost its connection to your other devices. Devices that are switched off hear of it when they connect again.")
    private val entry = removed("Anna’s laptop’s connection was removed", "Its other entry may still be in your account. Check with “ck account” on a computer.")

    @Test
    fun `its ends`() {
        looks("31-removed", content = sheet(removed()))
        looks("31-removed-others", Display.all, content = sheet(retiring.copy(rendered = retiring.rendered.copy(others = others(now)))))
        looks("31-removed-entry", content = sheet(entry))
        looks("31-removed-keys", Display.all, content = sheet(removed(names = names(more = 4))))
        looks("31-removed-four-keys", content = picture(removed(names = names()), words = RemovalInWords::removed))
        looks("31-removed-others-and-keys", content = sheet(removed(others = others(now).take(1), names = names(more = 4))))
        looks("31-removed-still-busy", content = sheet(removed(dismissal = Dismissal.Busy)))
        looks("31-removed-last-computer", listOf(Display.Light, Display.Large), content = sheet(removed(), hasComputer = false))
        looks("31-not-known", listOf(Display.Light, Display.Large), content = sheet(unknown))
        looks("31-not-known-trying", content = sheet(ended("It isn’t known whether Anna’s laptop was removed", "Your account didn’t answer. Try again: it can’t be removed twice.", again = false, Dismissal.Busy)))
        looks("31-not-removed", content = sheet(refused))
        looks("31-gone", content = sheet(gone))
    }

    // ---- What a tap does ----

    private fun AndroidComposeUiTest<ComponentActivity>.back() {
        waitForIdle()
        runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.stands() {
        mainClock.advanceTimeBy(1_100)
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.button(words: String) = onNode(hasText(words) and hasClickAction())

    @Test
    fun `each button sends back what stood on the page, and two quick taps send it once`() {
        fun taps(sheet: RemovalSheet, vararg expected: Pair<String, Any>) {
            for ((words, wanted) in expected) {
                val heard = ArrayList<Any>()
                screen(sheet(sheet, heard = heard)) {
                    stands()
                    button(words).performScrollTo().performTouchInput { doubleClick() }
                    waitForIdle()
                    assertEquals(words, listOf(wanted), heard)
                }
            }
        }
        val asks = question()
        taps(asks, "Remove it" to OnRemoval.Remove(asks.actions), "Keep it" to OnRemoval.Dismiss(asks.actions.sheet))
        taps(unreached, "Try again" to OnRemoval.TryAgain(unreached.actions), "Keep it" to OnRemoval.Dismiss(unreached.actions.sheet))
        taps(unknown, "Try again" to OnRemoval.TryAgain(unknown.actions), "Close" to OnRemoval.Dismiss(unknown.actions.sheet))
        taps(refused, "Close" to OnRemoval.Dismiss(refused.actions.sheet))
        val done = removed()
        taps(done, "Open Sign-ins & keys" to OpensKeys(OnRemoval.Done(done.actions)), "Done" to OnRemoval.Done(done.actions))
        val named = removed(names = names(more = 4))
        taps(named, "Open the list" to OnRemoval.OpenTheList(named.actions), "Done" to OnRemoval.Done(named.actions))
    }

    @Test
    fun `another connection sends its own number`() {
        val end = removed(others = others(now))
        val heard = ArrayList<Any>()
        screen(sheet(end, heard = heard)) {
            stands()
            onNodeWithContentDescription("Remove…, Office PC").performScrollTo().performTouchInput { doubleClick() }
            waitForIdle()
            assertEquals(listOf<Any>(OnRemoval.OtherConnection(end.actions, 72)), heard)
        }
    }

    @Test
    fun `a tap that led to nothing can be made again after a moment, and at once on another page`() {
        var shown by mutableStateOf(question())
        val heard = ArrayList<Any>()
        screen({ sheet(shown, heard = heard)() }) {
            stands()
            button("Remove it").performTouchInput { click() }
            stands()
            button("Remove it").performTouchInput { click() }
            assertEquals(List(2) { OnRemoval.Remove(shown.actions) }, heard)
            shown = question(revision = 2)
            waitForIdle()
            button("Remove it").performTouchInput { click() }
            assertEquals(OnRemoval.Remove(shown.actions), heard.last())
        }
    }

    @Test
    fun `a press that began on another question names that one`() {
        val before = question()
        var shown by mutableStateOf(before)
        val heard = ArrayList<Any>()
        screen({ sheet(shown, heard = heard)() }) {
            stands()
            button("Remove it").performTouchInput { down(center) }
            shown = question(listOf(LAST_APPROVER), revision = 2)
            waitForIdle()
            button("Remove it").performTouchInput { up() }
            waitForIdle()
            // The core takes nothing for a page that isn't there any more.
            assertEquals(heard.toString(), true, heard.all { it == OnRemoval.Remove(before.actions) })
        }
    }

    @Test
    fun `while it's being removed nothing closes the sheet, and otherwise back, a pull and a tap beside it do`() {
        val ways = listOf<Pair<String, AndroidComposeUiTest<ComponentActivity>.() -> Unit>>(
            "back" to { back() },
            "beside" to { onRoot().performTouchInput { click(Offset(width / 2f, 20f)) } },
            "pull" to {
                val title = onNodeWithText("Remove Anna’s laptop from your account?").fetchSemanticsNode().boundsInRoot.center
                onRoot().performTouchInput { swipe(title, Offset(title.x, height - 10f), 200) }
            },
        )
        for ((name, way) in ways) for (its in listOf(waits, question(), busy)) {
            val heard = ArrayList<Any>()
            screen(sheet(its, bridge, heard)) {
                stands()
                way()
                stands()
                assertEquals(name, if (its === busy) emptyList<Any>() else listOf<Any>(OnRemoval.Dismiss(its.actions.sheet)), heard)
            }
        }
        screen(sheet(busy, bridge)) {
            button("Remove it").assertIsNotEnabled()
            onNodeWithText("Keep it").assertDoesNotExist()
        }
    }

    @Test
    fun `nothing can be removed while the account hasn't answered or the losses aren't read`() {
        for (its in listOf(waits, unread, question(loses = false, lossFacts = LossFactsStatus.NotYetRead, primary = EffectiveAction.Disabled))) {
            val heard = ArrayList<Any>()
            screen(sheet(its, heard = heard)) {
                stands()
                button("Remove it").assertIsNotEnabled().performTouchInput { click() }
                waitForIdle()
                assertEquals(emptyList<Any>(), heard)
                button("Keep it").performTouchInput { click() }
                assertEquals(listOf<Any>(OnRemoval.Dismiss(its.actions.sheet)), heard)
            }
        }
    }

    @Test
    fun `without another computer nothing leads to the sign-ins and keys, and what has to be changed still stands there`() = screen(sheet(removed(), hasComputer = false)) {
        onNodeWithText("Change the keys and passwords that it had").assertExists()
        onNodeWithText("Open Sign-ins & keys").assertDoesNotExist()
        button("Done").assertIsDisplayed()
    }

    @Test
    fun `with other connections of the account left out there's no card for them`() = screen(sheet(removed())) { onNodeWithText("Other connections").assertDoesNotExist() }

    @Test
    fun `every button can be reached as a whole, also with the largest letters`() {
        val pages = mapOf(
            lastApprover to listOf("Remove it", "Keep it"), question(listOf(CHANGED, LAST_APPROVER), loses = true) to listOf("Remove it", "Keep it"), unreached to listOf("Try again", "Keep it"),
            removed(others = others(now), names = names(more = 4)) to listOf("Open the list", "Done"), removed(others = others(now)) to listOf("Open Sign-ins & keys", "Done"),
            unknown to listOf("Try again", "Close"),
        )
        for (display in listOf(Display.Small, Display.Large, Display.Side)) for ((page, buttons) in pages) screen(sheet(page, much), display) {
            stands()
            val beside = if (page.rendered.others.isEmpty()) emptyList() else listOf("Anna’s laptop · 4f2a91c0", "Office PC", "91b7e350")
            for (button in buttons.map(::hasText) + beside.map { hasContentDescription(it, substring = true) }) {
                val its = onNode(button and hasClickAction()).performScrollTo().assertIsDisplayed()
                assertEquals("$display: ${button.description}", its.getUnclippedBoundsInRoot(), its.getBoundsInRoot())
            }
        }
    }

    @Test
    fun `signing out lies over it, and back is for that one`() {
        val leaving = LeavingFacts(Leaves.Phone, nothing, LeavingStep.Reviewed(1, false), anyway = null)
        var isLeaving by mutableStateOf(false)
        val heard = ArrayList<Any>()
        val both: @Composable () -> Unit = {
            sheet(busy, bridge, heard)()
            if (isLeaving) LeavingSheet(leaving, { null }, { null }) { heard += it }
        }
        screen(both) {
            stands()
            isLeaving = true
            waitForIdle()
            stands()
            onNodeWithText("Remove this phone from your account?").assertIsDisplayed()
            back()
            assertEquals(listOf<Any>(OnLeaving.Keep), heard)
        }
        isLeaving = true
        looks("31-removing-below-signing-out", content = both)
    }

    // ---- A computer that was never paired ----

    private fun row(key: ComputerKey, name: String) = AccountRow(key, ComputerName(name, null), false, "ck callosum confirm 7f3a")
    private val alone = AccountComputers(listOf(row(laptop, "Anna’s laptop")), canConfirm = false)
    private val two = AccountComputers(alone.rows + row(desk, "Office PC"), canConfirm = true)

    @Composable
    private fun Adds(account: AccountComputers, hasOffer: Boolean = true, isInFront: Boolean = true, heard: MutableList<Any> = ArrayList()) = AddComputer(
        ThisPhone(NetworkRight.Given), account, emptyList(), {}, {}, {},
        removal = UnpairedRemoval(if (hasOffer) listOf(offer(laptop)) else emptyList(), isInFront, { heard += OnRemoval.SeesTheLine }) { heard += OnRemoval.Open(it) },
    ) { Spacer(Modifier) }

    private val opensLaptop: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {
        onNodeWithText("Anna’s laptop").performScrollTo().performTouchInput { click() }
        waitForIdle()
    }

    @Test
    fun `the page of a computer that was never paired`() {
        looks("32-unpaired", Display.all) { Adds(alone) }
        looks("32-unpaired-without-offer") { Adds(alone, hasOffer = false) }
        looks("32-unpaired-one-of-two", Display.all, before = opensLaptop) { Adds(two) }
        looks("32-unpaired-one-of-two-without-offer", before = opensLaptop) { Adds(two, hasOffer = false) }
    }

    @Test
    fun `with the largest letters the line comes after the buttons of its page and can be seen as a whole`() {
        for ((account, main) in listOf(alone to "Scan the code", two to "Continue")) screen({ Adds(account) }, Display.Large) {
            if (account === two) opensLaptop()
            val link = onNodeWithText("Remove it from your account…").performScrollTo().assertIsDisplayed()
            assertEquals(link.getUnclippedBoundsInRoot(), link.getBoundsInRoot())
            assertEquals(main, true, onNodeWithText(main).getUnclippedBoundsInRoot().bottom < link.getUnclippedBoundsInRoot().top)
        }
        looks("32-unpaired-one-of-two-end", listOf(Display.Large), before = { opensLaptop(); onNodeWithText("Remove it from your account…").performScrollTo() }) { Adds(two) }
    }

    @Test
    fun `its link sends the offer's number once`() {
        val heard = ArrayList<Any>()
        screen({ Adds(alone, heard = heard) }) {
            onNodeWithText("Remove it from your account…").performTouchInput { doubleClick() }
            waitForIdle()
            assertEquals(listOf<Any>(OnRemoval.SeesTheLine, OnRemoval.Open(41)), heard)
        }
        screen({ Adds(alone, hasOffer = false) }) { onNodeWithText("Don’t have this computer any more?").assertDoesNotExist() }
        // The list of several says nothing about removing, and the page of the one without an offer neither.
        screen({ Adds(two) }) {
            onNodeWithText("Remove it from your account…").assertDoesNotExist()
            onNodeWithText("Office PC").performScrollTo().performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Confirm on another computer").assertExists()
            onNodeWithText("Remove it from your account…").assertDoesNotExist()
        }
    }

    @Test
    fun `the core hears once for each time that somebody comes to such a page`() {
        var isInFront by mutableStateOf(true)
        var hasOffer by mutableStateOf(false)
        val heard = ArrayList<Any>()
        fun times(count: Int) = assertEquals(List(count) { OnRemoval.SeesTheLine }, heard)
        screen({ Adds(alone, hasOffer, isInFront, heard) }) {
            times(1)
            hasOffer = true
            waitForIdle()
            times(1)
            isInFront = false
            waitForIdle()
            times(1)
            isInFront = true
            waitForIdle()
            times(2)
            // Another app comes to the front, and then this one again.
            runOnUiThread {
                val life = activity!!.lifecycle as LifecycleRegistry
                life.handleLifecycleEvent(Lifecycle.Event.ON_STOP)
                life.handleLifecycleEvent(Lifecycle.Event.ON_START)
                life.handleLifecycleEvent(Lifecycle.Event.ON_RESUME)
            }
            waitForIdle()
            times(3)
        }
        heard.clear()
        // The list of several is about none of them.
        screen({ Adds(two, heard = heard) }) {
            times(0)
            opensLaptop()
            times(1)
        }
    }
}
