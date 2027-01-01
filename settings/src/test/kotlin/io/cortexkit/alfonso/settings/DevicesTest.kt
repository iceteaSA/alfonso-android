@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.features.ComputerDevicesPage
import io.cortexkit.alfonso.bridge.features.DevicesAction
import io.cortexkit.alfonso.bridge.features.DevicesBlocked
import io.cortexkit.alfonso.bridge.features.DevicesButton
import io.cortexkit.alfonso.bridge.features.DevicesConfirmation
import io.cortexkit.alfonso.bridge.features.DevicesIcon
import io.cortexkit.alfonso.bridge.features.DevicesLink
import io.cortexkit.alfonso.bridge.features.DevicesNotSent
import io.cortexkit.alfonso.bridge.features.DevicesOffer
import io.cortexkit.alfonso.bridge.features.DevicesOutcome
import io.cortexkit.alfonso.bridge.features.DevicesPeer
import io.cortexkit.alfonso.bridge.features.DevicesRefusal
import io.cortexkit.alfonso.bridge.features.DevicesRename
import io.cortexkit.alfonso.bridge.features.DevicesResult
import io.cortexkit.alfonso.bridge.features.DevicesRow
import io.cortexkit.alfonso.bridge.features.DevicesSection
import io.cortexkit.alfonso.bridge.features.DevicesStatus
import io.cortexkit.alfonso.bridge.features.OnComputerDevices
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The devices that are paired with a computer. The core sends finished sentences, and these are its English ones. */
class DevicesTest : ScreenTest() {
    private fun say(vararg pieces: Any) = Sentence(Language.English, pieces.map { it as? Piece ?: Piece.Words(it as String) })
    private fun named(name: String) = Piece.Name(name, Of.Computer, null)
    private val here = named("studio")
    private fun button(label: String, handle: Long?) = DevicesButton(say(label), handle)
    private fun peer(name: String, fingerprint: String = LAPTOP) = DevicesPeer(fingerprint, name, duplicateName = false)

    private val rename = DevicesRename(
        label = say("Name"), main = null, name = "Studio at home", noName = say("No name"), button = button("Rename", 11), why = null, blocked = null,
        ask = say("Rename ", here), text = say("Your other devices show the new name, too."), save = say("Save"), cancel = say("Cancel"),
    )
    private val notNow = say(here, " can’t do this right now.")
    private fun row(name: Any, fingerprint: String, icon: DevicesIcon, handle: Long?, vararg details: Sentence, why: Sentence? = null) = DevicesRow(
        fingerprint, duplicateName = false, icon, say(name), details.toList(), button("Unpair", handle), why, if (handle == null) DevicesBlocked.Offer(DevicesOffer.Unavailable) else null,
    )
    private val connected = say("Connected")
    private val rows = listOf(
        row(named("Laptop"), LAPTOP, DevicesIcon.Computer, 21, say("Main computer"), say("Last seen: ", Piece.Time(now - 3 * HOUR, TimeForm.Moment))),
        row(named("Attic · 42bb44f0"), ATTIC, DevicesIcon.Computer, 22, connected),
        row(named("Phone · bae93fea"), "bae93fea55d04c7f9c41aa02c5b7e611", DevicesIcon.Phone, null, connected,
            why = say("This phone can’t approve anything on ", here, " yet, so it can’t unpair this device.")),
        row(named("Phone · f607f615"), "f607f615b3f84b0e8a50c7d14e9ab322", DevicesIcon.Phone, 24, say("Not connected")),
        row(say("Device without a name · 7f343b4e").pieces.single(), "7f343b4e0a624f718c3b95d2e7f08c11", DevicesIcon.Phone, 25, say("Simulator"), say("Not connected")),
        row(named("Glasses"), "91c07ad2e6834a5cb7f0d31a48be5509", DevicesIcon.Unknown, null, connected, why = notNow),
        row(named("Pocket phone"), "3f9c7b20a1d24e5f8a6b0c1d2e3fa1d2", DevicesIcon.Phone, null, say("This phone")).copy(button = null, blocked = null),
    )
    private val missing = DevicesLink(LAPTOP, ATTIC, say(named("Laptop"), " isn’t paired with ", named("Attic · 42bb44f0")), button("Pair them", 31), null, null)
    private val permissions = say("What each device may do is set on the computer.")
    private val section = DevicesSection(say("Devices"), rename, rows, listOf(missing), listOf(permissions))
    private val page = ComputerDevicesPage(studioKey, DevicesStatus.Current, section, approvalKey = null, busy = false, confirmation = null, outcome = null)

    private fun question(handle: Long, name: String = "Laptop", check: Boolean = false) = DevicesConfirmation(
        handle, peer("studio", ATTIC), peer(name), check, say("Unpair ", named(name), " from ", here, "?"),
        listOfNotNull(
            say("The two devices won’t be able to reach each other until you pair them again."),
            say("The device you’re unpairing can approve requests on this computer. Your phone will ask you to verify your identity.").takeIf { check },
        ),
        say("Unpair"), say("Cancel"),
    )
    private fun came(action: DevicesAction, result: DevicesResult, vararg text: Any) =
        page.copy(outcome = DevicesOutcome(peer("studio", ATTIC), action, null, result, if (text.isEmpty()) null else say(*text)))

    private val offline = page.copy(
        status = DevicesStatus.Waiting(DevicesBlocked.Offline),
        section = section.copy(
            rename = rename.copy(button = button("Rename", null)), links = listOf(missing.copy(button = button("Pair them", null))),
            // Who is connected is only said of a current reading.
            rows = rows.map { row -> row.copy(button = row.button?.copy(handle = null), why = null, details = row.details - setOf(connected, say("Not connected"))) },
            lines = listOf(say(here, " isn’t connected, so nothing can be changed here now."), permissions),
        ),
    )

    private val beside = BesideComputer(listOf("Moss", "Tally"), fingerprint = null, program = null)
    private fun on(page: ComputerDevicesPage?, number: Long = 1, editor: NameEditor = NameEditor(), does: (OnComputer) -> Unit = {}): @Composable () -> Unit =
        { ComputerScreen(studio, beside.copy(devices = DevicesOnPage(studioKey, page, number, editor)), does, {}) }

    private fun AndroidComposeUiTest<ComponentActivity>.sees(what: SemanticsMatcher) = onNode(hasScrollToNodeAction()).performScrollToNode(what).let { onNode(what) }
    private fun buttonOf(label: String, about: String) = hasContentDescription("$label, $about") and hasClickAction()
    private fun AndroidComposeUiTest<ComponentActivity>.settles() {
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
    }
    private fun AndroidComposeUiTest<ComponentActivity>.back() {
        runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
        settles()
    }
    private val everywhere = Display.all + Display.LargeDark

    @Test
    fun keyStandingCard() {
        val note = io.cortexkit.alfonso.bridge.approvalwords.Heading(
            say("studio doesn’t accept approvals from this phone"),
            say("Confirm changes to settings and “Verify it’s you” on studio itself. If you ask again, studio asks once more after the next approval from this phone."),
            null,
        )
        val words = io.cortexkit.alfonso.bridge.approvalwords.AskAgainWords(note, say("Ask again"), null)
        val card = io.cortexkit.alfonso.bridge.features.ApprovalKeyCard(canPress = true, isUnderWay = false, words = words)
        val onlyCard = page.copy(section = null, status = DevicesStatus.Unsupported, approvalKey = card)
        val displays = listOf(Display.Light, Display.Large, Display.Small)
        looks("computer-key-standing", displays, content = on(onlyCard))
        val failed = card.copy(words = words.copy(failed = say("That didn’t work. Nothing has changed on studio.")))
        looks("computer-key-standing-failed", displays, content = on(onlyCard.copy(approvalKey = failed)))
    }

    @Test
    fun `the devices of a computer`() {
        looks("304-devices", listOf(Display.Long), content = on(page))
        // With usual letters the end of the page shows these, too.
        looks("304-devices-rows", listOf(Display.Large, Display.LargeDark), before = { sees(hasText("Phone · bae93fea")) }, content = on(page))
        looks("304-devices-end", everywhere, before = { sees(hasText("Remove from this phone")) }, content = on(page))
        looks("304-devices-offline", listOf(Display.Long), content = on(offline))
        looks("304-devices-only-read", listOf(Display.Long), content = on(page.copy(section = section.copy(
            rename = rename.copy(name = null, button = null), rows = rows.map { it.copy(button = null, why = null) }, links = listOf(missing.copy(button = null)),
        ))))
        val reading = section.copy(rename = null, rows = emptyList(), links = emptyList(), lines = listOf(say("Reading the devices…")))
        looks("304-devices-reading", listOf(Display.Long), content = on(page.copy(status = DevicesStatus.Waiting(DevicesBlocked.NoReading), section = reading)))
    }

    @Test
    fun `the main computer can be this one and the label never becomes part of its name`() {
        for (name in listOf("Studio at home", null)) {
            val own = rename.copy(name = name, main = say("Main computer"))
            val here = section.copy(rename = own, rows = rows.takeLast(1), links = emptyList())
            val editor = NameEditor()
            screen(on(page.copy(section = here), editor = editor), Display.Long) {
                onAllNodesWithText("Main computer", substring = true).assertCountEquals(1)
                onNodeWithText("${name ?: "No name"} · Main computer").assertExists()
                edits(null)
                assertEquals(name.orEmpty(), editor.draft?.text)
            }
        }
    }

    @Test
    fun `devices that only their whole fingerprints tell apart`() {
        val same = listOf(LAPTOP, "a3b19c04f7d24e6080c1d2e3f4a5b6c8").mapIndexed { at, its -> row(named("Workshop computer · $its"), its, DevicesIcon.Computer, 40L + at, connected) }
        val link = missing.copy(right = same[1].fingerprint, text = say(same[0].name.pieces.single(), " isn’t paired with ", same[1].name.pieces.single()))
        looks(
            "304-devices-fingerprints", everywhere, before = { sees(hasContentDescription("Pair them", substring = true) and hasClickAction()) },
            content = on(page.copy(section = section.copy(rows = same, links = listOf(link)))),
        )
    }

    @Test
    fun `what came of a change stands below what it was about`() {
        val unpaired = DevicesAction.Unpair(peer("Phone · f607f615"), check = false)
        looks("304-devices-renamed", listOf(Display.Long), content = on(came(DevicesAction.Rename, DevicesResult.Confirmed, "The computer is called ", named("Workshop"), " now.")))
        looks("304-devices-unpair-unknown", listOf(Display.Long), content = on(came(unpaired, DevicesResult.Unknown, "It isn’t known whether this worked.")))
        looks("304-devices-not-paired", listOf(Display.Long), content = on(came(
            DevicesAction.Introduce(peer("Laptop"), peer("Attic", ATTIC)), DevicesResult.Refused(DevicesRefusal.Unavailable), here, " can’t do this right now.",
        )))
        val words = "Something changed meanwhile, so nothing was done. Look at the list again."
        for (action in listOf(DevicesAction.Rename, unpaired, DevicesAction.Introduce(peer("Laptop"), peer("Attic", ATTIC)))) {
            screen(on(came(action, DevicesResult.NotSent(DevicesNotSent.Superseded), words)), Display.Long) { onAllNodesWithText(words).assertCountEquals(1) }
        }
        // Somebody who has taken it back knows that.
        screen(on(came(unpaired, DevicesResult.Cancelled)), Display.Long) { onAllNodesWithText("Phone · f607f615").assertCountEquals(1) }
    }

    @Test
    fun `the question before unpairing and the editor for the name`() {
        looks("305-unpair", everywhere, content = on(page.copy(busy = true, confirmation = question(51))))
        looks("305-unpair-check", listOf(Display.Light, Display.Large, Display.Small), content = on(page.copy(busy = true, confirmation = question(51, "Phone · f607f615", check = true))))
        // Each picture begins without a draft.
        val edited = @Composable { on(page, editor = remember { NameEditor() })() }
        looks("306-rename", everywhere + Display.Keyboard, before = { sees(buttonOf("Rename", "Name")).performTouchInput { click() } }, content = edited)
        looks("306-rename-discard", before = {
            sees(buttonOf("Rename", "Name")).performTouchInput { click() }
            settles()
            onNode(hasSetTextAction()).performTextReplacement("Workshop")
            waitForIdle()
            back()
        }, content = edited)
    }

    @Test
    fun `each button gives back its own handle`() {
        val heard = ArrayList<OnComputer>()
        screen(on(page) { heard += it }, Display.Long) {
            assertEquals("opening the page changes nothing", emptyList<OnComputer>(), heard)
            for (name in listOf("Laptop", "Attic · 42bb44f0", "Phone · f607f615")) onNode(buttonOf("Unpair", name)).performTouchInput { click() }
            onNode(buttonOf("Pair them", "Laptop isn’t paired with Attic · 42bb44f0")).performTouchInput { click() }
            val expected = listOf(21L, 22L, 24L).map(OnComputerDevices::Unpair) + OnComputerDevices.PairThem(31)
            assertEquals(expected.map { OnComputer.Devices(studioKey, it) }, heard)
            // The phone itself has nothing to press.
            onAllNodes(buttonOf("Unpair", "Pocket phone")).assertCountEquals(0)
            onAllNodes(hasSetTextAction()).assertCountEquals(0)
        }
    }

    @Test
    fun `nothing can be pressed without a handle, on an old reading, or while the page is busy`() {
        val stale = page.copy(status = DevicesStatus.Waiting(DevicesBlocked.NoReading))
        for (shown in listOf(offline, stale, page.copy(busy = true))) {
            val heard = ArrayList<OnComputer>()
            val editor = NameEditor()
            screen(on(shown, editor = editor) { heard += it }, Display.Long) {
                val all = listOf(buttonOf("Rename", "Name"), buttonOf("Unpair", "Laptop"), buttonOf("Pair them", "Laptop isn’t paired with Attic · 42bb44f0"))
                for (one in all) onNode(one).assertIsNotEnabled().performTouchInput { click() }
                assertEquals(emptyList<OnComputer>(), heard)
                assertEquals(null, editor.draft)
            }
        }
        // Where only one can't be pressed, TalkBack hears why with that one.
        screen(on(page), Display.Long) {
            onNode(buttonOf("Unpair", "Glasses")).assertIsNotEnabled().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "studio can’t do this right now."))
            onNode(buttonOf("Unpair", "Laptop")).assertIsEnabled()
        }
    }

    @Test
    fun `a button that was replaced below the finger isn't pressed`() {
        var shown by mutableStateOf(page)
        val heard = ArrayList<OnComputer>()
        screen({ on(shown) { heard += it }() }, Display.Long) {
            val laptop = buttonOf("Unpair", "Laptop")
            onNode(laptop).performTouchInput { down(center) }
            shown = page.copy(section = section.copy(rows = rows.map { if (it.fingerprint == LAPTOP) it.copy(button = button("Unpair", 71)) else it }))
            waitForIdle()
            onNode(laptop).performTouchInput { up() }
            assertEquals(emptyList<OnComputer>(), heard)
            onNode(laptop).performTouchInput { click() }
            assertEquals(listOf<OnComputer>(OnComputer.Devices(studioKey, OnComputerDevices.Unpair(71))), heard)
        }
    }

    @Test
    fun `an answer goes to the question that was shown, and leaving it says no`() {
        val asks = page.copy(busy = true, confirmation = question(51))
        fun answers(expected: OnComputerDevices, does: AndroidComposeUiTest<ComponentActivity>.() -> Unit) {
            val heard = ArrayList<OnComputer>()
            screen(on(asks) { heard += it }) {
                settles()
                does()
                waitForIdle()
                assertEquals(listOf<OnComputer>(OnComputer.Devices(studioKey, expected)), heard)
            }
        }
        answers(OnComputerDevices.Confirm(51)) { onNode(hasText("Unpair") and hasClickAction()).performTouchInput { click() } }
        answers(OnComputerDevices.Cancel(51)) { onNode(hasText("Cancel") and hasClickAction()).performTouchInput { click() } }
        answers(OnComputerDevices.Cancel(51)) { back() }
        answers(OnComputerDevices.Cancel(51)) { onNode(SemanticsMatcher.keyIsDefined(SemanticsActions.Dismiss)).performSemanticsAction(SemanticsActions.Dismiss) }
    }

    @Test
    fun `a reused rename handle cannot open a new page's editor under a finger`() {
        var number by mutableStateOf(1L)
        val editor = NameEditor()
        screen({ on(page, number, editor)() }, Display.Long) {
            val rename = buttonOf("Rename", "Name")
            onNode(rename).performTouchInput { down(center) }
            number = 2L
            waitForIdle()
            onNode(rename).performTouchInput { up() }
            waitForIdle()
            assertEquals(null, editor.draft)
            onNode(rename).performTouchInput { click() }
            waitForIdle()
            assertEquals(2L, editor.draft?.number)
        }
    }

    @Test
    fun `a reused confirmation number on a new page needs a fresh press`() {
        var number by mutableStateOf(1L)
        val heard = ArrayList<OnComputer>()
        val ask = page.copy(busy = true, confirmation = question(51))
        screen({ on(ask, number) { heard += it }() }) {
            settles()
            val yes = hasText("Unpair") and hasClickAction()
            onNode(yes).performTouchInput { down(center) }
            number = 2L
            settles()
            onNode(yes).performTouchInput { up() }
            waitForIdle()
            assertEquals(emptyList<OnComputer>(), heard)
            onNode(yes).performTouchInput { click() }
            assertEquals(listOf<OnComputer>(OnComputer.Devices(studioKey, OnComputerDevices.Confirm(51))), heard)
        }
    }

    @Test
    fun `a finger on one question never answers the next one, and an old reading can only be left`() {
        var shown by mutableStateOf(page.copy(busy = true, confirmation = question(51)))
        val heard = ArrayList<OnComputer>()
        screen({ on(shown) { heard += it }() }) {
            settles()
            val yes = hasText("Unpair") and hasClickAction()
            onNode(yes).performTouchInput { down(center) }
            shown = page.copy(busy = true, confirmation = question(52, "Attic · 42bb44f0"))
            settles()
            onNodeWithText("Unpair Attic · 42bb44f0 from studio?").assertExists()
            // The finger is lifted from the sheet that is there now.
            onNode(yes).performTouchInput { up() }
            waitForIdle()
            assertEquals(emptyList<OnComputer>(), heard)
            onNode(yes).performTouchInput { click() }
            assertEquals(listOf<OnComputer>(OnComputer.Devices(studioKey, OnComputerDevices.Confirm(52))), heard)
            heard.clear()
            shown = shown.copy(status = DevicesStatus.Waiting(DevicesBlocked.Offline))
            waitForIdle()
            onNode(yes).assertIsNotEnabled()
            shown = page
            settles()
            onAllNodesWithText("Unpair Attic · 42bb44f0 from studio?").assertCountEquals(0)
            assertEquals("a question that has gone needs no answer", emptyList<OnComputer>(), heard)
        }
    }

    @Test
    fun `without a section there is no group, and the page of another computer is never shown here`() {
        val editor = NameEditor().apply { draft = NameDraft(1, 11, rename, "Workshop") }
        val others = page.copy(computer = homeKey, confirmation = question(51))
        val beside = listOf(
            null, DevicesOnPage(studioKey, null, 1, NameEditor()), DevicesOnPage(studioKey, page.copy(status = DevicesStatus.Unsupported, section = null), 1, NameEditor()),
            DevicesOnPage(studioKey, others, 1, NameEditor()), DevicesOnPage(homeKey, others, 1, editor), DevicesOnPage(homeKey, page.copy(confirmation = question(51)), 1, editor),
        )
        for (devices in beside) screen({ ComputerScreen(studio, this.beside.copy(devices = devices), {}, {}) }, Display.Long) {
            settles()
            onAllNodesWithText("Devices", substring = true, ignoreCase = true).assertCountEquals(0)
            onAllNodesWithText("Unpair", substring = true).assertCountEquals(0)
            onAllNodes(hasSetTextAction()).assertCountEquals(0)
            onAllNodesWithText("Remove from this phone").assertCountEquals(1)
        }
    }

    // ---- The name ----

    private fun AndroidComposeUiTest<ComponentActivity>.edits(text: String?) {
        sees(buttonOf("Rename", "Name")).performTouchInput { click() }
        settles()
        if (text != null) types(text)
    }
    private fun AndroidComposeUiTest<ComponentActivity>.types(text: String) {
        onNode(hasSetTextAction()).performTextReplacement(text)
        waitForIdle()
    }
    private val save = hasText("Save") and hasClickAction()
    private val discards = "Discard your changes?"

    @Test
    fun `a new name is saved only with the button, letter for letter and with the handle from the beginning`() {
        for ((name, typed) in listOf("Studio at home" to null, "Studio at home" to " Cafe\u0301 ", null to "Workshop")) {
            val heard = ArrayList<OnComputer>()
            val editor = NameEditor()
            screen(on(page.copy(section = section.copy(rename = rename.copy(name = name))), editor = editor) { heard += it }) {
                edits(null)
                assertEquals(name.orEmpty(), editor.draft?.text)
                if (typed != null) types(typed)
                assertEquals(emptyList<OnComputer>(), heard)
                onNode(save).performTouchInput { click() }
                settles()
                assertEquals(listOf<OnComputer>(OnComputer.Devices(studioKey, OnComputerDevices.Save(11, typed ?: name.orEmpty()))), heard)
                onAllNodes(hasSetTextAction()).assertCountEquals(0)
            }
        }
    }

    @Test
    fun `which names can be saved`() {
        for (name in listOf("a", " ", "Workshop", "é".repeat(32), "e\u0301".repeat(32), "🙂".repeat(16), "a".repeat(64))) assertTrue(name, canBeName(name))
        for (name in listOf("", "a|b", "a\nb", "\u0000", "a\u001f", "a\u007f", "a\u0080", "a\u009f", "a".repeat(65), "é".repeat(33), "🙂".repeat(17))) assertFalse(name, canBeName(name))
        screen(on(page)) {
            edits("")
            onNode(save).assertIsNotEnabled()
            types("a|b")
            onNode(save).assertIsNotEnabled()
            types("Workshop")
            onNode(save).assertIsEnabled()
        }
    }

    @Test
    fun `leaving the editor asks only about changed words, and says nothing to the core`() {
        val heard = ArrayList<OnComputer>()
        val editor = NameEditor()
        screen(on(page, editor = editor) { heard += it }) {
            edits(null)
            back()
            assertEquals(null, editor.draft)
            edits("Workshop")
            back()
            onAllNodesWithText(discards, substring = true).assertCountEquals(1)
            onNodeWithText("Keep editing").performTouchInput { click() }
            settles()
            assertEquals("Workshop", editor.draft?.text)
            onNode(hasText("Cancel") and hasClickAction()).performTouchInput { click() }
            settles()
            onNodeWithText("Discard").performTouchInput { click() }
            settles()
            assertEquals(null, editor.draft)
            assertEquals(emptyList<OnComputer>(), heard)
        }
    }

    @Test
    fun `an edit outlives a turned phone, and one whose button has gone can only be read or left`() {
        var shown by mutableStateOf<ComputerDevicesPage?>(page)
        var number by mutableStateOf(1L)
        val editor = NameEditor()
        val heard = ArrayList<OnComputer>()
        restoringScreen({ on(shown, number, editor) { heard += it }() }, Display.Light) { restore ->
            fun stands(canSave: Boolean) {
                settles()
                onNode(hasSetTextAction() and hasText("Workshop")).assertExists()
                onNode(save).run { if (canSave) assertIsEnabled() else assertIsNotEnabled().performTouchInput { click() } }
                assertEquals(emptyList<OnComputer>(), heard)
            }
            edits("Workshop")
            restore()
            stands(canSave = true)
            // Another button in the same place, with the same words.
            shown = page.copy(section = section.copy(rename = rename.copy(button = button("Rename", 12))))
            stands(canSave = false)
            shown = page.copy(busy = true)
            stands(canSave = false)
            shown = offline
            stands(canSave = false)
            shown = page.copy(section = section.copy(rename = null))
            stands(canSave = false)
            restore()
            stands(canSave = false)
            shown = page.copy(section = null, status = DevicesStatus.Waiting(DevicesBlocked.Identity))
            stands(canSave = false)
            shown = null
            stands(canSave = false)
            // A new core has given the same number to a button of its own.
            shown = page
            number = 2
            stands(canSave = false)
            back()
            onAllNodesWithText(discards, substring = true).assertCountEquals(1)
        }
    }

    private companion object {
        const val LAPTOP = "a3b19c04f7d24e6080c1d2e3f4a5b6c7"
        const val ATTIC = "42bb44f0c6e14d3fa7b85e0912cd6f34"
    }
}
