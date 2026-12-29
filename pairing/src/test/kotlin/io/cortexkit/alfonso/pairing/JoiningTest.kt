@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.pairing

import android.Manifest
import android.app.AppOpsManager
import android.content.pm.PackageManager
import android.os.Looper
import android.os.Process
import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleRegistry
import io.cortexkit.alfonso.bridge.AccountComputers
import io.cortexkit.alfonso.bridge.AccountRow
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.Reason
import io.cortexkit.alfonso.bridge.SignedOut
import io.cortexkit.alfonso.bridge.WhySignedOut
import io.cortexkit.alfonso.bridge.devices.Cancelled
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.bridge.devices.Kind
import io.cortexkit.alfonso.bridge.devices.Line
import io.cortexkit.alfonso.bridge.devices.SignIn
import io.cortexkit.alfonso.bridge.devices.Start
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.Again
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.PairingEnd
import io.cortexkit.alfonso.bridge.join.Phase
import io.cortexkit.alfonso.bridge.join.PhoneClock
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.join.ProxyTrouble
import io.cortexkit.alfonso.bridge.join.Refusal
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.join.SignInWith
import io.cortexkit.alfonso.bridge.join.Stopping
import io.cortexkit.alfonso.bridge.join.Trouble
import io.cortexkit.alfonso.bridge.join.Unfinished
import io.cortexkit.alfonso.bridge.join.Way
import io.cortexkit.alfonso.scan.CameraPermission
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import java.util.concurrent.atomic.AtomicReference
import org.junit.Assert.assertEquals
import org.junit.Test
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/** Each state of the core with its picture, and what comes out of each thing that can be pressed. */
class JoiningTest : ScreenTest() {
    private val ada = Address("ada@harbour.example")
    private val signIn = Page.SignIn(null, null, null, phoneName = "Pixel 9", nameIsEmpty = false)
    private val noComputer = Page.NoComputer(false)
    private val nonePaired = AccountComputers(emptyList(), canConfirm = false)
    private val aComputer = AccountComputers(listOf(AccountRow(ComputerKey("juniper"), ComputerName("Juniper", null), true, null)), canConfirm = true)
    private val deletion = Deletion(CardId(Kind.Deletion, "d1"), now - 86_400_000, SignIn.GitHub, Start(now + 86_400_000, null, false), DeletionStands.Waits, null)

    @Composable
    private fun Joining(
        page: Page, phone: ThisPhone = ThisPhone(NetworkRight.Given), signedOut: SignedOut? = null, lost: Reason? = null, heard: MutableList<Any> = ArrayList(),
        account: AccountComputers? = null, unfinished: List<Unfinished> = emptyList(), actions: NoComputerActions? = null,
    ) = JoiningScreen(page, phone, account, unfinished, signedOut, lost, { heard += it }, { heard += it }, noComputer = actions) { ScanPage(CameraIs.Looking, it) { Spacer(Modifier) } }

    // ---- How they look ----

    @Test
    fun welcome() = looks("01-welcome", Display.all) { Joining(signIn) }

    @Test
    fun signIn() {
        looks("02-sign-in", Display.all) { Joining(signIn.copy(address = ada)) }
        looks("02-sign-in-google") { Joining(signIn.copy(underWay = Way.Google)) }
        looks("02-sign-in-no-passkey", Display.all) { Joining(signIn.copy(trouble = Trouble.NoSuchPasskey)) }
        looks("02-sign-in-refused") { Joining(signIn.copy(trouble = Trouble.Refused(Refusal.Unconfirmed))) }
        val until = now + 26 * 60 * 60_000L
        looks("02-sign-in-asked-before", Display.all) { Joining(signIn.copy(trouble = Trouble.Refused(Refusal.AskedBefore(until)))) }
        looks("02-sign-in-too-many-tries") { Joining(signIn.copy(trouble = Trouble.Refused(Refusal.TooManyTries(now + 9 * 60_000L)))) }
        looks("02-sign-in-too-many-waiting") { Joining(signIn.copy(trouble = Trouble.Refused(Refusal.TooManyWaiting))) }
        looks("02-sign-in-lost") { Joining(signIn, lost = Reason.KeyGone) }
        looks("02-sign-in-removed") { Joining(signIn, signedOut = SignedOut(WhySignedOut.DeviceRemoved, 2, 0, 1, 0, 0, recordings = 0)) }
    }

    @Test
    fun address() {
        val nothing: (Any) -> Unit = {}
        looks("02b-address", Display.all) { SignInPage(signIn.copy(address = ada), null, null, true, {}, nothing, nothing) }
        looks("02b-address-under-way") { SignInPage(signIn.copy(address = ada, underWay = Way.Email), null, null, true, {}, nothing, nothing) }
        looks("02b-address-again") { SignInPage(signIn.copy(address = ada, trouble = Trouble.TooManyTries), null, null, true, {}, nothing, nothing) }
    }

    @Test
    fun emailCode() {
        val page = Page.EmailCode(ada, steady - 1, sending = false, checking = false, trouble = null)
        looks("03-code", Display.all) { Joining(page) }
        looks("03-code-too-early") { Joining(page.copy(sendAgainAt = steady + 42_000)) }
        looks("03-code-wrong") { Joining(page.copy(trouble = Trouble.WrongCode)) }
        looks("03-code-too-many") { Joining(page.copy(trouble = Trouble.TooManyRequests(15))) }
        looks("03-code-checking") { EmailCodePage(page.copy(checking = true), begun = "40719385") {} }
        looks("03-code-sending") { Joining(page.copy(sending = true)) }
    }

    @Test
    fun joining() {
        looks("03b-joining", Display.all) { Joining(Page.Joining(null)) }
        looks("03b-no-connection") { Joining(Page.Joining(Trouble.NoConnection)) }
    }

    @Test
    fun `joining behind a proxy`() = looks("03b-joining-proxy", Display.all) {
        Joining(Page.Joining(Trouble.Proxy(ProxyTrouble.CannotBeUsed)))
    }

    @Test
    fun waiting() {
        val page = Page.WaitingForApproval("4071 9385", now - 60_000, Stopping.No)
        looks("03c-waiting", Display.all) { Joining(page) }
        for (stopping in Stopping.entries - Stopping.No) looks("03c-waiting-${stopping.name.lowercase()}") { Joining(page.copy(stopping = stopping)) }
    }

    @Test
    fun noComputer() {
        val displays = Display.all + listOf(Display.LargeDark, Display.Side, Display.Tablet)
        val actions = NoComputerActions({}, null) {}
        looks("04-no-computer", displays) { Joining(noComputer, account = nonePaired, actions = actions) }
        looks("04-after-all") { Joining(Page.NoComputer(true), actions = actions) }
        looks("04-no-pairing-yet") { Joining(noComputer, account = aComputer, actions = actions) }
        looks("04-deletion-waits", displays) { Joining(noComputer, account = nonePaired, actions = actions.copy(deletion = deletion)) }
        for ((name, value) in listOf(
            "cancelling" to deletion.copy(stands = DeletionStands.BeingCancelled),
            "refused" to deletion.copy(line = Line.Refused),
            "unsure" to deletion.copy(stands = DeletionStands.Unsure),
            "due" to deletion.copy(starts = Start(now, null, true)),
            "cancelled" to deletion.copy(stands = DeletionStands.Cancelled(Cancelled.ByThisPhone)),
        )) looks("04-deletion-$name") { Joining(noComputer, account = nonePaired, actions = actions.copy(deletion = value)) }
    }

    @Test
    fun `settings is named and disappears while scanning`() {
        var taps = 0
        val actions = NoComputerActions({ taps++ }, null) {}
        screen({ Joining(noComputer, account = aComputer, actions = actions) }, Display.Large) {
            val settings = onNodeWithContentDescription("Settings")
            settings.performTouchInput { click() }
            assertEquals(1, taps)
            onNodeWithText("Scan the code").performScrollTo().performTouchInput { click() }
            settings.assertDoesNotExist()
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            settings.assertExists()
        }
    }

    @Test
    fun `the deletion card follows account changes without leaving setup`() {
        var current by mutableStateOf<Deletion?>(null)
        val heard = ArrayList<OnAccount>()
        screen({ Joining(noComputer, account = nonePaired, actions = NoComputerActions({}, current) { heard += it }) }) {
            val cancel = onNodeWithText("Cancel deletion")
            cancel.assertDoesNotExist()
            runOnUiThread { current = deletion }
            onNodeWithText("GitHub").assertExists()
            cancel.performTouchInput { click() }
            assertEquals(listOf(OnAccount.CancelDeletion(deletion.id)), heard)
            runOnUiThread { current = deletion.copy(stands = DeletionStands.BeingCancelled) }
            cancel.assertIsNotEnabled()
            runOnUiThread { current = deletion.copy(stands = DeletionStands.Unsure) }
            onNodeWithText("Check again").performScrollTo().performTouchInput { click() }
            assertEquals(listOf(OnAccount.CancelDeletion(deletion.id), OnAccount.LookAgain), heard)
            runOnUiThread { current = deletion.copy(stands = DeletionStands.Cancelled(Cancelled.ByThisPhone)) }
            onNodeWithText("Deletion cancelled.").assertExists()
            cancel.assertDoesNotExist()
            runOnUiThread { current = null }
            onNodeWithText("Deletion cancelled.").assertDoesNotExist()
            onNodeWithText("Set up your computer").assertExists()
        }
    }

    @Test
    fun adding() {
        looks("05-pair", Display.all) { AddComputer(PHONE, null, emptyList(), {}, {}, {}) { } }
        looks("06-network", Display.all) { AddComputer(ThisPhone(NetworkRight.ToAsk), null, emptyList(), {}, {}, {}, isAgain = true) { } }
        looks("07-scan", Display.all) { ScanPage(CameraIs.Looking, SCANNING) { Spacer(Modifier) } }
        for (camera in CameraIs.entries - CameraIs.Looking) looks("07-scan-${camera.name.lowercase()}") { ScanPage(camera, SCANNING) { Spacer(Modifier) } }
    }

    @Test
    fun turningOffCameraAccessWhileAwayShowsSettingsOnReturn() {
        val app = RuntimeEnvironment.getApplication()
        shadowOf(app).grantPermissions(Manifest.permission.CAMERA)
        shadowOf(app.packageManager).setSystemFeature(PackageManager.FEATURE_CAMERA_ANY, true)
        val ops = shadowOf(app.getSystemService(AppOpsManager::class.java))
        ops.setMode(AppOpsManager.OPSTR_CAMERA, Process.myUid(), app.packageName, AppOpsManager.MODE_ALLOWED)
        screen({ CodeCamera(SCANNING) }) {
            val shown = checkNotNull(activity)
            val checked = AtomicReference<CameraPermission?>(null)
            // The answer is posted to the main thread, which does nothing by itself in such a test.
            fun assertChecked(expected: CameraPermission) {
                waitUntil(timeoutMillis = 5_000) {
                    shadowOf(Looper.getMainLooper()).idle()
                    checked.get() != null
                }
                assertEquals(expected, checked.getAndSet(null))
                waitForIdle()
            }
            waitForIdle()
            runOnUiThread { CameraPermission.look(shown, checked::set) }
            assertChecked(CameraPermission.Given)
            onNodeWithText(app.getString(R.string.open_settings)).assertDoesNotExist()

            runOnUiThread {
                val life = shown.lifecycle as LifecycleRegistry
                life.handleLifecycleEvent(Lifecycle.Event.ON_PAUSE)
                ops.setMode(AppOpsManager.OPSTR_CAMERA, Process.myUid(), app.packageName, AppOpsManager.MODE_IGNORED)
                life.handleLifecycleEvent(Lifecycle.Event.ON_RESUME)
                CameraPermission.look(shown, checked::set)
            }
            assertChecked(CameraPermission.RefusedForGood)
            onNodeWithText(app.getString(R.string.scan_not_allowed)).assertExists()
            onNodeWithText(app.getString(R.string.open_settings)).assertExists()
        }
    }

    @Test
    fun pairing() {
        val page = Page.Pairing("home-pc", provesAgain = false, Phase.GettingReady)
        looks("08-getting-ready", Display.all) { Joining(page) }
        looks("08-looking") { Joining(page.copy(name = null, phase = Phase.LookingAtTheCode)) }
        looks("08-connecting") { Joining(page.copy(phase = Phase.Connecting)) }
        looks("08-connecting-again") { Joining(page.copy(phase = Phase.ConnectingAgain)) }
        looks("09-words", Display.all) { Joining(page.copy(phase = Phase.Words(listOf("harbour", "violet", "ladder", "seven")))) }
        looks("09b-did-it-accept", Display.all) { Joining(page.copy(phase = Phase.DidItAccept)) }
    }

    @Test
    fun ended() {
        looks("09c-not-confirmed", Display.all) { Joining(Page.PairingEnded("home-pc", PairingEnd.NotConfirmed, Again.NewCode)) }
        val others = listOf(
            PairingEnd.NotInAccount, PairingEnd.NotReady, PairingEnd.Declined, PairingEnd.ExpiredBeforeWords(PhoneClock.Right), PairingEnd.ExpiredBeforeWords(PhoneClock.Wrong),
            PairingEnd.ExpiredAfterWords, PairingEnd.DidntFinish, PairingEnd.ComputerOffline, PairingEnd.NoNetworkPath, PairingEnd.LocalNetworkNotAllowed,
            PairingEnd.NotAPairingCode, PairingEnd.NewerVersion, PairingEnd.AlreadyUsed, PairingEnd.SameName,
        )
        for (why in others) {
            val again = when (why) {
                PairingEnd.SameName -> Again.PairItToo
                PairingEnd.NewerVersion -> Again.AfterUpdate
                PairingEnd.NotReady, PairingEnd.ComputerOffline -> Again.ThisCode
                else -> Again.NewCode
            }
            val name = why.toString().substringBefore("(") + if (why == PairingEnd.ExpiredBeforeWords(PhoneClock.Wrong)) "-clock" else ""
            looks("09d-${name.lowercase()}") { Joining(Page.PairingEnded("home-pc", why, again)) }
        }
    }

    @Test
    fun stillSaving() {
        looks("09e-still-saving", Display.all) { Joining(Page.PairingEnded("Studio", PairingEnd.StillSaving, Again.Done)) }
        taps(Page.PairingEnded("Studio", PairingEnd.StillSaving, Again.Done), "Done" to OnJoining.Close)
    }

    @Test
    fun paired() {
        looks("11-paired", Display.all) { Joining(Page.Paired("home-pc", Proof.Accepted)) }
        looks("10-not-confirmed", Display.all) { Joining(Page.Paired("home-pc", Proof.NotAccepted(ProofReason.Unlocked))) }
        for (why in ProofReason.entries - ProofReason.Unlocked) looks("10-${why.name.lowercase()}") { Joining(Page.Paired("home-pc", Proof.NotAccepted(why))) }
    }

    // ---- What a tap does ----

    private fun taps(page: Page, vararg expected: Pair<String, Any>, phone: ThisPhone = PHONE) {
        for ((words, wanted) in expected) {
            val heard = ArrayList<Any>()
            screen({ Joining(page, phone, heard = heard) }) {
                val target = onNodeWithText(words)
                try { target.performScrollTo() } catch (_: AssertionError) { /* It's in the foot, which stays where it is. */ }
                target.performTouchInput { click() }
                waitForIdle()
                assertEquals("$page: $words", listOf(wanted), heard)
            }
        }
    }

    @Test
    fun `each way to sign in`() = taps(
        signIn.copy(address = ada),
        "Sign in with Google" to OnJoining.SignIn(SignInWith.Google), "Sign in with GitHub" to OnJoining.SignIn(SignInWith.GitHub),
        "Use a passkey" to OnJoining.SignIn(SignInWith.Passkey), "Sign in with Apple" to OnJoining.SignIn(SignInWith.Apple),
    )

    @Test
    fun `what CortexKit keeps and its terms can be read before signing in`() = taps(
        signIn.copy(address = ada), "Privacy policy" to ToJoining.Privacy, "Terms" to ToJoining.Terms,
    )

    @Test
    fun `by mail, from the first page to the code and back to the address`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf<Page>(signIn)
        screen({ Joining(page, heard = heard) }) {
            fun tap(words: String) {
                onNodeWithText(words).performTouchInput { click() }
                waitForIdle()
            }
            tap("Get started")
            tap("Sign in with email")
            onNode(hasSetTextAction()).assertIsFocused().performTextInput(" ada@harbour.example")
            waitForIdle()
            tap("Send a code")
            assertEquals(listOf<Any>(OnJoining.SignIn(SignInWith.Email(ada))), heard)
            heard.clear()
            page = Page.EmailCode(ada, steady, sending = false, checking = false, trouble = null)
            waitForIdle()
            tap("Sign in")
            assertEquals("the code isn't whole", emptyList<Any>(), heard)
            onNode(hasSetTextAction()).assertIsFocused().performTextInput("40719385")
            waitForIdle()
            tap("Sign in")
            onNodeWithContentDescription("Send a new code, No email yet?").performTouchInput { click() }
            onNodeWithContentDescription("Change it, Wrong address?").performTouchInput { click() }
            assertEquals(listOf(OnJoining.EnterCode(Secret("40719385")), OnJoining.SendAgain, OnJoining.Close), heard)
            page = signIn.copy(address = ada)
            waitForIdle()
            onNode(hasSetTextAction() and hasText("ada@harbour.example")).assertExists()
        }
    }

    @Test
    fun `no button moves while one is at work or after it has failed`() {
        val buttons = listOf("Sign in with Google", "Sign in with GitHub", "Use a passkey", "Sign in with Apple", "Sign in with email")
        var page by mutableStateOf(signIn.copy(address = ada))
        screen({ Joining(page) }) {
            fun places() = buttons.map { onNodeWithText(it, useUnmergedTree = true).getUnclippedBoundsInRoot() }
            val before = places()
            page = page.copy(underWay = Way.Google)
            waitForIdle()
            assertEquals("while it's at work", before, places())
            page = page.copy(underWay = null, trouble = Trouble.NoConnection)
            waitForIdle()
            assertEquals("after it has failed", before, places())
        }
    }

    @Test
    fun `cancelling a request that fails moves neither its button nor the code`() {
        var page by mutableStateOf(Page.WaitingForApproval("4071 9385", now, Stopping.No))
        screen({ Joining(page) }) {
            fun places() = listOf("Cancel request", "4071 9385").map { onNodeWithText(it, useUnmergedTree = true).getUnclippedBoundsInRoot() }
            val before = places()
            for (stopping in listOf(Stopping.UnderWay, Stopping.Failed)) {
                page = page.copy(stopping = stopping)
                waitForIdle()
                assertEquals("$stopping", before, places())
            }
        }
    }

    @Test
    fun `while the sheet for the address is open, a trouble stands only below its field`() {
        val trouble = signIn.copy(address = ada, trouble = Trouble.TooManyTries)
        var isOpen by mutableStateOf(true)
        screen({ SignInPage(trouble, null, null, isOpen, { isOpen = it }, {}, {}) }) {
            val words = "That was wrong too often, so this code no longer works. Send a new code."
            onAllNodesWithText(words).assertCountEquals(1)
            isOpen = false
            waitForIdle()
            onAllNodesWithText(words).assertCountEquals(1)
        }
    }

    @Test
    fun `whoever has read why they are here again says so by going on`() {
        val heard = ArrayList<Any>()
        screen({ Joining(signIn, lost = Reason.Damaged, heard = heard) }) {
            onNodeWithText("Use a passkey").performScrollTo().performTouchInput { click() }
            assertEquals(listOf(ToJoining.HasRead, OnJoining.SignIn(SignInWith.Passkey)), heard)
        }
    }

    @Test
    fun `whoever was removed gets to the field for their address, and isn't welcomed as somebody new`() {
        var signedOut by mutableStateOf<SignedOut?>(SignedOut(WhySignedOut.DeviceRemoved, 2, 0, 1, 0, 0, recordings = 0))
        screen({
            // As the core does it: after `HasRead` there is no `signedOut` any more, and the page of joining is still the same.
            JoiningScreen(signIn, PHONE, null, emptyList(), signedOut, null, {}, { if (it == ToJoining.HasRead) signedOut = null }) { }
        }) {
            onNodeWithText("Sign in with email").performScrollTo().performTouchInput { click() }
            waitForIdle()
            onNode(hasSetTextAction()).assertExists()
            onNodeWithText("Get started").assertDoesNotExist()
        }
    }

    @Test
    fun `joining explains each proxy trouble without moving the actions`() {
        var trouble by mutableStateOf<Trouble>(Trouble.NoConnection)
        val heard = ArrayList<Any>()
        screen({ Joining(Page.Joining(trouble), heard = heard) }, Display.Small) {
            fun buttons() = listOf("Try again", "Cancel").map { onNodeWithText(it).getUnclippedBoundsInRoot() }
            val before = buttons()
            for ((why, words) in listOf(
                ProxyTrouble.NoAnswer to "The proxy of this phone’s network doesn’t answer",
                ProxyTrouble.Refuses to "The proxy of this phone’s network doesn’t let Alfonso reach your account",
                ProxyTrouble.WantsSignIn to "The proxy of this phone’s network wants a sign-in",
                ProxyTrouble.CannotBeUsed to "The proxy that’s set for this phone’s network can’t be used",
            )) {
                trouble = Trouble.Proxy(why)
                onNodeWithText(words, substring = true).assertExists()
                onNodeWithText("Couldn’t reach your account. Try again.").assertDoesNotExist()
                assertEquals(before, buttons())
            }
            onNodeWithText("Try again").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf(OnJoining.TryAgain, OnJoining.Close), heard)
        }
    }

    @Test
    fun `each button of the other pages`() {
        taps(Page.Joining(Trouble.NoConnection), "Try again" to OnJoining.TryAgain, "Cancel" to OnJoining.Close)
        taps(Page.WaitingForApproval("4071 9385", now, Stopping.No), "Cancel request" to OnJoining.StopWaiting)
        taps(Page.WaitingForApproval("4071 9385", now, Stopping.AlreadyIn), "Sign out" to ToJoining.SignOut)
        taps(noComputer, "Share the link" to ToJoining.ShareLink, "Copy the link" to ToJoining.CopyLink, "Sign out" to ToJoining.SignOut)
        taps(Page.NoComputer(true), "Remove this phone" to ToJoining.SignOut, "Add a computer" to OnJoining.Close)
        val pairing = Page.Pairing("home-pc", false, Phase.DidItAccept)
        taps(pairing, "Yes, it accepted them" to OnJoining.Accepted(true), "No, it didn’t" to OnJoining.Accepted(false))
        for (phase in listOf(Phase.LookingAtTheCode, Phase.Connecting, Phase.GettingReady, Phase.Words(listOf("harbour")))) {
            taps(pairing.copy(phase = phase), "Cancel" to OnJoining.Close)
        }
        taps(Page.Paired("home-pc", Proof.NotKnownYet), "Continue" to OnJoining.Close)
        taps(Page.Paired("home-pc", Proof.NotAccepted(ProofReason.Other)), "Done" to OnJoining.Close, "Sign out" to ToJoining.SignOut)
        taps(Page.PairingEnded("home-pc", PairingEnd.SameName, Again.PairItToo), "Pair it too" to OnJoining.PairItToo, "Not now" to OnJoining.Close)
        taps(Page.PairingEnded(null, PairingEnd.LocalNetworkNotAllowed, Again.NewCode), "Open settings" to ToJoining.Settings)
    }

    @Test
    fun `the question about the network comes once, before the camera or the paste`() {
        val heard = ArrayList<Any>()
        var phone by mutableStateOf(ThisPhone(NetworkRight.ToAsk))
        screen({ Joining(noComputer, phone, heard = heard) }) {
            fun tap(words: String) {
                onNodeWithText(words).performTouchInput { click() }
                waitForIdle()
            }
            tap("Add a computer")
            tap("Scan the code")
            onNodeWithText("Find your computer nearby").assertExists()
            tap("Continue")
            assertEquals(listOf<Any>(ToJoining.AskForNetwork), heard)
            phone = phone.copy(network = NetworkRight.Refused)
            waitForIdle()
            onNodeWithText("Alfonso uses the camera only to read the pairing code.").assertExists()
            tap("Paste the code instead")
            assertEquals(ToJoining.Paste, heard.last())
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            waitForIdle()
            tap("Scan the code")
            onNodeWithText("Alfonso uses the camera only to read the pairing code.").assertExists()
        }
    }

    private companion object {
        val PHONE = ThisPhone(NetworkRight.Given)
        val SCANNING = Scanning({}, {}, {})
    }
}
