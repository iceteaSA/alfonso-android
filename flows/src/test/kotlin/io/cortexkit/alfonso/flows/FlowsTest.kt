package io.cortexkit.alfonso.flows

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasStateDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Action
import io.cortexkit.alfonso.bridge.automations.AtEnd
import io.cortexkit.alfonso.bridge.automations.Below
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.Decline
import io.cortexkit.alfonso.bridge.automations.DurationBound
import io.cortexkit.alfonso.bridge.automations.DurationUnit
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.Heading
import io.cortexkit.alfonso.bridge.automations.Hold
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.LineKey
import io.cortexkit.alfonso.bridge.automations.Makers
import io.cortexkit.alfonso.bridge.automations.More
import io.cortexkit.alfonso.bridge.automations.Need
import io.cortexkit.alfonso.bridge.automations.Note
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.Refusal
import io.cortexkit.alfonso.bridge.automations.RemovedOn
import io.cortexkit.alfonso.bridge.automations.Shows
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.automations.TemplatePage
import io.cortexkit.alfonso.bridge.automations.Update
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.bridge.features.RowExplanation
import io.cortexkit.alfonso.ui.Moments
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Test

@Composable
internal fun Area(page: AutomationsPage?, does: (OnAutomations) -> Unit = {}, goes: (ToFlows) -> Unit = {}, view: View = page?.view ?: allFlows, actions: io.cortexkit.alfonso.ui.things.TroubleActions? = null) =
    FlowsArea(view, page, LastFlows(), isOnTop = true, core = 1, ::computers, does, actions, goes)

/** The lists of the flows: what needs the person and what runs, one kind, what is paused or was removed, what was found, and the templates, each in every state. */
class FlowsTest : ScreenTest() {
    // How it looks

    private fun because(card: Card, english: String, turkish: String) = RowExplanation(card.key, Trouble(
        says = core(english, turkish), short = null, help = null, doubt = null, reason = null, command = null, link = null, quotes = emptyList(), step = null, canTryAgain = false, code = null,
        details = null, computer = null,
    ))
    private val reasons = listOf(
        because(backup, "The server didn’t answer.", "Sunucu yanıt vermedi."), because(server, "The program isn’t running.", "Program çalışmıyor."),
    )

    @Test
    fun `what needs you and what runs`() {
        looks("automations", Display.all) { Area(much.copy(rowExplanations = reasons)) }
        looks("automations-long", listOf(Display.Long)) { Area(much.copy(rowExplanations = reasons)) }
    }

    @Test
    fun `hardly anything runs`() = looks("automations-few") { Area(few) }

    /** A kind of which many wait is one row there, and each reason has a color of its own. */
    @Test
    fun `everything that can need you`() {
        val update = tides.copy(key = tides.key.copy(id = "update"), name = named("Tide table"), update = Update.WaitsForApproval(3))
        val key = morning.copy(key = morning.key.copy(id = "key"), name = named("Weather report"), standing = Standing.WaitsForKey)
        val unclear = cake.copy(key = cake.key.copy(id = "unclear"), name = named("Order of the lemon cake"), standing = Standing.NeedsReconciling)
        val stopped = cake.copy(key = cake.key.copy(id = "stopped"), name = named("Photo upload"), standing = Standing.Paused(null))
        val moved = cake.copy(key = cake.key.copy(id = "moved"), name = named("Harbour mail"), standing = Standing.AfterMove(their("Its key isn’t kept on this computer yet.")))
        val lines = listOf(
            heading(Heading.NeedsYou), line(github.copy(below = Below.Ours(core("4 wait for your approval", "4 otomasyon onayınızı bekliyor")), count = null, need = Need.Approval)), line(update, Need.UpdateApproval),
            line(key, Need.Key), line(watches.copy(below = Below.Ours(core("5 of 24 failed", "24 otomasyondan 5 tanesi başarısız oldu")), count = null, need = Need.RunFailed)), line(backup, Need.RunFailed),
            line(unclear, Need.Decision), line(moved, Need.StoppedByMove), line(stopped, Need.StoppedByComputer), heading(Heading.Running), line(watches),
        )
        val all = page(allFlows, lines).copy(rowExplanations = reasons + because(stopped, "It repeatedly reached its limit.", "Sınırına tekrar tekrar ulaştı."))
        looks("automations-needs", listOf(Display.Light, Display.Dark, Display.Large, Display.Small)) { Area(all) }
    }

    @Test
    fun `an older computer says neither kinds nor short lines`() {
        val lines = listOf(heading(Heading.Running)) + listOf(
            line(reminders.copy(below = null, count = 12)), line(github.copy(title = their("Github watch"), icon = null, below = Below.Theirs(their("Each wakes one Fonso when a pull request, an issue or a run changes.")))),
            line(tides, below = "Fetches the tides for the harbour walk and tells Harbour when they change."), line(cake, below = null),
        )
        looks("automations-older-computer") { Area(page(allFlows, lines)) }
    }

    @Test
    fun `with several computers each row of one says where it is`() {
        val here = listOf(morning.copy(computer = onPc), cake.copy(key = cake.key.copy(computer = studio), computer = onStudio), backup.copy(computer = onStudio))
        val lines = listOf(heading(Heading.NeedsYou), line(here[2], Need.RunFailed), heading(Heading.Running), line(watches), line(here[0]), line(here[1]), line(here[2]))
        looks("automations-computers", listOf(Display.Light, Display.Large)) { Area(page(allFlows, lines).copy(rowExplanations = reasons)) }
    }

    @Test
    fun `the checked age ignores changes to the phone date`() {
        val day = 24 * HOUR
        val shown = page(allFlows, listOf(line(morning)), checkedAt = steady)
        var date by mutableLongStateOf(now)
        var elapsed by mutableLongStateOf(steady)
        screen({ Area(shown) }, moments = Moments({ date }, { elapsed })) {
            for (shift in listOf(day, -day)) {
                runOnUiThread {
                    date = now + shift + 10 * MINUTE - 1
                    elapsed = steady + 10 * MINUTE - 1
                }
                onNodeWithText("Checked ", substring = true).assertDoesNotExist()
                runOnUiThread {
                    date++
                    elapsed++
                }
                onNodeWithText("Checked 10 min ago").assertExists()
            }
        }
    }

    @Test
    fun `one kind`() {
        looks("kind", Display.all) { Area(oneKind.copy(rowExplanations = reasons)) }
        looks("kind-more", before = { onNodeWithText("More").performTouchInput { click() } }) { Area(oneKind) }
        looks("kind-end", before = { onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Printer", substring = true)) }) { Area(oneKind) }
    }

    @Test
    fun `one kind of which each runs once stands by day`() = looks("kind-by-day", Display.all) { Area(byDay) }

    @Test
    fun paused() {
        val by = copies[2].copy(name = named("Order the paper for the new signs"))
        val lines = listOf(line(by, below = null), line(tides.copy(standing = Standing.TurnedOff(FonsoId("Juniper"))), below = null), line(cake.copy(standing = Standing.Paused(null))), line(backup.copy(standing = Standing.Paused(null))))
        looks("paused", Display.all) { Area(page(View.Paused(noFilter), lines, headOfPaused)) }
    }

    @Test
    fun templates() = looks("templates", Display.all) { Area(page(View.Templates(""), templates.map { line(it) }, setUp)) }

    /** Those that are hidden are said to be hidden by the dot on the button. */
    @Test
    fun `the filter`() {
        val narrowed = few.copy(view = View.All("", filter("Juniper", "harbour-walk")))
        looks("filter-on") { Area(narrowed) }
        val opens: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {
            onNodeWithContentDescription(activity!!.getString(R.string.home_filter)).performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
        }
        looks("filter", Display.all, before = opens) { Area(narrowed) }
        looks("filter-hides") { Area(page(View.All("", filter("Tally")), emptyList(), links(paused = 0), empty = Empty.Hidden)) }
    }

    @Test
    fun searching() {
        val price = flow("file-watch_1", named("The price list"), Standing.Running, "Juniper", does = "Wakes Juniper when the printer’s price list changes.")
        val paper = cake.copy(name = named("Paper for the printer"), standing = Standing.Paused(null))
        val found = page(
            View.All("printer", noFilter),
            listOf(line(watch(20, "Printer", "Tally"), below = "Processor watches"), line(price), line(paper, end = AtEnd.Says(core("Paused", "Duraklatıldı")))), Head.All(null),
        )
        looks("found", listOf(Display.Light, Display.Large)) { Area(found) }
    }

    @Test
    fun `a template with what it asks for`() {
        val asks = listOf(
            asks("When", ParamKind.Moment(30 * 24 * 3600)), asks("Words", ParamKind.Other("string")), asks("How often", ParamKind.Number(1, 5), required = false),
            asks("Wakes it", ParamKind.Choice(listOf(their("at once"), their("when it’s idle")))),
        )
        val one = page(View.Template("reminder"), copies.take(3).map { line(it, below = it.words.firstOrNull()?.text) }, Head.Template(TemplatePage(templates[0].copy(computer = onStudio), asks, "reminder")))
        looks("template", Display.all) { Area(one) }
        looks("template-end", before = { onNode(hasScrollToNodeAction()).performScrollToNode(hasText("12 made")) }) { Area(one) }
    }

    @Test
    fun `a template with duration ranges`() {
        val card = templates[0].copy(key = "synthetic-self", title = their("Synthetic flow"), icon = null, does = their("A test flow."), makers = Makers.EveryFonso, made = 0, version = 1)
        val asks = listOf(
            asks("Check every", ParamKind.Duration(DurationBound(5, DurationUnit.Minutes), DurationBound(1, DurationUnit.Days))),
            asks("Limit", ParamKind.Duration(DurationBound(61, DurationUnit.Seconds), DurationBound(999_999_999, DurationUnit.Days))),
        )
        val one = page(View.Template(card.key), emptyList(), Head.Template(TemplatePage(card, asks, null)))
        looks("template-duration", listOf(Display.Light, Display.Small, Display.Large), before = {
            onNode(hasText("Check every") and hasText("5 minutes to 1 day")).assertExists()
            onNode(hasText("Limit") and hasText("61 seconds to 999999999 days")).assertExists()
        }) { Area(one) }
    }

    @Test
    fun `what was removed`() {
        fun gone(at: Int) = line(flow("gone_$at", named("Watch the tide office $at"), Standing.Removed, "Harbour", version = null))
        fun on(more: More, here: Long, computer: ComputerName = onPc) = Line(LineKey.Computer(computer.key), Shows.Removed(RemovedOn(computer, 369, here, more)))
        looks("removed", Display.all) { Area(page(View.Removed, listOf(on(More.Yes, 2), gone(1), gone(2), on(More.NotRead, 0, onStudio)), headOfRemoved)) }
        looks("removed-reading") { Area(page(View.Removed, listOf(on(More.OnItsWay, 1), gone(1)), headOfRemoved)) }
    }

    @Test
    fun `computers that say nothing`() {
        val notes = listOf(
            Note.Silent(onStudio, AT - 3 * HOUR), Note.NotYetRead(onPc), Note.NotAllowed(onStudio, Refusal.NotPermitted), Note.NotOffered(onStudio), Note.Unreadable(onPc, 1),
        )
        looks("notes") { Area(few.copy(facts = few.facts.copy(notes = notes, checkedAt = steady - 13 * MINUTE))) }
        looks("notes-templates") { Area(page(View.Templates(""), listOf(line(templates[0])), setUp, listOf(Note.NoTemplates(onStudio), Note.TemplatesUnreadable(onPc, 2)))) }
    }

    @Test
    fun `nothing there`() {
        looks("reading") { Area(page(allFlows, emptyList(), Head.All(null), empty = Empty.Reading)) }
        looks("none", listOf(Display.Light, Display.Dark, Display.Large)) { Area(page(allFlows, emptyList(), links(paused = 0, hasRemoved = false), empty = Empty.NothingYet(core("No automations yet.", "Henüz otomasyon yok.")))) }
        looks("no-hits") { Area(page(View.All("lighthouse", noFilter), emptyList(), Head.All(null), empty = Empty.NoHits)) }
        looks("not-known") { Area(page(allFlows, emptyList(), Head.All(null), empty = Empty.NotKnown, notes = listOf(Note.Silent(onStudio, null)))) }
        looks("before-anything") { Area(null) }
        looks("kind-gone") { Area(page(View.Kind("reminder", noFilter), emptyList(), Head.Kind(null), empty = Empty.Nothing)) }
    }

    /** Everything whose place alone doesn't say how it stands. */
    @Test
    fun `how one can stand`() {
        val all = listOf(
            Standing.TurnedOff(FonsoId("Juniper")), Standing.Paused(null), Standing.Paused(FonsoId("Moss")), Standing.NotInstalled(Decline.KeysTooLate), Standing.Other("asleep"),
        )
        val lines = all.mapIndexed { at, one -> line(flow("s$at", named("Automation $at"), one, if (at % 2 == 0) "Juniper" else null)) } +
            line(tides.copy(hold = Hold(true, null))) + line(cake.copy(tapped = Tapped.UnderWay(Action.Pause))) + line(morning.copy(tapped = Tapped.NotReached(Action.Pause)))
        looks("standings", listOf(Display.Light, Display.Large)) { Area(page(View.Paused(noFilter), lines, headOfPaused)) }
    }

    /** The color of the dot says nothing to somebody who hears the page. */
    @Test
    fun `a row with a red dot says so in words`() = screen({ Area(much) }) {
        onNode(hasStateDescription("Needs you") and hasText("Nightly backup check")).assertExists()
        onAllNodes(hasStateDescription("Needs you")).assertCountEquals(1)
    }

    /** With letters of double size there's no room beside the name, and the number is what the row is for. */
    @Test
    fun `no number and no time is cut in double letters`() {
        screen({ Area(much) }, display = Display.Large) {
            for (count in listOf("71", "38", "24")) {
                onNode(hasScrollToNodeAction()).performScrollToNode(hasText(count))
                onNodeWithText(count, useUnmergedTree = true).assertIsDisplayed()
            }
        }
        screen({ Area(byDay) }, display = Display.Large) {
            for (time in listOf("18:00", "09:00", "1 Mar")) {
                onNode(hasScrollToNodeAction()).performScrollToNode(hasText(time))
                onNodeWithText(time, useUnmergedTree = true).assertIsDisplayed()
            }
        }
    }

    private val setUp = Head.Templates(core("What Fonsos can set up", "Fonsolar neler kurabilir?"))

    // What a tap does

    private fun does(page: AutomationsPage, tap: AndroidComposeUiTest<ComponentActivity>.() -> Unit): List<Any> {
        val heard = ArrayList<Any>()
        screen({ Area(page, { heard += it }, { heard += it }) }) {
            assertEquals("the page says what it's about", listOf(OnAutomations.Look(page.view)), heard)
            heard.clear()
            tap()
            waitForIdle()
        }
        return heard
    }

    private fun AndroidComposeUiTest<ComponentActivity>.press(words: String) {
        onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words))
        onNodeWithText(words).performTouchInput { click() }
    }

    @Test
    fun `each row leads to what it says`() {
        assertEquals(listOf(ToFlows.Deeper(View.Kind("reminder", noFilter))), does(much) { press("Reminders") })
        // What the filter hides here, it hides there, too: otherwise the number would be another one.
        val narrowed = much.copy(view = View.All("", filter("Juniper")))
        assertEquals(listOf(ToFlows.Deeper(View.Kind("reminder", filter("Juniper")))), does(narrowed) { press("Reminders") })
        assertEquals(listOf(OnAutomations.OpenSheet(tides.key)), does(much) { press("Tide table every morning") })
        assertEquals(listOf(ToFlows.Deeper(View.Paused(noFilter))), does(much) { press(coreWords("Paused", "Duraklatılanlar")) })
        assertEquals(listOf(ToFlows.Deeper(View.Removed)), does(much) { press(coreWords("Removed", "Kaldırılanlar")) })
        assertEquals(listOf(ToFlows.Deeper(View.Templates(""))), does(much) { press(coreWords("What Fonsos can set up", "Fonsolar neler kurabilir?")) })
        assertEquals(listOf(ToFlows.Back), does(much) { onNodeWithContentDescription("Back").performTouchInput { click() } })
        assertEquals(listOf(ToFlows.Deeper(View.Template("reminder"))), does(page(View.Templates(""), templates.map { line(it) }, setUp)) { onNodeWithText("12 made", substring = true).performTouchInput { click() } })
        assertEquals(listOf(OnAutomations.OpenSheet(server.key)), does(oneKind) { press("Web server") })
    }

    @Test
    fun `the search and the filter look at something else`() {
        assertEquals(listOf(OnAutomations.Look(View.All("printer", noFilter))), does(much) { onNode(hasSetTextAction()).performTextInput("printer") })
        assertEquals(
            listOf(OnAutomations.Look(View.All("", filter("Juniper"))), OnAutomations.Look(View.All("", filter("Juniper", "sign-shop"))), OnAutomations.Look(View.All("", noFilter))),
            does(much) {
                onNodeWithContentDescription("Filter").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                for (words in listOf("Juniper", "Sign shop", "Clear all")) {
                    onNodeWithText(words).performTouchInput { click() }
                    mainClock.advanceTimeBy(500)
                    waitForIdle()
                }
            },
        )
    }

    /** Its last one was removed, or waits for a review now. Nothing is left to see there, and the first page says where it went. */
    @Test
    fun `a kind without automations leads back`() {
        val gone = page(View.Kind("reminder", noFilter), emptyList(), Head.Kind(null), empty = Empty.Nothing)
        assertEquals(listOf(ToFlows.Back), heardOnOpen(gone))
        // As long as nobody has read the list, nobody knows that.
        assertEquals(emptyList<Any>(), heardOnOpen(gone.copy(facts = gone.facts.copy(empty = Empty.Reading))))
    }

    private fun heardOnOpen(page: AutomationsPage): List<Any> {
        val heard = ArrayList<Any>()
        screen({ Area(page, goes = { heard += it }) }) { waitForIdle() }
        return heard
    }

    @Test
    fun `more of what was removed`() {
        fun on(more: More) = page(View.Removed, listOf(Line(LineKey.Computer(pc), Shows.Removed(RemovedOn(onPc, 369, 1, more))), line(tides.copy(standing = Standing.Removed))), headOfRemoved)
        assertEquals(listOf(OnAutomations.MoreRemoved(pc)), does(on(More.Yes)) { onNodeWithText("Show more").performTouchInput { click() } })
        assertEquals(listOf(OnAutomations.MoreRemoved(pc)), does(on(More.NotRead)) { onNodeWithContentDescription("Try again", substring = true).performTouchInput { click() } })
    }

    @Test
    fun `the page of a template leads to all its copies`() {
        val one = page(View.Template("reminder"), copies.take(1).map { line(it) }, Head.Template(TemplatePage(templates[0], emptyList(), "reminder")))
        assertEquals(listOf(ToFlows.Deeper(View.Kind("reminder", noFilter))), does(one) { onNodeWithText("12 made").performTouchInput { click() } })
    }

    // One page for several places

    @Test
    fun `the page below keeps what it had, and says again what it's about when it's on top`() {
        val heard = ArrayList<OnAutomations>()
        val last = LastFlows()
        var now by mutableStateOf(much)
        var isOnTop by mutableStateOf(true)
        var core by mutableStateOf(1L)
        screen({ FlowsArea(allFlows, now, last, isOnTop, core, ::computers, { heard += it }, goes = {}) }) {
            isOnTop = false
            now = byDay
            waitForIdle()
            onNodeWithText("Reminders", substring = true).assertExists()
            onNodeWithText("Renew the library cards", substring = true).assertDoesNotExist()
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
        var now by mutableStateOf(much)
        screen({ FlowsArea(allFlows, now, LastFlows(), true, 1, ::computers, {}, goes = {}) }) {
            onNode(hasSetTextAction()).performTextInput("print")
            now = page(View.All("pr", noFilter), emptyList(), empty = Empty.NoHits)
            waitForIdle()
            onNode(hasSetTextAction() and hasText("print")).assertExists()
        }
    }
}
