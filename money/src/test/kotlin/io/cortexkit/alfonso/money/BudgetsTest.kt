package io.cortexkit.alfonso.money

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import io.cortexkit.alfonso.bridge.budgets.CannotRead
import io.cortexkit.alfonso.bridge.budgets.CheckState
import io.cortexkit.alfonso.bridge.budgets.Page
import io.cortexkit.alfonso.bridge.budgets.Section
import io.cortexkit.alfonso.bridge.budgets.ShortList
import io.cortexkit.alfonso.bridge.budgets.What
import io.cortexkit.alfonso.bridge.budgets.Why
import io.cortexkit.alfonso.bridge.features.OnBudgets
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.BudgetWords
import io.cortexkit.alfonso.words.R
import org.junit.Assert.assertEquals
import org.junit.Test

class BudgetsTest : ScreenTest() {
    private val sample = BudgetSamples(now)

    @Test fun budgets() = looks("143-budgets", Display.all) { BudgetsScreen(sample.ready, {}, {}) }

    @Test fun furtherDown() = looks("144-budgets-further-down", Display.all, before = {
        onNode(hasScrollToIndexAction()).performScrollToIndex(FONSOS_SECTION)
    }) { BudgetsScreen(sample.ready, {}, {}) }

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
            onNodeWithText("Quotas").performTouchInput { click() }
            assertEquals(listOf(OnBudgets.Read), heard)
            assertEquals(listOf(ToBudgets.Quotas), goes)
        }
    }

    private companion object {
        const val FONSOS_SECTION = 8
    }
}
