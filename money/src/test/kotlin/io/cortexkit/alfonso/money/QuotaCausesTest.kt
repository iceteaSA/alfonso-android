package io.cortexkit.alfonso.money

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.causes.Command
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Link
import io.cortexkit.alfonso.bridge.causes.Quoted
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.OpenAccount
import io.cortexkit.alfonso.bridge.quotas.AccountKey
import io.cortexkit.alfonso.bridge.quotas.Age
import io.cortexkit.alfonso.bridge.quotas.Card
import io.cortexkit.alfonso.bridge.quotas.ResetOutcome
import io.cortexkit.alfonso.bridge.quotas.Shows
import io.cortexkit.alfonso.bridge.quotas.Tone
import io.cortexkit.alfonso.bridge.quotas.WhyNoReading
import io.cortexkit.alfonso.bridge.quotas.WhyStale
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import org.junit.Assert.assertEquals
import org.junit.Test

class QuotaCausesTest : ScreenTest() {
    private val sample = QuotaSamples(now)
    private val quiet = TroubleActions({ _, _ -> }, {}, { false })
    private val auth = Trouble(
        says = Sentence(Language.English, listOf(Piece.Words("The sign-in for "), Piece.Name("Claude", Of.Provider, "claude"),
            Piece.Words(" has ended."))),
        short = null, help = line("Sign in again."), doubt = null, reason = null, command = null, link = null,
        quotes = emptyList(), step = Leads.SignIns("claude"), canTryAgain = false, code = null, details = null, computer = studio.text,
    )
    private val unknown = auth.copy(says = line("Usage Limits couldn’t read this from the provider."), help = null, step = null,
        code = "plan_on_hold", details = "insula: plan_on_hold\nComputer: studio")
    private val failed = sample.chatRow.copy(key = sample.claude, plan = "Max", savedResets = 0, trouble = auth, point = Tone.Tight,
        age = Age.Stale(now - 3 * 3_600_000, now, WhyStale.SignInRefused), limits = emptyList())
    private val refused = failed.copy(key = AccountKey.SameKey("zai", "example"), name = "Key ending in 4f2a", plan = "Coding",
        age = Age.NoReading(WhyNoReading.SignInRefused), trouble = auth.copy(says = line("Z.AI doesn’t accept this key.")))
    private val list = sample.ready.list.copy(
        tiles = sample.ready.list.tiles.drop(1) + sample.ready.list.tiles.first().copy(shows = Shows.NoReading),
        cards = listOf(Card("claude", "Claude", emptyList(), listOf(failed), 1, 0), sample.ready.list.cards[1],
            Card("zai", "Z.AI", emptyList(), listOf(refused), 0, 1)),
    )

    private fun sheet(trouble: Trouble) = sample.ready.copy(list = list, open = OpenAccount(sample.claude, sample.detail.copy(
        provider = "claude", providerName = "Claude", row = failed.copy(trouble = trouble), readAt = now - 3 * 3_600_000, computers = listOf(studio), resets = null,
    )))

    @Test fun row() = looks("cause-row") {
        CompositionLocalProvider(LocalOffers provides Offers(listOf(studio), listOf(Lacks(studio, listOf(AppPart.Budgets))))) {
            QuotasScreen(sample.ready.copy(list = list), {}, {}, quiet)
        }
    }

    @Test fun signIns() = looks("cause-sign-in", listOf(Display.Light, Display.Dark, Display.Large, Display.Side)) {
        QuotasScreen(sheet(auth), {}, {}, quiet)
    }

    @Test fun withoutStep() = looks("cause-no-step") { QuotasScreen(sheet(auth.copy(step = null)), {}, {}, quiet) }

    @Test fun `the sign-ins action names the computer that returned the cause`() {
        val opened = ArrayList<Pair<Leads, String?>>()
        val actions = quiet.copy(step = { step, computer -> opened += step to computer })
        screen({ QuotasScreen(sheet(auth.copy(computer = homePc.text)), {}, {}, actions) }) { onNodeWithText("Open sign-ins").performClick() }
        assertEquals(listOf(Leads.SignIns("claude") to homePc.text), opened)
    }

    @Test fun unknown() = looks("cause-unknown") { QuotasScreen(sheet(unknown), {}, {}, quiet) }

    @Test fun `shows only the short cause next to the age`() {
        val row = failed.copy(trouble = auth.copy(short = line("The sign-in has ended.")))
        val withShort = list.copy(cards = list.cards.take(1).map { it.copy(accounts = listOf(row)) })
        screen({ QuotasScreen(sample.ready.copy(list = withShort), {}, {}, quiet) }) {
            onNodeWithText("Last reading 3 hours ago · The sign-in has ended.").assertIsDisplayed()
            onNodeWithText("Sign in again.").assertDoesNotExist()
            onNodeWithText("Open sign-ins").assertDoesNotExist()
        }
    }

    @Test fun `a refused reset has its own reason instead of the generic refusal`() {
        // The saved reset was refused because the request didn't name its kind.
        val failure = auth.copy(says = line("This account has several kinds of saved resets."), help = line("Choose which one to use."), step = null)
        val resets = sample.resets.copy(rows = listOf(sample.resetRow.copy(button = null, outcome = ResetOutcome.Refused("kind_needed"), trouble = failure)))
        screen({ QuotasScreen(sample.withAccount(sample.detail.copy(resets = resets)), {}, {}, quiet) }) {
            onNodeWithContentDescription("This account has several kinds of saved resets.\nChoose which one to use.").assertIsDisplayed()
            onNodeWithText("couldn’t be reset", substring = true).assertDoesNotExist()
        }
    }

    private val diagnostic = auth.copy(says = line("Spending Tracker had trouble recording new calls from Claude Code."), help = line("The amounts below can be too low."),
        doubt = line("It may have happened all the same."), reason = line("The computer has the details."), quotes = listOf(Quoted("The record is not ready.", "studio")),
        command = Command(line("In a terminal on studio:"), "ck health meadow"), step = null)

    @Test fun command() = looks("cause-command", listOf(Display.Light, Display.Large)) { TroubleLines(diagnostic, quiet) }

    @Test fun `copies the literal command and the literal details`() {
        val copied = ArrayList<String>()
        val actions = quiet.copy(copy = { copied += it; true })
        screen({ TroubleLines(diagnostic, actions) }) {
            onNodeWithContentDescription("In a terminal on studio:\nck health meadow").performClick()
            onNodeWithText("Copied").assertIsDisplayed()
        }
        screen({ TroubleLines(unknown, actions) }) { onNodeWithText("Copy details").performClick() }
        assertEquals(listOf("ck health meadow", "insula: plan_on_hold\nComputer: studio"), copied)
    }

    @Test fun `only an available retry appears but a help link still opens`() {
        val address = "https://example.test/help"
        val opened = ArrayList<String>()
        val actions = quiet.copy(link = { opened += it })
        val cause = unknown.copy(link = Link(line("Learn more"), address))
        var retries = 0
        screen({ TroubleLines(cause, actions, retry = { retries++ }) }) {
            onNodeWithText("Try again").assertDoesNotExist()
            onNodeWithText("Learn more").performClick()
        }
        screen({ TroubleLines(cause.copy(canTryAgain = true), actions) }) { onNodeWithText("Try again").assertDoesNotExist() }
        screen({ TroubleLines(cause.copy(canTryAgain = true), actions, retry = { retries++ }) }) { onNodeWithText("Try again").performClick() }
        assertEquals(listOf(address), opened)
        assertEquals(1, retries)
    }

    private fun line(text: String) = Sentence(Language.English, listOf(Piece.Words(text)))
}
