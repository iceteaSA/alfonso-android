package io.cortexkit.alfonso.pairing

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.AccountComputers
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.BeforeAdding
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.Reason
import io.cortexkit.alfonso.bridge.SignedOut
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.Unfinished

/**
 * What the pages of signing in and pairing need to know that only Android can say.
 *
 * @property network whether Android lets the app connect to devices in the same network.
 */
data class ThisPhone(val network: NetworkRight)

/**
 * Account actions that are available before the phone has a paired computer.
 *
 * @property adds opens the sheet on which a computer is added with one code. Null as long as the account doesn't offer it, and then the page leads to the
 *   pairing by six digits.
 * @property before what stands above the button for that sheet. It comes from the core together with the offer.
 */
data class NoComputerActions(
    val settings: (() -> Unit)?, val deletion: Deletion?, val isCovered: Boolean = false,
    val waits: (Boolean) -> Unit = {}, val canAct: () -> Boolean = { true }, val adds: (() -> Unit)? = null, val before: BeforeAdding? = null,
    val does: (OnAccount) -> Unit,
)

/** Android 17 asks the person before an app may reach the other devices in a network. Older ones don't. */
enum class NetworkRight {
    /** It's allowed, or this Android doesn't ask. */
    Given,

    /** Nobody was asked yet. Before Android's question stands a page of ours. */
    ToAsk,

    /** The person has said no, or "Not now" on our page. Pairing then goes over the internet. */
    Refused,
}

/** Where a page of joining leads, and what it wants from Android. Everything else goes to the core, as [OnJoining]. */
sealed interface ToJoining {
    data object ShareLink : ToJoining
    data object CopyLink : ToJoining

    /** What was copied goes to the core as if it had been scanned. No page of ours ever holds it. */
    data object Paste : ToJoining

    /** Android's own question about devices in the network. The answer comes back in [ThisPhone.network]. */
    data object AskForNetwork : ToJoining

    /** "Not now" on the page before that question. [ThisPhone.network] is [NetworkRight.Refused] from then on. */
    data object NoNetwork : ToJoining

    /** This app's page in Android's settings. */
    data object Settings : ToJoining

    /** "Sign out" and "Remove this phone". What it means is asked on a page of its own. */
    data object SignOut : ToJoining

    /** The person has read why they aren't signed in any more. */
    data object HasRead : ToJoining

    /** What CortexKit keeps and passes on, in the person's browser. */
    data object Privacy : ToJoining

    /** What the person agrees to when they sign in, in their browser. */
    data object Terms : ToJoining

    /** A command goes to the clipboard, exactly as the page shows it. */
    data class CopyCommand(val text: String) : ToJoining
}

/**
 * Everything between the first start and the first computer. The core knows where the person is, and each of its states has one page here.
 *
 * The screen itself remembers only which of the steps before the camera is open, and whether the field for the address is open.
 *
 * @param account the computers of the account that aren't paired. The list changes by itself, and with it only what stands on the page.
 * @param unfinished computers whose answer never came.
 * @param lost why nothing of the last time is there any more, and [signedOut] why the phone left its account by itself.
 * @param trouble why the phone has no connection to its account. With some of them it can't get to a computer either.
 * @param removal see [AddComputer].
 * @param looksAround opens the demo. Null where the core doesn't offer it.
 * @param camera the picture of the camera with everything about its permission, see [CodeCamera].
 */
@Composable
fun JoiningScreen(
    page: Page, phone: ThisPhone, account: AccountComputers?, unfinished: List<Unfinished>, signedOut: SignedOut?, lost: Reason?, does: (OnJoining) -> Unit, goes: (ToJoining) -> Unit,
    trouble: AccountTrouble? = null, noComputer: NoComputerActions? = null, removal: UnpairedRemoval? = null, looksAround: (() -> Unit)? = null,
    camera: @Composable (Scanning) -> Unit,
) {
    // It stays open while the code from the mail is typed. So whoever comes back from there finds their address in its field.
    var isAtAddress by rememberSaveable { mutableStateOf(false) }
    when (page) {
        is Page.SignIn -> SignInPage(page, signedOut, lost, isAtAddress, { isAtAddress = it }, does, goes, looksAround)
        is Page.EmailCode -> EmailCodePage(page, does = does)
        is Page.Joining -> JoiningPage(page, does)
        is Page.WaitingForApproval -> WaitingPage(page, does, goes)
        is Page.NoComputer -> NoComputerPage(page, phone, account, unfinished, does, goes, trouble, noComputer, removal, camera)
        is Page.Pairing -> PairingPage(page, does)
        is Page.Paired -> PairedPage(page, does, goes)
        is Page.PairingEnded -> EndedPage(page, phone, account, unfinished, does, goes, trouble, camera)
        is Page.Confirming -> ConfirmingPage(page, does)
        is Page.ConfirmingEnded -> ConfirmingEndedPage(page, trouble, does)
        Page.Done -> Unit
    }
}

/** "Back" does what the button for it does. On a page without a way back Android closes the app, as everywhere. */
@Composable
internal fun Back(does: (OnJoining) -> Unit) = BackHandler { does(OnJoining.Close) }
