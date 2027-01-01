@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextLayoutResult
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnRecord
import io.cortexkit.alfonso.bridge.RecordFacts
import io.cortexkit.alfonso.bridge.RecordText
import io.cortexkit.alfonso.bridge.StorageFacts
import io.cortexkit.alfonso.bridge.StorageLine
import io.cortexkit.alfonso.bridge.StorageRow
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.bridge.join.ProxyTrouble
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The settings of the app itself. */
class SettingsTest : ScreenTest() {
    private val storage = StorageFacts(
        listOf(
            StorageLine(StorageRow.Chats, 48_200_000, true), StorageLine(StorageRow.Files, 43_400_000, true), StorageLine(StorageRow.RoomsAndBoards, 4_100_000, true),
            StorageLine(StorageRow.Creatures, 15_800_000, true), StorageLine(StorageRow.WaitingToSend, 300_000, false), StorageLine(StorageRow.Record, 200_000, true),
        ),
        sum = 112_000_000, isClearing = false,
    )
    private val account = AccountCard("mila@example.com", "Mila’s phone")
    private val facts = SettingsFacts(account, Appearance.Light, true, 112_000_000, canDelete = true, version = "1.0 (12)")

    /** In the first moment, on a phone that has signed in with GitHub. */
    private val little = SettingsFacts(AccountCard(null, null), Appearance.System, null, null, canDelete = false, version = "0.1.0 (1)")

    @Test
    fun settings() {
        looks("22-settings", Display.all) { SettingsScreen(facts, {}) {} }
        looks("22-settings-before-pairing", Display.all + listOf(Display.LargeDark, Display.Side, Display.Tablet)) {
            SettingsScreen(facts.copy(hasComputer = false, stored = 4_000_000), {}) {}
        }
        looks("22-settings-little-known") { SettingsScreen(little, {}) {} }
        fun with(card: AccountCard) = facts.copy(account = card, notifications = false)
        looks("22-settings-sign-in-again") { SettingsScreen(with(account.copy(trouble = AccountTrouble.SignInAgain)), {}) {} }
        looks("22-settings-not-active") { SettingsScreen(with(account.copy(trouble = AccountTrouble.NotActive)), {}) {} }
        looks("22-settings-other-key") { SettingsScreen(with(account.copy(trouble = AccountTrouble.OtherKey)), {}) {} }
        for (why in listOf(ProxyTrouble.NoAnswer, ProxyTrouble.Refuses, ProxyTrouble.WantsSignIn, ProxyTrouble.CannotBeUsed)) {
            val on = if (why == ProxyTrouble.CannotBeUsed) Display.all else listOf(Display.Light)
            looks("22-settings-proxy-${why.name.lowercase()}", on) { SettingsScreen(with(account.copy(trouble = AccountTrouble.Proxy(why))), {}) {} }
        }
        for ((name, one) in deletions) looks("22-settings-deletion-$name") { SettingsScreen(with(account.copy(deletion = one)).copy(canDelete = false), {}) {} }
    }

    @Test
    fun `a computer is added from here only where one code is enough`() {
        looks("22-settings-adds-computer", Display.all) { SettingsScreen(facts.copy(addsComputer = true), {}) {} }
        val heard = ArrayList<ToSettings>()
        var isOffered by mutableStateOf(false)
        screen({ SettingsScreen(facts.copy(addsComputer = isOffered), {}) { heard += it } }) {
            onNodeWithText("Add a computer").assertDoesNotExist()
            isOffered = true
            waitForIdle()
            onNodeWithText("Add a computer").performTouchInput { click() }
            assertEquals(listOf(ToSettings.AddComputer), heard)
        }
    }

    private val look = LookFacts(Appearance.System, null, IconFacts(IconLook.Butter))

    @Test
    fun look() {
        looks("22a-look", Display.all) { LookScreen(look, {}, {}) }
        looks("22a-look-coming") { LookScreen(null, {}, {}) }
        looks("22a-look-another-icon") { LookScreen(LookFacts(Appearance.Dark, true, IconFacts(IconLook.Lagoon, isWaiting = true)), {}, {}) }
        looks("22a-look-icon-failed") { LookScreen(look.copy(icon = IconFacts(IconLook.Butter, IconLook.entries - IconLook.Plum, hasFailed = true)), {}, {}) }
    }

    private val groups = listOf(Group.Asks to true, Group.Approvals to true, Group.Notices to false)
    private val alerts = NotificationFacts(canArrive = true, isAllowed = true, groups, cantBeOpened = false)

    @Test
    fun notifications() {
        looks("22b-notifications", Display.all) { NotificationsPage(alerts) {} }
        looks("22b-notifications-coming") { NotificationsPage(null) {} }
        looks("22b-notifications-off") { NotificationsPage(alerts.copy(isAllowed = false)) {} }
        looks("22b-notifications-key-lost") { NotificationsPage(alerts.copy(cantBeOpened = true)) {} }
        looks("22b-notifications-no-google") { NotificationsPage(alerts.copy(canArrive = false)) {} }
    }

    @Test
    fun `notifications are off where none can arrive`() {
        assertEquals(true, alerts.areOn)
        assertEquals(false, alerts.copy(isAllowed = false).areOn)
        assertEquals(false, alerts.copy(canArrive = false).areOn)
    }

    @Test
    fun `each row of the storage has a title of the same size`() = screen(stored(storage)) {
        val sizes = listOf("Saved chats", "Waiting to send").map { title ->
            val layout = ArrayList<TextLayoutResult>()
            onNodeWithText(title, useUnmergedTree = true).performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(layout) }
            layout.single().layoutInput.style.fontSize
        }
        assertEquals(sizes[0], sizes[1])
    }

    private fun stored(facts: StorageFacts?, isFull: Boolean = false, hasFailed: Boolean = false): @Composable () -> Unit = { StorageScreen(facts, isFull, hasFailed, {}, {}) }

    @Test
    fun storage() {
        looks("22c-storage", Display.all, content = stored(storage))
        looks("22c-storage-coming", content = stored(null))
        looks("22c-storage-counting", content = stored(storage.copy(rows = storage.rows.mapIndexed { at, row -> if (at < 2) row else row.copy(bytes = null) }, sum = null)))
        looks("22c-storage-clearing-and-full", content = stored(storage.copy(isClearing = true), isFull = true))
        looks("22c-storage-not-cleared", content = stored(storage, hasFailed = true))
    }

    private val lines = listOf(
        "14:02:07 The app came to the front. Network 3: Wi-Fi.", "14:02:07 Computer 1: trying the address in the home network.",
        "14:02:09 Computer 1: no answer there, trying the relay.", "14:02:10 Computer 1: connected over the relay after 2.9 s.", "14:02:11 Computer 1: 4 lists read in 0.6 s.",
    )
    private val record = RecordFacts(1, RecordText(now - 30 * MINUTE, now, lines.size.toLong(), 1))
    private fun log(record: RecordFacts?, sharing: Sharing = Sharing.No): @Composable () -> Unit = { DiagnosticsScreen(record, listOf(null), sharing, {}, {}) }

    @Test
    fun diagnostics() {
        looks("22d-diagnostics", Display.all, content = log(record))
        looks("22d-diagnostics-coming", content = log(null))
        looks("22d-diagnostics-being-read", content = log(record.copy(text = null)))
        looks("22d-diagnostics-empty", content = log(record.copy(text = RecordText(null, null, 0, 0))))
        looks("22d-diagnostics-sharing", content = log(record, Sharing.UnderWay))
        looks("22d-diagnostics-not-shared", content = log(record, Sharing.Failed))
        val opens: AndroidComposeUiTest<ComponentActivity>.() -> Unit = { inSight("Preview file").performTouchInput { click() } }
        looks("22d-diagnostics-preview", Display.all, before = opens) {
            DiagnosticsScreen(record, listOf(PieceOfRecord.Lines(lines)), Sharing.No, {}, {})
        }
        looks("22d-diagnostics-preview-failed", before = opens) { DiagnosticsScreen(record, listOf(PieceOfRecord.Lines(lines), PieceOfRecord.Failed), Sharing.No, {}, {}) }
    }

    private val licenses = readLicenses(
        """{"libraries": [
            {"name": "androidx.activity:activity-compose", "version": "1.13.1", "license": "Apache-2.0", "texts": [0]},
            {"name": "tide", "version": "0.4.2", "license": "MIT OR Apache-2.0", "texts": [1, 0], "home": "somewhere"}],
            "texts": ["Apache License\n\nVersion 2.0, January 2004\n\n \nEverybody may use it.", "Copyright (c) 2024 The makers of tide\n\nPermission is hereby granted."]}""".byteInputStream(),
    )

    @Test
    fun licenses() {
        looks("22e-licenses", Display.all) { LicensesScreen(licenses) {} }
        looks("22e-licenses-coming") { LicensesScreen(null) {} }
        looks("22e-licenses-failed") { LicensesScreen(readLicenses("{".byteInputStream())) {} }
    }

    @Test
    fun `a license is read with all of its texts`() {
        val (first, second) = (licenses as LicensesFacts.There).libraries
        assertEquals(listOf(LicenseText(listOf("Apache License", "Version 2.0, January 2004", "Everybody may use it."))), first.texts)
        assertEquals(2, second.texts.size)
        assertEquals("0.4.2", second.version)
        assertTrue(readLicenses("""{"libraries": [{"name": "x", "texts": [5]}], "texts": []}""".byteInputStream()) is LicensesFacts.Failed)
    }

    @Test
    fun `each row of the settings leads to its page`() {
        val heard = ArrayList<ToSettings>()
        val rows = listOf(
            "Personalization" to ToSettings.Personalization, "Look & Feel" to ToSettings.Look, "Notifications" to ToSettings.Notifications,
            "App permissions" to ToSettings.Permissions, "Storage" to ToSettings.Storage, "Diagnostics" to ToSettings.Diagnostics, "Licenses" to ToSettings.Licenses,
            "Vault recovery" to ToSettings.Recovery, "Privacy" to ToSettings.Privacy, "Terms" to ToSettings.Terms,
            "Remove this phone" to ToSettings.RemovePhone, "Delete account" to ToSettings.DeleteAccount,
        )
        screen({ SettingsScreen(facts, {}) { heard += it } }) {
            for ((words, _) in rows) inSight(words).performTouchInput { click() }
            assertEquals(rows.map { it.second }, heard)
        }
        heard.clear()
        val told = ArrayList<OnAccount>()
        val deletion = deletions.getValue("unsure")
        screen({ SettingsScreen(facts.copy(account = account.copy(trouble = AccountTrouble.SignInAgain, deletion = deletion), canDelete = false), { told += it }) { heard += it } }) {
            for (words in listOf("Sign in again", "Check again", "Cancel deletion")) onNodeWithText(words).performTouchInput { click() }
            // It can't be asked for a second time.
            onNodeWithText("Delete account").assertDoesNotExist()
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf(ToSettings.SignInAgain, ToSettings.Back), heard)
            assertEquals(listOf(OnAccount.LookAgain, OnAccount.CancelDeletion(deletion.id)), told)
        }
    }

    @Test
    fun `only the computer rows disappear before pairing`() {
        val heard = ArrayList<ToSettings>()
        val rows = listOf(
            "Look & Feel" to ToSettings.Look, "Notifications" to ToSettings.Notifications, "App permissions" to ToSettings.Permissions,
            "Storage" to ToSettings.Storage, "Diagnostics" to ToSettings.Diagnostics, "Licenses" to ToSettings.Licenses,
            "Privacy" to ToSettings.Privacy, "Terms" to ToSettings.Terms, "Remove this phone" to ToSettings.RemovePhone,
            "Delete account" to ToSettings.DeleteAccount,
        )
        screen({ SettingsScreen(facts.copy(hasComputer = false), {}) { heard += it } }, Display.Long) {
            onNodeWithText("Personalization").assertDoesNotExist()
            onNodeWithText("Vault recovery").assertDoesNotExist()
            for ((words, _) in rows) inSight(words).performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(rows.map { it.second } + ToSettings.Back, heard)
        }
    }

    @Test
    fun `the look, the notifications and the storage do what they say`() {
        val heard = ArrayList<Any>()
        screen({ LookScreen(look.copy(vibrates = true), { heard += it }, { heard += "back" }) }) {
            onNodeWithText("Dark").performTouchInput { click() }
            onNode(isToggleable()).performTouchInput { click() }
            inSight("Night").performTouchInput { click() }
            assertEquals(listOf(OnLook.Appears(Appearance.Dark), OnLook.Vibrates(false), OnLook.Icon(IconLook.Night)), heard)
        }
        heard.clear()
        screen({ NotificationsPage(alerts.copy(cantBeOpened = true)) { heard += it } }) {
            for (words in listOf("Sign in again", "Asks", "Approvals", "Notices")) onNodeWithText(words).performTouchInput { click() }
            assertEquals(listOf(ToNotifications.SignInAgain) + Group.entries.map(ToNotifications::Of), heard)
        }
        heard.clear()
        screen({ NotificationsPage(alerts.copy(isAllowed = false)) { heard += it } }) {
            onNodeWithText("Turn on notifications").performTouchInput { click() }
            assertEquals(listOf(ToNotifications.TurnOn), heard)
        }
        heard.clear()
        val cleared = ArrayList<List<StorageRow>>()
        screen({ StorageScreen(storage, false, false, { cleared += it }, {}) }) {
            onNodeWithContentDescription("Clear, Saved chats").performTouchInput { click() }
            // What is still to be sent is nowhere else, so nothing here deletes it.
            onNodeWithContentDescription("Clear, Waiting to send").assertDoesNotExist()
            assertEquals(listOf(listOf(StorageRow.Chats)), cleared)
        }
    }

    @Test
    fun `everything is cleared only after a second question`() {
        val cleared = ArrayList<List<StorageRow>>()
        screen({ StorageScreen(storage, false, false, { cleared += it }, {}) }) {
            inSight("Clear all").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(emptyList<Any>(), cleared)
            onNodeWithText("Cancel").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(emptyList<Any>(), cleared)
            onNodeWithText("Clear all").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Clear all").performTouchInput { click() }
            waitForIdle()
            assertEquals(listOf(StorageRow.entries - StorageRow.WaitingToSend), cleared)
        }
    }

    @Test
    fun `the whole record can be read before it's shared, and a license to its end`() {
        val heard = ArrayList<Any>()
        var pieces by mutableStateOf(listOf<PieceOfRecord?>(null, null))
        screen({ DiagnosticsScreen(record, pieces, Sharing.No, { heard += it }, { heard += "back" }) }) {
            inSight("Preview file").performTouchInput { click() }
            waitForIdle()
            // The second one is far below, and nobody has come to it.
            assertEquals(listOf<Any>(OnRecord.Piece(0)), heard)
            pieces = listOf(PieceOfRecord.Lines(lines), null)
            waitForIdle()
            for (line in lines) onNodeWithText(line).assertExists()
            assertEquals(listOf<Any>(OnRecord.Piece(0), OnRecord.Piece(1)), heard)
            onNodeWithContentDescription("Back").performTouchInput { click() }
            waitForIdle()
            inSight("Share connection log").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf<Any>(OnRecord.Share, "back"), heard.drop(2))
        }
        heard.clear()
        screen({ LicensesScreen(licenses) { heard += "left" } }) {
            onNodeWithText("tide").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Permission is hereby granted.").assertExists()
            onNodeWithText("Everybody may use it.").assertExists()
            onNodeWithContentDescription("Back").performTouchInput { click() }
            waitForIdle()
            onNodeWithContentDescription("androidx.activity:activity-compose").assertExists()
            assertEquals(emptyList<Any>(), heard)
        }
    }
}
