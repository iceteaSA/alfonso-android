package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.approvals.ArrivalScreen
import io.cortexkit.alfonso.approvals.DeviceScreen
import io.cortexkit.alfonso.approvals.OnDevice
import io.cortexkit.alfonso.approvals.OneApproval
import io.cortexkit.alfonso.approvals.ToApproval
import io.cortexkit.alfonso.approvals.VerifySheet
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Lead
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.devices.Arrival
import io.cortexkit.alfonso.bridge.devices.Ended
import io.cortexkit.alfonso.bridge.devices.How
import io.cortexkit.alfonso.bridge.devices.State
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

// Where the pages on which a person allows something get what they show from the core, and give it what the person does.

/** The page of one approval. */
@Composable
internal fun ApprovalPlace(core: Core, navigator: Navigator, place: Destination.Approval, home: HomePage?, says: AndroidSays) {
    val newest by core.pages.approval.collectAsStateWithLifecycle()
    val activity = LocalActivity.current
    var isCopied by remember { mutableStateOf(false) }
    val faces = remember(home?.rows) { home?.rows.orEmpty().associate { it.fonso.text to it.face } }
    OneApproval(ApprovalKey(place.computer, place.id), newest, says.means, faces::get, { number, what -> core.command(Kind.OnPage(number, PageInput.Approval(what))) }) { to ->
        when (to) {
            ToApproval.Close -> navigator.back()
            ToApproval.Computer -> navigator.open(Destination.Computer(place.computer))
            is ToApproval.Newer -> navigator.turnsInto(Destination.Approval(place.computer, ApprovalId(to.id)))
            ToApproval.Permissions -> navigator.open(Destination.Permissions())
            ToApproval.LockSettings -> activity?.opensLockSettings()
            is ToApproval.Copy -> isCopied = activity?.copies(to.text) == true
        }
    }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }
}

/** The page of a new device, or of one that is being removed. */
@Composable
internal fun DevicePlace(core: Core, navigator: Navigator, place: Destination.Device, address: Address?, says: AndroidSays, isGone: Boolean) {
    val account by core.pages.account.collectAsStateWithLifecycle()
    val activity = LocalActivity.current
    val its = account?.facts
    val overSetup = navigator.isOverSetup
    val (number, page) = its?.card?.takeIf { it.second.id == place.card }
        // It went just when its row was tapped, or before the app was started again, and the core looks once more whether it's really gone.
        ?: return (if (overSetup && isGone) Arrival.NothingWaits else its?.arrival)?.let { Arrives(core, navigator, it, address, place, overSetup) }
            ?: NotYet(navigator, place)
    if (overSetup && page.state == State.Ended(Ended.ByThisPhone(How.Joined))) LaunchedEffect(place, number) {
        if (navigator.where.value.above.lastOrNull() == place) navigator.back()
    }
    DeviceScreen(page, address, says.means, overSetup) { does ->
        if (navigator.where.value.above.lastOrNull() != place) return@DeviceScreen
        when (does) {
            is OnDevice.Card -> core.command(Kind.OnPage(number, PageInput.Card(does.what)))
            is OnDevice.Account -> core.command(Kind.Account(does.what))
            OnDevice.LockSettings -> activity?.opensLockSettings(overSetup)
            OnDevice.FingerSettings -> activity?.opensFingerSettings(overSetup)
            OnDevice.Close -> navigator.back()
        }
    }
}

/** After a tapped alert of the account. Where it leads comes with [Core.goTo], and then that page stands in the place of this one. */
@Composable
internal fun ArrivedPlace(core: Core, navigator: Navigator, address: Address?, place: Destination) {
    val account by core.pages.account.collectAsStateWithLifecycle()
    // Until the core has heard of the tap, it's looking already as far as the person is concerned.
    Arrives(core, navigator, account?.facts?.arrival ?: Arrival.Checking, address, place, overSetup = place == Destination.SetupArrival)
}

@Composable
private fun Arrives(core: Core, navigator: Navigator, arrival: Arrival, address: Address?, place: Destination, overSetup: Boolean) = ArrivalScreen(
    arrival, address,
    tryAgain = { if (navigator.where.value.above.lastOrNull() == place) core.command(Kind.Account(OnAccount.LookAgain)) },
    close = { if (navigator.where.value.above.lastOrNull() == place) navigator.back() },
    overSetup = overSetup,
)

@Composable
private fun NotYet(navigator: Navigator, place: Destination) = Page(
    null, { if (navigator.where.value.above.lastOrNull() == place) navigator.back() }, say(R.string.page_close), isOver = true, hasCome = false,
) {}

/** "Verify it's you" opens by itself over whatever is there, when a computer asks. It's no page of the stack, so it opens and closes itself with the core. */
@Composable
internal fun VerifyPlace(core: Core, says: AndroidSays) {
    val leads by core.leads.collectAsStateWithLifecycle()
    val shown by core.pages.verify.collectAsStateWithLifecycle()
    val activity = LocalActivity.current
    for (lead in leads) if (lead is Lead.Opens && lead.page is Open.Verify) LaunchedEffect(lead) {
        core.command(Kind.Feature(OnFeature.Open(lead.page)))
        core.followed(lead)
    }
    val page = shown ?: return
    val number = page.number
    val closes = { core.command(Kind.Feature(OnFeature.Close(page.opening))) }
    page.page?.let { asks ->
        VerifySheet(asks, says.means, { core.command(Kind.Feature(OnFeature.Input(number, Input.Verify(it)))) }, { activity?.opensLockSettings() }) { if (page.isOver) closes() }
    }
    // It has ended by itself. Its last word stays for the moment in which it's read, and then the page is closed.
    if (page.isOver && page.page?.said == null) LaunchedEffect(page.opening) { closes() }
}
