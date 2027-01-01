@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnDeleting
import io.cortexkit.alfonso.bridge.deletion.Apple
import io.cortexkit.alfonso.bridge.deletion.For
import io.cortexkit.alfonso.bridge.deletion.HoldId
import io.cortexkit.alfonso.bridge.deletion.Line
import io.cortexkit.alfonso.bridge.deletion.Page
import io.cortexkit.alfonso.bridge.deletion.Step
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.AgainPage
import io.cortexkit.alfonso.bridge.join.SignInWith
import io.cortexkit.alfonso.bridge.join.Trouble
import io.cortexkit.alfonso.bridge.join.Way
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** Asking for the deletion of the account. No single tap sends it. */
class DeletingTest : ScreenTest() {
    private val address = "mila@example.com"
    private fun hold(number: Long = 1, what: For = For.Deletion) = Step.Hold(HoldId(number), Way.GitHub, steady + 4 * MINUTE, what)
    private val asked = Step.Asked(Apple.Nothing)
    private val ways = AgainPage.SignIn(null, null, null)
    private val code = AgainPage.EmailCode(Address(address), steady - MINUTE, sending = false, checking = false, trouble = null)
    private fun signIn(page: AgainPage = ways, what: For = For.Deletion) = Step.SignIn(page, what)

    private fun on(step: Step?, line: Line? = null, heard: MutableList<OnAccount> = ArrayList()): @Composable () -> Unit =
        { DeletingScreen(step?.let { Page(it, line) }, address, deletion.takeIf { step is Step.Asked }, { heard += it }) }

    @Test
    fun deleting() {
        looks("267-delete", Display.all, content = on(Step.Overview))
        looks("267-delete-coming", content = on(null))
        looks("267-delete-address-not-known") { DeletingScreen(Page(Step.Overview, null), null, null, {}) }
        looks("267-delete-refused", content = on(Step.Overview, Line.Refused))
        looks("267-delete-not-available", content = on(Step.Overview, Line.NotAvailable))
        looks("267-delete-too-often", content = on(Step.Overview, Line.TooManyRequests(now + 19 * HOUR)))
        looks("267a-sign-in", Display.all, content = on(signIn()))
        looks("267a-sign-in-under-way", content = on(signIn(ways.copy(underWay = Way.Google))))
        looks("267a-sign-in-failed", content = on(signIn(ways.copy(trouble = Trouble.NoConnection))))
        looks("267a-sign-in-another-account", content = on(signIn(), Line.OtherAccount))
        looks("267a-sign-in-address", before = { inSight("Sign in with email").performTouchInput { click() } }, content = on(signIn(ways.copy(address = Address(address)))))
        looks("267b-code", Display.all, content = on(signIn(code)))
        looks("267b-code-wrong", content = on(signIn(code.copy(trouble = Trouble.WrongCode))))
        looks("267b-code-checking", content = on(signIn(code.copy(checking = true))))
        looks("268d-apple-sign-in", content = on(signIn(what = For.Apple)))
        looks("268-hold", Display.all, content = on(hold()))
        looks("268-hold-not-now", content = on(hold(), Line.NotNow(30)))
        looks("268-hold-sending", content = on(Step.Sending(For.Deletion)))
        looks("268-hold-only-admin", content = on(Step.OnlyAdmin))
        looks("268a-unsure", Display.all, content = on(Step.Unsure(isChecking = false)))
        looks("268a-unsure-checking", content = on(Step.Unsure(isChecking = true)))
        looks("268b-asked", Display.all, content = on(asked))
        looks("268b-asked-apple", Display.all, content = on(Step.Asked(Apple.Offered)))
        looks("268b-asked-apple-failed", content = on(Step.Asked(Apple.Offered), Line.Refused))
        looks("268b-asked-apple-ready", content = on(Step.Asked(Apple.Ready)))
        looks("268b-asked-nothing-known") { DeletingScreen(Page(asked, null), address, null, {}) }
        looks("268b-asked-cancelled-here") { DeletingScreen(Page(asked, null), address, deletions.getValue("cancelled-bythisphone"), {}) }
        looks("268b-asked-cancelled-elsewhere") { DeletingScreen(Page(asked, null), address, deletions.getValue("cancelled-elsewhere"), {}) }
        looks("268c-apple", Display.all, content = on(hold(what = For.Apple)))
    }

    private val back = OnAccount.Delete(OnDeleting.Back)

    @Test
    fun `back leaves every step but the one that is on its way`() {
        for ((step, expected) in listOf(Step.Overview to listOf(back), hold() to listOf(back), asked to listOf(back), Step.Sending(For.Deletion) to emptyList())) {
            val heard = ArrayList<OnAccount>()
            screen(on(step, heard = heard)) {
                runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
                waitForIdle()
                assertEquals(expected, heard)
            }
        }
    }

    @Test
    fun `only a finger that stays for the whole time sends the request, and with the number of that button`() {
        val heard = ArrayList<OnAccount>()
        screen(on(hold(7), heard = heard)) {
            mainClock.autoAdvance = false
            onNodeWithText("Hold to delete account").performTouchInput { click() }
            mainClock.advanceTimeBy(3_000)
            assertEquals(emptyList<OnAccount>(), heard)
            onNodeWithText("Hold to delete account").performTouchInput { down(center) }
            mainClock.advanceTimeBy(1_700)
            assertEquals(listOf<OnAccount>(OnAccount.Delete(OnDeleting.Held(HoldId(7)))), heard)
        }
    }

    @Test
    fun `a finger on a button that has gone holds nothing of the next one`() {
        val heard = ArrayList<OnAccount>()
        var number by mutableStateOf(1L)
        screen({ on(hold(number), heard = heard)() }) {
            mainClock.autoAdvance = false
            onNodeWithText("Hold to delete account").performTouchInput { down(center) }
            mainClock.advanceTimeBy(1_000)
            number = 2
            mainClock.advanceTimeBy(1_400)
            assertEquals(emptyList<OnAccount>(), heard)
        }
    }

    @Test
    fun `each other button of the steps`() {
        fun taps(step: Step, words: String, expected: OnAccount) {
            val heard = ArrayList<OnAccount>()
            screen(on(step, heard = heard)) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithText(words).performTouchInput { click() }
                assertEquals("$step: $words", listOf(expected), heard)
            }
        }
        taps(Step.Overview, "Continue", OnAccount.Delete(OnDeleting.Continue))
        taps(signIn(), "Sign in with GitHub", OnAccount.Delete(OnDeleting.SignIn(SignInWith.GitHub)))
        taps(signIn(code), "Ask for a new code", OnAccount.Delete(OnDeleting.SendAgain))
        taps(signIn(code), "Change it", back)
        taps(Step.Unsure(false), "Check again", OnAccount.Delete(OnDeleting.LookAgain))
        taps(Step.OnlyAdmin, "OK", back)
        taps(asked, "Cancel deletion", OnAccount.CancelDeletion(deletion.id))
        taps(asked, "Done", back)
        taps(Step.Asked(Apple.Offered), "Sign in with Apple", OnAccount.Delete(OnDeleting.SignIn(SignInWith.Apple)))
        val heard = ArrayList<OnAccount>()
        screen(on(Step.Overview, heard = heard)) {
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf<OnAccount>(back), heard)
        }
    }
}
