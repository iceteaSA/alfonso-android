@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.PendingAddRemoval
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.join.ProxyTrouble
import io.cortexkit.alfonso.bridge.programs.Bar
import io.cortexkit.alfonso.bridge.programs.Broken
import io.cortexkit.alfonso.bridge.programs.Button
import io.cortexkit.alfonso.bridge.programs.FailedWhy
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.NoInstall
import io.cortexkit.alfonso.bridge.programs.Page as ProgramPage
import io.cortexkit.alfonso.bridge.programs.PageId
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Refusal
import io.cortexkit.alfonso.bridge.programs.Sheet
import io.cortexkit.alfonso.bridge.programs.Explanation
import io.cortexkit.alfonso.bridge.programs.ExplanationPlace
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.bridge.programs.TheirWords
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** The computers, one of them, and installing a program on it. */
class ComputersTest : ScreenTest() {
    private val homePc = PairedRow(homeKey, ComputerName("home-pc", null), Reach.Silent(now - 2 * HOUR, SilentReason.NoAnswer), 5, Proof.NotKnownYet, alerts = false)
    private fun studioIs(reach: Reach) = studio.copy(reach = reach)

    @Test
    fun pendingRemoval() {
        val name = "Garden Desktop"
        val line = "This phone hasn’t removed it yet. You can try again."
        val pending = PendingAddRemoval(21, homeKey, name, Sentence(Language.English, listOf(Piece.Words(line))), reopenOnEntry = true)
        val other = pending.copy(life = 22, computer = io.cortexkit.alfonso.bridge.ComputerKey("never paired"), name = "“Test Mac”", reopenOnEntry = false)
        looks("19-computers-pending-removal", listOf(Display.Light, Display.Dark, Display.Large)) {
            ComputersScreen(listOf(studio, homePc), pendingRemovals = listOf(pending)) {}
        }
        val inTurkish = pending.copy(words = Sentence(Language.Turkish, listOf(Piece.Words("Bu telefon yeni bilgisayarı henüz kaldırmadı. Yeniden deneyebilirsiniz."))))
        looksInLanguage("19-computers-pending-removal", "tr", listOf(Display.Light, Display.Dark)) { ComputersScreen(listOf(studio, homePc), pendingRemovals = listOf(inTurkish)) {} }
        val actions = mutableListOf<ToComputers>()
        screen({ ComputersScreen(listOf(studio, homePc), pendingRemovals = listOf(pending, other)) { actions += it } }) {
            onAllNodesWithText("home-pc").assertCountEquals(0)
            onNode(hasText(name) and hasText(line) and hasClickAction()).performTouchInput { click() }
            onNode(hasText(other.name) and hasText(line) and hasClickAction()).performTouchInput { click() }
            assertEquals(listOf(ToComputers.PendingRemoval(pending.life), ToComputers.PendingRemoval(other.life)), actions)
        }
    }

    @Test
    fun computers() {
        looks("19-computers", Display.all) { ComputersScreen(listOf(studio, homePc)) {} }
        val waits = Sentence(Language.English, listOf(Piece.Words("Press Continue there")))
        looks("19-computers-press-continue", listOf(Display.Light, Display.Dark, Display.Large)) {
            ComputersScreen(listOf(studio, studioIs(Reach.Connecting(null)).copy(key = homeKey, name = ComputerName("Test Mac", null), fonsos = 0)), pressContinue = listOf(homeKey), continueWords = waits) {}
        }
        looks("19-computers-coming") { ComputersScreen(null) {} }
        looks("19-computers-none") { ComputersScreen(emptyList()) {} }
        // Two with the same name have a mark behind it.
        fun named(at: Int, reach: Reach, proof: Proof = Proof.Accepted, mark: String? = null) =
            PairedRow(io.cortexkit.alfonso.bridge.ComputerKey("k$at"), ComputerName(if (mark == null) "computer-$at" else "studio", mark), reach, at.toLong(), proof, alerts = true)
        val every = listOf(
            named(1, Reach.Answering, Proof.NotAccepted(ProofReason.Other), "7f3a"), named(2, Reach.Connecting(null), mark = "c91d"), named(3, Reach.Updating),
            named(4, Reach.TooOld(Older.TheOther, now)), named(5, Reach.TooOld(Older.ThisApp, now)), named(6, Reach.Refused(now - HOUR)),
        )
        looks("19-computers-every-state") { ComputersScreen(every) {} }
    }

    private val beside = BesideComputer(listOf("Moss", "Tally"), fingerprint = "3f9c7b20a1d24e5f8a6b0c1d2e3fa1d2", program = null)
    private val unproven = studio.copy(proof = Proof.NotAccepted(ProofReason.Other))

    @Test
    fun `one computer`() {
        looks("20-computer", Display.all) { ComputerScreen(unproven, beside, {}, {}) }
        looks("20-computer-proven") { ComputerScreen(studio.copy(alerts = false), beside, {}, {}) }
        looks("20-computer-coming") { ComputerScreen(null, beside, {}, {}) }
        looks("20-computer-away") { ComputerScreen(homePc, beside.copy(fonsos = emptyList()), {}, {}) }
        looks("20-computer-connecting") { ComputerScreen(studioIs(Reach.Connecting(now - HOUR)), beside, {}, {}) }
        looks("20-computer-updating") { ComputerScreen(studioIs(Reach.Updating), beside, {}, {}) }
        looks("20-computer-too-old") { ComputerScreen(studioIs(Reach.TooOld(Older.TheOther, now)), beside, {}, {}) }
        looks("20-computer-removed-this-phone") { ComputerScreen(studioIs(Reach.Refused(now - HOUR)), beside, {}, {}) }
    }

    @Test
    fun `what the computer knows about an unavailable connection`() {
        val states = listOf(
            "not-in-account" to Reach.NotPaired(null),
            "may-be-unpaired" to Reach.Silent(null, SilentReason.MayBeUnpaired),
            "account-unreachable" to Reach.Silent(null, SilentReason.AccountUnreachable),
            "link-failed" to Reach.Silent(null, SilentReason.Failed),
        )
        for ((name, reach) in states) {
            looks("20-computer-$name") { ComputerScreen(studioIs(reach), beside, {}, {}) }
            val heard = mutableListOf<Any>()
            screen({ ComputerScreen(studioIs(reach), beside, { heard += it }, { heard += it }) }) {
                if (reach is Reach.NotPaired) {
                    onAllNodesWithText("Try again").assertCountEquals(0)
                    inSight("Remove from this phone").performTouchInput { click() }
                    assertEquals(listOf(OnComputer.Remove), heard)
                } else {
                    inSight("Try again").performTouchInput { click() }
                    assertEquals(listOf(OnComputer.Check), heard)
                }
                onAllNodesWithText("Pair again").assertCountEquals(if (name == "may-be-unpaired") 1 else 0)
            }
        }
    }

    private val proxy = AccountTrouble.Proxy(ProxyTrouble.NoAnswer)

    @Test
    fun `a computer out of reach says what is wrong with the phone's network, and one that was reached doesn't`() {
        looks("20-computer-proxy", Display.all) { ComputerScreen(homePc, beside.copy(fonsos = emptyList(), trouble = proxy), {}, {}) }
        val outOfReach = listOf(Reach.Silent(now - HOUR, SilentReason.NoAnswer), Reach.Connecting(null))
        val reached = listOf(Reach.Answering, Reach.Updating, Reach.TooOld(Older.TheOther, now), Reach.Refused(now - HOUR))
        for (reach in outOfReach + reached) screen({ ComputerScreen(studioIs(reach), beside.copy(trouble = proxy), {}, {}) }) {
            onAllNodesWithText("The proxy of this phone’s network", substring = true).assertCountEquals(if (reach in outOfReach) 1 else 0)
        }
        // The other troubles concern the account alone, and a computer is still reached.
        screen({ ComputerScreen(homePc, beside.copy(trouble = AccountTrouble.OtherKey), {}, {}) }) { onAllNodesWithText("your account", substring = true).assertCountEquals(0) }
    }

    @Test
    fun `why a computer doesn't trust the phone`() {
        for (why in ProofReason.entries - ProofReason.Other) {
            looks("20-computer-proof-${why.name.lowercase()}") {
                ComputerScreen(studio.copy(proof = Proof.NotAccepted(why)), beside.copy(fingerprint = null), {}, {})
            }
        }
    }

    private fun sheet(page: ProgramPage, vararg buttons: Button, program: Program = Program.ClaudeCode, isConnected: Boolean = true, kind: InstallKind = InstallKind.Install) =
        Sheet(madeByCore<PageId, Long>(7L), studioKey, program, kind, page, buttons.toList(), isConnected, null)

    private fun on(sheet: Sheet): @Composable () -> Unit = {
        ComputerScreen(studio, beside.copy(program = sheet), {}, {}, actions = TroubleActions({ _, _ -> }, {}, { false }))
    }

    private val german = System.getProperty("alfonso.language") == "de"
    private fun cause(says: String, help: String?, details: String): Trouble {
        fun line(words: String) = Sentence(if (german) Language.German else Language.English, listOf(Piece.Words(words)))
        return Trouble(says = line(says), short = null, help = help?.let(::line), doubt = null, reason = null, command = null, link = null,
            quotes = emptyList(), step = null, canTryAgain = false, code = null, details = details, computer = "studio")
    }

    @Test fun `the installation sheet explains a known fault without replacing its own advice`() {
        val old = "Exits while reading café"
        val reason = if (german) "Version 2.1.9 von Claude Code hat einen bekannten Fehler und wird deshalb nicht verwendet."
            else "Claude Code 2.1.9 has a known fault, so it isn’t used."
        val why = cause(reason, null, "thalamus-harness: program_has_fault\n$old")
        val page = sheet(ProgramPage.Asks(null), Button.NotNow, Button.Install, kind = InstallKind.Beside(Broken("2.1.9", TheirWords(old))))
        val shown = on(page.copy(explanation = Explanation(ExplanationPlace.Reason, why)))
        looks("211-cause-program-has-fault", listOf(Display.Light, Display.Large), content = shown)
        looks("211-cause-program-has-fault-end", listOf(Display.Large), before = {
            onNode(hasScrollAction() and hasAnyDescendant(hasText(reason)), useUnmergedTree = true)
                .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> scroll(0f, 10_000f) }
        }, content = shown)
    }

    @Test fun `a wrong clock explains the refused installation`() {
        val old = "This computer's clock seems to be wrong: it says 5 December 2039."
        val why = cause("The clock of studio seems to be wrong. It says 5 December 2039.", "Set the date and the time.", "thalamus-harness: clock_wrong\n$old")
        val page = sheet(ProgramPage.Refused(Refusal.Message(TheirWords(old))), Button.Close)
        looks("211-cause-clock-wrong", content = on(page.copy(explanation = Explanation(ExplanationPlace.Heading, why))))
    }

    @Test
    fun `installing a program`() {
        val megabyte = 1_000_000L
        val asks = sheet(ProgramPage.Asks(162 * megabyte), Button.NotNow, Button.Install)
        looks("211-install", Display.all, content = on(asks))
        looks("211-install-antigravity", content = on(asks.copy(program = Program.Antigravity)))
        looks("211-install-opencode", content = on(asks.copy(program = Program.OpenCode, page = ProgramPage.Asks(null))))
        val broken = Broken("2.0.14", TheirWords("claude: cannot execute binary file"))
        looks("211-install-broken", content = on(asks.copy(kind = InstallKind.Beside(broken))))
        looks("211-install-beside-opencode-1", content = on(asks.copy(program = Program.OpenCode, kind = InstallKind.BesideOpenCode1(Broken("1.0.4", null)))))
        val setUp = sheet(ProgramPage.Asks(12 * megabyte), Button.NotNow, Button.SetUp, program = Program.OpenCode, kind = InstallKind.SetUp("2.1.0"))
        looks("211-set-up", content = on(setUp))
        looks("211-install-pi", content = on(asks.copy(program = Program.Pi)))
        looks("211-set-up-pi", content = on(setUp.copy(program = Program.Pi, kind = InstallKind.SetUp("0.62.1"))))
        looks("212-setting-up", content = on(setUp.copy(page = ProgramPage.Runs(Bar.Checking), buttons = listOf(Button.Close))))
        looks("213-not-set-up", content = on(setUp.copy(page = ProgramPage.Failed(FailedWhy.Download, null), buttons = listOf(Button.Close, Button.TryAgain))))
        looks("212-installing", Display.all, content = on(sheet(ProgramPage.Runs(Bar.Loading(84 * megabyte, 162 * megabyte)), Button.Close)))
        looks("212-installing-starting", content = on(sheet(ProgramPage.Runs(Bar.Starting), Button.Close)))
        looks("212-installing-length-unknown", content = on(sheet(ProgramPage.Runs(Bar.Loading(84 * megabyte, null)), Button.Close)))
        looks("212-installing-checking", content = on(sheet(ProgramPage.Runs(Bar.Checking), Button.Close)))
        looks("212-installing-away", content = on(sheet(ProgramPage.Runs(Bar.Loading(84 * megabyte, 162 * megabyte)), Button.Close, isConnected = false)))
        looks("213-ready", content = on(sheet(ProgramPage.Ready, Button.Done)))
        val others = mapOf(
            "looking" to sheet(ProgramPage.Looking, Button.Close), "not-reached" to sheet(ProgramPage.NotReached, Button.Close, Button.TryAgain),
            "asked" to sheet(ProgramPage.Asked, Button.Close), "not-sent" to sheet(ProgramPage.NotSent, Button.Close, Button.TryAgain),
            "not-confirmed" to sheet(ProgramPage.NotConfirmed, Button.Close, Button.TryAgain),
            "failed" to sheet(ProgramPage.Failed(FailedWhy.DiskFull, TheirWords("No space left on device")), Button.Close, Button.TryAgain),
            "refused" to sheet(ProgramPage.Refused(Refusal.Busy), Button.Close, Button.TryAgain),
            "no-install" to sheet(ProgramPage.NoInstall(NoInstall.There), Button.Close),
        )
        for ((name, sheet) in others) looks("213-program-$name", content = on(sheet))
    }

    @Test
    fun `each thing to press on the pages of the computers`() {
        val heard = ArrayList<Any>()
        screen({ ComputersScreen(listOf(studio, studioIs(Reach.Refused(null)).copy(key = homeKey, name = ComputerName("home-pc", null)))) { heard += it } }) {
            for (words in listOf("studio", "home-pc", "Pair again", "Add a computer")) onNodeWithText(words).performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf(ToComputers.One(studioKey), ToComputers.One(homeKey), ToComputers.Add, ToComputers.Add, ToComputers.Back), heard)
        }
        heard.clear()
        screen({ ComputerScreen(unproven, beside, { heard += it }, { heard += it }) }) {
            onNodeWithText("Scan the code").performTouchInput { click() }
            onNodeWithText("Copy").performTouchInput { click() }
            for (words in listOf("Claude Code", "OpenCode 2", "Antigravity", "Pi")) inSight(words).performTouchInput { click() }
            inSight("Alert me when it isn’t answering")
            onNode(isToggleable()).performTouchInput { click() }
            inSight("Folder approvals").performTouchInput { click() }
            inSight("What this phone may use").performTouchInput { click() }
            inSight("Remove from this phone").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            val programs = listOf(Program.ClaudeCode, Program.OpenCode, Program.Antigravity, Program.Pi).map(OnComputer::Program)
            assertEquals(
                listOf(ToComputer.Scan, ToComputer.Copy("ck callosum pair --qr --attest 3f9c7b20a1d24e5f8a6b0c1d2e3fa1d2")) + programs +
                    listOf(OnComputer.Alerts(false), ToComputer.Folders, ToComputer.Reach, OnComputer.Remove, ToComputer.Back),
                heard,
            )
        }
        heard.clear()
        screen({ ComputerScreen(studioIs(Reach.Refused(null)), beside, { heard += it }, { heard += it }) }) {
            onNodeWithText("Pair again").performTouchInput { click() }
            assertEquals(listOf(ToComputer.PairAgain), heard)
        }
    }

    @Test
    fun `each button of the sheet about a program`() {
        val asks = sheet(ProgramPage.Asks(162_000_000), Button.NotNow, Button.Install)
        fun taps(sheet: Sheet, words: String, expected: Any) {
            val heard = ArrayList<Any>()
            screen({ ComputerScreen(studio, beside.copy(program = sheet), { heard += it }, { heard += it }) }) {
                mainClock.advanceTimeBy(1_000)
                onNode(hasText(words) and hasClickAction()).performTouchInput { click() }
                waitForIdle()
                assertEquals(words, listOf(expected), heard)
            }
        }
        taps(asks, "Install", OnComputer.Press(asks.id, Button.Install))
        taps(asks, "Not now", OnComputer.Press(asks.id, Button.NotNow))
        val setUp = sheet(ProgramPage.Asks(null), Button.NotNow, Button.SetUp, program = Program.OpenCode, kind = InstallKind.SetUp(null))
        taps(setUp, "Set up", OnComputer.Press(setUp.id, Button.SetUp))
        taps(asks, "Anthropic’s terms apply.", ToComputer.Web("https://code.claude.com/docs/en/legal-and-compliance"))
        taps(asks.copy(program = Program.Antigravity), "Google’s terms apply.", ToComputer.Web("https://antigravity.google/terms"))
    }
}
