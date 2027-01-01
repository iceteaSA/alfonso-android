package io.cortexkit.alfonso

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.core.net.toUri
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.MailPlace
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenMail
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.mail.MailKept
import io.cortexkit.alfonso.mail.MailScreen
import io.cortexkit.alfonso.mail.ToMail
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.WaysOut

/** Only the row that leads to Mail, with the number of addresses. */
internal fun mailRowOf(fonso: FonsoId) = Needs.OfFeature("mail row of ${fonso.text}", Open.Mail(OpenMail(fonso, MailPlace.Row)))

/**
 * The row as it was seen last. Its page is closed while Mail lies over it, and when the person comes back the card below it mustn't jump as soon as the core has
 * said the same once more.
 */
internal class MailRowSeen {
    var row: MailContent? = null
}

/** Mail itself. The core has one page for both, so the row's is closed for as long as this one lies over it, and opened again afterwards. */
internal fun mailOf(page: Destination.Mail) = Needs.OfFeature(page, Open.Mail(OpenMail(page.fonso, MailPlace.Page)))

@Composable
internal fun MailPlace(page: Destination.Mail, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, says: AndroidSays) {
    val activity = LocalActivity.current
    val its = mailOf(page)
    AtFeature(core, open, its, core.pages.mail) { mail, tells ->
        // "Back" has reached the core from a page that it had left already, and that closes Mail.
        val isOver = isTop && mail?.isOver == true
        LaunchedEffect(isOver) { if (isOver) navigator.back() }
        // Without the core's page nothing is known that would have to outlive the screen.
        val kept = remember(mail?.opening) { open.keptWith(its, ::MailKept) as? MailKept ?: MailKept() }
        MailScreen(mail?.page, mail?.number ?: 0L, says.means, kept, isTop, { tells(Input.Mail(it)) }) {
            when (it) {
                ToMail.Back -> navigator.back()
                is ToMail.Mailbox -> activity?.opensMailbox(it)
                is ToMail.SignInsOf -> navigator.open(it.credential.let { its ->
                    if (its != null) Destination.SignIns(seeks = SignInsAt.Credential(it.computer, its.text))
                    else Destination.SignIns(provider = SignInsAt.Provider(GOOGLE, it.computer))
                })
            }
        }
    }
}

/**
 * The address names the account, so the right mailbox opens on a phone with several of them. Without Google's own app, or with one that doesn't take it, it's
 * opened like every other link.
 */
private fun Activity.opensMailbox(mailbox: ToMail.Mailbox) {
    if (!WaysOut.leads()) return
    try {
        startActivity(Intent(Intent.ACTION_VIEW, mailbox.url.text.toUri()).addCategory(Intent.CATEGORY_BROWSABLE).setPackage(GMAIL))
    } catch (_: ActivityNotFoundException) {
        (application as AlfonsoApplication).exchange.follow(this, mailbox.url.text)
    }
}

private const val GMAIL = "com.google.android.gm"

/** As the list of the sign-ins calls the provider with the mail accounts. */
private const val GOOGLE = "google"
