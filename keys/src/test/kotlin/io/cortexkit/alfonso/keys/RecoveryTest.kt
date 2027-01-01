@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.keys

import android.view.WindowManager
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.RecoveryWords
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.features.CardNow
import io.cortexkit.alfonso.bridge.features.CardPage
import io.cortexkit.alfonso.bridge.features.FilePage
import io.cortexkit.alfonso.bridge.features.MakingNow
import io.cortexkit.alfonso.bridge.causes.Trouble as Cause
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.features.OnRecovery
import io.cortexkit.alfonso.bridge.features.OpenRecovery
import io.cortexkit.alfonso.bridge.features.RecoveryPage
import io.cortexkit.alfonso.bridge.features.UnfinishedFile
import io.cortexkit.alfonso.bridge.recovery.Code
import io.cortexkit.alfonso.bridge.recovery.End
import io.cortexkit.alfonso.bridge.recovery.Facts
import io.cortexkit.alfonso.bridge.recovery.Line
import io.cortexkit.alfonso.bridge.recovery.Make
import io.cortexkit.alfonso.bridge.recovery.NoMake
import io.cortexkit.alfonso.bridge.recovery.NotOpened
import io.cortexkit.alfonso.bridge.recovery.OpeningPage
import io.cortexkit.alfonso.bridge.recovery.Page
import io.cortexkit.alfonso.bridge.recovery.Refusal
import io.cortexkit.alfonso.bridge.recovery.Stage
import io.cortexkit.alfonso.bridge.recovery.Touch
import io.cortexkit.alfonso.bridge.recovery.Trouble
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Making a recovery file for a computer, and opening one to see its 24 words. All names and words are invented. */
class RecoveryTest : ScreenTest() {
    private val onStudio = ComputerName("studio", null)
    private val name = "cortexkit-recovery-3f9ca1d2-8e07b51c.ckrec"

    private val asked by lazy {
        Page(
            recoveryPageId(4), "key of studio", "card", Facts("3f9ca1d2".repeat(4), now), steady + 9 * MINUTE + 30_000, Stage.Asked, Make.Works, declines = true, line = null,
            passkeyIsLeft = false, mayExist = false, asksToLeave = false, worksFrom = steady,
        )
    }

    private fun at(stage: Stage) = asked.copy(stage = stage, make = Make.Past, declines = false, endsAt = null)
    private fun card(now: CardNow) = RecoveryPage.Card(CardPage(studio.key, onStudio, "card", now))
    private fun card(page: Page, remedy: ComputerName? = null, explanation: Cause? = null) =
        card(CardNow.Is(MakingNow(page, if (page.facts == null) null else "3f9c a1d2", "CortexKit recovery 3f9ca1d2", remedy, explanation)))

    private fun looks(name: String, page: RecoveryPage?, on: List<Display> = listOf(Display.Light)) = looks(name, on) { RecoveryScreen(page, Means.Fingerprint, {}, {}) }

    @Test fun `the vault explains why there is no recovery file`() {
        val german = System.getProperty("alfonso.language") == "de"
        val sentence = Sentence(if (german) Language.German else Language.English, listOf(Piece.Words(
            if (german) "Der Tresor hat keine Bestätigung bekommen." else "The vault couldn’t get confirmation.",
        )))
        val why = Cause(says = sentence, short = null, help = null, doubt = null, reason = null, command = null, link = null,
            quotes = emptyList(), step = null, canTryAgain = false, code = null, details = null, computer = "studio")
        val page = at(Stage.Over(End.Refused(Refusal(Code.Other("approval_unavailable"), null))))
        looks("184-cause-recovery-refused", card(page, explanation = why), listOf(Display.Light, Display.Large))
    }

    @Test
    fun `the vault asks`() {
        looks("180-asked", card(asked), Display.all)
        looks("180-asked-not-ready", card(asked.copy(worksFrom = steady + 1_000)))
        looks("180-asked-no-passkeys", card(asked.copy(make = Make.Not(NoMake.NoPasskeys))))
        looks("180-asked-no-lock", card(asked.copy(make = Make.Not(NoMake.NotHere(NotHere.NoScreenLock)))))
        looks("180-asked-unreadable", card(asked.copy(facts = null, make = Make.Not(NoMake.CannotBeRead))))
        looks("180-asked-failed", card(asked.copy(line = Line.PasskeyFailed, passkeyIsLeft = true)))
        looks("180-reading", card(CardNow.Reading))
        looks("180-not-read", card(CardNow.NotRead))
        looks("180-gone", card(CardNow.NoLongerOpen))
        looks("180-not-yet", null)
    }

    @Test
    fun `making the file`() {
        looks("181-passkey", card(at(Stage.Passkey)))
        looks("181-approval", card(at(Stage.Approval)))
        looks("181-sealing", card(at(Stage.Sealing)), Display.all)
        looks("181-again", card(at(Stage.Again).copy(line = Line.NoFileYet(null))))
        looks("181-needs-passkey", card(at(Stage.NeedsPasskey)))
        looks("181-declining", card(at(Stage.Declining)))
        looks("182-unsaved", card(at(Stage.Unsaved(name, wasClosed = false))))
        looks("182-not-saved", card(at(Stage.Unsaved(name, wasClosed = true))), Display.all)
        looks("182-saving", card(at(Stage.Saving(name))))
        looks("182-leave", card(at(Stage.Unsaved(name, wasClosed = true)).copy(asksToLeave = true)), Display.all)
        looks("183-saved", card(at(Stage.Saved(name))), Display.all)
    }

    @Test
    fun unfinishedCopyPictures() {
        looks("182-unfinished-copy", Display.all) {
            RecoveryScreen(card(at(Stage.Unsaved(name, wasClosed = false))), Means.Fingerprint, {}, {}, listOf(name))
        }
        looks("182-unfinished-copy-no-name", Display.all) {
            RecoveryScreen(card(at(Stage.Unsaved(name, wasClosed = true))), Means.Fingerprint, {}, {}, listOf(null))
        }
    }

    @Test
    fun `vault recovery reads each of up to three unfinished copy warnings as one thing`() {
        val title = "An unfinished copy may be left"
        screen({ RecoveryScreen(file(start), Means.Fingerprint, {}, {}, listOf(name, null, "third.ckrec", "fourth.ckrec")) }) {
            onAllNodesWithText(title).assertCountEquals(3)
            onNode(hasText(title) and hasText("while it saved $name", substring = true)).assertExists()
            onNode(hasText(title) and hasText("while it saved the recovery file", substring = true)).assertExists()
            onNodeWithText("fourth.ckrec", substring = true).assertDoesNotExist()
            onNodeWithText("Not saved yet", substring = true).assertDoesNotExist()
        }
    }

    @Test
    fun `there's no file`() {
        looks("184-cannot-lock", card(asked.copy(stage = Stage.CannotLock, passkeyIsLeft = true)), Display.all)
        looks("184-refused", card(at(Stage.Over(End.Refused(Refusal(Code.HomeElsewhere, null)))).copy(passkeyIsLeft = true), ComputerName("mila-laptop", null)))
        looks("184-may-exist", card(at(Stage.Over(End.NoAnswer)).copy(mayExist = true)))
        looks("184-expired", card(at(Stage.Over(End.Expired))))
        looks("184-declined", card(at(Stage.Over(End.Declined))))
    }

    private fun file(opening: OpeningPage, vararg unfinished: UnfinishedFile) = RecoveryPage.File(FilePage(opening, unfinished.asList()))
    private val start = OpeningPage.Start(null, isBusy = false)
    private fun unfinished(hasFile: Boolean) = UnfinishedFile(studio.key, onStudio, "card $hasFile", now - 2 * HOUR, hasFile, "3f9c a1d2")

    private fun theWords() = OpeningPage.Words(
        RecoveryWords(Bytes("maple wren thimble harbour pebble willow lantern moth acorn cinder clover dune flint ribbon lichen birch starling quartz meadow bluebell tulip dovetail fern lilac".toByteArray())),
        "3f9c a1d2",
    )

    @Test
    fun `opening a file`() {
        looks("185-open", file(start), Display.all)
        looks("185-open-busy", file(start.copy(isBusy = true)))
        looks("185-open-unfinished", file(start, unfinished(true), unfinished(false)))
        // The page wipes its words when it goes, so each display needs its own.
        for (display in Display.all) looks("186-words", file(theWords()), listOf(display))
        looks("187-not-opened", file(OpeningPage.Start(Trouble.NotOpened(NotOpened.NoPasskey), isBusy = false)), Display.all)
        looks("187-not-a-file", file(OpeningPage.Start(Trouble.NotAFile, isBusy = false)))
    }

    @Test
    fun `words that were wiped below another page close theirs`() {
        val heard = ArrayList<OnRecovery>()
        val opening = theWords().also { it.words.bytes.array.fill(0) }
        screen({ RecoveryScreen(file(opening), Means.Fingerprint, { heard += it }, {}) }) {
            waitForIdle()
            assertEquals(listOf<OnRecovery>(OnRecovery.Back), heard)
        }
    }

    private fun touch(touch: Touch) = OnRecovery.Touch(recoveryPageId(4), touch)

    @Test
    fun `each touch goes to the core, also the cross`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf<RecoveryPage>(card(asked))
        screen({ RecoveryScreen(page, Means.Fingerprint, { heard += it }, { heard += it }) }) {
            fun taps(vararg words: String, on: Page): List<Any> {
                page = card(on)
                mainClock.advanceTimeBy(1_000)
                waitForIdle()
                heard.clear()
                for (one in words) onNodeWithText(one).performTouchInput { click() }
                return heard.toList()
            }
            assertEquals(listOf(touch(Touch.Make), touch(Touch.Decline)), taps("Make it", "Decline", on = asked))
            heard.clear()
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf<Any>(touch(Touch.Close)), heard)
            assertEquals(listOf<Any>(ToRecovery.LockSettings), taps("Open settings", on = asked.copy(make = Make.Not(NoMake.NotHere(NotHere.NoScreenLock)))))
            assertEquals(listOf<Any>(touch(Touch.AnotherManager)), taps("Try another password manager", on = asked.copy(stage = Stage.CannotLock)))
            assertEquals(listOf<Any>(touch(Touch.TryAgain)), taps("Try again", on = at(Stage.Again)))
            assertEquals(listOf<Any>(touch(Touch.TryAgain)), taps("Use the passkey", on = at(Stage.NeedsPasskey)))
            assertEquals(listOf<Any>(touch(Touch.Save)), taps("Save the file", on = at(Stage.Unsaved(name, false))))
            assertEquals(emptyList<Any>(), taps("Save the file", on = at(Stage.Saving(name))))
            assertEquals(listOf<Any>(touch(Touch.Close)), taps("Done", on = at(Stage.Saved(name))))
            assertEquals(listOf(touch(Touch.Stay), touch(Touch.Leave)), taps("Stay", "Leave", on = at(Stage.Unsaved(name, true)).copy(asksToLeave = true)))
        }
    }

    @Test
    fun `going back asks the core first, and leaves at once when there's no card`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf<RecoveryPage>(card(at(Stage.Unsaved(name, false))))
        screen({ RecoveryScreen(page, Means.Fingerprint, { heard += it }, { heard += it }) }) {
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            waitForIdle()
            assertEquals(listOf<Any>(touch(Touch.Close)), heard)
            heard.clear()
            page = card(CardNow.NoLongerOpen)
            waitForIdle()
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(listOf<Any>(ToRecovery.Back), heard)
        }
    }

    @Test
    fun `a file that isn't saved leads to its card, and a file can be chosen`() {
        val heard = ArrayList<Any>()
        val page = file(start, unfinished(true))
        screen({ RecoveryScreen(page, Means.Fingerprint, { heard += it }, { heard += it }) }) {
            onNodeWithText("Your recovery file isn’t saved yet").performTouchInput { click() }
            onNodeWithText("Open a recovery file").performTouchInput { click() }
            assertEquals(listOf(ToRecovery.Unfinished(OpenRecovery.Card(studio.key, "card true")), OnRecovery.Choose), heard)
        }
    }

    @Test
    fun `the words can't be photographed, go back to the core, and nothing of them stays`() {
        val heard = ArrayList<OnRecovery>()
        val opening = theWords()
        var page by mutableStateOf<RecoveryPage>(file(opening))
        screen({ RecoveryScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            assertTrue("a screenshot", activity!!.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
            onNodeWithText("thimble", substring = true).assertExists()
            onNodeWithText("Done").performTouchInput { click() }
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            waitForIdle()
            assertEquals(listOf<OnRecovery>(OnRecovery.Back, OnRecovery.Back), heard)
            assertTrue("they are there as long as the page is", opening.words.bytes.array.any { it != 0.toByte() })
            page = file(start)
            waitForIdle()
            onNodeWithText("thimble", substring = true).assertDoesNotExist()
            assertTrue("the words are wiped", opening.words.bytes.array.all { it == 0.toByte() })
            assertFalse(activity!!.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
        }
    }
}
