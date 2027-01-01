package io.cortexkit.alfonso.money

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.budgets.Amount
import io.cortexkit.alfonso.bridge.budgets.Amounts
import io.cortexkit.alfonso.bridge.budgets.AtLimit
import io.cortexkit.alfonso.bridge.budgets.Bar
import io.cortexkit.alfonso.bridge.budgets.CannotRead
import io.cortexkit.alfonso.bridge.budgets.CheckState
import io.cortexkit.alfonso.bridge.budgets.Difference
import io.cortexkit.alfonso.bridge.budgets.Note
import io.cortexkit.alfonso.bridge.budgets.Page
import io.cortexkit.alfonso.bridge.budgets.Reported
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.ShortList
import io.cortexkit.alfonso.bridge.budgets.Span
import io.cortexkit.alfonso.bridge.budgets.Tone
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.budgets.WhenUnreachable
import io.cortexkit.alfonso.bridge.budgets.WhichComputer
import io.cortexkit.alfonso.bridge.budgets.Why
import io.cortexkit.alfonso.bridge.features.OnBudgets
import io.cortexkit.alfonso.ui.Moments
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.BudgetWords
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class BudgetsTest : ScreenTest() {
    private val sample = BudgetSamples(now, steady)

    @Test fun budgets() = looks("143-budgets", Display.all) { BudgetsScreen(sample.ready, {}, {}) }

    @Test fun `the read age ignores changes to the phone date`() {
        val minute = 60_000L
        val day = 24 * 60 * minute
        var date by mutableLongStateOf(now)
        var elapsed by mutableLongStateOf(steady)
        screen({ BudgetsScreen(sample.ready, {}, {}) }, moments = Moments({ date }, { elapsed })) {
            for (shift in listOf(day, -day)) {
                runOnUiThread {
                    date = now + shift + minute - 1
                    elapsed = steady + minute - 1
                }
                onNodeWithText("Read ", substring = true).assertDoesNotExist()
                runOnUiThread {
                    date++
                    elapsed++
                }
                onNodeWithText("Read 1 min", substring = true).assertExists()
            }
        }
    }

    @Test fun furtherDown() = looks("144-budgets-further-down", Display.all, before = {
        onNode(hasScrollToIndexAction()).performScrollToIndex(PROJECTS_SECTION)
    }) { BudgetsScreen(sample.ready, {}, {}) }

    @Test fun rules() = looks("144-budgets-rules", Display.all, before = {
        onNode(hasScrollToIndexAction()).performScrollToIndex(MEDIA_SECTION)
    }) { BudgetsScreen(sample.ready, {}, {}) }

    @Test fun explained() = looks("145-budgets-explained", Display.all, before = { onNodeWithContentDescription("How limits work").performClick() }) { BudgetsScreen(sample.ready, {}, {}) }

    @Test fun status() {
        looks("budgets-reading") { BudgetsScreen(sample.ready.copy(page = Page(null, true, null)), {}, {}) }
        looks("budgets-empty") { BudgetsScreen(sample.ready.copy(page = Page(null, false, null)), {}, {}) }
        for (why in Why.entries) {
            looks("budgets-${why.name}") { BudgetsScreen(sample.ready.copy(page = Page(CannotRead(why, sample.on, 1), false, null)), {}, {}) }
        }
        looks("budgets-last-reading") {
            BudgetsScreen(sample.ready.copy(page = Page(CannotRead(Why.NotAnswering, sample.on, 2), false, sample.shown.copy(answers = false))), {}, {})
        }
        looks("budgets-unreported-and-uncounted") { BudgetsScreen(sample.withRows(sample.uncounted(), sample.unknown()), {}, {}) }
        // Long names, large amounts and each thing that can be wrong with a computer, so that something has to go below the name.
        looks("budgets-long", Display.all) { BudgetsScreen(long(), {}, {}) }
    }

    @Test fun media() {
        looks("144-budgets-media", listOf(Display.Light, Display.Large)) { BudgetsScreen(sample.withRows(*sample.mediaRules()), {}, {}) }
        val none = sample.mediaRules().take(1) + sample.media()
        looks("budgets-no-media-rule") { BudgetsScreen(sample.withRows(*none.toTypedArray()), {}, {}) }
    }

    @Test fun check() {
        val states = listOf(
            "choose" to CheckState.NotChosen, "checking" to CheckState.Checking, "checked" to sample.checked,
            "unreadable" to CheckState.Unreadable, "no-computer" to CheckState.NoComputer, "no-fonsos" to CheckState.NoFonsos,
        ) + Why.entries.map { it.name to CheckState.CannotRead(it) }
        for ((label, state) in states) looks("budget-check-$label", if (state == sample.checked) Display.all else listOf(Display.Light)) {
            Page(say(R.string.budgets_title), {}, say(R.string.page_back)) {}
            val check = sample.check.copy(state = state)
            MediaCheck(check, sample.faces, BudgetWords({ sample.ready.computers[it] }, clock()), {}, {})
        }
    }

    @Test fun `unknown spending is not a zero, and an unknown price is no question here`() = screen({
        BudgetsScreen(sample.withRows(sample.uncounted(), sample.unknown()), {}, {})
    }) {
        onNodeWithText("$0.00", substring = false).assertDoesNotExist()
        onNodeWithText("Say how it is paid…").assertDoesNotExist()
        onAllNodesWithText("—")[0].assertExists()
        // Without columns to look at, a dash would say nothing.
        onNodeWithContentDescription("Today not reported").assertExists()
        onNodeWithContentDescription("This month not reported").assertExists()
    }

    @Test fun `only a reported zero is pale`() {
        val page = sample.withRows(sample.computer("attic", Reported.At(now), 0, 5_000_000_000), sample.computer("cellar", Reported.Nothing, null, null))
        screen({ BudgetsScreen(page, {}, {}) }) {
            fun color(said: String) = colorOf(onNodeWithContentDescription(said, useUnmergedTree = true))
            val usual = color("This month $5.00")
            assertNotEquals(usual, color("Today $0.00"))
            assertEquals(usual, color("Today not reported"))
        }
    }

    @Test fun `a spender is one line, and the amounts of all rows stand in the two columns of the heading`() {
        val rows = sample.shown.rows.filter { it.section == Section.Computers || it.section == Section.Fonsos }
        screen({ BudgetsScreen(sample.withRows(*rows.toTypedArray()), {}, {}) }) {
            fun amount(said: String) = onNodeWithContentDescription(said, useUnmergedTree = true).getUnclippedBoundsInRoot()
            val name = onNodeWithText("studio", useUnmergedTree = true).getUnclippedBoundsInRoot()
            val today = amount("Today $12.60")
            val month = amount("This month $132.30")
            assertTrue("the amounts stand beside the name", today.top < name.bottom && name.top < today.bottom && name.right <= today.left && today.right <= month.left)
            val ofToday = listOf("Today $1.60", "Today $5.00", "Today $8.20", "Today $0.00").map { amount(it).right.value }
            val ofMonth = listOf("This month $80.10", "This month $71.90", "This month $60.00", "This month $6.19").map { amount(it).right.value }
            for (right in ofToday) assertEquals(today.right.value, right, 0.6f)
            for (right in ofMonth) assertEquals(month.right.value, right, 0.6f)
            assertEquals(today.right.value, onAllNodesWithText("Today", useUnmergedTree = true)[0].getUnclippedBoundsInRoot().right.value, 0.6f)
            assertEquals(month.right.value, onAllNodesWithText("Month", useUnmergedTree = true)[0].getUnclippedBoundsInRoot().right.value, 0.6f)
            // A limit stands below its own amount, and is read right after it.
            val limit = onNodeWithText("of $150.00", useUnmergedTree = true).getUnclippedBoundsInRoot()
            assertTrue(limit.top >= amount("This month $60.00").bottom - 1.dp && limit.left >= today.right)
            onAllNodesWithText("No limit", ignoreCase = true).assertCountEquals(0)
        }
    }

    @Test fun `a row that has no room for its columns has its amounts below the name, each with its period`() {
        val page = sample.withRows(
            sample.computer("attic", Reported.At(now), 1_000_000_000, 2_000_000_000), sample.computer("cellar", Reported.At(now), 1_234_567_890_000_000, 9_876_543_210_000_000),
        )
        fun isBelow(name: DpRect, amount: DpRect) = amount.top >= name.bottom
        screen({ BudgetsScreen(page, {}, {}) }) {
            assertFalse(isBelow(onNodeWithText("attic", useUnmergedTree = true).getUnclippedBoundsInRoot(), onNodeWithText("$1.00", useUnmergedTree = true).getUnclippedBoundsInRoot()))
            assertTrue(isBelow(onNodeWithText("cellar", useUnmergedTree = true).getUnclippedBoundsInRoot(), onNodeWithText("$1,234,567.89", useUnmergedTree = true).getUnclippedBoundsInRoot()))
            // The other amount stands beside it, and each says its period although it's in no column.
            val today = onNodeWithContentDescription("Today $1,234,567.89", useUnmergedTree = true).getUnclippedBoundsInRoot()
            val month = onNodeWithContentDescription("This month $9,876,543.21", useUnmergedTree = true).getUnclippedBoundsInRoot()
            assertTrue(today.right <= month.left && today.top == month.top)
        }
        screen({ BudgetsScreen(page, {}, {}) }, Display.Large) {
            assertTrue(isBelow(onNodeWithText("attic", useUnmergedTree = true).getUnclippedBoundsInRoot(), onNodeWithText("$1.00", useUnmergedTree = true).getUnclippedBoundsInRoot()))
            onAllNodesWithText("Month").assertCountEquals(0)
        }
    }

    @Test fun `only a report that isn't fresh, another setting and what is missing are said beside the amounts`() {
        val old = sample.computer("cellar", Reported.OutOfDate(now - 17_640_000), 1, 1, listOf(Difference.Limits), listOf(Note.CountsOnlyFor(Span.Day), Note.IncludesLastReport))
        val page = sample.withRows(
            sample.about("UTC", WhichComputer(null, "attic")), sample.all(Note.HeldToday(420_000_000), Note.NotPriced(208)),
            sample.computer("studio", Reported.At(now), 1, 1, notes = listOf(Note.Parts(Span.Day, 1, 1, 1))), old,
        )
        screen({ BudgetsScreen(page, {}, {}) }) {
            onNodeWithText("208 calls have no price yet").assertExists()
            onNodeWithText("Limits differ on attic").assertExists()
            onAllNodesWithText("Last report", substring = true).assertCountEquals(1)
            onNodeWithText("Its limits are different", substring = true).assertExists()
            onNodeWithText("This report counts for today but not for this month.", substring = true).assertExists()
            for (gone in listOf("Reported today", "held", "Charged", "This total includes", "Days and months", "really charged")) onAllNodesWithText(gone, substring = true).assertCountEquals(0)
        }
    }

    @Test fun `the rules stand together, with the limit for everyone without one`() {
        val rows = arrayOf(sample.everyFonso(5_000_000_000, 50_000_000_000), sample.away(WhenUnreachable.KeepsGoing, true))
        screen({ BudgetsScreen(sample.withRows(*rows), {}, {}) }) {
            onNodeWithText("Limit for each Fonso").assertExists()
            onNodeWithText("$5.00 a day · $50.00 a month", substring = true).assertExists()
            onNodeWithText("Paid work goes on", substring = true).assertExists()
            // Nobody has spent anything, so there's no list of Fonsos.
            onAllNodesWithText("FONSOS").assertCountEquals(0)
        }
    }

    @Test fun `the explanations follow the reply that is shown, and close with the cross and with back`() {
        var page by mutableStateOf(sample.withRows(sample.about("Mars"), sample.away(WhenUnreachable.StopsPaidWork, true)))
        val heard = ArrayList<OnBudgets>()
        screen({ BudgetsScreen(page, { heard += it }, {}) }) {
            onNodeWithContentDescription("How limits work").performClick()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Days and months follow the time zone “Mars”.").assertExists()
            onNodeWithText("Only media allowances still use the last known totals.").assertExists()
            page = sample.withRows(sample.about(""), sample.away(WhenUnreachable.KeepsGoing, true))
            waitForIdle()
            onNodeWithText("The time zone for days and months isn’t known.").assertExists()
            onNodeWithText("Limits are checked with the last totals reported for this period.").assertExists()
            onAllNodesWithText("Only media allowances still use the last known totals.").assertCountEquals(0)
            onNodeWithContentDescription("Close").performClick()
            mainClock.advanceTimeBy(1_000)
            onAllNodesWithText("What counts").assertCountEquals(0)

            onNodeWithContentDescription("How limits work").performClick()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("What counts").assertExists()
            runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
            mainClock.advanceTimeBy(1_000)
            onAllNodesWithText("What counts").assertCountEquals(0)
            assertEquals("reading how it works asks for nothing", emptyList<OnBudgets>(), heard)
        }
    }

    @Test fun `without a reply there is nothing to explain`() {
        var page by mutableStateOf(sample.withRows(sample.about("UTC")))
        val with = page
        val without = page.copy(page = Page(CannotRead(Why.NotAnswering, sample.on, 1), false, null))
        screen({ BudgetsScreen(page, {}, {}) }) {
            onNodeWithContentDescription("How limits work").performClick()
            mainClock.advanceTimeBy(1_000)
            page = without
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            onAllNodesWithText("What counts").assertCountEquals(0)
            onAllNodesWithContentDescription("How limits work").assertCountEquals(0)
            page = with
            waitForIdle()
            onAllNodesWithText("What counts").assertCountEquals(0)
            onNodeWithContentDescription("How limits work").assertExists()
        }
    }

    @Test fun `rules that can't be shown are said above the others`() {
        for (isUnreadable in listOf(false, true)) {
            val about = sample.mediaRules()[0].copy(what = What.AboutMedia(null, if (isUnreadable) 0 else 2, isUnreadable))
            screen({ BudgetsScreen(sample.withRows(about), {}, {}) }) {
                onNodeWithText(if (isUnreadable) "The rules for generated media can’t be shown on this phone." else "2 rules can’t be shown on this phone.").assertExists()
                onNodeWithText("Check a Fonso").assertExists()
                onAllNodesWithText("don’t count", substring = true).assertCountEquals(0)
            }
        }
    }

    @Test fun `the folded count and the waiting event carry what the core gave them`() {
        val heard = ArrayList<OnBudgets>()
        val page = sample.withRows(*sample.shown.rows.filter { it.section in listOf(Section.Fonsos, Section.Reached) }.toTypedArray())
        screen({ BudgetsScreen(page, { heard += it }, {}) }) {
            onNodeWithText("14 more haven’t spent this month").performTouchInput { click() }
            onNodeWithText("Open the card").performTouchInput { click() }
            assertEquals(listOf(OnBudgets.Unfold(ShortList.Fonsos, true), OnBudgets.OpenApproval(studio, "juniper-card")), heard)
        }
    }

    @Test fun `the folded count shows whether its list is open`() {
        for (isOpen in listOf(false, true)) {
            val more = sample.shown.rows.first { it.what is What.More }.copy(what = What.More(ShortList.Fonsos, 14, isOpen))
            screen({ BudgetsScreen(sample.withRows(more), {}, {}) }) {
                onNodeWithText("14 more haven’t spent this month").assert(SemanticsMatcher.keyIsDefined(if (isOpen) SemanticsActions.Collapse else SemanticsActions.Expand))
            }
        }
    }

    @Test fun `a key without a price leads to its sign-in`() {
        val heard = ArrayList<OnBudgets>()
        val page = sample.withRows(sample.uncounted())
        screen({ BudgetsScreen(page, { heard += it }, {}) }) {
            onNodeWithText("OpenRouter", substring = true).performTouchInput { click() }
            assertEquals(listOf<OnBudgets>(OnBudgets.OpenSignIn(sample.shown.computer.key, "openrouter-key")), heard)
        }
    }

    @Test fun `the media check takes the Fonso and project that were picked`() {
        val heard = ArrayList<OnBudgets>()
        screen({ BudgetsScreen(sample.withRows(sample.media()), { heard += it }, {}) }) {
            onNodeWithText("Check a Fonso").performTouchInput { click() }
            onNodeWithText("Choose a Fonso").performTouchInput { click() }
            onNodeWithText("Juniper").performTouchInput { click() }
            onNodeWithText("No project").performTouchInput { click() }
            onNodeWithText("Harbour walk").performTouchInput { click() }
            onNodeWithContentDescription("Close").assertIsDisplayed().performTouchInput { click() }
            onNodeWithText("Check a Fonso").assertIsDisplayed()
            assertEquals(listOf(OnBudgets.CheckFonso(sample.juniper), OnBudgets.CheckProject(sample.picked.id)), heard)
        }
    }

    @Test fun `a pull reads again and the quotas link only navigates`() {
        val heard = ArrayList<OnBudgets>()
        val goes = ArrayList<ToBudgets>()
        screen({ BudgetsScreen(sample.withRows(sample.unknown()), { heard += it }, { goes += it }) }) {
            onNode(hasScrollToIndexAction()).performTouchInput { swipeDown(startY = height * 0.25f, endY = height * 0.8f) }
            onNodeWithText("Subscriptions are on Quotas").performTouchInput { click() }
            assertEquals(listOf(OnBudgets.Read), heard)
            assertEquals(listOf(ToBudgets.Quotas), goes)
        }
    }

    @Test fun `the way to the quotas is there with sign-ins, without them and without a reply`() {
        val goes = ArrayList<ToBudgets>()
        val signIns = sample.shown.rows.filter { it.section == Section.SignIns }.toTypedArray()
        for (page in listOf(sample.withRows(*signIns), sample.withRows(sample.unknown()), sample.ready.copy(page = Page(CannotRead(Why.Older, sample.on, 1), false, null)))) {
            screen({ BudgetsScreen(page, {}, { goes += it }) }) { onNodeWithText("Subscriptions are on Quotas").performClick() }
        }
        assertEquals(List(3) { ToBudgets.Quotas }, goes)
    }

    private fun long() = sample.withRows(
        sample.all(Note.NotPriced(1)).copy(amounts = Amounts(
            Amount(1_234_560_000_000, 1_000_000_000_000, true, Bar(1_000, Tone.Red)), Amount(98_765_430_000_000, 100_000_000_000_000, false, Bar(988, Tone.Amber)), AtLimit.AsksFirst,
        )),
        sample.computer("The computer in the boathouse", Reported.OutOfDate(now - 200_000_000), 1_234_560_000_000, 98_765_430_000_000, listOf(Difference.Limits, Difference.Something), listOf(Note.CountsOnlyFor(Span.Month))),
        sample.computer("Frachtschiffverwaltung", Reported.NotSynced, 0, 1_000_000), sample.computer("attic", Reported.At(now), 12_340_000_000, 1_234_560_000_000, notes = listOf(Note.CountsForNothing)),
    )

    private fun colorOf(text: SemanticsNodeInteraction): Color {
        val layouts = ArrayList<TextLayoutResult>()
        text.performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(layouts) }
        return layouts.single().layoutInput.style.color
    }

    private companion object {
        const val PROJECTS_SECTION = 11
        const val MEDIA_SECTION = 17
    }
}
