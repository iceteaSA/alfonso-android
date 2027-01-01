package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.style.TextDecoration
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.approval.Allow
import io.cortexkit.alfonso.bridge.approval.AtVault
import io.cortexkit.alfonso.bridge.approval.By
import io.cortexkit.alfonso.bridge.approval.At as CardAt
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Ending
import io.cortexkit.alfonso.bridge.approval.FieldState
import io.cortexkit.alfonso.bridge.approval.Gone
import io.cortexkit.alfonso.bridge.approval.Line
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.NoYes
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approval.OpenedText
import io.cortexkit.alfonso.bridge.approval.Fact
import io.cortexkit.alfonso.bridge.approval.Fonso
import io.cortexkit.alfonso.bridge.approval.Outcome
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.ProgramsAre
import io.cortexkit.alfonso.bridge.approval.RowsId
import io.cortexkit.alfonso.bridge.approval.State
import io.cortexkit.alfonso.bridge.approval.Tap
import io.cortexkit.alfonso.bridge.approval.TextId
import io.cortexkit.alfonso.bridge.approval.TextIs
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.approval.Version
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.bridge.approvalwords.Covers
import io.cortexkit.alfonso.bridge.approvalwords.SpendsFor
import io.cortexkit.alfonso.bridge.approvalwords.VaultHoldWords
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.signed.PermissionLine
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(androidx.compose.ui.test.ExperimentalTestApi::class)
class ApprovalTest : AllowingTest() {
    private val faces = { id: String -> Face("$id.png", null) }

    @androidx.compose.runtime.Composable
    private fun Shown(page: Page, text: OpenedText? = null, does: (OnApproval) -> Unit = {}, goes: (ToApproval) -> Unit = {}, vaultHold: VaultHoldWords? = null) =
        ApprovalScreen(page, text, juniperFace, Means.Fingerprint, faces, does, goes, fixtureWords(page), vaultHold = vaultHold)

    /** Drawn once before, because only then the page knows whether its end is in sight, and what stands at its foot. */
    private fun looks(name: String, page: Page, text: OpenedText? = null, on: List<Display> = listOf(Display.Light)) = looks(name, on, before = { draw() }) { Shown(page, text) }

    private fun androidx.compose.ui.test.AndroidComposeUiTest<androidx.activity.ComponentActivity>.toTheEnd() = repeat(3) {
        onRoot().performTouchInput { swipeUp(startY = height * 0.55f, endY = height * 0.15f) }
        waitForIdle()
    }

    // ---- Pictures ----

    @Test fun `a mail`() = looks("80-mail", mailUnread, mailText, Display.all)
    @Test fun `mail at its end`() = looks("81-mail-read", before = { toTheEnd() }) { Shown(mailRead, mailText) }
    @Test fun `mail opening`() = looks("82-mail-opening", mail(TextIs.Opening))
    @Test fun `mail failed`() = looks("83-mail-failed", mail(TextIs.Failed))
    @Test
    fun `whose spending limit it is, and who has filed the request`() {
        fun limit(title: String, of: String, spent: String) = page(
            Who.Fonso(Fonso("agent_juniper", "Juniper", needsId = false)), "studio",
            what(title = title, facts = listOf(Fact(words("Daily limit"), words(of)), Fact(words("Spent today"), words(spent)))),
            listOf(offer("once", "Allow once"), offer("no", "Decline", allows = false)),
        )
        fun said(text: String) = io.cortexkit.alfonso.bridge.sentences.Sentence(io.cortexkit.alfonso.bridge.sentences.Language.English, listOf(io.cortexkit.alfonso.bridge.sentences.Piece.Words(text)))
        fun looks(name: String, page: Page, covers: Covers, whose: String) = looks(name, before = { draw() }) {
            val words = fixtureWords(page)
            val more = words.copy(head = words.head.copy(filedBy = said("From Spending Tracker")), spendsFor = listOf(SpendsFor(covers, said(whose))))
            ApprovalScreen(page, null, juniperFace, Means.Fingerprint, faces, {}, {}, more)
        }
        looks("311-limit", limit("This Fonso reached its $5.00 daily limit. This needs about $2.00 more. Allow it once?", "$5.00", "$4.10"), Covers.Fonso("agent_juniper"), "For Juniper")
        looks("312-limit-key", limit("This sign-in reached its $15.00 daily limit. This needs about $0.40 more. Allow it once?", "$15.00", "$14.92"), Covers.SignIn, "OpenRouter · work")
    }

    @Test fun `mail with a sign that nobody sees`() = looks("mail-trick", mailRead, trickText)
    @Test fun `a command outside`() = looks("84-escape", escape(), on = listOf(Display.Light, Display.Large, Display.Small))

    @Test fun `the command card explains marked characters and names the choices on it`() {
        fun marked() = escape().let { page ->
            val what = checkNotNull(page.what)
            val command = checkNotNull(what.command)
            fun path(before: String, after: String) = Paragraph(listOf(Part.Words(before), Part.Lookalike("а"), Part.Words(after)))
            val marks = command.marked.copy(lines = listOf(path("m", "ke report")), folder = path("/Users/mila/g", "rden"), shell = path("/bin/b", "sh"))
            val programs = checkNotNull(page.programs)
            page.copy(hasLookalikes = true, what = what.copy(command = command.copy(marked = marks)), programs = programs.copy(
                markedProject = marks.folder, markedPrograms = listOf(path("/usr/bin/m", "ke")),
                worktrees = programs.worktrees?.copy(markedFolders = listOf(path("/Users/mila/g", "rden-spring"))),
            ))
        }
        val page = marked()
        val warning = "Underlined characters can look like other characters."
        looks("escape-lookalikes", page, on = Display.all + Display.LargeDark)
        screen({ Shown(page) }, Display.Long) {
            onNodeWithText("$warning Check them before you tap Run once or Always allow.").assertIsDisplayed()
            onNodeWithContentDescription("mаke report").assertIsDisplayed()
            onNodeWithText("Run once").assertIsDisplayed()
            for (text in listOf("mаke report", "/bin/bаsh", "/usr/bin/mаke", "/Users/mila/gаrden-spring")) {
                val layout = mutableListOf<TextLayoutResult>()
                onNodeWithContentDescription(text, useUnmergedTree = true).performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(layout) }
                val marked = layout.single().layoutInput.text
                val underlined = marked.spanStyles.filter { it.item.textDecoration == TextDecoration.Underline }
                assertEquals(listOf("а"), underlined.map { marked.text.substring(it.start, it.end) })
            }
        }
        screen({ Shown(page.copy(options = page.options.filterNot { it.isDangerous })) }, Display.Long) {
            onNodeWithText("$warning Check them before you tap Run once.").assertIsDisplayed()
        }
        screen({ Shown(page.copy(options = page.options.filterNot { it.allows })) }, Display.Long) {
            onNodeWithText(warning).assertIsDisplayed()
            onNodeWithText("Run once").assertDoesNotExist()
        }
    }

    @Test fun `a field to type into`() = looks("typed-empty", typed(FieldState.Empty))
    @Test fun `a field emptied after a send`() = looks("typed-cleared", typed(FieldState.Empty, cleared = true))

    @Test fun `typing leaves the editor and both answers in reach`() {
        var page by mutableStateOf(typed(FieldState.Empty))
        looks("typed-writing", listOf(Display.Keyboard, Display.KeyboardLarge), before = {
            onNode(hasScrollToIndexAction()).performScrollToIndex(2)
            onNode(hasSetTextAction()).performTouchInput { click() }
            onNode(hasSetTextAction()).performTextInput("invented value")
            waitForIdle()
            onNode(hasSetTextAction()).assertIsDisplayed()
            onNodeWithText("Send").assertIsDisplayed()
            onNodeWithText("Decline").assertIsDisplayed()
        }) {
            Shown(page, does = { if (it is OnApproval.FieldChanged && it.bytes > 0) page = typed(FieldState.Ready) })
        }
    }

    @Test fun `the first dangerous yes does not take the text`() {
        val state = typed(FieldState.Ready)
        val yes = state.options.first().copy(isDangerous = true, takesTwoTaps = true)
        var first: OnApproval? = null
        Taps({ state.copy(options = listOf(yes)) }, { first = it }).answer(yes.id, state.what!!.field!!.version, null)
        assertEquals(OnApproval.Tap(Tap(state.version, state.choices, yes.id)), first)
    }

    @Test fun `a field reports byte counts and hands over its value only on send`() {
        var page by mutableStateOf(typed(FieldState.Empty))
        val taps = ArrayList<OnApproval>()
        var length = 0L
        var matches = false
        var used: ByteArray? = null
        screen({ Shown(page, does = {
            when (it) {
                is OnApproval.FieldChanged -> { length = it.bytes; page = typed(if (it.bytes == 0L) FieldState.Empty else FieldState.Ready) }
                is OnApproval.Send -> { used = it.typed.bytes.array; matches = it.typed.bytes.array.contentEquals("é".encodeToByteArray()) }
                else -> taps += it
            }
        }) }) {
            onNodeWithText("Send").assertIsNotEnabled().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Type it first."))
            onNode(hasSetTextAction()).performTextInput("é")
            waitForIdle()
            assertEquals(2L, length)
            onNodeWithText("Decline").performTouchInput { click() }
            assertEquals(listOf(OnApproval.Tap(Tap(page.version, page.choices, "decline"))), taps)
            assertEquals(null, used)
            onNodeWithText("Send").performTouchInput { click() }
            assertEquals(true, matches)
            assertEquals(true, used?.all { it == 0.toByte() })
            runOnIdle {
                val cleared = typed(FieldState.Empty, cleared = true)
                val what = cleared.what!!
                page = cleared.copy(what = what.copy(field = what.field!!.copy(version = Version(3))))
            }
            onNodeWithText("Type it here").assertIsDisplayed()
            onNodeWithText("Send").assertIsNotEnabled()
        }
    }
    @Test fun `escape after the first tap`() = looks("85-escape-armed", before = { toTheEnd() }) { Shown(escape(isTicked = true, isArmed = true)) }
    @Test fun `escape with programs that nobody sees`() = looks("escape-hidden", listOf(Display.Long)) { Shown(escape(are = ProgramsAre.NotVisible)) }
    @Test fun `an everyday yes`() = looks("196-site", site)

    /** What the headline names already doesn't stand below it once more. */
    @Test fun `a headline that names the app`() = looks("196-app", editor)
    @Test fun `mail for good`() = looks("197-mail-for-good", mailForGood)
    @Test fun `fonsos to tick`() = looks("198-ticks", pickingRows(wasRead = true), on = listOf(Display.Light, Display.Large))
    @Test fun `ticks before their end`() = looks("ticks-to-the-end", pickingRows(wasRead = false))
    @Test fun `the last finger`() = looks("then-a-tap", mailForGood.copy(options = mailForGood.options.map { if (it.id == "anna") it.copy(thenATapIsEnough = true) else it }))
    @Test fun `many rows on their sheet`() = looks("many-rows-sheet", before = { onNodeWithText("Install").performTouchInput { click() } }) { Shown(manyRows(wasRead = false)) }
    @Test fun `ticks being read`() = looks("ticks-reading", picking(TicksAllow.Reading))
    @Test fun `ticks not read`() = looks("ticks-not-read", picking(TicksAllow.NotRead))
    @Test fun `nobody ticked`() = looks("ticks-none", picking(null, emptyList(), isReady = false))
    @Test fun `many rows`() = looks("many-rows", manyRows(wasRead = false))
    @Test fun `one secret`() = looks("12-secret", secret())
    @Test fun `several secrets`() = looks("24-secrets", secrets(), on = Display.all)
    @Test fun `a login of which a yes presses the button too`() = looks("24-logins", logins)
    @Test fun `one left out for long`() = looks("25-secrets-long", secrets(on = 1, length = "permanent"))
    @Test fun `a command as administrator`() = looks("26-sudo", sudo())
    @Test fun `sudo at the vault`() = looks("27-asking-vault", sudo(State.AtTheVault(AtVault.Asking)))
    @Test fun `sudo lost`() = looks("28-vault-unsure", sudo(State.AtTheVault(AtVault.Unsure)))
    @Test fun `sudo allowed and not heard`() = looks("vault-not-heard", sudo(State.AtTheVault(AtVault.NotHeard)))
    @Test fun `a login elsewhere`() = looks("ssh", ssh())
    @Test fun `a permission`() = looks("permission", grant)
    @Test fun `an automation`() = looks("flow", listOf(Display.Long)) { Shown(flow) }
    @Test fun `access to the vault`() = looks("vault-access", access)
    @Test fun `changed settings`() = looks("214-settings", settings(), on = Display.all)
    @Test fun `settings and one more`() = looks("215-settings-more", settings(Line.Replaced))
    @Test fun `something newer`() = looks("31-newer", newer)

    @Test fun `no screen lock`() = looks("no-lock", sudo().let { it.copy(signed = it.signed!!.copy(yes = null, noYes = NoYes.NotHere(NotHere.NoScreenLock))) })

    @Test
    fun android10BiometricReasonsAreShownOnACard() {
        for ((check, why, words) in listOf(
            Triple(NoCheck.NoFinger, NotHere.NoFinger, "Add a fingerprint or your face"),
            Triple(NoCheck.NoSensor, NotHere.NoSensor, "no sensor for either"),
        )) {
            val before = sudo()
            val unavailable = before.copy(signed = before.signed!!.copy(yes = null, noYes = NoYes.NotHere(why)))
            screen({ Shown(unavailable) }) { onNodeWithText(words, substring = true).assertExists() }
            screen({ Shown(before.copy(line = Line.NoCheck(check))) }) { onNodeWithText(words, substring = true).assertExists() }
        }
    }
    @Test fun `a word at the vault first`() = looks("vault-word", before = { draw() }) {
        val phone = "5f1c 22aa 90be"
        val page = sudo().let { it.copy(signed = it.signed!!.copy(yes = null, noYes = NoYes.NotHere(NotHere.VaultWantsAWord(phone)))) }
        val text = "Confirm this phone on studio first. Until then, its secrets can’t be used from this phone. " +
            "On studio, open Computers and allow vault use for this phone, or run the command below."
        val words = VaultHoldWords(Sentence(Language.English, listOf(Piece.Words(text))), "ck callosum vault-hold clear $phone")
        Shown(page, vaultHold = words)
    }
    @Test fun `choices that can't be given`() = looks("pale", mailForGood.copy(options = mailForGood.options.map { if (it.signs == null) it else it.copy(pale = Pale.ComputerTooOld, isReady = false) }))
    @Test fun `just now`() = looks("line-changed", site2.copy(line = Line.Changed))
    @Test fun checking() = looks("checking", site2.copy(state = State.Checking("once"), options = emptyList()))
    @Test fun sending() = looks("sending", site2.copy(state = State.Sending("once")))
    @Test fun lost() = looks("not-known", site2.copy(state = State.NotKnown, options = emptyList()))
    @Test fun allowed() = looks("allowed", ended(Ending.Allowed(CardText("Open it once", CardAt.Piece)), outcome = Outcome.Done))
    @Test fun `allowed for good`() =
        looks("allowed-for-good", ended(Ending.Allowed(null), outcome = null, lasting = listOf(PermissionLine("Juniper may read pages on tides.example.", emptyList()))))
    @Test fun declined() = looks("declined-elsewhere", ended(Ending.Declined(null), By.AnotherDevice))
    @Test fun expired() = looks("expired", ended(Ending.Expired, By.Nobody, newer = "el_2"))
    @Test fun away() = looks("away", page(null, "studio", null, state = State.Away))
    @Test fun gone() = looks("gone", page(null, "studio", null, state = State.Gone(Gone.NotThere)))
    @Test fun looking() = looks("looking", page(null, "studio", null, state = State.Looking))

    // ---- What a press does ----

    @Test
    fun `an answer names the page that was seen`() {
        val heard = ArrayList<OnApproval>()
        screen({ Shown(site, does = { heard += it }) }) {
            onNodeWithText("Open it once").performTouchInput { click() }
            onNodeWithText("Always allow").performTouchInput { click() }
            onNodeWithText("Not now").performTouchInput { click() }
            assertEquals(listOf("once", "always", "no").map { OnApproval.Tap(Tap(site.version, site.choices, it)) }, heard)
        }
    }

    @Test
    fun `a page that changes under the finger gets the answer to the one before`() {
        val heard = ArrayList<OnApproval>()
        var page by mutableStateOf(site2)
        screen({ Shown(page, does = { heard += it }) }) {
            onNodeWithText("Open it once").performTouchInput { down(center) }
            page = site2.copy(version = Version(2), line = Line.Changed)
            waitForIdle()
            onNodeWithText("Open it once").performTouchInput { up() }
            // The core throws it away, because it names the version that isn't there any more.
            assertEquals(listOf<OnApproval>(OnApproval.Tap(Tap(Version(1), site.choices, "once"))), heard)
        }
    }

    @Test
    fun `an answer that is on its way can't be given again, and there's no other`() {
        val heard = ArrayList<OnApproval>()
        var page by mutableStateOf(site2)
        screen({ Shown(page, does = { heard += it }) }) {
            onNodeWithText("Open it once").performTouchInput { down(center) }
            page = site2.copy(state = State.Sending("once"))
            waitForIdle()
            onNodeWithText("Open it once").assertDoesNotExist()
            onNodeWithText("Not now").assertDoesNotExist()
            assertEquals(emptyList<OnApproval>(), heard)
        }
    }

    @Test
    fun `the end of a text is said once, when it was in sight, and only then the yes is there`() {
        val heard = ArrayList<OnApproval>()
        var page by mutableStateOf(mailUnread)
        for (display in listOf(Display.Light, Display.Large)) {
            heard.clear()
            page = mailUnread
            screen({ Shown(page, mailText, { heard += it }) }, display) {
                draw()
                assertEquals("$display", emptyList<OnApproval>(), heard)
                onNodeWithText("Send it").assertDoesNotExist()
                var presses = 0
                while (heard.isEmpty() && presses < 20) {
                    onNodeWithText("Scroll down to allow").performTouchInput { click() }
                    mainClock.advanceTimeBy(1_000)
                    draw()
                    presses++
                }
                assertEquals("$display", listOf<OnApproval>(OnApproval.TextWasRead(TextId(7))), heard)
                if (display == Display.Large) assertEquals("a large text needs more than one screen", true, presses > 2)
                page = mailRead
                waitForIdle()
                draw()
                onNodeWithText("Send it", substring = true).performTouchInput { click() }
                assertEquals(OnApproval.Tap(Tap(page.version, page.choices, "send")), heard.last())
                assertEquals(2, heard.size)
            }
        }
    }

    @Test
    fun `new approval words ask the reader to scroll from the top again`() {
        val what = checkNotNull(mailRead.what)
        val title = checkNotNull(what.title).copy(at = io.cortexkit.alfonso.bridge.approval.At.Card("title"))
        val page = mailRead.copy(what = what.copy(title = title))
        val language = io.cortexkit.alfonso.bridge.sentences.Language.German
        val translated = io.cortexkit.alfonso.bridge.sentences.Sentence(language, listOf(io.cortexkit.alfonso.bridge.sentences.Piece.Words("Eine Nachricht senden?")))
        val card = io.cortexkit.alfonso.bridge.ApprovalCard("de", listOf(io.cortexkit.alfonso.bridge.ApprovalCardLine("title",
            io.cortexkit.alfonso.bridge.CardWording.Ours(listOf(io.cortexkit.alfonso.bridge.causes.Paragraph(listOf(translated)))),
        )))
        var isGerman by mutableStateOf(false)
        screen({
            val english = fixtureWords(page)
            val words = if (isGerman) english.copy(head = english.head.copy(title = english.head.title.copy(language = language)), card = card) else english
            ApprovalScreen(page, mailText, juniperFace, Means.Fingerprint, faces, {}, {}, words)
        }, Display.Large) {
            draw()
            repeat(20) {
                val scroll = onAllNodesWithText("Scroll down to allow")
                if (scroll.fetchSemanticsNodes().isNotEmpty()) {
                    scroll[0].performTouchInput { click() }
                    mainClock.advanceTimeBy(1_000)
                    draw()
                }
            }
            onNodeWithText("Send it").assertIsDisplayed()
            isGerman = true
            waitForIdle()
            draw()
            onNodeWithText("Eine Nachricht senden?").assertIsDisplayed()
            onNodeWithText("Scroll down to allow").assertIsDisplayed()
            onNodeWithText("Send it").assertDoesNotExist()
        }
    }

    @Test
    fun `a long command can only be allowed after its end was on the screen, and declined before`() {
        val heard = ArrayList<OnApproval>()
        var page by mutableStateOf(commandOf(longCommand()))
        for (display in listOf(Display.Light, Display.Large)) {
            heard.clear()
            page = commandOf(longCommand())
            screen({ Shown(page, does = { heard += it }) }, display) {
                draw()
                onNodeWithText("Run it once").assertDoesNotExist()
                onNodeWithText("Don’t run it").performTouchInput { click() }
                assertEquals(listOf<OnApproval>(OnApproval.Tap(Tap(page.version, page.choices, "no"))), heard)
                scrollsToAllow()
                onNodeWithText("Run it once").performTouchInput { click() }
                assertEquals(OnApproval.Tap(Tap(page.version, page.choices, "once")), heard.last())
                // Another command under the same card, and its end wasn't seen.
                page = commandOf(longCommand("rm -r /home/mira") + "\necho one\necho two\necho three\necho four\necho five\necho six\necho seven\necho eight\necho nine\necho ten")
                waitForIdle()
                draw()
                onNodeWithText("Run it once").assertDoesNotExist()
            }
        }
    }

    @Test
    fun `a signature waits for the end of the command as well`() {
        val heard = ArrayList<OnApproval>()
        screen({ Shown(sudo(command = longCommand()), does = { heard += it }) }) {
            draw()
            onNodeWithText("Allow once").assertDoesNotExist()
            onNodeWithText("Decline").assertIsDisplayed()
            scrollsToAllow()
            onNodeWithText("Allow once").performTouchInput { click() }
            assertEquals(listOf<OnApproval>(OnApproval.Allow(Allow(Version(1), "once", listOf("r1")))), heard)
        }
    }

    @Test
    fun `what fits on the screen can be allowed at once, also after a look away`() {
        val heard = ArrayList<OnApproval>()
        var page by mutableStateOf(commandOf("make report"))
        screen({ Shown(page, does = { heard += it }) }) {
            draw()
            onNodeWithText("Scroll down to allow").assertDoesNotExist()
            page = page.copy(version = Version(2), line = Line.Changed)
            waitForIdle()
            draw()
            onNodeWithText("Run it once").performTouchInput { click() }
            assertEquals(listOf<OnApproval>(OnApproval.Tap(Tap(Version(2), page.choices, "once"))), heard)
        }
    }

    @Test
    fun `a text that couldn't be opened leaves the no, and another try`() {
        val heard = ArrayList<OnApproval>()
        screen({ Shown(mail(TextIs.Failed), does = { heard += it }) }) {
            onNodeWithText("Try again").performTouchInput { click() }
            onNodeWithText("Don’t send").performTouchInput { click() }
            assertEquals(listOf(OnApproval.LookAgain, OnApproval.Tap(Tap(mailRead.version, mailRead.choices, "no"))), heard)
        }
    }

    @Test
    fun `ticks, switches, lengths and worktrees say which one`() {
        val heard = ArrayList<OnApproval>()
        screen({ Shown(picking(twoMayUseNotion), does = { heard += it }) }) {
            onNodeWithText("Ember").performTouchInput { click() }
            onNodeWithText("Wren").performTouchInput { click() }
            assertEquals(listOf<OnApproval>(OnApproval.Pick(Version(1), "fonsos", "agent_ember", true), OnApproval.Pick(Version(1), "fonsos", "agent_wren", false)), heard)
        }
        heard.clear()
        screen({ Shown(secrets(), does = { heard += it }) }) {
            onNodeWithContentDescription("tide-table").performTouchInput { click() }
            onNodeWithText("For a day").performTouchInput { click() }
            onNodeWithText("Allow both").performTouchInput { click() }
            onNodeWithText("Decline").performTouchInput { click() }
            assertEquals(
                listOf(
                    OnApproval.Switch(Version(1), "r2", false), OnApproval.Length(Version(1), "day"), OnApproval.Allow(Allow(Version(1), "once", listOf("r1", "r2"))),
                    OnApproval.Tap(Tap(Version(1), secrets().choices, "decline")),
                ), heard,
            )
        }
        heard.clear()
        screen({ Shown(escape(), does = { heard += it }) }, Display.Long) {
            onNodeWithText("Also in this project’s other worktrees").performTouchInput { click() }
            onNodeWithText("Always allow these programs for this project").performTouchInput { click() }
            assertEquals(listOf(OnApproval.Worktrees(Version(1), true), OnApproval.Tap(Tap(Version(1), escape().choices, "always_programs"))), heard)
        }
    }

    @Test
    fun `what ticks allow is said to be read when its last line was in sight, and again when it's something else`() {
        val heard = ArrayList<OnApproval>()
        var page by mutableStateOf(pickingRows(wasRead = false))
        screen({ Shown(page, does = { heard += it }) }) {
            draw()
            assertEquals(emptyList<OnApproval>(), heard)
            onNodeWithText("Install").assertDoesNotExist()
            onNodeWithText("Scroll down to allow").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            draw()
            assertEquals(listOf<OnApproval>(OnApproval.RowsWereRead(RowsId(4))), heard)
            page = pickingRows(wasRead = false, id = 9)
            waitForIdle()
            draw()
            assertEquals("it's in sight already", OnApproval.RowsWereRead(RowsId(9)), heard.last())
            assertEquals(2, heard.size)
        }
        heard.clear()
        screen({ Shown(pickingRows(wasRead = false), does = { heard += it }) }, Display.Long) {
            draw()
            assertEquals("also when all of it is in sight at once", listOf<OnApproval>(OnApproval.RowsWereRead(RowsId(4))), heard)
        }
    }

    @Test
    fun `with more rows than fit the yes opens a sheet, and waits there until the last one was seen`() {
        val heard = ArrayList<OnApproval>()
        var page by mutableStateOf(manyRows(wasRead = false))
        screen({ Shown(page, does = { heard += it }) }) {
            onNodeWithText("Install").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            draw()
            assertEquals("nothing was allowed", emptyList<OnApproval>(), heard)
            var presses = 0
            while (heard.isEmpty() && presses < 20) {
                onNodeWithText("Scroll down to allow").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                draw()
                presses++
            }
            assertEquals(listOf<OnApproval>(OnApproval.RowsWereRead(RowsId(5))), heard)
            page = manyRows(wasRead = true)
            waitForIdle()
            onNodeWithText("Scroll down to allow").assertDoesNotExist()
            // The one on the page lies below the sheet and can't be reached.
            onNodeWithText("Install").performTouchInput { click() }
            assertEquals(OnApproval.Tap(Tap(page.version, page.choices, "install")), heard.last())
        }
    }

    @Test
    fun `the exact values of settings are one press away`() {
        screen({ Shown(settings()) }, Display.Long) {
            onNodeWithText("/clock/interval_minutes").assertDoesNotExist()
            onNodeWithText("Exact values").performTouchInput { click() }
            waitForIdle()
            onNodeWithContentDescription("/clock/interval_minutes").assertExists()
        }
    }

    @Test
    fun `whoever chooses that it lasts sees what that means`() {
        var page by mutableStateOf(secrets(on = 1))
        screen({ Shown(page) }, Display.Small) {
            onNodeWithText("Lasts until you revoke it").assertDoesNotExist()
            page = secrets(on = 1, length = "permanent")
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText("Lasts until you revoke it").assertIsDisplayed()
        }
    }

    @Test
    fun `a choice that can't be given does nothing, and the others work`() {
        val heard = ArrayList<OnApproval>()
        val page = mailForGood.copy(options = mailForGood.options.map { if (it.id != "anna") it else it.copy(pale = Pale.ComputerTooOld, isReady = false) })
        screen({ Shown(page, does = { heard += it }) }) {
            onNodeWithText("anna@harbour-print.example.", substring = true).assertIsNotEnabled().performTouchInput { click() }
            assertEquals(emptyList<OnApproval>(), heard)
            onNodeWithText("Send it once").performTouchInput { click() }
            assertEquals(1, heard.size)
        }
    }

    @Test
    fun `where it leads`() {
        val heard = ArrayList<ToApproval>()
        screen({ Shown(ended(Ending.Expired, By.Nobody, newer = "el_2"), goes = { heard += it }) }) {
            onNodeWithText("Open the newer one").performTouchInput { click() }
            onNodeWithContentDescription("Close").performTouchInput { click() }
        }
        screen({ Shown(ended(Ending.Allowed(null), lasting = listOf(PermissionLine("Juniper may read.", emptyList()))), goes = { heard += it }) }) {
            onNodeWithText("Open Permissions").performTouchInput { click() }
        }
        screen({ Shown(sudo().let { it.copy(signed = it.signed!!.copy(yes = null, noYes = NoYes.NotHere(NotHere.NoScreenLock))) }, goes = { heard += it }) }) {
            onNodeWithText("Open settings").performTouchInput { click() }
        }
        val held = sudo().let { it.copy(signed = it.signed!!.copy(yes = null, noYes = NoYes.NotHere(NotHere.VaultWantsAWord("ab")))) }
        val text = "Confirm this phone on studio first."
        val vaultHold = VaultHoldWords(Sentence(Language.English, listOf(Piece.Words(text))), "ck callosum vault-hold clear ab")
        screen({ Shown(held, goes = { heard += it }, vaultHold = vaultHold) }) {
            onNodeWithText(text).assertExists()
            onNodeWithText("Copy").performTouchInput { click() }
        }
        assertEquals(listOf(ToApproval.Newer("el_2"), ToApproval.Close, ToApproval.Permissions, ToApproval.LockSettings, ToApproval.Copy("ck callosum vault-hold clear ab")), heard)
    }

    @Test
    fun `a yes to a text is pressed only on the page that has it`() {
        // The text goes off the screen as soon as the core takes it back, and with it the yes.
        var text by mutableStateOf<OpenedText?>(mailText)
        var page by mutableStateOf(mailRead)
        screen({ Shown(page, text) }) {
            onNodeWithText("To: office@harbour-print.example").assertExists()
            text = null
            page = mail(TextIs.Opening)
            waitForIdle()
            onNodeWithText("To: office@harbour-print.example").assertDoesNotExist()
            onNodeWithText("Send it").assertDoesNotExist()
        }
    }

    @Test
    fun `a covered touch does nothing, and no other window may lie over it`() {
        var isOpen by mutableStateOf(true)
        screen({ if (isOpen) Shown(mailUnread, mailText) }) {
            fun window() = checkNotNull(activity).window
            val secure = android.view.WindowManager.LayoutParams.FLAG_SECURE
            assertEquals(true, window().decorView.filterTouchesWhenObscured)
            assertEquals(secure, window().attributes.flags and secure)
            isOpen = false
            waitForIdle()
            assertEquals(false, window().decorView.filterTouchesWhenObscured)
            assertEquals(0, window().attributes.flags and secure)
        }
    }
}
