package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.features.LastWord
import io.cortexkit.alfonso.bridge.features.OnVerify
import io.cortexkit.alfonso.bridge.features.VerifyPage
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.verify.Approve
import io.cortexkit.alfonso.bridge.verify.Asks
import io.cortexkit.alfonso.bridge.verify.Back
import io.cortexkit.alfonso.bridge.verify.Close
import io.cortexkit.alfonso.bridge.verify.Decline
import io.cortexkit.alfonso.bridge.verify.Entry
import io.cortexkit.alfonso.bridge.verify.Failure
import io.cortexkit.alfonso.bridge.verify.Review
import io.cortexkit.alfonso.bridge.verify.Said
import io.cortexkit.alfonso.bridge.verify.Scope
import io.cortexkit.alfonso.bridge.verify.Section
import io.cortexkit.alfonso.bridge.verify.Sheet
import io.cortexkit.alfonso.bridge.verify.SheetId
import io.cortexkit.alfonso.bridge.verify.Stage
import io.cortexkit.alfonso.bridge.verify.Touch
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class VerifyTest : AllowingTest() {
    /** No screen can make one, so a test needs the way behind it. */
    private fun id(number: Long) = SheetId::class.java.getDeclaredMethod("box-impl", Long::class.javaPrimitiveType).invoke(null, number) as SheetId

    private val rule = Asks.Text(listOf(Paragraph(listOf(Part.Words("Revoke this permission in Service Connections")))))
    private val folder = Asks.Text(listOf(Paragraph(listOf(Part.Words("Let the project “Garden” use the folder /Users/mila/garden.")))))
    private val german = Asks.Words(
        listOf(
            io.cortexkit.alfonso.bridge.cardwords.Paragraph(
                listOf(
                    Sentence(
                        Language.German,
                        listOf(Piece.Words("Darf das Projekt „"), Piece.Name("Garden", Of.Other, null), Piece.Words("“ den Ordner „"), Piece.Quote("/Users/mila/garden", null), Piece.Words("“ nutzen?")),
                    ),
                ),
            ),
        ),
    )
    private val sheet = Sheet(
        id(3), "ab".repeat(32), "Approvals", rule, Scope.ThisDevice, steady + 281_000, Stage.Open, keyNote = null, Approve.Works, Decline.Works, close = null, back = Back.Declines, failure = null, worksFrom = steady,
    )
    private val review = sheet.copy(
        askedBy = "Settings", scope = Scope.AllDevices, approve = Approve.ReadFirst, close = Close.WithoutAnswering,
        asks = Asks.Review(
            Review(
                "Settings", "A computer’s settings are to change",
                listOf(
                    Section("Service Connections", listOf(Entry("Ask before a plugin sends an email", "from On to Off"), Entry("Longest answer of a plugin", "from 256 KB to 1 MB"))),
                    Section("Agent Coordination", listOf(Entry("Workers at the same time", "from 6 to 12"), Entry("Longest run of a worker", "from 2 hours to 6 hours"))),
                ),
                "3FA-91C",
            ),
        ),
    )

    @Composable
    private fun Shown(page: VerifyPage, does: (OnVerify) -> Unit = {}) {
        ApprovalScreen(site2, null, juniperFace, Means.Fingerprint, { null }, {}, {}, fixtureWords(site2))
        VerifySheet(page, Means.Fingerprint, does, {}, {})
    }

    private fun page(sheet: Sheet?, said: LastWord? = null) = VerifyPage(sheet, ComputerName("home-pc", null), said)
    private fun looks(name: String, sheet: Sheet, on: List<Display> = listOf(Display.Light)) = looks(name, on) { Shown(page(sheet)) }

    @Test fun `after a tap of the person`() = looks("97-verify", sheet, Display.all)
    @Test fun `all devices are asked`() = looks("98-verify-all", sheet.copy(askedBy = "Agents and Projects", asks = folder, scope = Scope.AllDevices, endsAt = steady + 238_000, close = Close.WithoutAnswering))
    @Test fun `in the person's language`() = looks("98b-verify-german", sheet.copy(asks = german, scope = Scope.AllDevices, close = Close.WithoutAnswering))
    @Test fun `it wasn't the person`() = looks("99-verify-failed", sheet.copy(failure = Failure.NotVerified, close = Close.WithoutAnswering, endsAt = steady + 246_000))
    @Test fun `a review`() = looks("100-verify-review", review, listOf(Display.Light, Display.Small))
    @Test fun `on its way`() = looks("verify-approving", sheet.copy(stage = Stage.Approving, approve = Approve.Waits, decline = Decline.Waits, close = Close.AnswerMayHaveArrived))
    @Test fun `it can't be shown`() = looks("verify-cannot-show", sheet.copy(asks = Asks.CannotBeShown, approve = Approve.Not))
    @Test fun `no screen lock`() = looks("verify-no-lock", sheet.copy(approve = Approve.NotHere(NotHere.NoScreenLock)))
    @Test fun `it's over`() = looks("verify-over", sheet.copy(stage = Stage.Over, approve = Approve.Waits, decline = Decline.Waits, close = Close.WithoutAnswering))

    @Test
    fun `verify a pairing or hub change in the phone language`() {
        org.junit.Assume.assumeTrue("These pictures are for language runs", pictureLanguage.isNotEmpty())
        val questions = org.json.JSONObject(checkNotNull(javaClass.getResourceAsStream("/verify-pair-and-hub.json")).bufferedReader().use { it.readText() })
        for (request in listOf("pair", "hub")) {
            val question = questions.getJSONObject(request)
            looks("verify-computer-$request") {
                val language = androidx.compose.ui.platform.LocalConfiguration.current.locales[0].toLanguageTag()
                val askedBy = "Connected Devices"
                val asks = androidx.compose.runtime.remember(question, language) {
                    io.cortexkit.alfonso.bridge.PagesInWords(language).verify(question, askedBy, "home-pc", sheet.computer)
                }
                Shown(page(sheet.copy(askedBy = askedBy, asks = asks, scope = Scope.AllDevices, close = Close.WithoutAnswering)))
            }
        }
    }

    private fun keyStanding(line: String): Sheet {
        fun sentence(value: String) = Sentence(Language.English, listOf(Piece.Words(value)))
        val note = io.cortexkit.alfonso.bridge.approvalwords.Heading(sentence("Confirm this on home-pc"), sentence(line), null)
        return sheet.copy(keyNote = note, approve = Approve.Not, decline = Decline.Not, close = Close.WithoutAnswering, back = Back.Closes)
    }

    @Test fun keyStandingWaits() = looks("verify-key-waits", keyStanding("home-pc hasn’t allowed approvals from this phone yet, so a yes from here doesn’t count."), listOf(Display.Light, Display.Large, Display.Small))

    @Test fun keyStandingNotListed() = looks("verify-key-not-listed", keyStanding("home-pc doesn’t accept approvals from this phone, so a yes from here doesn’t count."), listOf(Display.Light, Display.Large, Display.Small))

    @Test
    fun `a request that can't be shown isn't said to wait for this phone alone`() = screen({ Shown(page(sheet.copy(asks = Asks.CannotBeShown, approve = Approve.Not))) }) {
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
        onNodeWithText("This phone can’t show this request. Look at it and answer it on home-pc.").assertExists()
        onNodeWithText("Only this phone can answer this request.").assertDoesNotExist()
    }

    @Test
    fun `each touch goes to the core with the sheet that it was on`() {
        val heard = ArrayList<OnVerify>()
        var page by mutableStateOf(page(sheet.copy(close = Close.WithoutAnswering)))
        screen({ Shown(page) { heard += it } }) {
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText("Approve").performTouchInput { click() }
            onNodeWithText("Decline").performTouchInput { click() }
            onNodeWithText("Close without answering").performTouchInput { click() }
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            onRoot().performTouchInput { click(Offset(width / 2f, 60f)) }
            waitForIdle()
            assertEquals(listOf(Touch.Approve, Touch.Decline, Touch.Close, Touch.Back, Touch.Beside).map { OnVerify.Touch(id(3), it) }, heard)
            heard.clear()
            page = page(sheet.copy(stage = Stage.Approving, approve = Approve.Waits, decline = Decline.Waits))
            waitForIdle()
            onAllNodesWithText("Approving…")[0].performTouchInput { click() }
            onNodeWithText("Decline").performTouchInput { click() }
            assertEquals("nothing of it works twice", emptyList<OnVerify>(), heard)
        }
    }

    @Test
    fun `the end of a review is said when it was in sight`() {
        val heard = ArrayList<OnVerify>()
        for (display in listOf(Display.Small, Display.Large)) {
            heard.clear()
            screen({ Shown(page(review)) { heard += it } }, display) {
                mainClock.advanceTimeBy(1_000)
                draw()
                assertEquals("$display", emptyList<OnVerify>(), heard)
                var presses = 0
                while (heard.isEmpty() && presses < 20) {
                    onNodeWithText("Scroll down to approve").performTouchInput { click() }
                    mainClock.advanceTimeBy(1_000)
                    draw()
                    presses++
                }
                assertEquals("$display", listOf<OnVerify>(OnVerify.WasRead(id(3))), heard)
            }
        }
    }

    @Test
    fun `the last word is said once`() {
        var ends = 0
        var page by mutableStateOf(page(null, LastWord(1, ComputerName("home-pc", null), Said.Expired)))
        screen({ VerifySheet(page, Means.Fingerprint, {}, {}) { ends++ } }) {
            onNodeWithText("The request expired.").assertExists()
            mainClock.advanceTimeBy(4_000)
            waitForIdle()
            onNodeWithText("The request expired.").assertDoesNotExist()
            assertEquals(1, ends)
            page = page.copy(computer = ComputerName("studio", null))
            waitForIdle()
            onNodeWithText("The request expired.").assertDoesNotExist()
        }
    }
}
