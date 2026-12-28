package io.cortexkit.alfonso.flows

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.GroupKey
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.Hold
import io.cortexkit.alfonso.bridge.automations.Heading
import io.cortexkit.alfonso.bridge.automations.LastRun
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.LineKey
import io.cortexkit.alfonso.bridge.automations.Marks
import io.cortexkit.alfonso.bridge.automations.More
import io.cortexkit.alfonso.bridge.automations.Note
import io.cortexkit.alfonso.bridge.automations.Outcome
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.Refusal
import io.cortexkit.alfonso.bridge.automations.RemovedOn
import io.cortexkit.alfonso.bridge.automations.Shows
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.TemplatePage
import io.cortexkit.alfonso.bridge.automations.Update
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.automations.Which
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

@Composable
internal fun Area(page: AutomationsPage?, does: (OnAutomations) -> Unit = {}, goes: (ToFlows) -> Unit = {}, view: View = page?.view ?: allFlows) =
    FlowsArea(view, page, LastFlows(), isOnTop = true, core = 1, ::computers, does, goes)

/** The lists of the flows: in groups, one group, found and filtered, the templates, and what was removed, each in every state. */
class FlowsTest : ScreenTest() {
    // How it looks

    @Test
    fun `what runs in your name`() = looks("groups", Display.all) { Area(groups) }

    @Test
    fun `a group`() = looks("group", Display.all) { Area(oneGroup) }

    @Test
    fun templates() = looks("templates", Display.all) { Area(page(View.Templates(""), templates.map { line(it) }, Head.Templates)) }

    private val failed = flow(
        "github-watch_9", named("Watch the sign shop’s issues"), Standing.LastRunFailed, "Moss", does = "Wakes Moss when an issue is opened in sign-shop.",
    )
    private val narrowed = page(
        View.Groups("", filter(Which.Failed)), listOf(Line(LineKey.Group(github.key), Shows.Heading(Heading(github.key, github.title, 1, 5))), line(failed)),
    )

    @Test
    fun `the filter`() = looks("filter", before = { onNodeWithText("Failed").performTouchInput { click() } }) { Area(narrowed) }

    @Test
    fun searching() {
        val said = "Ask the printer whether the handout is ready."
        val does = "Wakes Juniper when the printer’s price list changes."
        val price = flow("file-watch_1", named("The price list"), Standing.Running, "Juniper", does = does, lastRun = LastRun(AT - 2 * HOUR, Outcome.Succeeded))
        val found = page(
            View.Groups("printer", filter()),
            listOf(
                Line(LineKey.Group(reminders.key), Shows.Heading(Heading(reminders.key, reminders.title, 1, 12))), line(atSix, Marks(emptyList(), emptyList(), listOf(mark(said, "printer")))),
                Line(LineKey.Group(files.key), Shows.Heading(Heading(files.key, files.title, 1, 2))), line(price, Marks(emptyList(), listOf(mark(does, "printer")), emptyList())),
            ),
        )
        looks("found") { Area(found) }
    }

    @Test
    fun `a template with what it asks for`() {
        val asks = listOf(
            asks("When", ParamKind.Moment(30 * 24 * 3600)), asks("Words", ParamKind.Other("string")), asks("How often", ParamKind.Number(1, 5), required = false),
            asks("Wakes it", ParamKind.Choice(listOf(their("at once"), their("when it’s idle")))),
        )
        val one = page(View.Template("reminder"), copies.take(3).map { line(it) }, Head.Template(TemplatePage(templates[0].copy(computer = onStudio), asks, listOf(reminders.key))))
        looks("template", Display.all) { Area(one) }
        looks("template-end", before = { onNode(hasScrollToNodeAction()).performScrollToNode(hasText("12 made")) }) { Area(one) }
    }

    @Test
    fun `what was removed`() {
        fun gone(at: Int) = line(flow("gone_$at", named("Watch the tide office $at"), Standing.Removed, "Harbour", version = null))
        fun on(more: More, here: Long, computer: io.cortexkit.alfonso.bridge.automations.ComputerName = onPc) = Line(LineKey.Computer(computer.key), Shows.Removed(RemovedOn(computer, 369, here, more)))
        looks("removed", Display.all) { Area(page(View.Removed, listOf(on(More.Yes, 2), gone(1), gone(2), on(More.NotRead, 0, onStudio)), Head.Removed)) }
        looks("removed-reading") { Area(page(View.Removed, listOf(on(More.OnItsWay, 1), gone(1)), Head.Removed)) }
    }

    @Test
    fun `computers that say nothing`() {
        val notes = listOf(
            Note.Silent(onStudio, AT - 3 * HOUR), Note.NotYetRead(onPc), Note.NotAllowed(onStudio, Refusal.NotPermitted), Note.NotOffered(onStudio), Note.Unreadable(onPc, 1), Note.MayReach(3),
        )
        looks("notes") { Area(page(View.Groups("", filter(fonso = "Juniper")), listOf(line(atSix)), Head.Groups(369), notes, checkedAt = AT - 3 * MINUTE)) }
        looks("notes-templates") { Area(page(View.Templates(""), listOf(line(templates[0])), Head.Templates, listOf(Note.NoTemplates(onStudio), Note.TemplatesUnreadable(onPc, 2)))) }
    }

    @Test
    fun `nothing there`() {
        looks("reading") { Area(page(allFlows, emptyList(), empty = Empty.Reading)) }
        looks("none") { Area(page(allFlows, emptyList(), empty = Empty.Nothing)) }
        looks("no-hits") { Area(page(View.Groups("lighthouse", filter()), emptyList(), empty = Empty.NoHits)) }
        looks("not-known") { Area(page(allFlows, emptyList(), empty = Empty.NotKnown, notes = listOf(Note.Silent(onStudio, null)))) }
        looks("before-anything") { Area(null) }
        looks("group-gone") { Area(page(View.Group(reminders.key), emptyList(), Head.Group(null), empty = Empty.Nothing)) }
    }

    @Test
    fun `how one can stand`() {
        val all = listOf(
            Standing.TurnedOff(io.cortexkit.alfonso.bridge.FonsoId("Juniper")), Standing.Paused(null), Standing.WaitsAfterMove, Standing.NotInstalled(io.cortexkit.alfonso.bridge.automations.Decline.KeysTooLate),
            Standing.WaitsForKey, Standing.WaitsForApproval, Standing.NeedsReconciling, Standing.Other("asleep"),
        )
        val lines = all.mapIndexed { at, one -> line(flow("s$at", named("Flow $at"), one, if (at % 2 == 0) "Juniper" else null, update = if (at == 1) Update.WaitsForApproval(3) else null)) }
        looks("standings") { Area(page(View.Group(files.key), lines, Head.Group(files))) }
        val afterMove = listOf(line(flow("after-move", named("Flow after move"), Standing.AfterMove(io.cortexkit.alfonso.bridge.automations.TheirWords("Allow its key on Studio to let it run.")), null)))
        looks("standings-after-move", Display.all) { Area(page(View.Group(files.key), afterMove, Head.Group(files))) }
    }

    @Test
    fun `one that a Fonso has installed on its own`() {
        val all = listOf(
            tides, tides.copy(key = tides.key.copy(id = "paused"), standing = Standing.Paused(null)), tides.copy(key = tides.key.copy(id = "failed"), standing = Standing.LastRunFailed, hasFailed = true),
            tides.copy(key = tides.key.copy(id = "held"), hold = Hold(true, null)), tides.copy(key = tides.key.copy(id = "nobody"), installerName = null),
        )
        looks("installed", listOf(Display.Light, Display.Large)) { Area(page(allFlows, all.map { line(it) })) }
    }

    // What a tap does

    private fun does(page: AutomationsPage, tap: androidx.compose.ui.test.AndroidComposeUiTest<androidx.activity.ComponentActivity>.() -> Unit): List<Any> {
        val heard = ArrayList<Any>()
        screen({ Area(page, { heard += it }, { heard += it }) }) {
            assertEquals("the page says what it's about", listOf(OnAutomations.Look(page.view)), heard)
            heard.clear()
            tap()
            waitForIdle()
        }
        return heard
    }

    @Test
    fun `a group, a flow and what was removed can be opened`() {
        val all = groups.copy(facts = groups.facts.copy(head = Head.Groups(369)))
        assertEquals(listOf(ToFlows.Deeper(View.Group(reminders.key))), does(all) { onNodeWithText("Reminders", substring = true).performTouchInput { click() } })
        assertEquals(
            listOf(OnAutomations.OpenSheet(tides.key)),
            does(all) {
                onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Tide table", substring = true))
                onNodeWithText("Tide table", substring = true).performTouchInput { click() }
            },
        )
        assertEquals(
            listOf(ToFlows.Deeper(View.Removed)),
            does(all) {
                onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Removed", substring = true))
                onNodeWithText("Removed · 369").performTouchInput { click() }
            },
        )
        assertEquals(listOf(ToFlows.Back), does(all) { onNodeWithContentDescription("Back").performTouchInput { click() } })
        assertEquals(listOf(ToFlows.Deeper(View.Template("reminder"))), does(page(View.Templates(""), templates.map { line(it) }, Head.Templates)) { onNodeWithText("12 made", substring = true).performTouchInput { click() } })
        assertEquals(listOf(OnAutomations.OpenSheet(atSix.key)), does(oneGroup) { onNodeWithText("Ask the printer", substring = true).performTouchInput { click() } })
    }

    @Test
    fun `the switch, the search and the filter look at something else`() {
        assertEquals(listOf(OnAutomations.Look(View.Templates(""))), does(groups) { onNodeWithText("Templates").performTouchInput { click() } })
        assertEquals(listOf(OnAutomations.Look(View.Groups("printer", filter()))), does(groups) { onNode(hasSetTextAction()).performTextInput("printer") })
        assertEquals(
            listOf(OnAutomations.Look(View.Groups("", filter(Which.Paused)))),
            does(groups) {
                onNodeWithText("All automations").performTouchInput { click() }
                mainClock.advanceTimeBy(500)
                onAllNodesWithText("Paused").onLast().performTouchInput { click() }
            },
        )
        assertEquals(
            listOf(OnAutomations.Look(View.Groups("", filter(fonso = "Juniper")))),
            does(groups) {
                onNodeWithText("All automations").performTouchInput { click() }
                mainClock.advanceTimeBy(500)
                onNodeWithText("Juniper").performTouchInput { click() }
            },
        )
    }

    @Test
    fun `more of what was removed`() {
        fun on(more: More) = page(View.Removed, listOf(Line(LineKey.Computer(pc), Shows.Removed(RemovedOn(onPc, 369, 1, more))), line(tides.copy(standing = Standing.Removed))), Head.Removed)
        assertEquals(listOf(OnAutomations.MoreRemoved(pc)), does(on(More.Yes)) { onNodeWithText("Show more").performTouchInput { click() } })
        assertEquals(listOf(OnAutomations.MoreRemoved(pc)), does(on(More.NotRead)) { onNodeWithContentDescription("Try again", substring = true).performTouchInput { click() } })
    }

    @Test
    fun `the page of a template leads to all its copies`() {
        val one = page(View.Template("reminder"), copies.take(1).map { line(it) }, Head.Template(TemplatePage(templates[0], emptyList(), listOf(reminders.key))))
        assertEquals(listOf(ToFlows.Deeper(View.Group(GroupKey.Template("reminder")))), does(one) { onNodeWithText("12 made").performTouchInput { click() } })
    }

    // One page for several places

    @Test
    fun `the page below keeps what it had, and says again what it's about when it's on top`() {
        val heard = ArrayList<OnAutomations>()
        val last = LastFlows()
        var now by mutableStateOf(groups)
        var isOnTop by mutableStateOf(true)
        var core by mutableStateOf(1L)
        screen({ FlowsArea(allFlows, now, last, isOnTop, core, ::computers, { heard += it }, {}) }) {
            isOnTop = false
            now = oneGroup
            waitForIdle()
            onNodeWithText("Reminders", substring = true).assertExists()
            onNodeWithText("Ask the printer", substring = true).assertDoesNotExist()
            assertEquals(1, heard.size)
            isOnTop = true
            waitForIdle()
            assertEquals(listOf(OnAutomations.Look(allFlows), OnAutomations.Look(allFlows)), heard)
            // A core that began anew has only what the area was opened with.
            core = 2
            waitForIdle()
            assertEquals(3, heard.size)
        }
    }

    @Test
    fun `an earlier letter's answer doesn't take away what was typed`() {
        var now by mutableStateOf(groups)
        screen({ FlowsArea(allFlows, now, LastFlows(), true, 1, ::computers, {}, {}) }) {
            onNode(hasSetTextAction()).performTextInput("print")
            now = page(View.Groups("pr", filter()), emptyList(), empty = Empty.NoHits)
            waitForIdle()
            onNode(hasSetTextAction() and hasText("print")).assertExists()
        }
    }
}
