@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.permissions

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.AboutPermission
import io.cortexkit.alfonso.bridge.AlsoEnding
import io.cortexkit.alfonso.bridge.AlsoEndingWords
import io.cortexkit.alfonso.bridge.AlsoEnds
import io.cortexkit.alfonso.bridge.ApprovalCheck
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.LinkedHeading
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PermissionTrouble
import io.cortexkit.alfonso.bridge.PermissionsFound
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.causes.Paragraph
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.Choice
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.permissions.Ends
import io.cortexkit.alfonso.bridge.permissions.Found
import io.cortexkit.alfonso.bridge.permissions.NotRevoked
import io.cortexkit.alfonso.bridge.permissions.Offer
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.Question
import io.cortexkit.alfonso.bridge.permissions.QuestionId
import io.cortexkit.alfonso.bridge.permissions.Row
import io.cortexkit.alfonso.bridge.permissions.TheirWords
import io.cortexkit.alfonso.bridge.permissions.Waiting
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** Permissions that end with another one: on the card of that one, and in the question before it's revoked. */
class LinkedTest : ScreenTest() {
    private val looks = listOf(Display.Light, Display.Dark, Display.Large, Display.LargeDark, Display.Small)
    private val group = listOf(website) + extras
    private val names = extras.map { checkNotNull(it.sentence).text }

    private fun holds(rows: List<Row>, headings: List<LinkedHeading>, heard: MutableList<Any> = ArrayList(), reasons: Reasons = NoReasons): @Composable () -> Unit =
        { HolderScreen(of(rows), faces[juniper], null, { heard += it }, { heard += it }, reasons, headings) }

    private fun found(rows: List<Row>, headings: List<LinkedHeading>, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit = {
        val found = PermissionsFound("harbour", listOf(Found(one(juniper, "Juniper", rows.size.toLong()), rows)), now, emptyList(), emptyList())
        PermissionsScreen(PermissionsShown.Search(found), faces, { heard += it }, { heard += it }, headings = headings)
    }

    // ---- The card ----

    @Test
    fun `what ends with a permission stands below it`() {
        looks("linked", looks, content = holds(group + library + printerKey, listOf(heading(website))))
        looks("linked-search", listOf(Display.Light, Display.Dark), content = found(group, listOf(heading(website))))
    }

    /** Everything that a permission says on a card of its own, it says here as well. Only what is just the same as above isn't repeated. */
    @Test
    fun `how each one stands is said even when it can only end together`() {
        val key = printerKey.copy(offer = Offer.Nothing, places = listOf(place(home, PlaceState.Revoking(false)), place(studio)))
        fun below(id: String, scope: String, vararg places: io.cortexkit.alfonso.bridge.permissions.Place) = extra(id, scope, *places, of = key)
        val rows = listOf(
            key,
            below("ends", "Order a proof", place(home), place(studio)).copy(ends = Ends(now + 20 * HOUR, false, null)),
            below("waits", "Order a poster", place(home, waiting = Waiting.NeedsCheck), place(studio)),
            below("failed", "Cancel an order", place(home, PlaceState.NotRevoked(NotRevoked.Refused("busy"))), place(studio)),
            below("broken", "See the prices", place(home, problem = TheirWords("The price list is out of date.")), place(studio)).copy(broad = true),
            below("other", "Read and write files", place(home), place(studio)).copy(subject = TheirWords("The printer’s folder")),
        )
        val why = Reasons(listOf(PermissionTrouble(AboutPermission.Place(rows[3].key, home.key), ReasonsTest.damaged)), null)
        looks("linked-states", listOf(Display.Long), content = holds(rows, listOf(heading(key, withTheOneAbove)), reasons = why))
    }

    @Test
    fun `each has a button of its own, and TalkBack tells them apart`() {
        for (page in listOf(::holds2, ::found2)) {
            val heard = ArrayList<Any>()
            screen(page(heard), Display.Long) {
                for ((row, name) in group.zip(listOf(website.subject.text) + names)) {
                    heard.clear()
                    onNodeWithContentDescription("Revoke, $name").performTouchInput { click() }
                    waitForIdle()
                    assertEquals(name, listOf<Any>(OnPermissions.Press(row.key)), heard)
                }
                onAllNodesWithText(withTheBot).assertCountEquals(1)
            }
        }
    }

    private fun holds2(heard: MutableList<Any>) = holds(group, listOf(heading(website)), heard)
    private fun found2(heard: MutableList<Any>) = found(group, listOf(heading(website)), heard)

    /** The first one can be on its way out already. The others still can be ended alone, and the words above them stay. */
    @Test
    fun `the heading stands there once, also when nothing can be done with the first one`() {
        val heard = ArrayList<Any>()
        screen(holds(listOf(website.copy(offer = Offer.Nothing)) + extras, listOf(heading(website)), heard), Display.Long) {
            onAllNodesWithText(withTheBot).assertCountEquals(1)
            onNodeWithContentDescription("Revoke, ${website.subject.text}").assertDoesNotExist()
            onNodeWithContentDescription("Revoke, ${names[1]}").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf<Any>(OnPermissions.Press(extras[1].key)), heard)
        }
    }

    /** The core names no parent that isn't there. Then the words alone mustn't bring two of them together, although they say the same bot. */
    @Test
    fun `what a search has found without the one above stands alone`() {
        val alone = extras.map { it.copy(parent = null) }
        assertEquals(List(3) { emptyList<Row>() }, together(alone, emptyList(), emptyList()).map { it.below })
        assertEquals(listOf(emptyList<Row>(), emptyList()), together(listOf(website, alone[0]), emptyList(), listOf(heading(website))).map { it.below })
        assertEquals("another one stands between them", listOf(0, 0, 0), together(listOf(website, library, extras[0]), emptyList(), emptyList()).map { it.below.size })
        screen(found(alone.take(1), emptyList())) {
            onNodeWithText(withTheBot).assertDoesNotExist()
            onNodeWithContentDescription("Revoke, ${website.subject.text}").assertExists()
        }
    }

    // ---- The question ----

    private fun over(question: Question, alsoEnds: AlsoEnds?, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit = {
        HolderScreen(of(group), faces[juniper], null, {}, {}, headings = listOf(heading(website)))
        AskingSheet(Asking.Ask(question), null, ApprovalCheck.Fingerprint, alsoEnds = alsoEnds) { heard += it }
    }

    private val alone = question(website, Change.Revoke, listOf(Choice.Only(studio)))
    private val several = question(website, Change.Revoke, listOf(Choice.Everywhere, Choice.Only(home), Choice.Only(studio)))
    private val forEach = alsoEnds(several, listOf(ending(names[0]), ending(names[1], "studio")), emptyList(), listOf(ending(names[1])))

    /** The sheet has come up and was drawn. Its button waits for that. */
    private fun AndroidComposeUiTest<ComponentActivity>.comes() {
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
        draw()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.readsToTheEnd() {
        repeat(6) {
            if (onAllNodesWithText("Scroll down to revoke").fetchSemanticsNodes().isEmpty()) return
            onNodeWithText("Scroll down to revoke").performTouchInput { click() }
            comes()
        }
    }

    @Test
    fun `the question names what else ends`() {
        looks("linked-revoke", looks, before = { comes() }, content = over(alone, alsoEnds(alone, names.map { ending(it) })))
        looks("linked-revoke-several", looks, before = { comes() }, content = over(several, forEach))
        val lines = listOf("From mila@harbour.example", "To anna@harbour-print.example", "Another rule reads the same.").map(::sentence)
        val mail = AlsoEnding(AlsoEndingWords.Ours(listOf(Paragraph(lines))), sentence("studio"))
        looks("linked-revoke-mail", before = { comes() }, content = over(alone, alsoEnds(alone, listOf(mail))))
    }

    private fun AndroidComposeUiTest<*>.ends(vararg expected: String) {
        for (name in names) onAllNodesWithText(name, substring = true).fetchSemanticsNodes().let { nodes ->
            assertEquals(name, if (name in expected) 1 else 0, nodes.size)
        }
        if (expected.isEmpty()) onNodeWithText(thisAlsoEnds).assertDoesNotExist() else onNodeWithText(thisAlsoEnds).assertExists()
    }

    @Test
    fun `each choice shows only what it ends, and the button sends that choice`() {
        val heard = ArrayList<Any>()
        screen({ AskingSheet(Asking.Ask(several), null, ApprovalCheck.Fingerprint, alsoEnds = forEach) { heard += it } }) {
            comes()
            ends(names[0], names[1])
            onNodeWithText("studio").assertExists()
            onNodeWithText("Only on home-pc").performTouchInput { click() }
            waitForIdle()
            ends()
            onNodeWithText("Only on studio").performTouchInput { click() }
            waitForIdle()
            ends(names[1])
            assertEquals("to choose sends nothing", emptyList<Any>(), heard)
            onNodeWithText("Revoke on studio").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf<Any>(OnPermissions.Confirm(several.id, studio.key)), heard)
        }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.chooses(choice: String) {
        onNodeWithText(choice).performScrollTo()
        waitForIdle()
        onNodeWithText(choice).performTouchInput { click() }
        waitForIdle()
    }

    /** From one choice to another and back. The list becomes longer and shorter, and what the finger aims at next stays where it is. */
    @Test
    fun `no choice moves when another one ends more or less`() {
        for (display in looks) screen(over(several, forEach), display) {
            comes()
            readsToTheEnd()
            onNodeWithText("Only on home-pc").performScrollTo()
            waitForIdle()
            val place = onNodeWithText("Only on home-pc").getUnclippedBoundsInRoot()
            for ((choice, button) in listOf("Only on home-pc" to "Revoke on home-pc", "On all computers" to "Revoke on all computers", "Only on home-pc" to "Revoke on home-pc")) {
                onNodeWithText(choice).performSemanticsAction(SemanticsActions.OnClick)
                waitForIdle()
                onNodeWithText(button).assertExists()
                assertEquals("$display, $choice", place, onNodeWithText("Only on home-pc").getUnclippedBoundsInRoot())
            }
        }
    }

    /** What is in sight after somebody has scrolled to the last choice, and once they have gone back to the first one. */
    @Test
    fun `the question after another choice was made`() {
        val narrow = listOf(Display.Light, Display.Small, Display.Large)
        looks("linked-revoke-other", narrow, before = { comes(); chooses("Only on studio") }, content = over(several, forEach))
        looks("linked-revoke-back", narrow, before = { comes(); chooses("Only on studio"); chooses("On all computers") }, content = over(several, forEach))
    }

    /** More ends now than when the person chose, so the question has another number. What was chosen still means the same computers, so it stays. */
    @Test
    fun `a choice stays while it means the same computers`() {
        val heard = ArrayList<Any>()
        val next = several.copy(id = QuestionId(8))
        var shown by mutableStateOf(several to forEach)
        restoringScreen({ AskingSheet(Asking.Ask(shown.first), null, ApprovalCheck.Fingerprint, alsoEnds = shown.second) { heard += it } }, Display.Long) { restore ->
            comes()
            onNodeWithText("Only on studio").performTouchInput { click() }
            waitForIdle()
            restore()
            comes()
            onNodeWithText("Revoke on studio").assertExists()

            shown = next to forEach
            waitForIdle()
            ends()
            shown = next to alsoEnds(next, emptyList(), emptyList(), listOf(ending(names[2])))
            comes()
            ends(names[2])
            onNodeWithText("Revoke on studio").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf<Any>(OnPermissions.Confirm(next.id, studio.key)), heard)
        }
    }

    /** "All computers" would be others than those that the person has read, and the one that was chosen can be gone. */
    @Test
    fun `nothing is chosen any more when the computers are others`() {
        val attic = ComputerName(ComputerKey("a".repeat(64)), "attic", null)
        val more = several.copy(id = QuestionId(8), choices = listOf(Choice.Everywhere, Choice.Only(home), Choice.Only(studio), Choice.Only(attic)))
        val gone = several.copy(id = QuestionId(9), choices = listOf(Choice.Everywhere, Choice.Only(home), Choice.Only(attic)))
        for ((picked, then) in listOf(null to more, "Only on studio" to gone)) {
            val heard = ArrayList<Any>()
            var shown by mutableStateOf(several)
            screen({ AskingSheet(Asking.Ask(shown), null, ApprovalCheck.Fingerprint) { heard += it } }, Display.Long) {
                comes()
                if (picked != null) onNodeWithText(picked).performTouchInput { click() }
                waitForIdle()
                shown = then
                comes()
                onNodeWithText("Revoke on", substring = true).assertDoesNotExist()
                onNodeWithText("The computers have changed. Choose again.").assertExists()
                onNodeWithText("Revoke").performTouchInput { click() }
                waitForIdle()
                assertEquals("a pale button sends nothing", emptyList<Any>(), heard)
                onNodeWithText("Only on home-pc").performTouchInput { click() }
                waitForIdle()
                onNodeWithText("Revoke on home-pc").performTouchInput { click() }
                waitForIdle()
                assertEquals(listOf<Any>(OnPermissions.Confirm(then.id, home.key)), heard)
            }
        }
        looks("linked-revoke-changed", listOf(Display.Light, Display.Large, Display.Dark), before = { comes() }, content = {
            var shown by remember { mutableStateOf(several) }
            LaunchedEffect(Unit) { shown = more }
            HolderScreen(of(group), faces[juniper], null, {}, {}, headings = listOf(heading(website)))
            AskingSheet(Asking.Ask(shown), null, ApprovalCheck.Fingerprint) {}
        })
    }

    /** With large letters the end of the list lies below the edge. The first tap leads there, and only then the red button stands. */
    @Test
    fun `nothing is revoked before the end was on the screen`() {
        val heard = ArrayList<Any>()
        screen({ AskingSheet(Asking.Ask(alone), null, ApprovalCheck.Fingerprint, alsoEnds = alsoEnds(alone, List(6) { ending("Permission $it") })) { heard += it } }, Display.Large) {
            comes()
            onNodeWithText("Revoke on studio").assertDoesNotExist()
            onNodeWithText("Cancel").assertExists()
            readsToTheEnd()
            assertEquals("scrolling sends nothing", emptyList<Any>(), heard)
            onNodeWithText("Revoke on studio").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf<Any>(OnPermissions.Confirm(alone.id, studio.key)), heard)
        }
    }
}
