package io.cortexkit.alfonso.money

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.features.OnQuotas
import io.cortexkit.alfonso.bridge.quotas.Age
import io.cortexkit.alfonso.bridge.quotas.Blocked
import io.cortexkit.alfonso.bridge.quotas.Button
import io.cortexkit.alfonso.bridge.quotas.PageState
import io.cortexkit.alfonso.bridge.quotas.ProviderRefusal
import io.cortexkit.alfonso.bridge.quotas.ResetKind
import io.cortexkit.alfonso.bridge.quotas.ResetOutcome
import io.cortexkit.alfonso.bridge.quotas.Shows
import io.cortexkit.alfonso.bridge.quotas.Standing
import io.cortexkit.alfonso.bridge.quotas.WhyNoReading
import io.cortexkit.alfonso.bridge.quotas.WhyStale
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class QuotasTest : ScreenTest() {
    private val sample = QuotaSamples(now)

    @Test fun quotas() = looks("141-quotas", Display.all) { QuotasScreen(sample.ready, {}, {}) }

    @Test fun keys() = looks("quotas-keys", Display.all) { QuotasScreen(sample.withKeys, {}, {}) }

    @Test fun account() = looks("142-account", Display.all) { QuotasScreen(sample.withAccount(), {}, {}) }

    @Test fun `a quota's own reason stands on card and sheet without broken sign-in or sign in again`() {
        val reason = "Two keys are stored for this provider. Keep one of them."
        val row = sample.chatRow.copy(age = Age.NoReading(WhyNoReading.Says(reason)), limits = emptyList())
        screen({ QuotasScreen(sample.withAccount(sample.detail.copy(row = row, readAt = null, resets = null)), {}, {}) }) {
            onAllNodesWithText(reason, substring = true)[0].assertExists()
            onNodeWithText("the sign-in is broken", substring = true).assertDoesNotExist()
            onNodeWithText("Sign in again", substring = true).assertDoesNotExist()
        }
        val card = sample.ready.list.cards.first { it.accounts.any { account -> account.key == sample.chat } }.copy(accounts = listOf(row))
        val list = sample.ready.list.copy(cards = listOf(card))
        screen({ QuotasScreen(sample.ready.copy(list = list, open = null), {}, {}) }) {
            onAllNodesWithText(reason, substring = true)[0].assertExists()
            onNodeWithText("the sign-in is broken", substring = true).assertDoesNotExist()
            onNodeWithText("Sign in again", substring = true).assertDoesNotExist()
        }
    }

    @Test fun listStates() {
        for ((key, state) in listOf("reading" to PageState.Loading, "unreadable" to PageState.NotRead, "older" to PageState.NotOffered(listOf(studio)), "empty" to PageState.Nothing)) {
            looks("quotas-$key") { QuotasScreen(sample.withState(state), {}, {}) }
        }
        looks("quotas-last-reading") {
            QuotasScreen(sample.ready.copy(list = sample.ready.list.copy(refreshFailed = true)), {}, {})
        }
        looks("quotas-readings-without-fractions") {
            val page = sample.ready.list
            val tiles = page.tiles.zip(listOf(Shows.NoReading, Shows.PayAsYouGo, Shows.Credit)) { tile, shows -> tile.copy(shows = shows) }
            QuotasScreen(sample.ready.copy(list = page.copy(tiles = tiles)), {}, {})
        }
        looks("quotas-unmeasured") {
            val page = sample.ready.list
            val tiles = page.tiles.take(1).map { it.copy(shows = Shows.QuotaUnknown) }
            QuotasScreen(sample.ready.copy(list = page.copy(tiles = tiles)), {}, {})
        }
    }

    @Test fun accountStates() {
        looks("account-no-reading") { QuotasScreen(sample.withAccount(null), {}, {}) }
        for (standing in listOf(Standing.ChooseAgain, Standing.Gone)) {
            looks("account-${standing.name}") { QuotasScreen(sample.withAccount(sample.detail.copy(standing = standing, resets = null)), {}, {}) }
        }
        looks("account-away") {
            val row = sample.chatRow.copy(age = Age.Old(now - 300_000))
            QuotasScreen(sample.withAccount(sample.detail.copy(row = row)), {}, {})
        }
        looks("account-stale") {
            val row = sample.chatRow.copy(age = Age.Stale(now - 300_000, now - 60_000, WhyStale.ProviderSilent))
            QuotasScreen(sample.withAccount(sample.detail.copy(row = row)), {}, {})
        }
        looks("account-broken-sign-in") {
            val row = sample.chatRow.copy(age = Age.NoReading(WhyNoReading.SignInBroken), limits = emptyList())
            QuotasScreen(sample.withAccount(sample.detail.copy(row = row, readAt = null, resets = null)), {}, {})
        }
        reset("working", Button.Working, null)
        reset("retry", Button.HoldAgain(studio), ResetOutcome.NotConfirmed)
        reset("blocked", Button.Blocked(Blocked.Until(now + 600_000)), ResetOutcome.NobodyKnows)
        reset("stored", Button.Hold, ResetOutcome.NotStored(isFull = true))
        reset("newer", null, ResetOutcome.NotUnderstood)
        reset("reset", null, ResetOutcome.Reset)
    }

    @Test fun remainingResetOutcomes() {
        val ends = listOf(
            "earlier" to ResetOutcome.AnEarlierOne(now - 300_000), "none-left" to ResetOutcome.NoneLeft,
            "nothing-to-reset" to ResetOutcome.NothingToReset, "recently-reset" to ResetOutcome.RecentlyReset(now - 300_000, null, now + 600_000),
            "provider-refused" to ResetOutcome.ProviderRefused(ProviderRefusal.NotWithThisPlan, null, null, null), "provider-silent" to ResetOutcome.ProviderSilent,
            "forbidden" to ResetOutcome.Forbidden, "reset-gone" to ResetOutcome.AccountGone, "person-needed" to ResetOutcome.PersonNeeded,
            "reset-not-supported" to ResetOutcome.ProviderNotSupported, "request-refused" to ResetOutcome.RequestRefused,
            "other-refusal" to ResetOutcome.Refused("bad_request"), "not-reached" to ResetOutcome.NotReached,
        )
        for ((label, end) in ends) reset(label, null, end)
    }

    private fun reset(label: String, button: Button?, outcome: ResetOutcome?) = looks("account-$label") {
        val resets = sample.resets.copy(rows = listOf(sample.resetRow.copy(button = button, outcome = outcome)))
        QuotasScreen(sample.withAccount(sample.detail.copy(resets = resets)), {}, {})
    }

    @Test fun `provider tile goes to its card and account row opens that account`() {
        val heard = ArrayList<OnQuotas>()
        screen({ QuotasScreen(sample.ready, { heard += it }, {}) }) {
            onNodeWithContentDescription("ChatGPT, 63%, 5-hour limit left").performTouchInput { click() }
            val accounts = onAllNodesWithContentDescription(mila)
            accounts[accounts.fetchSemanticsNodes().lastIndex].assertIsDisplayed().performTouchInput { click() }
            assertEquals(listOf(OnQuotas.Touched(true), OnQuotas.Touched(false), OnQuotas.Touched(true), OnQuotas.Open(sample.chat), OnQuotas.Touched(false)), heard)
        }
    }

    @Test fun `only a completed hold sends the reset command`() {
        val heard = ArrayList<OnQuotas>()
        screen({ QuotasScreen(sample.withAccount(), { heard += it }, {}) }) {
            mainClock.autoAdvance = false
            mainClock.advanceTimeBy(1_000)
            val button = onNodeWithText("Hold to reset now")
            button.performTouchInput { click() }
            mainClock.advanceTimeBy(1_700)
            assertEquals(emptyList<OnQuotas.Held>(), heard.filterIsInstance<OnQuotas.Held>())
            button.performTouchInput { down(center) }
            mainClock.advanceTimeBy(1_700)
            assertEquals(listOf(OnQuotas.Held(sample.chat, null)), heard.filterIsInstance<OnQuotas.Held>())
            button.performTouchInput { up() }
        }
    }

    @Test fun `a hold on a retry sends the account and kind back to the core`() {
        val heard = ArrayList<OnQuotas>()
        val retry = sample.resetRow.copy(kind = ResetKind.Weekly, button = Button.HoldAgain(studio), outcome = ResetOutcome.NotConfirmed)
        val page = sample.withAccount(sample.detail.copy(resets = sample.resets.copy(rows = listOf(retry))))
        screen({ QuotasScreen(page, { heard += it }, {}) }) {
            mainClock.autoAdvance = false
            mainClock.advanceTimeBy(1_000)
            val button = onNodeWithText("Hold again")
            button.performTouchInput { down(center) }
            mainClock.advanceTimeBy(1_700)
            button.performTouchInput { up() }
            assertEquals(listOf(OnQuotas.Held(sample.chat, ResetKind.Weekly)), heard.filterIsInstance<OnQuotas.Held>())
        }
    }

    @Test fun `close the account and try again from an unreadable list`() {
        val heard = ArrayList<OnQuotas>()
        screen({ QuotasScreen(sample.withAccount(), { heard += it }, {}) }) {
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf(OnQuotas.Close), heard.filterNot { it is OnQuotas.Touched })
        }
        heard.clear()
        screen({ QuotasScreen(sample.withState(PageState.NotRead), { heard += it }, {}) }) {
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf(OnQuotas.Refresh), heard.filterNot { it is OnQuotas.Touched })
        }
    }

    @Test fun `the budgets link is navigation rather than a quota action`() {
        val goes = ArrayList<ToQuotas>()
        screen({ QuotasScreen(sample.withState(PageState.Nothing), {}, { goes += it }) }) {
            onNodeWithText("For paid usage, see the Budgets page.").performTouchInput { click() }
            assertEquals(listOf(ToQuotas.Budgets), goes)
        }
    }
}
