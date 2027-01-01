@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.features.RestoreCause
import io.cortexkit.alfonso.bridge.features.RestoreChecklist
import io.cortexkit.alfonso.bridge.features.RestoreNotice
import io.cortexkit.alfonso.bridge.features.RestorePage
import io.cortexkit.alfonso.bridge.features.RestorePart
import io.cortexkit.alfonso.bridge.features.RestoreProgress
import io.cortexkit.alfonso.bridge.features.RestoreRun
import io.cortexkit.alfonso.bridge.features.RestoreTask
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.TroubleActions
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** A lost computer that comes back onto the one whose page is open. The core sends finished sentences, and these are its English ones. */
class RestoreTest : ScreenTest() {
    private fun say(vararg pieces: Any) = Sentence(Language.English, pieces.map { it as? Piece ?: Piece.Words(it as String) })
    private fun computer(name: String) = Piece.Name(name, Of.Computer, null)
    private fun progress(done: Long, total: Long) = RestoreProgress(say(Piece.Size(done), " of ", Piece.Size(total)), done, total)
    private fun cause(vararg says: Any, advice: String? = null, step: Leads? = null) = RestoreCause(say(*says), advice?.let { say(it) }, step)

    private val gigabyte = 1_000_000_000L
    private val fernStudy = computer("Fern Study")
    private val goOn = say("You can go on with it in Alfonso on ", computer("studio"), ".")

    private fun part(name: String, state: String?, isBack: Boolean = false, progress: RestoreProgress? = null, causes: List<RestoreCause> = emptyList()) =
        RestorePart(say(name), state?.let { say(it) }, isBack, progress, causes)

    private val running = RestoreRun(
        id = "run-1", heading = say("Bringing back ", fernStudy), phase = say("Downloading"), progress = progress(12 * gigabyte / 10, 4 * gigabyte), causes = emptyList(),
        unchanged = null, lostRemoved = null, continuation = say("It goes on by itself."), isUnfinished = false,
        chats = say("You can’t write in ", computer("studio"), "’s chats until it’s done."),
        parts = listOf(
            part("Credential Vault", "Back", isBack = true), part("Fonsos and Projects", "Ready"),
            part("Agent Coordination", "Downloading", progress = progress(12 * gigabyte / 10, 26 * gigabyte / 10)),
            part("Chat Views", "Waiting"), part("Automations", "Waiting"), part("Spending Tracker", "Waiting"),
        ),
    )
    private val update = cause("Automations needs a newer version of itself first.")
    private val partial = running.copy(
        heading = say("Only part of the backup was restored"), phase = null, progress = null, causes = listOf(update), lostRemoved = say(fernStudy, " has already left your account."),
        continuation = goOn, isUnfinished = true, chats = null,
        parts = listOf(part("Credential Vault", "Back", isBack = true), part("Automations", "Waiting", causes = listOf(update)), part("Part of the backup", null)),
    )
    private val ended = running.copy(phase = null, progress = null, chats = null, isUnfinished = true, continuation = goOn)

    private fun task(id: String, cause: RestoreCause, done: Boolean? = false, canTick: Boolean = true, pending: Boolean = false) = RestoreTask(id, canTick, done, pending, listOf(cause))
    private val pair = cause("Pair your phone with this computer")
    private val automations = cause(
        "After a restore, ", Piece.Count(3), " automations are paused, so that you can look at them first.", advice = "They stay paused until you turn them back on.", step = Leads.Automations,
    )
    private val lostComputer = cause("Check whether the lost computer is still listed under Computers. If it is, remove it from your account.", step = Leads.Computers)
    private val signIn = cause("Connected Devices has a problem with a sign-in or a key.")
    private val list = RestoreChecklist("list-1", say("What’s left to do"), listOf(task("pair", pair, done = true), task("automations", automations), task("lost", lostComputer), task("new", signIn)))

    private fun page(run: RestoreRun? = null, checklist: RestoreChecklist? = null, notice: RestoreNotice? = null) = RestorePage(studioKey, run, checklist, notice)
    private val nowhere = TroubleActions({ _, _ -> }, {}, { false })
    private val beside = BesideComputer(listOf("Moss", "Tally"), fingerprint = null, program = null)
    private fun on(page: RestorePage?, does: (OnComputer) -> Unit = {}, actions: TroubleActions = nowhere): @Composable () -> Unit =
        { ComputerScreen(studio, beside.copy(restore = page), does, {}, actions) }

    private val everywhere = Display.all + Display.LargeDark

    @Test
    fun `a computer comes back`() {
        looks("300-restore", everywhere, content = on(page(running)))
        looks("300-restore-interrupted", content = on(page(running.copy(
            heading = say("The restore was interrupted"), phase = null, progress = null, continuation = say("It goes on when ", computer("studio"), " starts again."),
        ))))
        // Without a name there's the day of the backup, and without that one neither.
        looks("300-restore-by-its-day", content = on(page(running.copy(heading = say("Restoring a backup from ", Piece.Time(now - 48 * HOUR, TimeForm.Day))))))
        looks("300-restore-without-a-name", content = on(page(running.copy(heading = say("Bringing back a computer")))))
    }

    @Test
    fun `a backup of yesterday has its date`() = screen(on(page(running.copy(heading = say("Restoring a backup from ", Piece.Time(now - 24 * HOUR, TimeForm.Day)))))) {
        onNodeWithText("Restoring a backup from Dec 22").assertExists()
    }

    @Test
    fun `its parts`() {
        val opens = "Bringing back Fern Study"
        looks("301-restore-parts", everywhere, before = { onNode(hasText(opens) and hasClickAction()).performTouchInput { click() } }, content = on(page(running)))
        looks("301-restore-parts-partial", listOf(Display.Light, Display.Large), before = {
            onNode(hasText("Only part of the backup was restored") and hasClickAction()).performTouchInput { click() }
        }, content = on(page(partial.copy(parts = partial.parts + part("Fonsos and Projects", "Left out", causes = listOf(signIn.copy(step = Leads.SignIns(null))))))))
    }

    @Test
    fun `it stopped`() {
        looks("302-restore-partial", everywhere, content = on(page(partial)))
        // What is left to do belongs to a run of its own and stands below, also below one that isn't whole.
        looks("302-restore-partial-and-to-do", listOf(Display.Light, Display.Large), content = on(page(partial, list)))
        looks("302-restore-stopped", content = on(page(ended.copy(
            heading = say("This computer already has spending records"), parts = emptyList(), unchanged = say("Nothing changed."),
            causes = listOf(cause("This computer already has a spending history.", advice = "Use a computer with no spending history. Alfonso can’t combine the two histories.")),
        ))))
    }

    @Test
    fun `what is left to do`() {
        looks("303-to-do", everywhere, content = on(page(checklist = list)))
        looks("303-to-do-on-its-way", content = on(page(checklist = list.copy(rows = listOf(task("pair", pair, done = true, pending = true), task("lost", lostComputer, pending = true))))))
        looks("303-to-do-not-sent", listOf(Display.Light, Display.Large), content = on(page(checklist = list, notice = RestoreNotice(say("Your checklist change wasn’t sent."), emptyList()))))
        looks("303-to-do-only-to-read", content = on(page(checklist = list.copy(rows = list.rows.map { it.copy(canTick = false) }))))
    }

    @Test
    fun `the parts follow only their own run and stay open while it goes on`() {
        var shown by mutableStateOf<RestorePage?>(page(running))
        val chats = "until it’s done"
        restoringScreen({ on(shown)() }, Display.Light) { restore ->
            fun isOpen(open: Boolean) {
                mainClock.advanceTimeBy(1_000)
                waitForIdle()
                onAllNodesWithText(chats, substring = true).assertCountEquals(if (open) 1 else 0)
            }
            isOpen(false)
            onNode(hasText("Bringing back Fern Study") and hasClickAction()).performTouchInput { click() }
            isOpen(true)
            shown = page(running.copy(progress = progress(2 * gigabyte, 4 * gigabyte)))
            isOpen(true)
            restore()
            isOpen(true)
            // Another run doesn't slip under the sheet, and the first one doesn't open it by itself when it comes back.
            shown = page(running.copy(id = "run-2"))
            isOpen(false)
            shown = page(running)
            isOpen(false)
            onNode(hasText("Bringing back Fern Study") and hasClickAction()).performTouchInput { click() }
            isOpen(true)
            shown = page()
            isOpen(false)
        }
    }

    @Test
    fun `a run without parts or without an id opens nothing and offers nothing to press`() {
        for (run in listOf(running.copy(parts = emptyList()), running.copy(id = null), ended.copy(parts = emptyList()))) screen(on(page(run))) {
            onAllNodesWithText("Bringing back Fern Study").assertCountEquals(1)
            onAllNodes(hasText("Bringing back Fern Study") and hasClickAction()).assertCountEquals(0)
        }
    }

    @Test
    fun `the page of another computer is never shown here`() {
        screen(on(RestorePage(homeKey, running, list, null))) {
            onAllNodesWithText("Bringing back Fern Study").assertCountEquals(0)
            onAllNodesWithText("What’s left to do", substring = true, ignoreCase = true).assertCountEquals(0)
        }
    }

    @Test
    fun `a box ticks, its link only leads there, and opening the page does neither`() {
        val heard = ArrayList<Any>()
        val actions = TroubleActions({ step, computer -> heard += step to computer }, {}, { false })
        val paused = "After a restore, 3 automations are paused, so that you can look at them first.\nThey stay paused until you turn them back on."
        screen(on(page(checklist = list), { heard += it }, actions)) {
            assertEquals(emptyList<Any>(), heard)
            fun box(says: String) = hasContentDescription(says) and isToggleable()
            fun sees(says: SemanticsMatcher) = onNode(hasScrollToNodeAction()).performScrollToNode(says).let { onNode(says) }
            sees(box("Pair your phone with this computer")).assertIsOn().performTouchInput { click() }
            assertEquals(listOf<Any>(OnComputer.Tick("list-1", "pair", false)), heard)
            heard.clear()
            sees(box(paused)).assertIsOff().performTouchInput { click() }
            assertEquals(listOf<Any>(OnComputer.Tick("list-1", "automations", true)), heard)
            heard.clear()
            val link = hasClickAction() and hasContentDescription("Open Automations", substring = true, ignoreCase = true)
            sees(link).performTouchInput { click() }
            assertEquals(listOf<Any>(Leads.Automations to studioKey.text), heard)
            heard.clear()
            sees(hasClickAction() and hasContentDescription("Computers, Check whether", substring = true)).performTouchInput { click() }
            assertEquals(listOf<Any>(Leads.Computers to studioKey.text), heard)
            heard.clear()
            // A tap on the words is one on the box beside them.
            sees(box("Connected Devices has a problem with a sign-in or a key.")).performTouchInput { click(center.copy(x = width + 40f)) }
            assertEquals(listOf<Any>(OnComputer.Tick("list-1", "new", true)), heard)
        }
    }

    @Test
    fun `the box and the link are two controls for TalkBack and for a keyboard`() {
        screen(on(page(checklist = list.copy(rows = listOf(task("automations", automations)))))) {
            val box = onNode(isToggleable() and hasContentDescription("After a restore", substring = true)).assertHasClickAction().fetchSemanticsNode()
            val link = onNode(hasClickAction() and hasContentDescription(", After a restore", substring = true)).fetchSemanticsNode()
            for (node in listOf(box, link)) {
                assertTrue("a keyboard reaches it", SemanticsActions.RequestFocus in node.config)
                assertTrue("$node is large enough for a finger", node.size.width >= 48 * Display.PIXELS && node.size.height >= 48 * Display.PIXELS)
            }
            assertTrue("they don't lie over each other", !box.boundsInRoot.overlaps(link.boundsInRoot))
            assertTrue(SemanticsProperties.ToggleableState !in link.config)
            onAllNodes(hasText("After a restore", substring = true)).assertCountEquals(0)
        }
    }

    @Test
    fun `a tick on its way can be taken back, and a box that can't be changed takes no tap`() {
        val heard = ArrayList<OnComputer>()
        val waits = list.copy(rows = listOf(task("pair", pair, done = true, pending = true), task("lost", lostComputer, canTick = false)))
        screen(on(page(checklist = waits), { heard += it })) {
            val isOnItsWay = SemanticsMatcher.expectValue(SemanticsProperties.ProgressBarRangeInfo, ProgressBarRangeInfo.Indeterminate)
            onNode(isToggleable() and isOnItsWay).assertIsOn().performTouchInput { click() }
            assertEquals(listOf<OnComputer>(OnComputer.Tick("list-1", "pair", false)), heard)
            heard.clear()
            val rests = onNode(isToggleable() and hasContentDescription("Check whether", substring = true)).assertIsNotEnabled()
            rests.performTouchInput { click(); click(center.copy(x = width + 40f)) }
            assertEquals(emptyList<OnComputer>(), heard)
        }
    }

    @Test
    fun `a tick on its way moves nothing on the page`() {
        var shown by mutableStateOf(list)
        screen({ on(page(checklist = shown))() }) {
            val paused = isToggleable() and hasContentDescription("After a restore", substring = true)
            val before = onNode(paused).fetchSemanticsNode().boundsInRoot
            shown = list.copy(rows = list.rows.map { it.copy(done = it.done != true, pending = true) })
            waitForIdle()
            onNode(paused).assertIsOn()
            assertEquals(before, onNode(paused).fetchSemanticsNode().boundsInRoot)
        }
    }

    @Test
    fun `a cause of the whole run has its own way below the card`() {
        val heard = ArrayList<Any>()
        val actions = TroubleActions({ step, computer -> heard += step to computer }, {}, { false })
        screen(on(page(partial.copy(causes = listOf(signIn.copy(step = Leads.SignIns("claude")), signIn.copy(step = Leads.SignIns("claude"))))), actions = actions)) {
            onNode(hasText("Open sign-ins", ignoreCase = true, substring = true) and hasClickAction()).performTouchInput { click() }
            assertEquals(listOf<Any>(Leads.SignIns("claude") to studioKey.text), heard)
        }
    }
}
