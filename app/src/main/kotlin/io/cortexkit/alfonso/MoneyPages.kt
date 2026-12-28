package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FeaturePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnQuotas
import io.cortexkit.alfonso.bridge.features.QuotasPage
import io.cortexkit.alfonso.money.BudgetsScreen
import io.cortexkit.alfonso.money.QuotasScreen
import io.cortexkit.alfonso.money.ToBudgets
import io.cortexkit.alfonso.money.ToQuotas
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator

@Composable
internal fun AtQuotas(core: Core, navigator: Navigator, open: OpenPages) {
    AtFeature(core, open, quotasNeed, core.pages.quotas) { shown, does ->
        val hand = remember { QuotaHand() }
        val causeActions = rememberCauseActions(navigator)
        QuotasScreen(shown?.page, does = { on ->
            // The pointer observer around the quotas list cannot see touches inside the sheet. The sheet reports when its own hold begins.
            when (on) {
                is OnQuotas.Touched -> {
                    hand.sees = shown.takeIf { on.on }
                    core.quotaInput(shown, on)
                }
                is OnQuotas.Held -> core.quotaInput(hand.sees ?: shown, on)
                else -> does(Input.Quotas(on))
            }
        }, goes = {
            when (it) {
                ToQuotas.Back -> navigator.back()
                ToQuotas.Budgets -> navigator.open(Destination.Budgets)
            }
        }, actions = causeActions)
    }
}

@Composable
internal fun AtBudgets(core: Core, navigator: Navigator, open: OpenPages) {
    AtFeature(core, open, budgetsNeed, core.pages.budgets) { shown, does ->
        BudgetsScreen(shown?.page, { does(Input.Budgets(it)) }) {
            when (it) {
                ToBudgets.Back -> navigator.back()
                ToBudgets.Quotas -> navigator.open(Destination.Quotas)
            }
        }
    }
}

private class QuotaHand(var sees: FeaturePage<QuotasPage>? = null)

private fun Core.quotaInput(seen: FeaturePage<QuotasPage>?, input: OnQuotas) {
    if (seen != null && !seen.isOver) command(Kind.Feature(OnFeature.Input(seen.number, Input.Quotas(input))))
}
