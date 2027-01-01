@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.pairing

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.Beginning
import io.cortexkit.alfonso.bridge.Closed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Leaves
import io.cortexkit.alfonso.bridge.LeavingFacts
import io.cortexkit.alfonso.bridge.LeavingStep
import io.cortexkit.alfonso.bridge.LostAnswer
import io.cortexkit.alfonso.bridge.LostChange
import io.cortexkit.alfonso.bridge.LostDraft
import io.cortexkit.alfonso.bridge.LostMessage
import io.cortexkit.alfonso.bridge.LostNotes
import io.cortexkit.alfonso.bridge.LostPost
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.SignedOut
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.WhySignedOut
import io.cortexkit.alfonso.bridge.WouldBeLost
import io.cortexkit.alfonso.bridge.changes.Kind
import io.cortexkit.alfonso.bridge.devices.Approvals
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.devices.SetUpLine
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

/** Signing out and removing a computer, the two questions after the first Fonso, and what stands in place of all pages. */
class LeavingTest : ScreenTest() {
    private val studio = ComputerKey("studio-key")
    private val moss = FonsoId("moss")
    private val nothing = WouldBeLost(emptyList(), emptyList(), emptyList(), 0, emptyList(), emptyList(), emptyList(), 0)
    private val order = nothing.copy(messages = listOf(LostMessage(studio, moss, Beginning("The wider sign is fine. Please order it."), 0, mayHaveArrived = false)))
    private val computer = LeavingFacts(Leaves.Computer(studio), order, LeavingStep.Asks, anyway = null)
    private val phone = LeavingFacts(Leaves.Phone, nothing.copy(approvals = 2), LeavingStep.Reviewed(1, false), anyway = null)

    private fun sheet(leaving: LeavingFacts, heard: MutableList<Any> = ArrayList()): @androidx.compose.runtime.Composable () -> Unit = {
        StageScreen(Stage.Ready, false, {}, {})
        LeavingSheet(leaving, { ComputerName("studio", null) }, { if (it == moss) "Moss" else null }, { heard += it })
    }

    @Test
    fun computer() {
        looks("20-remove-computer", Display.all, content = sheet(computer))
        looks("20-remove-computer-under-way", content = sheet(computer.copy(step = LeavingStep.UnderWay)))
        looks("20-remove-computer-refused", content = sheet(computer.copy(step = LeavingStep.Refused("no"))))
    }

    @Test
    fun lastApprover() {
        val warning = "After this, none of your devices can approve a new one."
        val warned = phone.copy(step = LeavingStep.Reviewed(2, true))
        looks("21-last-approver", Display.all, content = sheet(warned))
        looks("21-last-approver-much", Display.all, content = sheet(warned.copy(lost = much)))
        for (page in listOf(phone, computer, phone.copy(step = LeavingStep.Checking), phone.copy(step = LeavingStep.NotConfirmed, anyway = 4))) {
            screen(sheet(page)) { onNodeWithText(warning).assertDoesNotExist() }
        }
        val heard = ArrayList<Any>()
        screen(sheet(warned, heard)) {
            mainClock.advanceTimeBy(1_000)
            val notice = onNodeWithText(warning, useUnmergedTree = true).assertIsDisplayed().getUnclippedBoundsInRoot()
            val remove = onNodeWithText("Remove this phone", useUnmergedTree = true).assertIsDisplayed()
            check(notice.bottom < remove.getUnclippedBoundsInRoot().top)
            remove.performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(OnLeaving.Yes), heard)
        }
    }

    @Test
    fun lastApproverChecking() {
        val heard = ArrayList<Any>()
        screen(sheet(phone.copy(step = LeavingStep.Checking), heard)) {
            onNodeWithText("Remove this phone").assertIsNotEnabled().performTouchInput { click() }
            waitForIdle()
            assertEquals(emptyList<Any>(), heard)
            onNodeWithText("Keep it").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(OnLeaving.Keep), heard)
        }
    }

    @Test
    fun lastApproverStaysVisibleWhileReadingLosses() {
        val many = nothing.copy(messages = List(30) { LostMessage(studio, moss, Beginning("Number ${it + 1}"), 0, mayHaveArrived = false) })
        for (display in listOf(Display.Large, Display.Small)) {
            screen(sheet(phone.copy(step = LeavingStep.Reviewed(2, true), lost = many)), display) {
                fun places() = listOf("After this, none of your devices can approve a new one.", "Remove this phone", "Keep it")
                    .map { onNodeWithText(it).assertIsDisplayed().getUnclippedBoundsInRoot() }
                val before = places()
                // The list scrolls inside the sheet. Scrolling only its nearest parent can leave the
                // last message behind the footer, so use swipes that also move the surrounding sheet.
                val list = onNode(hasScrollAction() and hasAnyDescendant(hasText("To Moss: Number 30")) and !hasAnyDescendant(hasScrollAction()))
                repeat(12) {
                    list.performTouchInput { swipeUp(durationMillis = 100) }
                    waitForIdle()
                }
                val last = onNodeWithText("To Moss: Number 30").assertIsDisplayed()
                assertEquals("$display: the full final row is reachable", last.getUnclippedBoundsInRoot(), last.getBoundsInRoot())
                assertEquals("$display: the warning stays with the buttons", before, places())
            }
        }
    }

    @Test
    fun lastApproverChangesDuringPress() {
        var current by mutableStateOf(phone)
        val heard = ArrayList<Any>()
        screen({ sheet(current, heard)() }) {
            mainClock.advanceTimeBy(1_000)
            for (review in listOf(LeavingStep.Reviewed(2, true), LeavingStep.Reviewed(3, true))) {
                onNodeWithText("Remove this phone").performTouchInput { down(center) }
                current = phone.copy(step = review)
                waitForIdle()
                onNodeWithText("Remove this phone").performTouchInput { up() }
                waitForIdle()
                assertEquals(emptyList<Any>(), heard)
            }
            onNodeWithText("Remove this phone").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(OnLeaving.Yes), heard)
        }
    }

    @Test
    fun phone() {
        looks("21-remove-phone", Display.all, content = sheet(phone))
        looks("21-remove-phone-under-way", content = sheet(phone.copy(step = LeavingStep.UnderWay)))
        looks("21-remove-phone-not-confirmed", Display.all, content = sheet(phone.copy(step = LeavingStep.NotConfirmed, anyway = 4)))
    }

    private val much = nothing.copy(
        posts = listOf(LostPost(studio, RoomId("harbour"), Beginning("The crane comes on Monday."), mayHaveArrived = false)),
        messages = listOf(LostMessage(studio, moss, Beginning("The bridge is closed until Friday, so please take the road along the river."), 1, mayHaveArrived = false), LostMessage(null, FonsoId("gone"), Beginning(""), 2, mayHaveArrived = false)),
        drafts = listOf(LostDraft(studio, Field.Fonso(moss), Beginning("Please book the hall for the 9th."), 0)),
        notes = listOf(LostNotes(studio, null, moss, drafts = Count(3, 0, 0), onTheirWay = Count(1, 0, 0))),
        answers = listOf(LostAnswer(studio, QuestionId("q"))), recordings = 1, approvals = 2,
        changes = listOf(Kind.Answer, Kind.CreateRoom, Kind.CreateRoom).map { LostChange(studio, it) },
    )

    @Test
    fun `what is lost and what is on its way`() {
        looks("21-remove-phone-much", Display.all, content = sheet(LeavingFacts(Leaves.Phone, much, LeavingStep.Asks, anyway = null)))
        looks("20-remove-computer-much", content = sheet(computer.copy(lost = much)))
        val many = nothing.copy(messages = List(30) { LostMessage(studio, moss, Beginning("Number ${it + 1}"), 0, mayHaveArrived = false) })
        looks("21-remove-phone-many", Display.all, content = sheet(LeavingFacts(Leaves.Phone, many, LeavingStep.Asks, anyway = null)))
        screen(sheet(LeavingFacts(Leaves.Phone, many, LeavingStep.Asks, anyway = null))) {
            fun places() = listOf("Remove this phone from your account?", "Remove this phone").map { onNodeWithText(it, useUnmergedTree = true).getUnclippedBoundsInRoot() }
            val before = places()
            onNodeWithText("To Moss: Number 30").performScrollTo().assertIsDisplayed()
            assertEquals("the title and the button stay", before, places())
        }
    }

    @Test
    fun `the first page after the phone was removed`() {
        val page = Page.SignIn(null, null, null, phoneName = "Pixel 9", nameIsEmpty = false)
        val removed = SignedOut(WhySignedOut.DeviceRemoved, posts = 2, changes = 1, answers = 1, drafts = 1, notes = 3, recordings = 0)
        looks("02-sign-in-removed-much", Display.all) { SignInPage(page, removed, null, false, {}, {}, {}) }
        val byPerson = removed.copy(why = WhySignedOut.ByThePerson, changes = 0, notes = 0, drafts = 0, recordings = 1)
        looks("02-removed-by-person") { SignInPage(page, byPerson, null, false, {}, {}, {}) }
        val everything = removed.copy(posts = 1, changes = 2, notes = 1, recordings = 2)
        looks("02-sign-in-removed-everything", Display.all) { SignInPage(page, everything, null, false, {}, {}, {}) }
        // Nothing that may have arrived is called lost.
        looks("02-sign-in-removed-not-known") { SignInPage(page, SignedOut(WhySignedOut.DeviceRemoved, 0, 2, 0, 0, 0, recordings = 0), null, false, {}, {}, {}) }
        looks("02-sign-in-removed-still-listed") { SignInPage(page, SignedOut(WhySignedOut.StillListed, 0, 0, 0, 0, 0, recordings = 0), null, false, {}, {}, {}) }
    }

    private val approvals = Approvals(Key.ToSetUp, false, null)

    @Test
    fun afterwards() {
        looks("12-notifications", Display.all) { NotificationsScreen({}, {}) }
        looks("13-approvals", Display.all) { ApprovalsScreen(approvals, Checks.With(Means.Fingerprint), {}, {}, {}) }
        looks("13-approvals-face") { ApprovalsScreen(approvals.copy(isSettingUp = true), Checks.With(Means.Face), {}, {}, {}) }
        looks("13-approvals-again") { ApprovalsScreen(approvals.copy(line = SetUpLine.MayNotHaveFinished), Checks.With(Means.ScreenLock), {}, {}, {}) }
        looks("13-approvals-no-lock") { ApprovalsScreen(approvals.copy(key = Key.NoScreenLock), Checks.With(Means.ScreenLock), {}, {}, {}) }
        looks("14-approvals-no-finger", Display.all) { ApprovalsScreen(approvals, Checks.NoFinger, {}, {}, {}) }
    }

    @Test
    fun android10BiometricsPictures() {
        looks("308-approvals-no-finger", Display.all) {
            ApprovalsScreen(approvals.copy(key = Key.NoFinger), Checks.NoFinger, {}, {}, {})
        }
        looks("309-approvals-no-sensor", Display.all) {
            ApprovalsScreen(approvals.copy(key = Key.NoSensor), Checks.NoFinger, {}, {}, {})
        }
    }

    @Test
    fun android10BiometricsActions() {
        val heard = ArrayList<String>()
        screen({ ApprovalsScreen(approvals.copy(key = Key.NoFinger), Checks.NoFinger, {}, { heard += "settings" }, { heard += "later" }) }) {
            onNodeWithText("Approve with your fingerprint").assertExists()
            onNodeWithText("your screen lock alone", substring = true).assertExists()
            onNodeWithText("Open settings").performTouchInput { click() }
            onNodeWithText("Later").performTouchInput { click() }
        }
        screen({ ApprovalsScreen(approvals.copy(key = Key.NoSensor), Checks.NoFinger, {}, { heard += "settings" }, { heard += "later" }) }) {
            onNodeWithText("This phone can’t verify it’s you").assertExists()
            onNodeWithText("Open settings").assertDoesNotExist()
            onNodeWithText("Later").assertDoesNotExist()
            onNodeWithText("OK").performTouchInput { click() }
        }
        assertEquals(listOf("settings", "later", "later"), heard)
    }

    @Test
    fun stages() {
        looks("00-starting") { StageScreen(Stage.Starting, false, {}, {}) }
        looks("00-starting-restart") { StageScreen(Stage.Starting, true, {}, {}) }
        looks("00-cant-open", Display.all) { StageScreen(Stage.CantOpen(Closed.Full, leaves = null), false, {}, {}) }
        looks("15b-not-confirmed", Display.all) { NotConfirmedScreen(Proof.NotAccepted(ProofReason.Unlocked), ComputerName("home-pc", null)) {} }
    }

    @Test
    fun `a phone that was removed can retry emptying its store`() = looks("00-removed-try-again", Display.all) {
        StageScreen(Stage.CantOpen(Closed.Full, WhySignedOut.ByThePerson), false, {}, {})
    }

    @Test
    fun `what was lost is shown only once the store has been emptied`() {
        val page = Page.SignIn(null, null, null, phoneName = "Pixel 9", nameIsEmpty = false)
        val signedOut = SignedOut(WhySignedOut.ByThePerson, posts = 0, changes = 2, answers = 0, drafts = 0, notes = 1, recordings = 0)
        var stage by mutableStateOf<Stage>(Stage.CantOpen(Closed.Full, signedOut.why))
        var tries = 0
        screen({
            if (stage == Stage.SignedOut) SignInPage(page, signedOut, null, false, {}, {}, {})
            else StageScreen(stage, false, { tries++ }, {})
        }) {
            onNodeWithText("This phone was removed from your account.").assertIsDisplayed()
            onNodeWithText("Alfonso can’t open", substring = true).assertDoesNotExist()
            onNodeWithText("Not sent, and now lost", substring = true).assertDoesNotExist()
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(1, tries)

            stage = Stage.SignedOut
            onNodeWithText("Not sent, and now lost: 1 note.", substring = true).assertIsDisplayed()
            onNodeWithText("It isn’t known whether 2 other things you asked for were done.", substring = true).assertIsDisplayed()
        }
    }

    @Test
    fun `restart stands below a page, and the page keeps what was typed`() {
        val page = Page.EmailCode(Address("ada@harbour.example"), steady, sending = false, checking = false, trouble = null)
        looks("00-page-restart", Display.all) { WithRestart(true, {}) { EmailCodePage(page) {} } }
        var isOffered by mutableStateOf(false)
        val heard = ArrayList<String>()
        screen({ WithRestart(isOffered, { heard += "restart" }) { EmailCodePage(page) {} } }) {
            onNode(hasSetTextAction()).performTextInput("4071")
            isOffered = true
            waitForIdle()
            onNode(hasSetTextAction() and hasText("4071")).assertExists()
            onNodeWithText("Restart").performTouchInput { click() }
            assertEquals(listOf("restart"), heard)
        }
    }

    @Test
    fun `an app that is too old says so above its pages, and in their place when no computer is there`() {
        val page = Page.EmailCode(Address("ada@harbour.example"), steady, sending = false, checking = false, trouble = null)
        looks("00-too-old", Display.all) { WithTooOld(true, goesOn = true, {}) { EmailCodePage(page) {} } }
        looks("00-too-old-page", Display.all, before = { mainClock.advanceTimeBy(11_000) }) { WithTooOld(true, goesOn = false, {}) { EmailCodePage(page) {} } }
        var isTooOld by mutableStateOf(false)
        var goesOn by mutableStateOf(true)
        val heard = ArrayList<String>()
        val sentence = "This version of Alfonso is too old. Please update it."
        screen({ WithTooOld(isTooOld, goesOn, { heard += "update" }) { EmailCodePage(page) {} } }) {
            onNodeWithText(sentence).assertDoesNotExist()
            onNode(hasSetTextAction()).performTextInput("4071")
            isTooOld = true
            mainClock.advanceTimeBy(60_000)
            onNodeWithText(sentence).assertExists()
            onNodeWithText("Update").performTouchInput { click() }
            assertEquals(listOf("update"), heard)
            // The computer goes away. For a few seconds nobody can say whether it stays away.
            goesOn = false
            mainClock.advanceTimeBy(9_000)
            onNodeWithText("Everything on this phone stays as it is.").assertDoesNotExist()
            mainClock.advanceTimeBy(2_000)
            onNodeWithText("Everything on this phone stays as it is.").assertExists()
            goesOn = true
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Everything on this phone stays as it is.").assertDoesNotExist()
            onNode(hasSetTextAction() and hasText("4071")).assertExists()
        }
    }

    @Test
    fun `each button of leaving`() {
        fun taps(leaving: LeavingFacts, vararg expected: Pair<String, OnLeaving>) {
            for ((words, wanted) in expected) {
                val heard = ArrayList<Any>()
                screen(sheet(leaving, heard)) {
                    mainClock.advanceTimeBy(1_000)
                    onNodeWithText(words).performTouchInput { click() }
                    waitForIdle()
                    assertEquals("${leaving.step}: $words", listOf(wanted), heard)
                }
            }
        }
        taps(computer, "Remove from this phone" to OnLeaving.Yes, "Keep it" to OnLeaving.Keep)
        taps(phone, "Remove this phone" to OnLeaving.Yes, "Keep it" to OnLeaving.Keep)
        val open = phone.copy(step = LeavingStep.NotConfirmed, anyway = 4)
        // While the phone looks at the losses again, there's no offer, and a press may not go out for an older one.
        val between = ArrayList<Any>()
        screen(sheet(open.copy(anyway = null), between)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Sign out anyway").performTouchInput { click() }
            waitForIdle()
            assertEquals(emptyList<Any>(), between)
        }
        taps(open, "Try again" to OnLeaving.Yes, "Sign out anyway" to OnLeaving.Anyway(4), "Keep it" to OnLeaving.Keep)
    }

    @Test
    fun `each button of the questions afterwards`() {
        val heard = ArrayList<Any>()
        screen({ ApprovalsScreen(approvals, Checks.With(Means.Fingerprint), { heard += it }, { heard += "settings" }, { heard += "later" }) }) {
            onNodeWithText("Set up approvals").performTouchInput { click() }
            onNodeWithText("Later").performTouchInput { click() }
            assertEquals(listOf(OnAccount.SetUp, "later"), heard)
        }
        screen({ StageScreen(Stage.CantOpen(Closed.Keys, leaves = null), true, { heard += "again" }, { heard += "restart" }) }) {
            onNodeWithText("Try again").performTouchInput { click() }
            onNodeWithText("Restart").performTouchInput { click() }
            assertEquals(listOf("again", "restart"), heard.drop(2))
        }
    }

    @Test
    fun `a phone that has left and couldn't delete everything says that it has left`() {
        val heard = ArrayList<Any>()
        screen({ StageScreen(Stage.CantOpen(Closed.Full, WhySignedOut.ByThePerson), false, { heard += "again" }, {}) }) {
            onNodeWithText("This phone was removed from your account.").assertExists()
            onNodeWithText("Alfonso can’t open what it saved on this phone").assertDoesNotExist()
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf("again"), heard)
        }
    }
}
