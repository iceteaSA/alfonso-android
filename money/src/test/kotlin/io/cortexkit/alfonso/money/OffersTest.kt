@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.money

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithText
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.quotas.PageState
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import org.junit.Assert.assertEquals
import org.junit.Test

/** The two pages lead to each other only when a computer offers the other one. */
class OffersTest : ScreenTest() {
    private val budgets = BudgetSamples(now, steady)
    private val homePc = ComputerKey("home-pc")

    /** A computer that hasn't said anything lacks nothing, and neither does one that has said its whole list. */
    private fun offers(vararg lacks: AppPart) = Offers(listOf(homePc), if (lacks.isEmpty()) emptyList() else listOf(Lacks(homePc, lacks.toList())))

    /** Whether these words are on the page, for a computer that lacks [part], for one that only lacks something else, and for one of which nobody knows anything. */
    private fun isThere(words: String, part: AppPart, other: AppPart, page: @Composable () -> Unit): List<Boolean> = listOf(offers(part), offers(other), offers()).map { offers ->
        var found = false
        screen({ CompositionLocalProvider(LocalOffers provides offers, page) }, Display.Long) { found = onAllNodesWithText(words).fetchSemanticsNodes().isNotEmpty() }
        found
    }
    private val onlyWhereOffered = listOf(false, true, true)

    @Test
    fun `the way to the budgets`() =
        assertEquals(onlyWhereOffered, isThere("For paid usage, see the Budgets page.", AppPart.Budgets, AppPart.Quotas) { QuotasScreen(QuotaSamples(now).withState(PageState.Nothing), {}, {}) })

    @Test
    fun `the way to the quotas`() = assertEquals(onlyWhereOffered, isThere("Subscriptions are on Quotas", AppPart.Quotas, AppPart.Budgets) { BudgetsScreen(budgets.withRows(budgets.unknown()), {}, {}) })
}
