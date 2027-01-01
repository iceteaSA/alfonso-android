@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.permissions

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.AboutPermission
import io.cortexkit.alfonso.bridge.ApprovalCheck
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PermissionTrouble
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.causes.Command
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.Choice
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.permissions.NotRevoked
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Offer
import io.cortexkit.alfonso.bridge.permissions.Page
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.Row
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.permissions.Said
import io.cortexkit.alfonso.bridge.permissions.SignedChange
import io.cortexkit.alfonso.bridge.permissions.TheirWords
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.TroubleActions
import org.junit.Assert.assertEquals
import org.junit.Test

/** The word of a computer about why something is so. It stands beside what the page says, and the page offers the same with and without it. */
class ReasonsTest : ScreenTest() {
    private val quiet = TroubleActions({ _, _ -> }, {}, { false })

    private fun reasons(vararg all: Pair<AboutPermission, Trouble>, actions: TroubleActions? = quiet) = Reasons(all.map { (about, why) -> PermissionTrouble(about, why) }, actions)

    private fun at(row: Row, computer: ComputerName) = AboutPermission.Place(row.key, computer.key)

    private fun holders(notes: List<Note>, reasons: Reasons, said: List<Said> = emptyList()): @Composable () -> Unit =
        { PermissionsScreen(PermissionsShown.Holders(Page(listOf(one(juniper, "Juniper", 4)), false, now, notes, said, emptyList())), faces, {}, {}, reasons) }

    private fun cards(rows: List<Row>, reasons: Reasons, does: (OnPermissions) -> Unit = {}): @Composable () -> Unit =
        { HolderScreen(of(rows), faces[juniper], null, does, {}, reasons) }

    private val pending = identify(PlaceState.Pending(null, TheirWords(FROM_THE_MODULE)))
    private val notDone = printerKey.copy(places = listOf(place(home, PlaceState.NotRevoked(NotRevoked.Refused("store_error"))), place(studio, PlaceState.NotRevoked(NotRevoked.Unavailable))))

    /** Two computers have refused, each for its own reason, and of the third nothing is known but that it's silent. */
    @Test
    fun `why the list of a computer is not there`() = looks(
        "reasons-notes", Display.all,
        content = holders(
            listOf(Note.Silent(home, now - HOUR), Note.Silent(studio, null), Note.NotAllowed(computer("attic", "3f0a")), Note.ModuleOff(home, vault, now - HOUR)),
            reasons(
                AboutPermission.List(home.key) to damaged, AboutPermission.List(studio.key) to unknownModules,
                AboutPermission.Module(home.key, vault.id) to moduleClosed,
            ),
        ),
    )

    @Test
    fun `why a permission was not revoked`() = looks(
        "reasons-revoke", Display.all,
        content = cards(
            listOf(
                notDone, pending.copy(key = RowKey("pending")),
                sendsMail.copy(places = listOf(place(home, PlaceState.NotRevoked(NotRevoked.Refused("store_error"))))),
            ),
            reasons(
                at(notDone, home) to full, at(notDone, studio) to unknownModules, AboutPermission.Place(RowKey("pending"), studio.key) to paused,
                at(sendsMail, home) to newer.copy(doubt = doubt),
            ),
        ),
    )

    @Test
    fun `a reason with exact words stands in place of what the module wrote`() {
        val said = Said(3, home, gmail, TheirWords("GitHub: harbour-walk"), TheirWords(FROM_THE_MODULE))
        val about = AboutPermission.Said(3)
        looks("reasons-said", content = holders(emptyList(), reasons(about to paused), listOf(said)))
        for ((why, isKept) in listOf(null to true, newer to true, paused to false)) {
            val all = if (why == null) NoReasons else reasons(about to why, at(pending, studio) to why)
            for (content in listOf(holders(emptyList(), all, listOf(said)), cards(listOf(pending), all))) screen(content) {
                val node = onNodeWithText(FROM_THE_MODULE)
                if (isKept) node.assertExists() else node.assertDoesNotExist()
            }
        }
    }

    /** What was wrong with one computer never stands beside another one, or beside another permission. */
    @Test
    fun `a reason stays where it belongs`() {
        val others = reasons(
            AboutPermission.List(studio.key) to damaged, AboutPermission.Module(home.key, gmail.id) to damaged, AboutPermission.Place(RowKey("another"), home.key) to damaged,
            AboutPermission.Said(4) to damaged, AboutPermission.Question to damaged,
        )
        val said = Said(3, home, gmail, TheirWords("GitHub: harbour-walk"), TheirWords(FROM_THE_MODULE))
        val notes = listOf(Note.Silent(home, null), Note.ModuleUnread(home, vault, hasOlderRows = false), Note.NotYetRead(studio, null))
        for (content in listOf(holders(notes, others, listOf(said)), cards(listOf(notDone, pending), others))) screen(content, Display.Long) { isNowhere(damaged) }
    }

    /** A reason needn't name its computer, so on a card about several of them the name stands above it. */
    @Test
    fun `each reason on a card about several computers says whose it is`() {
        val names = listOf("home-pc:", "studio:")
        fun shown(row: Row, all: Reasons): List<String> {
            var there = emptyList<String>()
            screen(cards(listOf(row), all), Display.Long) { there = names.filter { onAllNodesWithText(it).fetchSemanticsNodes().isNotEmpty() } }
            return there
        }
        assertEquals(names, shown(notDone, reasons(at(notDone, home) to full, at(notDone, studio) to unknownModules)))
        assertEquals(listOf("studio:"), shown(notDone, reasons(at(notDone, studio) to unknownModules)))
        assertEquals(emptyList<String>(), shown(pending, reasons(at(pending, studio) to unknownModules)))
    }

    /** With a reason and without one: the same buttons, which do the same, and no new way to try again. */
    @Test
    fun `a reason adds no button of its own to a permission`() {
        val row = notDone.copy(offer = Offer.Revoke)
        for (all in listOf(NoReasons, reasons(at(row, home) to full.copy(canTryAgain = true)))) {
            val heard = ArrayList<OnPermissions>()
            screen(cards(listOf(row), all) { heard += it }) {
                onNodeWithText("Try again").assertDoesNotExist()
                onNodeWithText("Couldn’t revoke this.", substring = true).assertExists()
                onNodeWithContentDescription("Revoke, The key for the printer’s website").performTouchInput { click() }
                waitForIdle()
            }
            assertEquals(listOf(OnPermissions.Press(row.key)), heard)
        }
    }

    @Test
    fun `what can be copied or opened leaves with the computer that it's about`() {
        val heard = ArrayList<Any?>()
        val actions = TroubleActions({ step, computer -> heard += step to computer }, { heard += it }, { heard += it; true })
        val leads = moduleClosed.copy(step = Leads.SignIns("google"))
        screen(holders(listOf(Note.ModuleUnread(home, vault, hasOlderRows = false), Note.Silent(studio, null)), reasons(AboutPermission.Module(home.key, vault.id) to leads, AboutPermission.List(studio.key) to newer, actions = actions)), Display.Long) {
            for (words in listOf("Open sign-ins", "Copy details")) {
                onNodeWithText(words).performTouchInput { click() }
                waitForIdle()
            }
            onNodeWithContentDescription("In a terminal on home-pc:\nck doctor").performTouchInput { click() }
            waitForIdle()
        }
        assertEquals(listOf(Leads.SignIns("google") to "home-pc", newer.details, "ck doctor"), heard)
    }

    // ---- In the place of a question ----

    private fun sheet(asking: Asking, why: Trouble?, heard: MutableList<OnPermissions> = ArrayList()): @Composable () -> Unit = {
        HolderScreen(of(listOf(sendsMail, printerKey)), faces[juniper], null, {}, {})
        AskingSheet(asking, null, ApprovalCheck.Fingerprint, if (why == null) NoReasons else reasons(AboutPermission.Question to why)) { heard += it }
    }

    @Test
    fun `why nothing can be signed or asked`() {
        looks("reasons-cant-sign", Display.all, content = sheet(Asking.CantSign(home), tooLarge))
        looks("reasons-no-answer", content = sheet(Asking.NoAnswer(home), damaged))
        looks("reasons-not-allowed", content = sheet(Asking.NotAllowed(home), damaged))
        looks("reasons-cant-read", content = sheet(Asking.CantRead(home, vault), moduleClosed))
        looks("reasons-cant-sign-unknown", content = sheet(Asking.CantSign(home), newer))
    }

    @Test
    fun `a sheet with a reason has the buttons that it has without one`() {
        for (why in listOf(null, damaged.copy(canTryAgain = true), newer)) {
            for ((words, wanted) in listOf("Try again" to OnPermissions.Again, "Done" to OnPermissions.Dismiss)) {
                val heard = ArrayList<OnPermissions>()
                screen(sheet(Asking.NoAnswer(home), why, heard)) {
                    mainClock.advanceTimeBy(1_000)
                    onNodeWithText(words).performTouchInput { click() }
                    waitForIdle()
                }
                assertEquals(listOf(wanted), heard)
            }
            screen(sheet(Asking.CantSign(home), why)) { onNodeWithText("Try again").assertDoesNotExist() }
        }
    }

    /** What is confirmed or signed has only what was checked, even if a reason were still there. */
    @Test
    fun `nothing that can be confirmed has a reason`() {
        val confirms = Asking.Ask(question(printerKey, Change.Revoke, listOf(Choice.Only(home))))
        val signs = Asking.Sign(sheet(SignedChange.Confirm, listOf(part("Juniper may send email with Gmail to anna@harbour-print.example."))))
        for (asking in listOf(confirms, signs, Asking.Reading, Asking.Over)) screen(sheet(asking, damaged)) {
            mainClock.advanceTimeBy(1_000)
            isNowhere(damaged)
        }
    }

    private fun AndroidComposeUiTest<*>.isNowhere(why: Trouble) {
        val words = why.says.pieces.joinToString("") { (it as Piece.Words).text }
        onNodeWithText(words, substring = true).assertDoesNotExist()
        onNodeWithContentDescription(words, substring = true).assertDoesNotExist()
    }

    companion object {
        private const val FROM_THE_MODULE = "It waits until the print is done."
        private val german = System.getProperty("alfonso.language") == "de"
        private fun line(english: String, inGerman: String) = Sentence(if (german) Language.German else Language.English, listOf(Piece.Words(if (german) inGerman else english)))

        private fun because(says: Sentence, help: Sentence? = null, reason: Sentence? = null, command: Command? = null, code: String? = null, details: String? = null) = Trouble(
            says = says, short = null, help = help, doubt = null, reason = reason, command = command, link = null, quotes = emptyList(), step = null, canTryAgain = false,
            code = code, details = details, computer = "home-pc",
        )

        internal val damaged = because(
            line(
                "Nothing can be approved on home-pc at the moment. Your permissions stay as they are.",
                "Auf home-pc kann im Moment nichts genehmigt werden. Deine Berechtigungen bleiben, wie sie sind.",
            ),
            reason = line("The database of Approvals is damaged.", "Die Datenbank von „Genehmigungen“ ist beschädigt."),
        )
        private val unknownModules = because(
            line("Approvals couldn’t find out which parts of CortexKit are there.", "„Genehmigungen“ konnte nicht herausfinden, welche Teile von CortexKit es gibt."),
            line("Try again in a moment.", "Versuch es gleich noch einmal."),
        )
        private val moduleClosed = because(
            line("Credential Vault can’t open its database.", "„Tresor“ kann die eigene Datenbank nicht öffnen."),
            line(
                "Check that the disk works and has free space. If that doesn’t help, let CortexKit check itself.",
                "Prüfe, ob der Datenträger funktioniert und noch Platz hat. Falls das nicht hilft, lass CortexKit sich selbst prüfen.",
            ),
            command = Command(line("In a terminal on home-pc:", "In einem Terminal auf home-pc:"), "ck doctor"),
        )
        private val full = because(
            line("The disk is full, so Credential Vault can’t save anything.", "Der Speicher ist voll, deshalb kann „Tresor“ nichts speichern."),
            line("Free up some space, then try again.", "Schaff etwas Platz und versuch es dann noch einmal."),
        )
        private val paused = because(
            line("studio is checking for changes to shared permissions. Until then, Fonsos ask again.", "studio prüft, ob sich die gemeinsamen Berechtigungen geändert haben. Bis dahin fragen die Fonsos erneut nach."),
            details = "cerebellum: shared_permissions_paused\nMessage: $FROM_THE_MODULE",
        )
        private val tooLarge = because(
            line(
                "This permission can’t be confirmed. It’s too long, or it took the place of too many earlier ones.",
                "Diese Berechtigung lässt sich nicht bestätigen. Sie ist zu lang oder hat zu viele frühere ersetzt.",
            ),
            line("Revoke it and allow it again, with less in it if you can.", "Widerrufe sie und erteile sie erneut. Beschränke dabei nach Möglichkeit, was sie erlaubt."),
        )
        private val newer = because(
            line("Credential Vault can’t read or save something. The disk may be full.", "„Tresor“ kann etwas nicht lesen oder speichern. Vielleicht ist der Speicher voll."),
            code = "shelf_is_full", details = "claustrum: shelf_is_full\nComputer: home-pc",
        )
        private val doubt = line("It may have gone through. Look before you try again.", "Vielleicht hat es trotzdem geklappt. Sieh nach, bevor du es noch einmal versuchst.")
    }
}
