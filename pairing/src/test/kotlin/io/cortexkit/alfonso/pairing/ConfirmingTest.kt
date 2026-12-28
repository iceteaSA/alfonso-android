package io.cortexkit.alfonso.pairing

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.AccountComputers
import io.cortexkit.alfonso.bridge.AccountRow
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.join.AccountWays
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.Again
import io.cortexkit.alfonso.bridge.join.ConfirmAgain
import io.cortexkit.alfonso.bridge.join.ConfirmEnd
import io.cortexkit.alfonso.bridge.join.ConfirmPhase
import io.cortexkit.alfonso.bridge.join.LeftOut
import io.cortexkit.alfonso.bridge.join.OfferId
import io.cortexkit.alfonso.bridge.join.OfferRow
import io.cortexkit.alfonso.bridge.join.OfferSheet
import io.cortexkit.alfonso.bridge.join.OfferState
import io.cortexkit.alfonso.bridge.join.OfferStep
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.PairingEnd
import io.cortexkit.alfonso.bridge.join.ProxyTrouble
import io.cortexkit.alfonso.bridge.join.SignInWith
import io.cortexkit.alfonso.bridge.join.Trouble
import io.cortexkit.alfonso.bridge.join.Unfinished
import io.cortexkit.alfonso.bridge.join.Way
import io.cortexkit.alfonso.bridge.join.WhyNotPaired
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The phone's name, the account's computers, pairing by comparing codes, and the offer of several computers. */
@OptIn(ExperimentalTestApi::class)
class ConfirmingTest : ScreenTest() {
    private val signIn = Page.SignIn(null, Address("ada@harbour.example"), null, phoneName = "Pixel 9", nameIsEmpty = false)
    private val none = Page.NoComputer(false)
    private val pc = ComputerKey("pc")
    private val studio = ComputerKey("studio")

    private fun row(key: ComputerKey, name: String, isOnline: Boolean, command: String? = COMMAND) = AccountRow(key, ComputerName(name, null), isOnline, command)
    private val two = AccountComputers(listOf(row(pc, "home-pc", true), row(studio, "studio", false)), canConfirm = true)
    private val alone = AccountComputers(listOf(row(pc, "home-pc", true)), canConfirm = false)

    @Composable
    private fun Joining(page: Page, account: AccountComputers? = null, unfinished: List<Unfinished> = emptyList(), network: NetworkRight = NetworkRight.Given, heard: MutableList<Any> = ArrayList(), trouble: AccountTrouble? = null) =
        JoiningScreen(page, ThisPhone(network), account, unfinished, null, null, { heard += it }, { heard += it }, trouble) { ScanPage(CameraIs.Looking, it) { Spacer(Modifier) } }

    private fun AndroidComposeUiTest<ComponentActivity>.tap(words: String) {
        val target = onNodeWithText(words)
        try { target.performScrollTo() } catch (_: AssertionError) { /* It's in the foot, which stays where it is. */ }
        target.performTouchInput { click() }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.back() {
        // What was typed just now has reached the form.
        waitForIdle()
        runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
    }

    /** Lets the first second pass, in which a page or a sheet that came by itself takes no tap. */
    private fun AndroidComposeUiTest<ComponentActivity>.settles() {
        // First the page hears of what the test has just changed, and only then does its time run.
        waitForIdle()
        mainClock.advanceTimeBy(1_100)
        waitForIdle()
        // The end of a sheet counts as read only when it was drawn.
        draw()
    }

    // ---- The first page ----

    @Test
    fun name() {
        val opens: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {
            onNodeWithContentDescription("Change, This phone: Pixel 9").performTouchInput { click() }
            waitForIdle()
        }
        looks("22-name", Display.all, before = opens) { Joining(signIn) }
        looks("22-name-empty") { Joining(signIn.copy(nameIsEmpty = true)) }
    }

    @Test
    fun `the name goes to the core as it was typed, and closing the field gives up nothing`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf(signIn)
        screen({ Joining(page, heard = heard) }) {
            fun opens() = onNodeWithContentDescription("Change, This phone: Pixel 9").performTouchInput { click() }.also { waitForIdle() }
            opens()
            onNode(hasSetTextAction()).performTextReplacement("  ")
            tap("Done")
            assertEquals("nothing to read", emptyList<Any>(), heard)
            onNode(hasSetTextAction()).performTextReplacement(" Mila | work ")
            tap("Done")
            assertEquals(listOf<Any>(OnJoining.Rename(" Mila | work ")), heard)
            onAllNodesWithText("Device name").fetchSemanticsNodes().let { assertTrue("the sheet is closed", it.isEmpty()) }
            // The core has found nothing in it that can be read.
            heard.clear()
            page = signIn.copy(nameIsEmpty = true)
            waitForIdle()
            onNodeWithText("Type a name.").assertExists()
            back()
            assertEquals(listOf<Any>(OnJoining.Close), heard)
        }
    }

    @Test
    fun `closing a change to the phone name asks before it is lost`() {
        val heard = ArrayList<Any>()
        screen({ Joining(signIn, heard = heard) }) {
            fun opens() {
                onNodeWithContentDescription("Change, This phone: Pixel 9").performTouchInput { click() }
                settles()
            }
            opens()
            back()
            onNodeWithText("Discard your changes?").assertDoesNotExist()
            opens()
            onNode(hasSetTextAction()).performTextReplacement("Mila’s phone")
            back()
            tap("Keep editing")
            onNodeWithText("Mila’s phone").assertExists()
            back()
            tap("Discard")
            settles()
            onNodeWithText("Device name").assertDoesNotExist()
            assertEquals(emptyList<Any>(), heard)
        }
    }

    private fun hasAccount(vararg ways: Way) = signIn.copy(trouble = Trouble.AddressHasAccount(AccountWays(ways.toList())))

    @Test
    fun `an address with an account`() {
        looks("23-has-account-one", Display.all) { Joining(hasAccount(Way.GitHub)) }
        looks("23-has-account-two") { Joining(hasAccount(Way.GitHub, Way.Email)) }
        looks("23-has-account-none") { Joining(hasAccount()) }
    }

    @Test
    fun `the link for a second account keeps the margin of the page with the largest letters`() = screen({ Joining(hasAccount(Way.GitHub)) }, Display.Large) {
        val link = onNodeWithText("Open a second account anyway").performScrollTo().fetchSemanticsNode().boundsInRoot
        assertTrue("it begins at ${link.left}", link.left >= 16 * Display.PIXELS)
    }

    @Test
    fun `only the known way is offered, a second account by a link, and all ways after going back`() {
        val heard = ArrayList<Any>()
        screen({ Joining(hasAccount(Way.GitHub), heard = heard) }) {
            assertTrue(onAllNodesWithText("Sign in with Google").fetchSemanticsNodes().isEmpty())
            tap("Sign in with GitHub")
            tap("Open a second account anyway")
            assertEquals(listOf(OnJoining.SignIn(SignInWith.GitHub), OnJoining.SecondAccount), heard)
            back()
            onNodeWithText("Sign in with Google").assertExists()
            assertTrue(onAllNodesWithText("Open a second account anyway").fetchSemanticsNodes().isEmpty())
        }
    }

    // ---- The computers ----

    private val lost = listOf(Unfinished(pc, "home-pc"))

    @Test
    fun computers() {
        looks("24-computers", Display.all) { Joining(none, two) }
        looks("24-computers-one", Display.all) { Joining(none, alone) }
        looks("24-computers-none", Display.all) { Joining(none, AccountComputers(emptyList(), false)) }
        looks("24-computers-one-can-confirm") { Joining(none, alone.copy(canConfirm = true)) }
        looks("24-unfinished", Display.all) { Joining(none, two, lost) }
        looks("24-unfinished-only") { Joining(none, AccountComputers(emptyList(), false), lost) }
        looks("24-computers-later") { AddComputer(ThisPhone(NetworkRight.Given), two, emptyList(), {}, {}, {}) {} }
    }

    @Test
    fun `where the network lets the phone out to nobody`() {
        val proxy = AccountTrouble.Proxy(ProxyTrouble.Refuses)
        looks("24-computers-proxy", Display.all) { Joining(none, two, trouble = proxy) }
        looks("24-computers-none-proxy", Display.all) { Joining(none, trouble = proxy) }
        looks("24-ended-proxy", Display.all) { Joining(Page.PairingEnded("home-pc", PairingEnd.NoNetworkPath, Again.NewCode), trouble = proxy) }
        looks("27-noconnection-proxy") { Joining(ended(ConfirmEnd.NoConnection), trouble = proxy) }
        // Whoever has said no was reached.
        screen({ Joining(Page.PairingEnded("home-pc", PairingEnd.Declined, Again.NewCode), trouble = proxy) }) {
            onAllNodesWithText("The proxy of this phone’s network", substring = true).assertCountEquals(0)
        }
    }

    @Test
    fun `first the other computer, then continue`() {
        val tapsPc: AndroidComposeUiTest<ComponentActivity>.() -> Unit = { tap("home-pc") }
        looks("25-first", Display.all, before = tapsPc) { Joining(none, two) }
        looks("25-first-no-command", before = tapsPc) { Joining(none, two.copy(rows = two.rows.map { it.copy(command = null) })) }

        val heard = ArrayList<Any>()
        screen({ Joining(none, two, heard = heard) }) {
            tap("home-pc")
            tap("Copy the command")
            tap("Continue")
            assertEquals(listOf(ToJoining.CopyCommand(COMMAND), OnJoining.Confirm(pc)), heard)
        }
    }

    @Test
    fun `with one computer nobody can confirm it, so its row does nothing`() {
        val heard = ArrayList<Any>()
        screen({ Joining(none, alone, heard = heard) }) {
            onNodeWithText("home-pc").performScrollTo().performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Pair home-pc").assertExists()
            assertEquals(emptyList<Any>(), heard)
        }
    }

    @Test
    fun `the question about the network comes when a computer is chosen, and its page is gone with the computer`() {
        val heard = ArrayList<Any>()
        var network by mutableStateOf(NetworkRight.ToAsk)
        var account by mutableStateOf(two)
        screen({ Joining(none, account, network = network, heard = heard) }) {
            tap("home-pc")
            onNodeWithText("Find your computer nearby").assertExists()
            network = NetworkRight.Refused
            waitForIdle()
            onNodeWithText("Confirm on another computer").assertExists()
            account = two.copy(rows = two.rows.drop(1))
            waitForIdle()
            onNodeWithText("Scan the code").assertExists()
        }
    }

    @Test
    fun `a pairing without an answer can be checked`() {
        val heard = ArrayList<Any>()
        screen({ Joining(none, two, lost, heard = heard) }) {
            onNodeWithContentDescription("Check again, A pairing with home-pc didn’t finish").performTouchInput { click() }
            assertEquals(listOf<Any>(OnJoining.LookAgain(pc)), heard)
        }
    }

    // ---- Comparing ----

    private fun confirming(phase: ConfirmPhase) = Page.Confirming(pc, "home-pc", phase)
    private val compare = ConfirmPhase.Compare("012 345", "studio")

    @Test
    fun confirming() {
        looks("26-compare", Display.all) { Joining(confirming(compare)) }
        looks("26-connecting") { Joining(confirming(ConfirmPhase.Connecting)) }
        looks("26-getting-ready") { Joining(confirming(ConfirmPhase.GettingReady)) }
        looks("26-waiting", Display.all) { Joining(confirming(ConfirmPhase.Waiting("studio"))) }
    }

    @Test
    fun `a code that has just come takes no tap, and then the tap names the code that stood there`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf<Page>(confirming(ConfirmPhase.GettingReady))
        screen({ Joining(page, heard = heard) }) {
            mainClock.autoAdvance = false
            page = confirming(compare)
            // As soon as it's there.
            for (frame in 0..60) if (onAllNodesWithText("The codes match").fetchSemanticsNodes().isEmpty()) mainClock.advanceTimeByFrame()
            onNodeWithText("The codes match").performTouchInput { click() }
            mainClock.advanceTimeBy(200)
            assertEquals("nobody can have compared it", emptyList<Any>(), heard)
            mainClock.advanceTimeBy(1_100)
            mainClock.autoAdvance = true
            tap("The codes match")
            tap("The codes don’t match")
            assertEquals(listOf<Any>(OnJoining.Compared("012 345", true), OnJoining.Compared("012 345", false)), heard)
        }
    }

    @Test
    fun `nothing else than the button says that the codes match, and the screen stays on`() {
        for (phase in listOf(ConfirmPhase.Connecting, ConfirmPhase.GettingReady, compare, ConfirmPhase.Waiting("studio"))) {
            val heard = ArrayList<Any>()
            var page by mutableStateOf<Page>(confirming(phase))
            screen({ Joining(page, two, heard = heard) }) {
                settles()
                assertTrue("$phase: touches through another window", activity!!.window.decorView.filterTouchesWhenObscured)
                assertTrue("$phase: the screen", keepsOn(activity!!.window.decorView))
                back()
                assertEquals(listOf<Any>(OnJoining.Stop), heard)
                if (phase != compare) tap("Cancel").also { assertEquals(listOf<Any>(OnJoining.Stop, OnJoining.Stop), heard) }
                page = none
                waitForIdle()
                assertFalse("afterwards it may go dark", keepsOn(activity!!.window.decorView))
                assertFalse(activity!!.window.decorView.filterTouchesWhenObscured)
            }
        }
    }

    private fun keepsOn(view: android.view.View): Boolean =
        view.keepScreenOn || (view as? android.view.ViewGroup)?.let { group -> (0 until group.childCount).any { keepsOn(group.getChildAt(it)) } } == true

    @Test
    fun `TalkBack reads the digits one by one`() = screen({ Joining(confirming(compare)) }) {
        onNodeWithContentDescription("0 1 2, 3 4 5").assertExists()
    }

    // ---- Its ends ----

    private fun again(why: ConfirmEnd) = when (why) {
        ConfirmEnd.DidntMatch, ConfirmEnd.PhonesNotAccepted, ConfirmEnd.Refused, ConfirmEnd.NothingLeft -> ConfirmAgain.Back
        ConfirmEnd.Stopped, ConfirmEnd.NoAnswer -> ConfirmAgain.CheckAgain
        ConfirmEnd.Cancelled, ConfirmEnd.NotAdded, ConfirmEnd.NoConnection, ConfirmEnd.NotSaved, ConfirmEnd.Failed -> ConfirmAgain.TryAgain
    }

    private fun ended(why: ConfirmEnd) = Page.ConfirmingEnded(pc, "home-pc", "studio", why, again(why), isChecking = false, trouble = null)

    @Test
    fun ends() {
        looks("27-noanswer", Display.all) { Joining(ended(ConfirmEnd.NoAnswer)) }
        looks("27-noanswer-checking") { Joining(ended(ConfirmEnd.NoAnswer).copy(isChecking = true)) }
        for (why in ConfirmEnd.entries - ConfirmEnd.NoAnswer) looks("27-${why.name.lowercase()}") { Joining(ended(why)) }
    }

    @Test
    fun `each button of an end`() {
        for (why in ConfirmEnd.entries) {
            val heard = ArrayList<Any>()
            screen({ Joining(ended(why), heard = heard) }) {
                val wanted: OnJoining = when (again(why)) {
                    ConfirmAgain.Back -> OnJoining.Close.also { tap("Back") }
                    ConfirmAgain.TryAgain -> OnJoining.Confirm(pc).also { tap("Try again") }
                    ConfirmAgain.CheckAgain -> OnJoining.LookAgain(pc).also { tap("Check again") }
                }
                assertEquals("$why", listOf<Any>(wanted), heard)
            }
        }
    }

    // ---- Several computers ----

    private fun offer(step: OfferStep, vararg states: OfferState, leftOut: List<LeftOut> = emptyList()) = OfferSheet(
        OfferId(7), "studio", step, states.mapIndexed { at, state -> OfferRow(ComputerKey("k$at"), NAMES[at % NAMES.size] + if (at < NAMES.size) "" else "-$at", state, trouble = null) }, leftOut,
    )

    private val waiting = OfferState.Waiting
    private val asks = offer(OfferStep.Asks, waiting, waiting)
    private fun not(why: WhyNotPaired) = OfferState.NotPaired(why)
    private val attic = LeftOut("attic", "1a2b3c4d")

    @Test
    fun offers() {
        fun one(name: String, offer: OfferSheet, on: List<Display> = listOf(Display.Light)) = looks("28-offer$name", on, { settles() }) {
            Joining(none, two)
            OfferOver(offer) {}
        }
        one("", asks, Display.all)
        one("-one", offer(OfferStep.Asks, waiting))
        one("-left-out", asks.copy(leftOut = listOf(attic, LeftOut(null, "9f8e7d6c"))))
        one("-many", offer(OfferStep.Asks, *Array(14) { waiting }))
        one("-pairs", offer(OfferStep.Pairs, OfferState.Paired, OfferState.Pairing, waiting))
        one("-all", offer(OfferStep.Over(2), OfferState.Paired, OfferState.Paired))
        one("-some", offer(OfferStep.Over(1), OfferState.Paired, not(WhyNotPaired.NotReached)), Display.all)
        one("-intercepted", offer(OfferStep.Over(1), OfferState.Paired, not(WhyNotPaired.Intercepted)), Display.all)
        one("-no-answer", offer(OfferStep.Over(1), OfferState.Paired, OfferState.NoAnswer))
        val others = listOf(
            WhyNotPaired.NotAllowed, WhyNotPaired.PhonesNotAccepted, WhyNotPaired.RanOutOfTime, WhyNotPaired.NotInAccount, WhyNotPaired.PairedAlready,
            WhyNotPaired.Failed,
        )
        one("-reasons-1", offer(OfferStep.Over(0), *others.take(3).map(::not).toTypedArray()))
        one("-reasons-2", offer(OfferStep.Over(0), *others.drop(3).map(::not).toTypedArray()))
        one("-ended", offer(OfferStep.Ended, waiting, waiting))
        one("-nothing", offer(OfferStep.NothingToPair, leftOut = listOf(attic)))
    }

    @Test
    fun `an offer that has just risen takes no tap, and the yes names those that stood there`() {
        val heard = ArrayList<Any>()
        screen({ OfferOver(asks) { heard += it } }) {
            settles()
            tap("Pair with 2 computers")
            assertEquals(listOf<Any>(OnJoining.AcceptOffer(OfferId(7), asks.computers.map { it.computer })), heard)
        }
        heard.clear()
        var isThere by mutableStateOf(false)
        screen({ if (isThere) OfferOver(asks) { heard += it } }) {
            mainClock.autoAdvance = false
            isThere = true
            waitForIdle()
            mainClock.advanceTimeBy(600)
            for (words in listOf("Pair with 2 computers", "Not now")) onNodeWithText(words).performTouchInput { click() }
            mainClock.advanceTimeBy(100)
            assertEquals("nobody can have read it", emptyList<Any>(), heard)
            mainClock.advanceTimeBy(1_000)
            mainClock.autoAdvance = true
            tap("Not now")
            assertEquals(listOf<Any>(OnJoining.CloseOffer(OfferId(7))), heard)
        }
    }

    @Test
    fun `a longer list has to be seen to its end, and a changed one anew`() {
        val heard = ArrayList<Any>()
        var many by mutableStateOf(offer(OfferStep.Asks, *Array(14) { waiting }))
        screen({ OfferOver(many) { heard += it } }) {
            settles()
            assertTrue(onAllNodesWithText("Pair with 14 computers").fetchSemanticsNodes().isEmpty())
            repeat(8) { if (onAllNodesWithText("Scroll down to pair").fetchSemanticsNodes().isNotEmpty()) tap("Scroll down to pair").also { draw() } }
            onNodeWithText("Pair with 14 computers").assertExists()
            many = many.copy(computers = many.computers.dropLast(1))
            settles()
            assertTrue("another list", onAllNodesWithText("Pair with 13 computers").fetchSemanticsNodes().isEmpty())
            assertEquals(emptyList<Any>(), heard)
        }
    }

    @Test
    fun `nothing closes it while it pairs, and Done closes it afterwards`() {
        val heard = ArrayList<Any>()
        var now by mutableStateOf(offer(OfferStep.Pairs, OfferState.Pairing))
        screen({ OfferOver(now) { heard += it } }) {
            settles()
            back()
            assertEquals(emptyList<Any>(), heard)
            now = offer(OfferStep.Over(1), OfferState.Paired)
            waitForIdle()
            tap("Done")
            assertEquals(listOf<Any>(OnJoining.CloseOffer(OfferId(7))), heard)
        }
    }

    private companion object {
        const val COMMAND = "ck callosum remote-pair add 7f3a19c2d4e8b06155aa90cf31e27d84 0b9d6e21f7c348a5921d3ce04f8ab716"
        val NAMES = listOf("home-pc", "workshop", "attic", "greenhouse", "library")
    }
}
