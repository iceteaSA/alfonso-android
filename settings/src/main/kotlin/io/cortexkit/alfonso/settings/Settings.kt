package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.PhoneWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.size

/**
 * What the first page of the settings shows. A row whose value nobody can say yet has none.
 *
 * @property notifications whether any can arrive and Android shows them. Null until it's known.
 * @property stored how many bytes the app keeps on the phone. Null until all of it was counted.
 * @property canDelete whether the deletion of the account can be asked for. Not while one waits: then the card of the account says so.
 * @property hasComputer whether the phone is paired, even if its computer is offline.
 * @property addsComputer a computer can be added with one code. Without it there's no row for it here.
 * @property version the app's, with the number of the build: "1.0 (12)".
 */
data class SettingsFacts(
    val account: AccountCard, val appearance: Appearance, val notifications: Boolean?, val stored: Long?,
    val canDelete: Boolean, val version: String, val hasComputer: Boolean = true, val addsComputer: Boolean = false,
)

/**
 * The account of this phone.
 *
 * @property address of the person's mail. Null when this phone doesn't know it.
 * @property phone what this phone is called in the account. Null until the core knows it.
 * @property trouble why there's no connection to the account.
 * @property deletion somebody has asked for it, here or on another device. It's there until the person has read how it has ended.
 */
data class AccountCard(val address: String?, val phone: String?, val trouble: AccountTrouble? = null, val deletion: Deletion? = null)

/** Where the settings lead, and what can be done on their first page. */
enum class ToSettings {
    Back, Personalization, AddComputer, Look, Notifications, Recovery,

    /** This app's page in Android's settings. */
    Permissions,
    Storage, Diagnostics, Licenses, Privacy, Terms,

    /** What would be lost is said before anything happens, on a sheet that lies over every page. */
    RemovePhone,
    DeleteAccount,

    /** To repair the connection to the account, the phone leaves it and comes back. It asks before. */
    SignInAgain,
}

/** The first page of the settings. */
@Composable
fun SettingsScreen(facts: SettingsFacts, does: (OnAccount) -> Unit, goes: (ToSettings) -> Unit) {
    val hasPersonalization = rememberOffers().has(AppPart.Personalization)
    Page(say(R.string.menu_settings), { goes(ToSettings.Back) }, say(R.string.page_back)) {
        // The demo has no account, and nothing of Android's and no website opens from it. What is left is what the app itself can show.
        val isDemo = !WaysOut.areOpen
        if (!isDemo) item("account") { Account(facts.account, does, goes) }
        if (facts.hasComputer && hasPersonalization) item("person") {
            RowsCard { Leads(R.string.profile_title, Sign.Person, { goes(ToSettings.Personalization) }, second = R.string.set_personal_text) }
        }
        if (facts.addsComputer) item("computer") {
            RowsCard { Leads(R.string.scan_title, Sign.Plus, { goes(ToSettings.AddComputer) }, second = R.string.computers_add_text) }
        }
        item("phone") {
            RowsCard {
                Leads(R.string.set_look, Sign.Look, { goes(ToSettings.Look) }, End.Value(say(facts.appearance.words)))
                if (isDemo) return@RowsCard
                Leads(
                    R.string.set_notifications, Sign.Bell, { goes(ToSettings.Notifications) },
                    facts.notifications?.let { End.Value(say(if (it) R.string.set_on else R.string.set_off)) },
                )
                Leads(R.string.set_permissions, Sign.Hand, { goes(ToSettings.Permissions) })
                // The number comes a moment later, once everything was counted.
                Leads(R.string.set_storage, Sign.Disk, { goes(ToSettings.Storage) }, facts.stored?.let { End.Value(say(size(it))) })
            }
        }
        item("app") {
            RowsCard {
                if (facts.hasComputer && !isDemo) Leads(R.string.recovery_vault_title, Sign.Key, { goes(ToSettings.Recovery) })
                if (!isDemo) Leads(R.string.set_diagnostics, Sign.Pulse, { goes(ToSettings.Diagnostics) })
                Leads(R.string.set_licenses, Sign.Text, { goes(ToSettings.Licenses) })
                if (isDemo) return@RowsCard
                Leads(R.string.set_privacy, Sign.Lock, { goes(ToSettings.Privacy) })
                Leads(R.string.legal_terms, Sign.Text, { goes(ToSettings.Terms) })
            }
        }
        if (!isDemo) item("leaving") {
            RowsCard {
                Row(say(R.string.leave_phone_yes), start = Start.ASign(Sign.PhoneOff, Tone.Brick), onTap = { goes(ToSettings.RemovePhone) }, tone = Tone.Brick)
                if (facts.canDelete) {
                    Row(say(R.string.set_delete), start = Start.ASign(Sign.Bin, Tone.Brick), end = End.Arrow, onTap = { goes(ToSettings.DeleteAccount) }, tone = Tone.Brick)
                }
            }
        }
        PhoneWords.version(facts.version)?.let { version ->
            item("version") { Box(Modifier.padding(top = 4.dp, bottom = 8.dp)) { Paragraph(say(version), Letters.Meta, Tone.Soft, isCentered = true) } }
        }
    }
}

@Composable
private fun Leads(title: Int, sign: Sign, onTap: () -> Unit, value: End.Value? = null, second: Int? = null) =
    Row(say(title), second?.let { say(it) }, Start.ASign(sign), if (value == null) End.Arrow else value + End.Arrow, onTap)

@Composable
private fun Account(account: AccountCard, does: (OnAccount) -> Unit, goes: (ToSettings) -> Unit) = Card {
    Paragraph(account.address?.let(::exact) ?: say(R.string.set_signed_in), Letters.Title)
    account.phone?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it)) }
    account.trouble?.let(AppWords::account)?.let { trouble ->
        Box(Modifier.padding(top = 8.dp)) { Paragraph(say(trouble), tone = Tone.Brick) }
        if (account.trouble == AccountTrouble.SignInAgain) SmallButton(say(R.string.account_sign_in_button), { goes(ToSettings.SignInAgain) })
    }
    val deletion = account.deletion ?: return@Card
    Column(Modifier.padding(top = 10.dp), Arrangement.spacedBy(2.dp)) {
        Paragraph(titleOf(deletion), Letters.Title, if (deletion.stands is DeletionStands.Cancelled) Tone.Ink else Tone.Brick)
        AboutDeletion(deletion, does)
    }
}
