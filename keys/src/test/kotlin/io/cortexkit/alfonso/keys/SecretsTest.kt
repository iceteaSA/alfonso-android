@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.keys

import android.view.View
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.focus.FocusManager
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.MemberComputer
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.features.OnSecrets
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line as ProgramLine
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program as NeededProgram
import io.cortexkit.alfonso.bridge.programs.Says as ProgramSays
import io.cortexkit.alfonso.bridge.secrets.About
import io.cortexkit.alfonso.bridge.secrets.AddressField
import io.cortexkit.alfonso.bridge.secrets.AddressTrouble
import io.cortexkit.alfonso.bridge.secrets.Broken
import io.cortexkit.alfonso.bridge.secrets.Card
import io.cortexkit.alfonso.bridge.secrets.ChangeBlocked
import io.cortexkit.alfonso.bridge.secrets.ChoiceState
import io.cortexkit.alfonso.bridge.secrets.Delete
import io.cortexkit.alfonso.bridge.secrets.DeleteQuestion
import io.cortexkit.alfonso.bridge.secrets.Edit
import io.cortexkit.alfonso.bridge.secrets.Ended
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.FieldName
import io.cortexkit.alfonso.bridge.secrets.FormPage
import io.cortexkit.alfonso.bridge.secrets.Holder
import io.cortexkit.alfonso.bridge.secrets.HowFar
import io.cortexkit.alfonso.bridge.secrets.KeepChange
import io.cortexkit.alfonso.bridge.secrets.KeepChoice
import io.cortexkit.alfonso.bridge.secrets.KeepOffer
import io.cortexkit.alfonso.bridge.secrets.KeepQuestion
import io.cortexkit.alfonso.bridge.secrets.Keeping
import io.cortexkit.alfonso.bridge.secrets.Kept
import io.cortexkit.alfonso.bridge.secrets.Lasts
import io.cortexkit.alfonso.bridge.secrets.Line
import io.cortexkit.alfonso.bridge.secrets.ListTrouble
import io.cortexkit.alfonso.bridge.secrets.NameTrouble
import io.cortexkit.alfonso.bridge.secrets.NoChanges
import io.cortexkit.alfonso.bridge.secrets.NotTheSame
import io.cortexkit.alfonso.bridge.secrets.PlaceKind
import io.cortexkit.alfonso.bridge.secrets.Program
import io.cortexkit.alfonso.bridge.secrets.ProgramElsewhere
import io.cortexkit.alfonso.bridge.secrets.ReportQuestion
import io.cortexkit.alfonso.bridge.secrets.ReportState
import io.cortexkit.alfonso.bridge.secrets.ReportedComputer
import io.cortexkit.alfonso.bridge.secrets.RevokeQuestion
import io.cortexkit.alfonso.bridge.secrets.RowState
import io.cortexkit.alfonso.bridge.secrets.Said
import io.cortexkit.alfonso.bridge.secrets.Saving
import io.cortexkit.alfonso.bridge.secrets.Says
import io.cortexkit.alfonso.bridge.secrets.SealedField
import io.cortexkit.alfonso.bridge.secrets.SecretKind
import io.cortexkit.alfonso.bridge.secrets.ServicePage
import io.cortexkit.alfonso.bridge.secrets.Sheet
import io.cortexkit.alfonso.bridge.secrets.SshKey
import io.cortexkit.alfonso.bridge.secrets.TextTrouble
import io.cortexkit.alfonso.bridge.secrets.Used
import io.cortexkit.alfonso.bridge.secrets.ValueTrouble
import io.cortexkit.alfonso.bridge.secrets.Why
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The secrets of the Fonsos: the list, taking a permission back, deleting, and adding one. */
class SecretsTest : ScreenTest() {
    private val all by lazy { Secrets(now) }

    private fun looks(
        name: String, page: SecretsPage?, on: List<Display> = listOf(Display.Light), before: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {},
    ) = looks(name, on, before) { SecretsScreen(page, Means.Fingerprint, {}, {}) }

    private val scrolled: AndroidComposeUiTest<ComponentActivity>.() -> Unit = { onRoot().performTouchInput { swipeUp() } }

    @Test
    fun `the list`() {
        looks("105-secrets", secrets(list(all.shown)), Display.all)
        looks("106-other-computers", secrets(list(all.everywhere)), Display.all)
        looks("106-other-computers-end", secrets(list(all.everywhere)), before = scrolled)
        looks("105-secrets-not-yet", null)
    }

    @Test
    fun `a vault hold on the secrets page`() {
        val nowhere = secrets(list(null).copy(kept = Kept.Nowhere, canAdd = false))
        val page = nowhere.copy(vaultHolds = listOf(studioVaultHold()))
        looks("105-secrets-vault-hold", page, listOf(Display.Light, Display.Large, Display.Dark))
        looksInLanguage("105-secrets-vault-hold", "tr") {
            SecretsScreen(nowhere.copy(vaultHolds = listOf(studioVaultHold(Language.Turkish))), Means.Fingerprint, {}, {})
        }
    }

    @Test
    fun `a vault hold can be copied and retried on the secrets page`() {
        val card = studioVaultHold()
        val page = secrets(list(null).copy(kept = Kept.Nowhere, canAdd = false)).copy(vaultHolds = listOf(card))
        val went = ArrayList<ToKeys>()
        val heard = ArrayList<OnSecrets>()
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, { went += it }) }) {
            onNodeWithText("No paired computer keeps secrets yet.").assertDoesNotExist()
            onNodeWithText("Confirm this phone on", substring = true).assertExists()
            onNodeWithText("Copy").performTouchInput { click() }
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf(ToKeys.Copy(card.words.command)), went)
            assertEquals(listOf(OnSecrets.RetryVault(studio.key)), heard)
        }
    }

    @Test
    fun `a password reported elsewhere opens only its read-only details`() {
        val report = ProgramElsewhere(MemberComputer("fed-computer:0123456789", atStudio.key, "studio"), "garden password", listOf(Program.Sudo("mira")), delete = null)
        val listWithoutReport = all.shown.copy(cards = emptyList())
        var page by mutableStateOf(secrets(list(listWithoutReport.copy(programsElsewhere = listOf(report)))))
        val heard = ArrayList<OnSecrets>()
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            onNodeWithText("garden password").performTouchInput { click() }
            onNodeWithText("Run sudo as mira").assertExists()
            onNodeWithText("Delete", substring = true).assertDoesNotExist()
            assertEquals(emptyList<OnSecrets>(), heard)
            runOnIdle { page = secrets(list(listWithoutReport)) }
            onNodeWithText("garden password").assertDoesNotExist()
        }
    }

    @Test
    fun `where the secrets are isn't known`() {
        val none = list(null)
        looks("105-secrets-finding", secrets(none.copy(kept = Kept.NotFound, asking = listOf(atStudio), canAdd = false)))
        looks("105-secrets-not-found", secrets(none.copy(kept = Kept.NotFound, silent = listOf(atHome, atStudio), canAdd = false)))
        looks("105-secrets-nowhere", secrets(none.copy(kept = Kept.Nowhere, canAdd = false)))
        looks("105-secrets-disagree", secrets(none.copy(kept = Kept.NoAgreement(listOf(Line(atHome, Says.Itself), Line(atStudio, Says.Other(atLaptop)))), canAdd = false)))
        looks("105-secrets-reading", secrets(none.copy(isReading = true)))
        looks("105-secrets-no-answer", secrets(none.copy(trouble = ListTrouble.NoAnswer)))
        looks("105-secrets-unreadable", secrets(none.copy(trouble = ListTrouble.Unreadable)))
        looks("105-secrets-old", secrets(list(all.shown).copy(trouble = ListTrouble.Refused(Why.NotNow), kept = Kept.At(atHome, false), silent = listOf(atStudio))))
        looks("105-secrets-none", secrets(list(all.shown.copy(cards = emptyList(), isEmpty = true))))
        looks("105-secrets-no-match", secrets(list(all.shown.copy(cards = emptyList())), search = "tides"))
        looks("105-secrets-catching-up", secrets(list(all.shown.copy(isCatchingUp = true, cards = listOf(all.printer.copy(here = emptyList(), isCatchingUp = true)), unreadable = 2))))
        looks("105-secrets-no-changes", secrets(list(all.shown.copy(cards = listOf(all.printer.copy(here = listOf(all.juniper.copy(canRevoke = false)), delete = notNow)))).copy(noChanges = NoChanges.OtherKeys, canAdd = false)))
    }

    @Test
    fun `other kinds and states`() {
        val sudo = townLogin.copy(key = cardKey("sudo-home"), kind = SecretKind.Sudo, used = Used.Sudo(listOf("root")), here = listOf(may("tally", program = Program.Sudo("root"), lasts = Lasts.Hour, endsAt = now + 20 * MINUTE + 30_000)))
        val broken = townLogin.copy(key = cardKey("old-key"), kind = SecretKind.Key, used = Used.Unreadable, broken = Broken.CantRead, onlyOn = atHome, unreadable = 2, delete = Delete.Checking)
        val ssh = SshKey("id_ed25519", "SHA256:8bQ2mJ5tq0hZ7wXvN3kR1yLpD6sF4gUeC9aTiOoMnBs", listOf(may("moss", program = Program.Ssh("mila", "studio.example"))), 0)
        looks("105-secrets-kinds", secrets(list(all.shown.copy(cards = listOf(sudo, broken), sshKeys = listOf(ssh)))), before = scrolled)
        val states = listOf(
            RowState.NotYet, RowState.Revoking, RowState.Removing, RowState.RemovalNotConfirmed, RowState.Removed, RowState.NotKnown, RowState.NotRevoked(Why.NoAnswer), RowState.Other,
        ).mapIndexed { at, state -> may("moss", state = state, canRevoke = at % 3 == 0).copy(key = rowKey("$at", "home")) }
        val holders = listOf(Holder.Worker(fonsos[0].id), Holder.Worker(null), Holder.Fonso(null, false), Holder.Other).mapIndexed { at, holder -> may("moss").copy(key = rowKey("holder $at", "home"), holder = holder) }
        looks("105-secrets-states", secrets(list(all.shown.copy(cards = listOf(townLogin.copy(here = states, delete = Delete.NotKnown))))), before = scrolled)
        looks("105-secrets-holders", secrets(list(all.shown.copy(cards = listOf(townLogin.copy(here = holders, delete = Delete.Deleting))))))
    }

    @Test
    fun `the list shows ended changes without an option to retry a save`() {
        val said = listOf(Said(1, "github", "home-pc", Ended.Deleted), Said(2, "weather-api", "studio", Ended.NotSaved))
        looks("105-secrets-on-the-way", secrets(list(all.shown).copy(said = said)))
        val heard = ArrayList<OnSecrets>()
        val page = secrets(list(all.shown).copy(said = said))
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            onNodeWithText("Try again").assertDoesNotExist()
            onNodeWithText("Start over").assertDoesNotExist()
            onNode(hasContentDescription("Done", substring = true) and hasContentDescription("github", substring = true)).performTouchInput { click() }
            assertEquals(listOf(OnSecrets.PutAway(1)), heard)
        }
    }

    @Test
    fun `a service key form says media can't use the key on its computer, above the field and never after saving`() {
        val media = service.copy(computer = atStudio.copy(name = "Studio"), about = service.about!!.copy(mediaChoice = true))
        val sentence = "Voice and media can’t use this key until you allow it on the computer."
        screen({ ServiceKeySheet(secrets(null, sheet = Sheet.Service(media)), {}, {}) }) {
            onNodeWithText(sentence).assertExists()
            val sentenceBox = onNodeWithText(sentence).fetchSemanticsNode().boundsInRoot
            val noteBox = onNodeWithText(media.about!!.note!!).fetchSemanticsNode().boundsInRoot
            val linkBox = onNodeWithText("Get a key").fetchSemanticsNode().boundsInRoot
            val fieldBox = onAllNodes(hasSetTextAction())[0].fetchSemanticsNode().boundsInRoot
            assertTrue("note=$noteBox sentence=$sentenceBox link=$linkBox field=$fieldBox", sentenceBox.top > noteBox.top)
            assertTrue("note=$noteBox sentence=$sentenceBox link=$linkBox field=$fieldBox", sentenceBox.bottom <= linkBox.top && linkBox.top < fieldBox.top)
        }
        // With no vault note it still stands above the field.
        val noNote = media.copy(about = media.about!!.copy(note = null))
        screen({ ServiceKeySheet(secrets(null, sheet = Sheet.Service(noNote)), {}, {}) }) {
            onNodeWithText(sentence).assertExists()
        }
        // Once saved, or when the vault didn't ask, nothing is said.
        screen({ ServiceKeySheet(secrets(null, sheet = Sheet.Service(media.copy(isSaved = true))), {}, {}) }) {
            onAllNodes(hasText(sentence, substring = true)).assertCountEquals(0)
        }
        screen({ ServiceKeySheet(secrets(null, sheet = Sheet.Service(service)), {}, {}) }) {
            onAllNodes(hasText(sentence, substring = true)).assertCountEquals(0)
        }
    }

    @Test
    fun `the saved key sheet opens the existing install sheet for the needed program`() {
        val needed = ProgramLine(atStudio.key, NeededProgram.ClaudeCode, ProgramSays.Missing, InstallKind.Install, OpenWith.Install, null, null)
        val saved = secrets(null, sheet = Sheet.Service(service.copy(computer = atStudio, isSaved = true)))
            .copy(savedPrograms = listOf(needed))
        val opened = mutableListOf<Pair<ComputerKey, NeededProgram>>()
        screen({ ServiceKeySheet(saved, {}, {}, { computer, program -> opened += computer to program }) }) {
            onNodeWithText("You need Claude Code to use this sign-in.").assertExists()
            onNodeWithText("Done").assertExists()
            onNodeWithText("Install…").performTouchInput { click() }
            assertEquals(listOf(atStudio.key to NeededProgram.ClaudeCode), opened)
        }
    }

    @Test
    fun `when sharing is switched off the vault's sentence stands without try again`() {
        val text = "Turn on secret sharing on Studio."
        val off = service.copy(about = null, trouble = Why.SyncDisabled(text))
        screen({ ServiceKeySheet(secrets(null, sheet = Sheet.Service(off)), {}, {}) }) {
            onNodeWithText(text).assertExists()
            onNodeWithText("Try again").assertDoesNotExist()
        }
        // A refusal that can pass still offers trying again.
        screen({ ServiceKeySheet(secrets(null, sheet = Sheet.Service(service.copy(about = null, trouble = Why.NoAnswer))), {}, {}) }) {
            onNodeWithText("Try again").assertExists()
        }
        val page = adding(lost.copy(saving = Saving.Editing(Why.SyncDisabled(text))))
        screen({ SecretsScreen(page, Means.Fingerprint, {}, {}) }) {
            onNodeWithText(text).assertExists()
            onNodeWithText("Try again").assertDoesNotExist()
        }
    }

    // ---- The two questions ----

    private val revoke = Sheet.Revoke(RevokeQuestion(sheetId(1), "printer-api", Holder.Fonso(fonsos[0].id, true), atStudio, false, 2))
    private val delete = DeleteQuestion(sheetId(2), "printer-api", atHome, 1, ofAnother = null, endsAt = 0, isSigning = false)

    @Test
    fun `a reported password can be deleted without naming the reporting vault in the sheet`() {
        val member = MemberComputer("fed-computer:00000000000000000000000000000041", atStudio.key, "studio")
        val key = io.cortexkit.alfonso.bridge.secrets.ElsewhereKey(atHome.key, member.id, "sudo", listOf(
            io.cortexkit.alfonso.bridge.signed.SyncedVersion("00000000000000000000000000000001", 1),
        ))
        val report = ProgramElsewhere(member, "sudo", listOf(Program.Sudo("mira")), key)
        val list = list(all.shown.copy(cards = emptyList(), programsElsewhere = listOf(report)))
        val question = Sheet.Delete(delete.copy(name = "sudo", ofAnother = member))
        val heard = ArrayList<OnSecrets>()
        var page by mutableStateOf(secrets(list))
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            onNodeWithText("Delete…").performTouchInput { click() }
            assertEquals(listOf<OnSecrets>(OnSecrets.DeleteElsewhere(key)), heard)
            runOnIdle { page = secrets(list, sheet = question) }
            onNodeWithText("Delete the saved password sudo for studio?").assertExists()
            onNodeWithText("When studio syncs again", substring = true).assertExists()
        }
        looks("110-delete-elsewhere-row", secrets(list))
        looks("110-delete-elsewhere-question", secrets(list, sheet = question))
    }

    @Test
    fun `the two questions`() {
        looks("110-delete", secrets(list(all.shown), sheet = Sheet.Delete(delete)), Display.all)
        looks("110-delete-one", secrets(list(all.shown), sheet = Sheet.Delete(delete.copy(everywhere = null))))
        looks("110-delete-signing", secrets(list(all.shown), sheet = Sheet.Delete(delete.copy(isSigning = true))))
        looks("110-delete-cant-sign", secrets(list(all.shown), sheet = Sheet.Delete(delete), cantSign = NotHere.NoScreenLock))
        looks("110-revoke", secrets(list(all.shown), sheet = revoke), Display.all)
    }

    @Test
    fun `a tap on a card asks first, and the yes is for the sheet that was seen`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf(secrets(list(all.shown)))
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, { heard += it }) }) {
            onNode(hasContentDescription("Revoke", substring = true)).performTouchInput { click() }
            onNodeWithText("The automation daily-prices may use it", substring = true).performTouchInput { click() }
            onNodeWithText("Delete printer-api").performTouchInput { click() }
            onNodeWithContentDescription("Add a secret").performTouchInput { click() }
            assertEquals(listOf(OnSecrets.Revoke(all.juniper.key), ToKeys.Flow("daily-prices"), OnSecrets.Delete(cardKey("printer-api")), OnSecrets.Add), heard)
            heard.clear()
            page = secrets(list(all.shown), sheet = Sheet.Delete(delete))
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText("Delete").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf<Any>(OnSecrets.Confirm(sheetId(2)), OnSecrets.Dismiss(sheetId(2))), heard)
            heard.clear()
            page = secrets(list(all.shown), sheet = Sheet.Delete(delete), cantSign = NotHere.NoScreenLock)
            waitForIdle()
            onNodeWithText("Delete").performTouchInput { click() }
            assertEquals(emptyList<Any>(), heard)
        }
    }

    // ---- What another computer reports ----

    private val reports by lazy { Reports(now) }
    private val revokesUnknown = "Some requests to revoke access may still be waiting for another computer. This page can’t say which ones right now."

    /** The page of studio, which can't check what the laptop says. */
    private fun reported(shown: io.cortexkit.alfonso.bridge.secrets.Shown = reports.shown, sheet: ReportQuestion? = null) =
        secrets(list(shown).copy(kept = Kept.At(atStudio, true)), sheet = sheet?.let(Sheet::RevokeReported)).copy(fonsos = fonsos + cedar)

    private val asked = ReportQuestion(sheetId(8), "deploy-key", Holder.Fonso(cedar.id, false), laptop, atStudio, hasSameName = true, scope = null)

    @Test
    fun `what another computer says that it allowed`() {
        looks("113-reported", reported(), Display.all)
        looks("113-reported-end", reported(), listOf(Display.Large, Display.LargeDark, Display.Small), before = scrolled)
        looks("113-reported-ask", reported(sheet = asked), Display.all)
        val scope = deploy("d", "POST").scope
        looks("113-reported-ask-scope", reported(sheet = asked.copy(holder = Holder.Automation("deploy", 2), hasSameName = false, scope = scope)), listOf(Display.Light, Display.Large))
        val states = ReportState.entries.map { report(it.name, state = it) }.toTypedArray()
        looks("113-reported-states", reported(reports.of(*states)), Display.all)
        val unnamed = ReportedComputer(laptop.member.copy(paired = null, name = null), "3333cccc")
        looks("113-reported-unnamed", reported(reports.of(deploy("a", "GET", "studio-install"), deploy("b", "GET", "attic-install"), report("c"), by = unnamed)))
    }

    @Test
    fun `unknown revocations have a note with and without reported rows`() {
        val atNote: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {
            onAllNodes(hasScrollToNodeAction()).onFirst().performScrollToNode(hasText(revokesUnknown))
            scrolled()
        }
        val withRows = reports.of(report("a", state = ReportState.Started)).copy(shownGrantsIncomplete = true)
        looks("113-reported-revokes-unknown", reported(withRows), Display.all, before = atNote)
        val withoutRows = reports.shown.copy(reported = emptyList(), shownGrantsIncomplete = true)
        looks("113-revokes-unknown-without-reports", reported(withoutRows), Display.all, before = atNote)
    }

    @Test
    fun `an incomplete list has one spoken note and a complete list has none`() {
        val withRows = reports.of(report("a", state = ReportState.Started)).copy(shownGrantsIncomplete = true)
        var page by mutableStateOf(reported(withRows))
        screen({ SecretsScreen(page, Means.Fingerprint, {}, {}) }) {
            val note = hasText(revokesUnknown)
            onAllNodes(hasScrollToNodeAction()).onFirst().performScrollToNode(note)
            onAllNodes(note).assertCountEquals(1)
            onAllNodes(hasContentDescription(revokesUnknown)).assertCountEquals(0)
            onNodeWithText("Revoking… Access may still work on Laptop.", substring = true).assertExists()
            onNodeWithContentDescription("studio").assertDoesNotExist()

            val withoutRows = withRows.copy(reported = emptyList())
            runOnIdle { page = reported(withoutRows) }
            onAllNodes(note).assertCountEquals(1)
            onNodeWithContentDescription("Reported by Laptop").assertDoesNotExist()
            onNodeWithContentDescription("studio").assertExists()
            onAllNodes(hasText("Revoked", substring = true)).assertCountEquals(0)

            runOnIdle { page = reported(withoutRows.copy(shownGrantsIncomplete = false)) }
            onNode(note).assertDoesNotExist()
            onNodeWithContentDescription("studio").assertDoesNotExist()
        }
    }

    @Test
    fun `a reported permission offers only to ask its computer, and TalkBack says which one it is`() {
        val heard = ArrayList<OnSecrets>()
        var page by mutableStateOf(reported())
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            fun taps(button: String) {
                onAllNodes(hasScrollToNodeAction()).onFirst().performScrollToNode(hasContentDescription(button))
                onNodeWithContentDescription(button).performTouchInput { click() }
            }
            onNodeWithContentDescription("Reported by Laptop").assertExists()
            onNodeWithText("Laptop says that it allowed these. studio can’t check them, because it doesn’t know the device they were approved on.").assertExists()
            // A key and a flow with one title each time, so the button says the secret and how far it reaches.
            taps("Revoke, deploy-key · Cedar · Until revoked")
            taps("Revoke, deploy-key · The automation deploy may use it · Version 2 · GET only")
            taps("Revoke, studio-login · Cedar · Sign-in · For an hour · Ends in 43 min")
            val rows = reports.shown.reported.flatMap { it.secrets }.flatMap { it.rows }
            assertEquals(rows.map { OnSecrets.RevokeReported(it.key) }, heard)
            heard.clear()

            page = reported(sheet = asked)
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText("Revoke access to deploy-key?").assertExists()
            onNodeWithText("This asks Laptop, and every other computer with this permission, to end the access of Cedar. deploy-key on studio isn’t affected.").assertExists()
            onNodeWithText("Revoke").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf<OnSecrets>(OnSecrets.Confirm(sheetId(8)), OnSecrets.Dismiss(sheetId(8))), heard)
        }
    }

    @Test
    fun `nothing ever says that a reported permission has ended`() {
        val heard = ArrayList<OnSecrets>()
        var page by mutableStateOf(reported(reports.of(report("a", state = ReportState.Started))))
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            fun saysNothingTooMuch() {
                onAllNodes(hasContentDescription("Revoke", substring = true)).assertCountEquals(0)
                onAllNodes(hasText("Revoked", substring = true)).assertCountEquals(0)
                onAllNodes(hasText("Delete", substring = true)).assertCountEquals(0)
            }
            onNodeWithText("Revoking… Access may still work on Laptop.", substring = true).assertExists()
            saysNothingTooMuch()
            runOnIdle { page = reported(reports.of(report("a", state = ReportState.NotKnown))) }
            onNodeWithText("It isn’t known whether this was revoked.", substring = true).assertExists()
            onAllNodes(hasContentDescription("Revoke", substring = true)).assertCountEquals(0)
            // The row is gone with the next list.
            runOnIdle { page = reported(reports.shown.copy(cards = emptyList(), reported = emptyList())) }
            onNode(hasContentDescription("Reported by", substring = true)).assertDoesNotExist()
            saysNothingTooMuch()
            val said = Said(1, "deploy-key", "studio", Ended.RevocationNotStarted)
            runOnIdle { page = reported().let { it.copy(list = it.list!!.copy(said = listOf(said))) } }
            onNodeWithText("Couldn’t start revocation. Check the list again.").assertExists()
            assertEquals(emptyList<OnSecrets>(), heard)
        }
    }

    /** The core offers nothing for these, but a page that can't draw them would be worse. */
    @Test
    fun `the same report twice is two rows without a button`() {
        val twice = report("a", canRevoke = false)
        screen({ SecretsScreen(reported(reports.of(twice, twice)), Means.Fingerprint, {}, {}) }) {
            onAllNodes(hasText("Cedar", substring = true)).assertCountEquals(2)
            onAllNodes(hasContentDescription("Revoke", substring = true)).assertCountEquals(0)
        }
    }

    // ---- Keeping one on one computer ----

    private fun choices(vararg states: ChoiceState, picked: Int = -1) =
        KeepQuestion(sheetId(5), "atlas-api", listOf(atStudio, atHome, atLaptop).zip(states.asList()).mapIndexed { at, (computer, state) -> KeepChoice(computer, at == picked, state) }, picked >= 0 && states[picked] == ChoiceState.Ready)

    private fun keeping(offers: KeepOffer, works: Boolean = true, howFar: HowFar? = null) = Keeping(offers, if (works) Allowed.Yes else Allowed.No(ChangeBlocked.NoAnswer), howFar?.let { KeepChange(atStudio, true, it) })
    private val shared get() = all.printer.copy(key = cardKey("atlas-api"), here = listOf(may("moss")), keeping = keeping(KeepOffer.Choose))
    private val alone get() = all.printer.copy(key = cardKey("harbour-api", studio.key), here = listOf(may("tally")), onlyOn = atStudio, keeping = keeping(KeepOffer.Share))
    private fun cards(vararg cards: Card) = list(all.shown.copy(cards = cards.asList()))

    @Test
    fun `keeping one on one computer`() {
        looks("112-keep", secrets(cards(shared, alone)), Display.all)
        looks("112-keep-choose", secrets(cards(shared, alone), sheet = Sheet.Keep(choices(ChoiceState.Ready, ChoiceState.Free, ChoiceState.NotConnected, picked = 0))), Display.all)
        looks("112-keep-choose-none", secrets(cards(shared), sheet = Sheet.Keep(choices(ChoiceState.Free, ChoiceState.NotKnownYet, ChoiceState.NoChanges(NoChanges.OtherKeys)))))
        looks("112-keep-choose-checking", secrets(cards(shared), sheet = Sheet.Keep(choices(ChoiceState.Checking, ChoiceState.Free, ChoiceState.Free, picked = 0))))
        looks("112-keep-choose-another", secrets(cards(shared), sheet = Sheet.Keep(choices(ChoiceState.NotTheSame(NotTheSame.Another), ChoiceState.Free, ChoiceState.Free, picked = 0))))
        val howFar = listOf(HowFar.Checking, HowFar.UnderWay(true), HowFar.Done, HowFar.NotHeardHere, HowFar.NotKnown)
        looks("112-keep-how-far", secrets(cards(*howFar.mapIndexed { at, far -> townLogin.copy(key = cardKey("town-$at"), keeping = keeping(KeepOffer.Choose, false, far), delete = notNow) }.toTypedArray())), before = scrolled)
        val silent = alone.copy(isSilent = true, keeping = keeping(KeepOffer.Share, false), delete = notNow, here = emptyList())
        val versions = shared.copy(keeping = keeping(KeepOffer.ChooseVersionFirst, false), here = emptyList())
        looks("112-keep-cant", secrets(cards(silent, versions, townLogin.copy(keeping = keeping(KeepOffer.KeepOn(atStudio), false)))))
    }

    @Test
    fun `a secret is kept on the computer that the person has picked, and goes back to all by a tap`() {
        val heard = ArrayList<OnSecrets>()
        val only = townLogin.copy(keeping = keeping(KeepOffer.KeepOn(atStudio)))
        var page by mutableStateOf(secrets(cards(shared.copy(here = emptyList()), alone.copy(here = emptyList()), only)))
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            onNodeWithText("Keep on one computer…").performTouchInput { click() }
            onNodeWithText("Share with all your computers").performTouchInput { click() }
            onRoot().performTouchInput { swipeUp() }
            waitForIdle()
            onNodeWithText("Keep only on studio").performTouchInput { click() }
            // Both cards could have the same name, so the computer is a part of the key.
            assertEquals(listOf(OnSecrets.Keep(cardKey("atlas-api")), OnSecrets.Share(cardKey("harbour-api", studio.key)), OnSecrets.KeepOn(cardKey("town-login"), studio.key)), heard)
            heard.clear()
            page = secrets(cards(shared), sheet = Sheet.Keep(choices(ChoiceState.Free, ChoiceState.Free, ChoiceState.NotConnected)))
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            onNodeWithText("Keep only on", substring = true).assertDoesNotExist()
            onNodeWithText("mila-laptop", substring = true).performTouchInput { click() }
            onNodeWithText("studio").performTouchInput { click() }
            assertEquals(listOf<OnSecrets>(OnSecrets.Pick(sheetId(5), studio.key)), heard)
            heard.clear()
            page = secrets(cards(shared), sheet = Sheet.Keep(choices(ChoiceState.Ready, ChoiceState.Free, ChoiceState.NotConnected, picked = 0)))
            waitForIdle()
            onNodeWithText("Keep only on studio").performTouchInput { click() }
            assertEquals(listOf<OnSecrets>(OnSecrets.KeepPicked(sheetId(5), studio.key)), heard)
        }
    }

    // ---- Adding one ----

    private fun adding(form: FormPage) = secrets(list(all.shown), sheet = Sheet.Add(form))

    @Test
    fun `the form`() {
        looks("107-add", adding(form), Display.all)
        looks("107-add-end", adding(form), before = {
            onNode(hasSetTextAction() and hasText("Key")).performScrollTo()
            onNode(hasSetTextAction() and hasText("Key")).performTextInput("sk-tides-0123456789abc")
        })
        looks("107-add-empty", adding(emptyForm))
        looks("107-add-login", adding(form.copy(kind = SecretKind.Login, name = text("town-login"), sites = listOf(text("https://town.example"), text("")), sealed = listOf(sealed(Field.User), sealed(Field.Password), sealed(Field.Link)))))
        val login = form.copy(kind = SecretKind.Login, name = text("town-login"), sites = listOf(text("https://town.example")), sealed = listOf(sealed(Field.User), sealed(Field.Password)))
        looks("107-add-login-refused", adding(login.copy(saving = Saving.Editing(Why.Refused), canSave = false)), Display.all)
        looks("107-add-login-no-answer", adding(login.copy(savingId = lost.savingId, saving = Saving.Waits(Why.NoAnswer))))
        looks("107-add-sudo", adding(form.copy(kind = SecretKind.Sudo, name = text("sudo-home"), sealed = listOf(sealed(Field.Sudo)), needsCertificate = false)))
        val hosts = listOf(AddressField(text("*.harbour-print.example"), text(""), "harbour-print.example"), AddressField(text("192.168.1.20"), text("/api"), null))
        looks("107-add-hosts", adding(form.copy(addresses = hosts, needsCertificate = true, canAddAddress = false, place = PlaceKind.Bearer)))
        val wrong = form.copy(
            name = text("printer key", TextTrouble.Name(NameTrouble.Form)), addresses = listOf(AddressField(text("harbour print", TextTrouble.Address(AddressTrouble.NotAName)), text("/v1"), null)),
            sealed = listOf(SealedField(Field.Key, true, ValueTrouble.TooShort(16), null, false, false)), canSave = false,
        )
        looks("108-wrong", adding(wrong), Display.all)
        looks("108-wrong-end", adding(wrong), before = { onNodeWithText("Key").performScrollTo() })
    }

    private val lost = form.copy(computer = atStudio, sealed = listOf(sealed(Field.Key)), saving = Saving.Waits(Why.NoAnswer), savingId = savingId("s"), canSave = false)

    @Test
    fun `how far the saving is`() {
        looks("109-no-answer", adding(lost), Display.all)
        looks("109-saving", adding(form.copy(saving = Saving.Under)))
        looks("109-refused", adding(form.copy(sealed = listOf(sealed(Field.Key)), saving = Saving.Editing(Why.NameTaken), canSave = false)))
    }

    private val service = ServicePage(
        sheetId(4), atStudio, About("Tide Tables", "https://tides.example/keys", "Tide Tables keeps what you ask for 30 days.", false), null,
        listOf(SealedField(Field.Part(FieldName("api_key", 200)), false, null, "API key", false, false)), false, Saving.Editing(null), null, false,
    )

    @Test
    fun aServiceKeyFileHasAFileControlInsteadOfAPasswordEditor() {
        val file = service.sealed.single().copy(label = "Private key", isAFile = true)
        val page = secrets(null, sheet = Sheet.Service(service.copy(sealed = listOf(file))))
        screen({ ServiceKeySheet(page, {}, {}) }) {
            mainClock.advanceTimeBy(1_000)
            onAllNodes(hasSetTextAction()).assertCountEquals(0)
            onNodeWithContentDescription("Private key, Choose file…").assertExists()
        }
    }

    private val appKey = Field.Part(FieldName("private_key", 4096))
    private val appStore = service.copy(
        about = About("App Store Connect", null, null, false),
        sealed = listOf(
            SealedField(Field.Part(FieldName("issuer_id", 36)), false, null, "Issuer ID", false, true),
            SealedField(Field.Part(FieldName("key_id", 10)), false, null, "Key ID", false, true),
            SealedField(appKey, false, null, "Private key (.p8)", true, false),
        ),
    )

    private class Picked : PickKeyFile {
        var most = 0L
        private lateinit var accepts: (ByteArray) -> Boolean
        private lateinit var says: (KeyFileResult) -> Unit

        override fun pick(most: Long, accepts: (ByteArray) -> Boolean, says: (KeyFileResult) -> Unit) {
            this.most = most
            this.accepts = accepts
            this.says = says
        }

        fun reading() = says(KeyFileResult.Reading)
        fun closes() = says(KeyFileResult.Closed)

        fun finish(name: String, bytes: ByteArray?) {
            if (bytes != null && accepts(bytes)) says(KeyFileResult.Read(name, bytes))
            else {
                bytes?.fill(0)
                says(KeyFileResult.Unreadable)
            }
        }
    }

    @Test
    fun aKeyFileReplacesThePreviousOneAndKeepsItsLastLineBreak() {
        val files = KeyFiles()
        val picker = Picked()
        val sent = mutableListOf<ByteArray>()
        val advertised = appStore.copy(canSave = true)
        val page = secrets(null, sheet = Sheet.Service(advertised))
        screen({ ServiceKeySheet(page, {}, {}, files = files, picker = picker, takesFile = { sent += it.typed.bytes.array.copyOf() }) }) {
            onNodeWithContentDescription("Private key (.p8), Choose file…").performTouchInput { click() }
            runOnIdle { picker.reading() }
            onNodeWithText("Save").assertIsNotEnabled()
            val first = "first\n".toByteArray()
            runOnIdle { picker.finish("first.p8", first) }
            assertArrayEquals(ByteArray(6), first)
            onNodeWithContentDescription("Private key (.p8), first.p8, Change…").performTouchInput { click() }
            runOnIdle { picker.closes() }
            assertEquals(1, sent.size)
            onNodeWithContentDescription("Private key (.p8), first.p8, Change…").performTouchInput { click() }
            runOnIdle { picker.finish("second.p8", "\r\n café\r\n last\n".toByteArray()) }
            onNodeWithContentDescription("Private key (.p8), second.p8, Change…").assertExists()
            assertArrayEquals("first\n".toByteArray(), sent[0])
            assertArrayEquals("\r\n café\r\n last\n".toByteArray(), sent[1])
            assertEquals(4096L, picker.most)
            onNodeWithText("Cancel").performTouchInput { click() }
            onNodeWithText("Discard your changes?").assertExists()
        }
    }

    @Test
    fun aKeyFileThatCannotBeReadClearsThePreviousValue() {
        val files = KeyFiles()
        val picker = Picked()
        val sheet = appStore.id
        val sent = mutableListOf<ByteArray>()
        fun pick() = files.choose(sheet, appKey, picker) {
            assertEquals(sheet, it.sheet)
            assertEquals(appKey, it.field)
            sent += it.typed.bytes.array.copyOf()
        }
        val invalid = listOf(null, ByteArray(4097) { 'x'.code.toByte() }, byteArrayOf(0xc3.toByte(), 0x28), " \r\n\u2003\t".toByteArray())
        for (one in invalid) {
            pick()
            picker.finish("first.p8", ByteArray(4096) { 'x'.code.toByte() })
            assertEquals("first.p8", files.name(sheet, appKey))
            assertFalse(files.failed(sheet, appKey))
            pick()
            picker.finish("second.p8", one)
            assertEquals(null, files.name(sheet, appKey))
            assertTrue(files.failed(sheet, appKey))
            assertEquals(0, sent.last().size)
            if (one != null) assertArrayEquals(ByteArray(one.size), one)
        }
    }

    @Test
    fun aKeyFileHasTheThreeLooks() {
        fun drawing(name: String, chosen: Boolean?) {
            val picker = Picked()
            lateinit var focus: FocusManager
            looks(name, Display.all, before = {
                onNode(hasSetTextAction() and hasText("Issuer ID")).performTextInput("70251c6e-91d4-4b0e-8a63-000000000000")
                onNode(hasSetTextAction() and hasText("Key ID")).performTextInput("7Q2M4X9R1T")
                runOnIdle { focus.clearFocus() }
                if (chosen != null) {
                    onNodeWithContentDescription("Private key (.p8), Choose file…").performTouchInput { click() }
                    runOnIdle { picker.finish("AuthKey_7Q2M4X9R1T.p8", if (chosen) "invented file\n".toByteArray() else null) }
                }
            }) {
                val manager = LocalFocusManager.current
                SideEffect { focus = manager }
                var filled by remember { mutableStateOf(emptySet<Field>()) }
                val fields = appStore.sealed.map { it.copy(isFilled = it.field in filled) }
                val page = secrets(null, sheet = Sheet.Service(appStore.copy(sealed = fields, canSave = fields.all { it.isFilled })))
                val edits: (OnSecrets) -> Unit = {
                    if (it is OnSecrets.Types) filled = if (it.typed.bytes.array.isEmpty()) filled - it.field else filled + it.field
                }
                ServiceKeySheet(page, edits, {}, picker = picker)
            }
        }
        drawing("305-key-file", null)
        drawing("306-key-file-chosen", true)
        drawing("307-key-file-unreadable", false)
    }

    @Test
    fun `the key that a flow waits for`() {
        fun service(name: String, page: ServicePage?, on: List<Display> = listOf(Display.Light)) = looks(name, on) { ServiceKeySheet(secrets(null, sheet = page?.let(Sheet::Service)), {}, {}) }
        service("107-service", service, Display.all)
        service("107-service-asking", service.copy(about = null))
        service("107-service-no-answer", service.copy(about = null, trouble = Why.NoAnswer))
        service("107-service-saved", service.copy(isSaved = true))
        service("107-service-media", service.copy(about = service.about!!.copy(mediaChoice = true)), Display.all)
        service("107-service-gone", null)
        val heard = ArrayList<OnSecrets>()
        var closed = 0
        val page = secrets(null, sheet = Sheet.Service(service))
        screen({ ServiceKeySheet(page, { heard += it }, { closed++ }) }) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Get a key").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf(OnSecrets.GetKey(sheetId(4)), OnSecrets.Dismiss(sheetId(4))), heard)
            assertEquals(1, closed)
        }
    }

    @Test
    fun `a saved key no longer offers to install a program that just became ready`() {
        val computer = service.computer.key
        val claude = computer to NeededProgram.ClaudeCode
        val lines = listOf(NeededProgram.ClaudeCode, NeededProgram.Pi).map {
            ProgramLine(computer, it, ProgramSays.Missing, InstallKind.Install, OpenWith.Install, null, null)
        }
        val page = secrets(null, sheet = Sheet.Service(service.copy(isSaved = true))).copy(savedPrograms = lines)
        var ready by mutableStateOf(emptySet<Pair<ComputerKey, NeededProgram>>())
        screen({ ServiceKeySheet(page, {}, {}, readyPrograms = ready) }) {
            onNodeWithText("You need Claude Code to use this sign-in.").assertExists()
            runOnIdle { ready = setOf(claude) }
            onNodeWithText("You need Claude Code to use this sign-in.").assertDoesNotExist()
            onNodeWithText("You need Pi to use this sign-in.").assertExists()
            onNodeWithText("Install…").assertExists()
        }
    }

    /** Does with a form what the core does: it has every letter, and of a sealed field only whether something stands in it. */
    private inner class Core(start: FormPage) {
        var form by mutableStateOf(start)
        val heard = ArrayList<OnSecrets>()
        var key = ""
        private var bytes = ArrayList<ByteArray>()

        fun does(what: OnSecrets) {
            if (what is OnSecrets.Types) {
                bytes += what.typed.bytes.array
                key = what.typed.bytes.array.decodeToString()
                form = form.copy(sealed = form.sealed.map { if (it.field == what.field) it.copy(isFilled = key.isNotEmpty()) else it })
            } else heard += what
            val edit = (what as? OnSecrets.Edits)?.edit
            if (edit is Edit.Name) form = form.copy(name = text(edit.text))
        }

        val isWiped get() = bytes.all { all -> all.all { it == 0.toByte() } }
    }

    private fun form(core: Core, does: suspend AndroidComposeUiTest<ComponentActivity>.() -> Unit) = screen({ SecretsScreen(adding(core.form), Means.Fingerprint, core::does, {}) }) {
        mainClock.advanceTimeBy(1_000)
        waitForIdle()
        does()
    }

    @Test
    fun `everything on the form is said to the core, for this sheet`() {
        val core = Core(form.copy(addresses = form.addresses + AddressField(text("b.example"), text(""), null)))
        form(core) {
            onNodeWithText("Site login").performTouchInput { click() }
            onNodeWithContentDescription("Remove, b.example").performScrollTo().performTouchInput { click() }
            onNodeWithText("Add another host").performScrollTo().performTouchInput { click() }
            onNodeWithText("A query parameter").performScrollTo().performTouchInput { click() }
            onNodeWithText("Save").performTouchInput { click() }
            assertEquals(
                listOf(Edit.Kind(SecretKind.Login), Edit.RemoveAddress(1), Edit.AddAddress, Edit.Place(PlaceKind.Query)).map { OnSecrets.Edits(sheetId(3), it) } + OnSecrets.Save(sheetId(3)), core.heard,
            )
        }
        val login = Core(form.copy(kind = SecretKind.Login, sites = listOf(text(""), text("b.example")), sealed = emptyList()))
        form(login) {
            onNodeWithContentDescription("Remove, b.example").performScrollTo().performTouchInput { click() }
            onNodeWithText("Add another site").performScrollTo().performTouchInput { click() }
            assertEquals(listOf(Edit.RemoveSite(1), Edit.AddSite).map { OnSecrets.Edits(sheetId(3), it) }, login.heard)
        }
    }

    @Test
    fun `leaving a secret form asks about changed text or kind but not sealed saves`() {
        val core = Core(emptyForm)
        screen({
            SecretsScreen(adding(core.form), Means.Fingerprint, { event ->
                core.does(event)
                val kind = (event as? OnSecrets.Edits)?.edit as? Edit.Kind
                if (kind != null) core.form = core.form.copy(kind = kind.secretKind)
            }, {})
        }) {
            mainClock.advanceTimeBy(1_000)
            fun tap(words: String) {
                onNodeWithText(words).performTouchInput { click() }
                mainClock.advanceTimeBy(600)
            }
            val dismiss = OnSecrets.Dismiss(emptyForm.id)
            tap("Cancel")
            assertEquals(1, core.heard.count { it == dismiss })
            val name = onNode(hasSetTextAction() and hasText("Name"))
            name.performTextInput("tides-api")
            tap("Cancel")
            tap("Keep editing")
            assertEquals("tides-api", core.form.name.text)
            assertEquals(1, core.heard.count { it == dismiss })
            name.performTextReplacement("")
            tap("Cancel")
            assertEquals(2, core.heard.count { it == dismiss })
            tap("Site login")
            tap("Cancel")
            onNodeWithText("Discard your changes?").assertExists()
            assertEquals(2, core.heard.count { it == dismiss })
            tap("Discard")
            assertEquals(3, core.heard.count { it == dismiss })
            core.form = lost
            waitForIdle()
            tap("Cancel")
            assertEquals(4, core.heard.count { it == dismiss })
        }
    }

    @Test
    fun `leaving a service key asks only while the value is still in its field`() {
        var current by mutableStateOf(service)
        val heard = ArrayList<OnSecrets>()
        var closed = 0
        screen({
            ServiceKeySheet(secrets(null, sheet = Sheet.Service(current)), { event ->
                if (event is OnSecrets.Types) {
                    current = current.copy(sealed = current.sealed.map { it.copy(isFilled = event.typed.bytes.array.isNotEmpty()) })
                } else heard += event
            }, onClose = { closed++ })
        }) {
            mainClock.advanceTimeBy(1_000)
            fun tap(words: String) {
                onNodeWithText(words).performTouchInput { click() }
                mainClock.advanceTimeBy(600)
            }
            tap("Cancel")
            assertEquals(1, closed)
            val key = onNode(hasSetTextAction() and hasText("API key"))
            key.performTextInput("tides-fixture-key")
            tap("Cancel")
            tap("Keep editing")
            assertEquals(1, closed)
            assertEquals("tides-fixture-key", typed("API key"))
            key.performTextReplacement("")
            tap("Cancel")
            assertEquals(2, closed)
            key.performTextInput("tides-fixture-key")
            tap("Cancel")
            tap("Discard")
            assertEquals(3, closed)
            assertEquals(List(3) { OnSecrets.Dismiss(service.id) }, heard)
        }
    }

    @Test
    fun `after a lost answer the same goes again, or it begins anew`() {
        val heard = ArrayList<OnSecrets>()
        val page = adding(lost)
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            mainClock.advanceTimeBy(1_000)
            onNode(hasText("Start over") and !hasText("same", substring = true)).performTouchInput { click() }
            onAllAgain().forEach { it.performTouchInput { click() } }
            assertEquals(listOf(OnSecrets.StartOver(savingId("s")), OnSecrets.TryAgain(savingId("s")), OnSecrets.TryAgain(savingId("s"))), heard)
        }
    }

    @Test
    fun `both forms can close while the deposit is on its way`() {
        val heard = ArrayList<OnSecrets>()
        screen({ SecretsScreen(adding(lost.copy(saving = Saving.Under)), Means.Fingerprint, { heard += it }, {}) }) {
            onNodeWithText("Cancel").performTouchInput { click() }
        }
        var closed = 0
        val page = secrets(null, sheet = Sheet.Service(service.copy(saving = Saving.Under)))
        screen({ ServiceKeySheet(page, { heard += it }, { closed++ }) }) {
            onNodeWithText("Cancel").performTouchInput { click() }
        }
        assertEquals(listOf(OnSecrets.Dismiss(lost.id), OnSecrets.Dismiss(service.id)), heard)
        assertEquals(1, closed)
    }

    private fun AndroidComposeUiTest<ComponentActivity>.onAllAgain() = onAllNodes(hasText("Try again")).let { all -> all.fetchSemanticsNodes().indices.map { all[it] } }

    private fun AndroidComposeUiTest<ComponentActivity>.typed(name: String) =
        onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.InputText) and hasText(name, substring = true)).fetchSemanticsNode().config[SemanticsProperties.InputText].text

    @Test
    fun `a typed key is seen by nobody, and goes as soon as it's sealed`() {
        val core = Core(emptyForm)
        val secret = "sk-tides-0123456789"
        form(core) {
            assertTrue("no picture of the window", activity!!.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
            assertFalse("no password manager hears of it", activity!!.findViewById<View>(android.R.id.content).isImportantForAutofill)
            val key = onNode(hasSetTextAction() and hasText("Key"))
            key.performScrollTo()
            key.performTextInput(secret)
            waitForIdle()
            assertEquals(secret, core.key)
            assertTrue("the bytes are overwritten once the core has them", core.isWiped)
            // Neither the page nor what was said besides has it, and what TalkBack reads are dots.
            assertFalse("the page has it", secret in adding(core.form).toString() + core.heard)
            assertFalse("TalkBack says it", secret in onRoot().fetchSemanticsNode().let(::everythingIn))
            assertEquals(secret, typed("Key"))
            core.form = core.form.copy(saving = Saving.Under, sealed = listOf(sealed(Field.Key)))
            waitForIdle()
            assertEquals("", typed("Key"))
        }
    }

    private fun everythingIn(node: androidx.compose.ui.semantics.SemanticsNode): String =
        node.config.filter { it.key != SemanticsProperties.InputText }.joinToString { "${it.value}" } + node.children.joinToString { everythingIn(it) }

    @Test
    fun `a key typed for one kind doesn't stay in the field of the next`() {
        val core = Core(emptyForm)
        form(core) {
            val key = onNode(hasSetTextAction() and hasText("Key"))
            key.performScrollTo()
            key.performTextInput("sk-tides-0123456789")
            waitForIdle()
            core.form = core.form.copy(kind = SecretKind.Sudo, sealed = listOf(sealed(Field.Sudo)))
            waitForIdle()
            assertEquals("", typed("Password"))
        }
    }

    @Test
    fun `a card with many permissions makes only the rows that are seen`() {
        val many = List(300) { may("moss").copy(key = rowKey("$it", "home")) }
        val page = secrets(list(all.shown.copy(cards = listOf(all.printer.copy(here = many)))))
        screen({ SecretsScreen(page, Means.Fingerprint, {}, {}) }) {
            val made = onAllNodes(hasContentDescription("Revoke", substring = true)).fetchSemanticsNodes().size
            assertTrue("$made rows", made in 3..20)
        }
    }

    @Test
    fun `each letter of a search goes to the core`() {
        val heard = ArrayList<OnSecrets>()
        val page = secrets(list(all.shown))
        screen({ SecretsScreen(page, Means.Fingerprint, { heard += it }, {}) }) {
            onNode(hasSetTextAction()).performTextInput("tide")
            waitForIdle()
            assertEquals(OnSecrets.Search("tide"), heard.last())
        }
    }
}
