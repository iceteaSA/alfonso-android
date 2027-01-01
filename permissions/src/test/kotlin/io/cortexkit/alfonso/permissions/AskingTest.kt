@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.permissions

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ApprovalCheck
import io.cortexkit.alfonso.bridge.AskingWords
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PermissionWarning
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.permissions.AllowedState
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.Choice
import io.cortexkit.alfonso.bridge.permissions.Elsewhere
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.LeftOut
import io.cortexkit.alfonso.bridge.permissions.Mail
import io.cortexkit.alfonso.bridge.permissions.NotHere as Away
import io.cortexkit.alfonso.bridge.permissions.NotSigned
import io.cortexkit.alfonso.bridge.permissions.QuestionId
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.permissions.SignedChange
import io.cortexkit.alfonso.bridge.permissions.TheirWords
import io.cortexkit.alfonso.bridge.permissions.WhyLeftOut
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.signed.TimeState
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The sheet between a tap and a change. */
class AskingTest : ScreenTest() {
    private val both = listOf(Choice.Everywhere, Choice.Only(home), Choice.Only(studio))
    private val shared = question(printerKey, Change.Revoke, both)
    private val lift = sheet(SignedChange.AllowAgain, listOf(part("Juniper may not send email with Gmail to press@harbour.example.")))
    private val confirm = sheet(SignedChange.Confirm, listOf(part("Juniper may send email with Gmail to anna@harbour-print.example.")))
    private val many = confirm.copy(parts = List(32) { part("Juniper may send email with Gmail to walker-$it@harbour.example.") }, waiting = 47)

    private fun over(
        asking: Asking, heard: MutableList<Any> = ArrayList(), cannotSign: NotHere? = null, check: ApprovalCheck = ApprovalCheck.Fingerprint, reasons: Reasons = NoReasons,
        warnings: List<PermissionWarning> = emptyList(),
    ): @Composable () -> Unit = {
        HolderScreen(of(listOf(sendsMail, printerKey, refused)), faces[juniper], null, {}, {})
        AskingSheet(asking, cannotSign, check, reasons, warnings = warnings) { heard += it }
    }

    @Test
    fun `taking back`() {
        seen("46-revoke", Display.all, content = over(Asking.Ask(shared)))
        seen("46-revoke-one", content = over(Asking.Ask(question(sendsMail, Change.Revoke, listOf(Choice.Only(home)), note = "From now on, your Fonsos see your messages without it."))))
        val far = printerKey.copy(elsewhere = listOf(Elsewhere(which("work-mac"), AllowedState.Active, Away.NotPaired)))
        seen("46-revoke-silent", content = over(Asking.Ask(question(far, Change.Revoke, listOf(Choice.Only(home)), silent = listOf(studio)))))
        val these = listOf(Choice.These(listOf(home, studio)), Choice.Only(home), Choice.Only(studio))
        seen("46-revoke-these", content = over(Asking.Ask(question(far, Change.Revoke, these, silent = listOf(computer("attic"))))))
        val sent = sendsMail.copy(mail = Mail.Rule((sendsMail.mail as Mail.Rule).rule.copy(sentFrom = which("studio"))))
        seen("46-revoke-sent-from", content = over(Asking.Ask(question(sent, Change.Revoke, listOf(Choice.Only(home))))))
        seen("46-again", content = over(Asking.Ask(question(refused, Change.AllowAgain, listOf(Choice.Only(home))))))
        seen("46-again-counts", content = over(Asking.Ask(question(refused, Change.AllowAgain, listOf(Choice.Only(home)), asksAgain = false).copy(countsAgain = listOf(other(sendsMail))))))
        seen("46-revoke-unclear", content = over(Asking.Ask(shared.copy(holder = HolderKey.Fonso(io.cortexkit.alfonso.bridge.FonsoId("agent_7b1e0c44d2aa4f19")), needsId = true))))
    }

    @Test
    fun `nothing to ask`() {
        looks("46-reading", content = over(Asking.Reading))
        looks("46-over", content = over(Asking.Over))
        looks("46-gone", content = over(Asking.NotHere))
        looks("46-no-answer", content = over(Asking.NoAnswer(home)))
        looks("46-not-allowed", content = over(Asking.NotAllowed(home)))
        looks("46-cant-read", content = over(Asking.CantRead(home, vault)))
        looks("200-cant-sign", content = over(Asking.CantSign(home)))
        val changed = LeftOut(other(waits.copy(sentence = TheirWords("Email to anna@harbour-print.example"))), WhyLeftOut.Changed)
        val away = LeftOut(other(tides), WhyLeftOut.ModuleAway(gmail, home))
        looks("200-nothing-left", content = over(Asking.NothingLeft(listOf(changed, away))))
        val notReady = LeftOut(other(refused), WhyLeftOut.NotReady)
        looks("200-not-before", content = over(Asking.NothingLeft(listOf(LeftOut(other(refused), WhyLeftOut.NotBefore(now + 14 * MINUTE))))))
        looks("200-not-yet", content = over(Asking.NothingLeft(listOf(LeftOut(other(refused), WhyLeftOut.NotBefore(null))))))
        looks("200-not-ready", content = over(Asking.NothingLeft(listOf(notReady))))
        looks("200-nothing-left-one", content = over(Asking.NothingLeft(listOf(away))))
        looks("200-nothing-waits", content = over(Asking.NothingLeft(emptyList())))
    }

    /** Each is looked at as it stands once its end was in sight, or as far as one gets without scrolling. */
    private fun seen(name: String, on: List<Display> = listOf(Display.Light), content: @Composable () -> Unit) = looks(
        name, on,
        before = {
            mainClock.advanceTimeBy(1_000)
            draw()
        },
        content,
    )

    @Test
    fun `the scope of allowing again in the phone language`() {
        org.junit.Assume.assumeTrue("These pictures are for language runs", !System.getProperty("alfonso.language").isNullOrEmpty())
        seen("allow-again-on-all-computers", content = over(Asking.Ask(question(refused, Change.AllowAgain, both))))
    }

    @Test
    fun `what is signed`() {
        seen("200-again", Display.all, over(Asking.Sign(lift)))
        seen("200-confirm", Display.all, over(Asking.Sign(confirm)))
        seen("200-confirm-many", Display.all, over(Asking.Sign(many)))
        seen("200-confirm-signing", content = over(Asking.Sign(confirm.copy(state = SheetState.Signing))))
        seen("200-confirm-not-verified", content = over(Asking.Sign(confirm.copy(state = SheetState.NotSigned(NotSigned.NotVerified)))))
        seen("200-confirm-not-now", content = over(Asking.Sign(confirm.copy(state = SheetState.NotSigned(NotSigned.Time(TimeState.CheckClock)))), check = ApprovalCheck.ScreenLock))
        seen("200-confirm-not-possible", content = over(Asking.Sign(confirm.copy(state = SheetState.NotSigned(NotSigned.NotPossible))), check = ApprovalCheck.Face))
        seen("200-confirm-no-key", content = over(Asking.Sign(confirm), cannotSign = NotHere.NotAccepted))
        seen("200-confirm-no-lock", content = over(Asking.Sign(confirm), cannotSign = NotHere.NoScreenLock))
        val whole = confirm.copy(
            parts = listOf(
                part("Juniper may use Gmail.", "Juniper may send email with Gmail to anyone.", computers = null, endsAt = now + 50 * HOUR),
                part("Juniper ‹agent_7b1e0c44d2aa4f19› may read files.", computers = listOf(signed("studio", needsId = true)), leavesOut = listOf("agent_7b1e0c44d2aa4f19", "/work/harbour-walk/printed-handouts")),
            ),
            belongsTogether = true, leftOut = listOf(LeftOut(other(tides), WhyLeftOut.Changed)),
        )
        seen("200-confirm-whole", content = over(Asking.Sign(whole)))
    }

    @Test
    fun `each permission that isn't on the sheet keeps its reason when only one name is known`() {
        val comment = LeftOut(other(tides).copy(words = TheirWords("Post a comment"), namesActions = true), WhyLeftOut.Changed)
        val unknown = LeftOut(other(tides).copy(words = TheirWords("Merge everything"), namesActions = true), WhyLeftOut.NotReady)
        for (all in listOf(listOf(comment, unknown), listOf(unknown, comment))) {
            val asking = Asking.Sign(confirm.copy(leftOut = all))
            var reasons = emptyList<String>()
            screen({
                val words = inWords(PermissionsShown.Question, asking).words.asking as AskingWords.Sheet
                reasons = words.words.leftOut.map { one -> one.reason.pieces.joinToString("") { (it as Piece.Words).text } }
                AskingSheet(asking, null, ApprovalCheck.Fingerprint) {}
            }, Display.Long, language = "de-") {
                mainClock.advanceTimeBy(1_000)
                draw()
                assertEquals(2, reasons.toSet().size)
                val names = all.map { if (it == comment) "Einen Kommentar schreiben" else "Merge everything" }
                val from = names.zip(reasons).flatMap { it.toList() }.map { onNodeWithText(it).assertExists().fetchSemanticsNode().boundsInRoot.top }
                assertEquals("each reason stands right below its name", from.sorted(), from)
                onNodeWithText("Post a comment").assertDoesNotExist()
            }
        }
    }

    private fun taps(asking: Asking, vararg expected: Pair<String, OnPermissions>) {
        for ((words, wanted) in expected) {
            val heard = ArrayList<Any>()
            screen(over(asking, heard)) {
                mainClock.advanceTimeBy(1_000)
                draw()
                onNodeWithText(words).performTouchInput { click() }
                waitForIdle()
                assertEquals(words, listOf(wanted), heard)
            }
        }
    }

    @Test
    fun `each button`() {
        val question = QuestionId(7)
        taps(Asking.Ask(shared), "Revoke on all computers" to OnPermissions.Confirm(question, null), "Cancel" to OnPermissions.Dismiss)
        taps(Asking.Ask(question(refused, Change.AllowAgain, listOf(Choice.Only(home)))), "Allow again on home-pc" to OnPermissions.Confirm(question, home.key))
        taps(Asking.Sign(lift), "Allow again" to OnPermissions.Sign(QuestionId(9)), "Cancel" to OnPermissions.Dismiss)
        taps(Asking.NoAnswer(home), "Try again" to OnPermissions.Again, "Done" to OnPermissions.Dismiss)
        taps(Asking.NothingLeft(listOf(LeftOut(other(refused), WhyLeftOut.NotReady))), "Try again" to OnPermissions.Again)
        taps(Asking.Over, "Done" to OnPermissions.Dismiss)
    }

    @Test
    fun `a renewed lift shows its warning and only a fresh tap counts`() {
        val heard = ArrayList<OnPermissions>()
        val title = "studio hasn’t answered yet"
        val offline = PermissionWarning(sentence(title), null, emptyList())
        val renewed = lift.copy(id = QuestionId(10), asksAgain = false)
        var asking by mutableStateOf(Asking.Sign(lift))
        var warnings by mutableStateOf(emptyList<PermissionWarning>())
        screen({ AskingSheet(asking, null, ApprovalCheck.Fingerprint, warnings = warnings) { heard += it } }, Display.Long) {
            val label = "Allow again"
            mainClock.advanceTimeBy(1_000)
            draw()
            onNodeWithText(label).performTouchInput { down(center) }
            asking = Asking.Sign(renewed)
            warnings = listOf(offline)
            waitForIdle()
            onNodeWithText(title).assertExists()
            onRoot().performTouchInput { up() }
            mainClock.advanceTimeBy(1_000)
            draw()
            waitForIdle()
            assertEquals(emptyList<OnPermissions>(), heard)
            val button = onNodeWithText(label)
            assertTrue(onNodeWithText(title).fetchSemanticsNode().boundsInRoot.bottom < button.fetchSemanticsNode().boundsInRoot.top)
            button.performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(OnPermissions.Sign(renewed.id)), heard)
        }
    }

    @Test
    fun `allow again while a computer is offline`() = seen(
        "46-again-offline", content = over(
            Asking.Sign(lift.copy(asksAgain = false, countsAgain = listOf(other(sendsMail)))),
            warnings = listOf(PermissionWarning(sentence("studio isn’t answering, so its permissions aren’t listed here."), null, emptyList())),
        ),
    )

    @Test
    fun `the button does what is chosen, and another question begins with its first choice`() {
        val heard = ArrayList<Any>()
        var asking by mutableStateOf<Asking>(Asking.Reading)
        screen({ AskingSheet(asking, null, ApprovalCheck.Fingerprint) { heard += it } }) {
            asking = Asking.Ask(shared)
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            draw()
            onNodeWithText("Only on studio").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Revoke on studio").performTouchInput { click() }
            assertEquals(listOf(OnPermissions.Confirm(QuestionId(7), studio.key)), heard)
            asking = Asking.Ask(question(sendsMail, Change.Revoke, both).copy(id = QuestionId(8)))
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            draw()
            onNodeWithText("Revoke on all computers").assertExists()
        }
    }

    @Test
    fun `no window of another app may lie over what is asked`() {
        var asking by mutableStateOf<Asking?>(null)
        screen({
            HolderScreen(of(listOf(printerKey)), faces[juniper], null, {}, {})
            asking?.let { AskingSheet(it, null, ApprovalCheck.Fingerprint) {} }
        }) {
            fun ignoresCoveredTouches() = checkNotNull(activity).window.decorView.filterTouchesWhenObscured
            assertEquals("on the page itself", false, ignoresCoveredTouches())
            for (one in listOf(Asking.Reading, Asking.Sign(confirm), Asking.Ask(shared))) {
                asking = one
                waitForIdle()
                assertEquals("$one", true, ignoresCoveredTouches())
            }
            asking = null
            waitForIdle()
            assertEquals("once it's gone", false, ignoresCoveredTouches())
        }
    }

    /** Whoever signs has to have had the last line in front of them. Until then the button only leads on. */
    @Test
    fun `nothing is signed before its end was in sight`() {
        val heard = ArrayList<Any>()
        screen(over(Asking.Sign(many), heard)) {
            mainClock.advanceTimeBy(1_000)
            draw()
            var presses = 0
            while (runCatching { onNodeWithText("Scroll down to confirm").assertExists() }.isSuccess) {
                onNodeWithText("Confirm").assertDoesNotExist()
                onNodeWithText("Scroll down to confirm").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                draw()
                presses++
            }
            assertTrue("$presses", presses in 4..12)
            onNodeWithText("Juniper may send email with Gmail to walker-31@harbour.example.").assertExists()
            assertEquals(emptyList<Any>(), heard)
            onNodeWithText("Confirm").performTouchInput { click() }
            assertEquals(listOf(OnPermissions.Sign(QuestionId(9))), heard)
        }
    }
}
