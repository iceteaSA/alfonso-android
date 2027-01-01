@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.approval.GlanceAsker
import io.cortexkit.alfonso.bridge.approval.GlanceLine
import io.cortexkit.alfonso.bridge.signed.Decision
import io.cortexkit.alfonso.bridge.BellOrder
import io.cortexkit.alfonso.bridge.BellPart
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.SilentComputer
import io.cortexkit.alfonso.bridge.UnreadableComputer
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.devices.About
import io.cortexkit.alfonso.bridge.devices.AdditionRow
import io.cortexkit.alfonso.bridge.devices.Cancelled
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.CardRow
import io.cortexkit.alfonso.bridge.devices.Check
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.bridge.devices.Hold
import io.cortexkit.alfonso.bridge.devices.Kind
import io.cortexkit.alfonso.bridge.devices.Line
import io.cortexkit.alfonso.bridge.devices.Row
import io.cortexkit.alfonso.bridge.devices.Section
import io.cortexkit.alfonso.bridge.devices.SignIn
import io.cortexkit.alfonso.bridge.devices.Silence
import io.cortexkit.alfonso.bridge.devices.Start
import io.cortexkit.alfonso.bridge.devices.Then
import io.cortexkit.alfonso.bridge.devices.Who
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import org.junit.Assert.assertEquals
import org.junit.Test

class BellTest : ScreenTest() {
    private val silent = SilentComputer(studio, ComputerName("studio", null), NOW - 2 * HOUR, refused = false, tooOld = null)
    private val bell = Bell(waiting, facts(waiting).copy(silent = listOf(silent)), null)

    private val laptop = CardId(Kind.Device, "d1")
    private fun device(id: CardId, about: About, who: Who, name: String?, then: Then) =
        Row.Card(CardRow(id, about, who, name, Silence(then, NOW + 20 * HOUR, isEarliest = false, isDue = false)))

    private val account = Section(
        listOf(device(CardId(Kind.Removal, "r1"), About.IsRemoved, Who.ThisPhone, "Mila’s phone", Then.IsRemoved), device(laptop, About.Joins, Who.Computer, "laptop", Then.Joins), Row.Unreadable(Kind.Link, "x")),
        3, Check.Failed, nothingWaits = false,
    )

    @Composable
    private fun Shown(bell: Bell?, does: (OnBell) -> Unit = {}, goes: (ToBell) -> Unit = {}) {
        Page(own("Juniper"), {}, own("Back")) {}
        BellSheet(bell, rememberBellPlace(), does, goes)
    }

    @Test
    fun bell() = looks("bell", Display.all) { Shown(bell) }

    @Test
    fun reviewNews() = looks("bell-review-news", Display.all) {
        val rows = listOf(
            waiting[1].copy(reviewNews = bellSentence("Juniper answered with a new version")),
            waiting[2].copy(reviewNews = bellSentence("Juniper answered your notes")),
            waiting[3].copy(reviewNews = bellSentence("Moss changed the document")),
        )
        Shown(Bell(rows, facts(rows), null))
    }

    @Test
    fun `what comes from the account and from other pages`() = looks("bell-account") {
        val file = ask("f", null, "", HOUR).copy(key = NeedsKey.Feature(WaitsKey("recovery", "file-unsaved", studio, NOW - HOUR)), words = Words.Missing, computerName = ComputerName("studio", null))
        val rows = listOf(file) + waiting.take(1)
        Shown(Bell(rows, facts(rows, account = 3), account))
    }

    private fun words(vararg text: Any) = io.cortexkit.alfonso.bridge.sentences.Sentence(
        io.cortexkit.alfonso.bridge.sentences.Language.English, text.map { it as? io.cortexkit.alfonso.bridge.sentences.Piece ?: io.cortexkit.alfonso.bridge.sentences.Piece.Words(it as String) },
    )

    private fun added(life: Long, name: String, by: String? = null, isTurkish: Boolean = false): Row {
        val text = when {
            isTurkish -> "“$name” hesabınızda." + if (by == null) "" else " Bu bilgisayarın eklenmesine “$by” adlı cihazda izin verildi."
            by == null -> "“$name” is in your account."
            else -> "“$name” is in your account, allowed on $by."
        }
        return Row.Addition(AdditionRow(life, words(if (isTurkish) "Bir bilgisayar eklendi" else "A computer was added"), words(text), words("“$name”")))
    }

    private fun addedElsewhere(isTurkish: Boolean = false): Bell {
        val rows = listOf(added(21, "Test Mac", isTurkish = isTurkish), added(22, "Garden Desktop", "Mila’s iPhone", isTurkish))
        return Bell(waiting.take(1), facts(waiting.take(1), account = 2), Section(rows, 2, Check.Checked, nothingWaits = false))
    }

    /** The sentence stands there if it fits into one line, and otherwise only the name. */
    @Test
    fun `computers that were added on other devices`() {
        looks("bell-added", listOf(Display.Light, Display.Dark, Display.Small, Display.Large)) { Shown(addedElsewhere()) }
        looksInLanguage("bell-added", "tr", listOf(Display.Light, Display.Dark)) { Shown(addedElsewhere(isTurkish = true)) }
    }

    @Test
    fun `each row of an added computer is one thing to TalkBack and leads to its own card`() {
        val heard = ArrayList<ToBell>()
        screen({ Shown(addedElsewhere(), goes = { heard += it }) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("All 3").assertExists()
            // The whole sentence is too long for the line.
            onNode(hasText("A computer was added") and hasClickAction() and hasText("“Garden Desktop”")).performTouchInput { click() }
            waitForIdle()
            onNode(hasText("A computer was added") and hasClickAction() and hasText("“Test Mac” is in your account.")).performTouchInput { click() }
            assertEquals(listOf<ToBell>(ToBell.Addition(22), ToBell.Addition(21)), heard)
        }
    }

    private val deletion = Deletion(CardId(Kind.Deletion, "x"), NOW - HOUR, SignIn.GitHub, Start(NOW + 47 * HOUR, hold = null, isDue = false), DeletionStands.Waits, line = null)
    private val deleted = Section(listOf(Row.Deletion), 1, Check.Checked, nothingWaits = false)
    private fun deleting(deletion: Deletion, account: Section = deleted) = Bell(waiting, facts(waiting, account.count), account, deletion)

    @Test
    fun `the account is being deleted`() = looks("bell-deletion", Display.all) { Shown(deleting(deletion)) }

    @Test
    fun `nobody knows whether the deletion was cancelled`() = looks("bell-deletion-unsure") { Shown(deleting(deletion.copy(starts = null, stands = DeletionStands.Unsure))) }

    @Test
    fun `the deletion is being cancelled once more after a failure`() = looks("bell-deletion-again") {
        Shown(deleting(deletion.copy(starts = Start(NOW + 47 * HOUR, Hold.MailNotAccepted, isDue = false), stands = DeletionStands.BeingCancelled, line = Line.NotArrived)))
    }

    @Test
    fun `the deletion was cancelled`() = looks("bell-deletion-cancelled") { Shown(deleting(deletion.copy(stands = DeletionStands.Cancelled(Cancelled.ByThisPhone)), Section(emptyList(), 0, Check.Checked, nothingWaits = false))) }

    @Test
    fun `a deletion is stopped by its own id, and the account is asked again`() {
        val heard = ArrayList<OnBell>()
        screen({ Shown(deleting(deletion.copy(stands = DeletionStands.Unsure)), { heard += it }) }) {
            onNodeWithText("Cancel deletion").performTouchInput { click() }
            onNodeWithText("Check again").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(OnBell.CancelDeletion(deletion.id), OnBell.CheckAccount), heard)
        }
    }

    /** The number of a tab is that of the cards below its heading, and what is about the account itself is under every tab. */
    @Test
    fun `the account's own cards are under every tab and count only among all`() {
        val file = ask("f", null, "", HOUR).copy(key = NeedsKey.Feature(WaitsKey("recovery", "file-unsaved", studio, NOW - HOUR)), words = Words.Missing, computerName = ComputerName("studio", null))
        val rows = listOf(file) + waiting.take(1)
        val heard = ArrayList<ToBell>()
        screen({ Shown(Bell(rows, facts(rows, account = 1), deleted, deletion), goes = { heard += it }) }) {
            mainClock.advanceTimeBy(1_000)
            for (tab in listOf("All 3", "Approvals 1", "Asks", "Notices")) {
                onNodeWithText(tab).performTouchInput { click() }
                waitForIdle()
                onNodeWithText("Cancel deletion").assertExists(tab)
                onNodeWithText("Your recovery file isn’t saved yet").assertExists(tab)
            }
        }
    }

    @Test
    fun `each state of a row`() = looks("bell-rows") {
        val rows = listOf(
            approval("1", "Tally", Words.Approval(GlanceLine.Permission(Decision.Use, 1), GlanceAsker.Issuer("claustrum")), 9 * MINUTE).copy(
                byWorker = true,
                approvalWords = io.cortexkit.alfonso.bridge.approvalwords.GlanceWords(
                    card = null,
                    bellSentence("Claustrum asks"),
                    io.cortexkit.alfonso.bridge.approvalwords.Headline.App(bellSentence("Allow this permission?")),
                    bellSentence("On home-pc"), null,
                ),
            ),
            approval("2", null, Words.Missing, -MINUTE).copy(ended = true, readable = false),
            ask("a", "Juniper", "", 12 * MINUTE).copy(words = Words.Missing, readable = false),
            ask("b", "Juniper", "May the ramp get its own picture?", HOUR).copy(byWorker = true, moving = true, decidesAt = NOW + 3 * HOUR + MINUTE / 2),
            ask("c", null, "Which paper should the sign be printed on?", 3 * HOUR).copy(kept = true),
        )
        Shown(Bell(rows, facts(rows), null))
    }

    @Test
    fun `a question doesn't say an hour less than there is`() {
        val row = ask("a", "Juniper", "May the ramp get its own picture?", HOUR).copy(decidesAt = NOW + 2 * HOUR - MINUTE / 2)
        screen({ Shown(Bell(listOf(row), facts(listOf(row)), null)) }) { onNodeWithText("Goes ahead in 1h 59m", substring = true).assertExists() }
    }

    private fun bellSentence(text: String) = io.cortexkit.alfonso.bridge.sentences.Sentence(io.cortexkit.alfonso.bridge.sentences.Language.English, listOf(io.cortexkit.alfonso.bridge.sentences.Piece.Words(text)))

    @Test
    fun `computers that can't be asked`() = looks("bell-computers") {
        val old = SilentComputer(homePc, ComputerName("home-pc", "7f3a"), null, refused = false, tooOld = Older.TheOther)
        val refuses = SilentComputer(homePc, ComputerName("laptop", null), null, refused = true, tooOld = null)
        Shown(Bell(emptyList(), facts(emptyList()).copy(silent = listOf(silent, old, refuses), unreadable = listOf(UnreadableComputer(studio, ComputerName("studio", null), listOf(BellPart.Questions)))), null))
    }

    @Test
    fun `nothing waits`() = looks("bell-nothing") { Shown(Bell(emptyList(), facts(emptyList()).copy(nothingWaits = true), null)) }

    @Test
    fun `no network`() = looks("bell-offline") { Shown(Bell(emptyList(), facts(emptyList()).copy(offline = true, silent = listOf(silent)), null)) }

    @Test
    fun `not read yet`() = looks("bell-reading") { Shown(null) }

    @Test
    fun `everything that can be pressed does what it says`() {
        val heard = ArrayList<Any>()
        val rows = waiting.take(3)
        screen({ Shown(Bell(rows, facts(rows, 3), account), { heard += it }, { heard += it }) }) {
            mainClock.advanceTimeBy(1_000)
            fun press(words: String) = onNodeWithText(words).performTouchInput { click() }
            press("Allow using the key for the printer’s website?")
            press("A computer wants to join your account")
            onNodeWithContentDescription("Newest first").performTouchInput { click() }
            onNodeWithContentDescription("Try again, Couldn’t check with your account. Try again.").performTouchInput { click() }
            press("Asks 2")
            waitForIdle()
            press("May the ramp get its own picture?")
            onNodeWithContentDescription("Close").performTouchInput { click() }
            assertEquals(
                listOf(
                    ToBell.Approval(ApprovalKey(homePc, ApprovalId("1"))), ToBell.Device(laptop), OnBell.Order(BellOrder.NewestFirst), OnBell.CheckAccount, ToBell.Question(QuestionId("b")), ToBell.Close,
                ),
                heard,
            )
        }
    }

    @Test
    fun `a filter shows its own rows, and the badge's number is that of all`() {
        screen({ Shown(bell) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("All 4").assertExists()
            onNodeWithText("Approvals 1").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("May the ramp get its own picture?").assertDoesNotExist()
            onNodeWithText("Allow using the key for the printer’s website?").assertExists()
        }
    }

    /** The first ask is answered elsewhere in the moment in which a finger goes down on it, and the next one would come up below that finger. */
    @Test
    fun `nothing moves under a finger, and what has just moved takes no tap for half a second`() {
        var now by mutableStateOf(bell)
        val heard = ArrayList<ToBell>()
        screen({ Shown(now, goes = { heard += it }) }) {
            mainClock.advanceTimeBy(1_000)
            val first = onNodeWithText("What should the first page of the handout show?")
            val second = onNodeWithText("May the ramp get its own picture?")
            first.performTouchInput { down(center) }
            now = bell.copy(rows = waiting.filterNot { it.key == NeedsKey.Question(QuestionId("a")) })
            waitForIdle()
            first.assertExists()
            first.performTouchInput { up() }
            waitForIdle()
            assertEquals(listOf<ToBell>(ToBell.Question(QuestionId("a"))), heard)
            first.assertDoesNotExist()
            mainClock.autoAdvance = false
            now = bell
            mainClock.advanceTimeBy(100)
            second.performTouchInput { click() }
            assertEquals("it stands there only since a moment", 1, heard.size)
            mainClock.advanceTimeBy(600)
            second.performTouchInput { click() }
            assertEquals(ToBell.Question(QuestionId("b")), heard.last())
        }
    }

    @Test
    fun `an approval that comes above the asks is seen at once`() {
        var now by mutableStateOf(Bell(waiting.drop(1), facts(waiting.drop(1)), null))
        screen({ Shown(now) }) {
            onNodeWithText("Allow using the key for the printer’s website?").assertDoesNotExist()
            now = bell.copy(facts = facts(waiting))
            waitForIdle()
            onNodeWithText("Allow using the key for the printer’s website?").assertIsDisplayed()
        }
    }

    @Test
    fun `a row above which nothing has moved can be pressed at once`() {
        val old = Bell(waiting, facts(waiting), null)
        assertEquals(waiting.size, Steady.moves(old, old))
        assertEquals("the last one is new", 3, Steady.moves(old.copy(rows = waiting.take(3)), old))
        assertEquals("one has other words, so all below it can stand elsewhere", 2, Steady.moves(old, old.copy(rows = waiting.map { if (it == waiting[1]) it.copy(stops = false) else it })))
        assertEquals("a computer above them has come", -1, Steady.moves(old, old.copy(facts = old.facts.copy(silent = listOf(silent)))))
    }
}
