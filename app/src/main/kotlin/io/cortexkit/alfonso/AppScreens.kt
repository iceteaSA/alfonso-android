package io.cortexkit.alfonso

import android.Manifest
import android.app.Activity
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.asks.rememberBellPlace
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Leaves
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.exchange.GivingOut
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.SettingsPage
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.pairing.AddComputer
import io.cortexkit.alfonso.pairing.ApprovalsScreen
import io.cortexkit.alfonso.pairing.CodeCamera
import io.cortexkit.alfonso.pairing.INSTALL
import io.cortexkit.alfonso.pairing.JoiningScreen
import io.cortexkit.alfonso.pairing.LeavingSheet
import io.cortexkit.alfonso.pairing.NetworkRight
import io.cortexkit.alfonso.pairing.NoComputerActions
import io.cortexkit.alfonso.pairing.OfferOver
import io.cortexkit.alfonso.pairing.StageScreen
import io.cortexkit.alfonso.pairing.ThisPhone
import io.cortexkit.alfonso.pairing.ToJoining
import io.cortexkit.alfonso.pairing.WithRestart
import io.cortexkit.alfonso.pairing.WithTooOld
import io.cortexkit.alfonso.ui.LocalWindowLayout
import io.cortexkit.alfonso.ui.PageStack
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.UnderSheets
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.nameOf
import io.cortexkit.alfonso.bridge.join.Page as JoinPage

/**
 * Which page is on the screen. The core says it: what it's opening, signing in and pairing, and leaving go before everything. Behind them is what
 * the person has opened, see [Navigator].
 *
 * No command here names the page that was seen. The core looks by itself whether joining and leaving are still where the person saw them, and it
 * throws a command with such a number away when it had to begin anew, so that somebody would tap "Sign in" for nothing. Pages with rows that
 * can be changed need it: `Seen` of `ui/` gives it to them.
 */
@Composable
internal fun AppScreens(core: Core, navigator: Navigator, open: OpenPages, says: AndroidSays, putOff: PutOff, lastTime: LastTime) {
    val app by core.pages.app.collectAsStateWithLifecycle()
    val restart by core.offersRestart.collectAsStateWithLifecycle()
    val sheets by core.sheets.collectAsStateWithLifecycle()
    val account by core.leftAccounts.collectAsStateWithLifecycle()
    val facts = app?.facts
    LaunchedEffect(facts, sheets) { navigator.stands(facts, sheets.isNotEmpty()) }
    LaunchedEffect(facts) { lastTime.stands(facts) }
    val application = LocalContext.current.applicationContext as AlfonsoApplication
    val activity = LocalActivity.current
    val goesOn = facts?.computers?.any { it.reach == Reach.Answering } == true || application.screens.callPlace.page != null
    // With another account nothing may be left of the fields and places of the one before.
    WithTooOld(facts.isTooOld(), goesOn, { activity?.let { application.exchange.follow(it, STORE) } }) { key(account) {
        val stage = facts?.stage ?: Stage.Starting
        val verify by core.pages.verify.collectAsStateWithLifecycle()
        // It takes nothing away from the page below, and leaving goes before it.
        val offer = facts?.offer?.takeIf { facts.stage == Stage.Ready && facts.joining == null && facts.leaving == null }
        UnderSheets(isCovered = offer != null || facts?.leaving != null || verify?.page != null) {
            if (stage == Stage.Starting || stage is Stage.CantOpen) {
                BeforeCore(stage, restart, lastTime) { StageScreen(stage, restart, { core.command(Kind.KeysAgain) }, core::restart) }
            } else WithRestart(restart, core::restart) {
                if (facts?.joining != null && facts.joining !is JoinPage.NoComputer) Joins(core, facts, says, putOff)
                else Ordinary(core, navigator, open, facts, says, putOff)
            }
        }
        if (offer != null) OfferOver(offer) { core.command(Kind.Joining(it)) }
        if (facts?.leaving != null) Leaves(core, facts)
        VerifyPlace(core, says)
        LinksInTextsOver(application)
    } }
}

/** The services of CortexKit no longer know this version of the app. */
internal fun AppFacts?.isTooOld() = (this?.accountTrouble as? AccountTrouble.NoCommonVersion)?.older == Older.ThisApp

/** Google Play opens it, and a browser on a phone without it. */
private const val STORE = "https://play.google.com/store/apps/details?id=io.cortexkit.alfonso"

@Composable
private fun Joins(core: Core, facts: AppFacts, says: AndroidSays, putOff: PutOff, noComputer: NoComputerActions? = null) {
    val goes = rememberErrands(core, putOff)
    JoiningScreen(
        facts.joining ?: return, phone(says, putOff), facts.accountComputers, facts.unfinished, facts.signedOut, facts.lost, { core.command(Kind.Joining(it)) }, goes,
        facts.accountTrouble, noComputer,
    ) { CodeCamera(it) }
}

@Composable
private fun phone(says: AndroidSays, putOff: PutOff) = ThisPhone(
    when {
        says.isNetworkAllowed -> NetworkRight.Given
        putOff.isOpen(Question.Network) -> NetworkRight.ToAsk
        else -> NetworkRight.Refused
    },
)

/** What the pages of joining want from Android and from the rest of the app. */
@Composable
private fun rememberErrands(core: Core, putOff: PutOff): (ToJoining) -> Unit {
    val activity = LocalActivity.current ?: return {}
    var isCopied by remember { mutableStateOf(false) }
    // Whatever the answer is, the page isn't shown again. `host/` hears of the answer when the activity is in front again, and tells the core.
    val network = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { putOff.add(Question.Network) }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }
    return remember(core, putOff, activity, network) {
        { errand ->
            when (errand) {
                ToJoining.ShareLink -> activity.shares(ADDRESS)
                ToJoining.CopyLink -> isCopied = activity.copies(ADDRESS)
                is ToJoining.CopyCommand -> isCopied = activity.copies(errand.text)
                ToJoining.Paste -> core.command(Kind.Joining(OnJoining.Scanned(Secret(activity.pasted()))))
                // An older Android doesn't ask, and there the page before the question never comes.
                ToJoining.AskForNetwork -> if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.CINNAMON_BUN) network.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
                ToJoining.NoNetwork -> putOff.add(Question.Network)
                ToJoining.Settings -> activity.opensOwnSettings()
                ToJoining.SignOut -> core.command(Kind.Leave(OnLeaving.Ask))
                ToJoining.HasRead -> core.command(Kind.ForgetLost)
                ToJoining.Privacy -> activity.opensInBrowser(PRIVACY)
                ToJoining.Terms -> activity.opensInBrowser(TERMS)
            }
        }
    }
}

private const val ADDRESS = "https://$INSTALL"

private fun Activity.shares(address: String) =
    (application as AlfonsoApplication).exchange.givingOut.share(address, INSTALL) { if (it is GivingOut.Result.Opens) startActivity(it.page) }

@Composable
private fun Leaves(core: Core, facts: AppFacts) {
    val leaving = facts.leaving ?: return
    val home by core.pages.home.collectAsStateWithLifecycle()
    val computer: (ComputerKey) -> ComputerName? = remember(facts.computers) { { facts.computers.nameOf(it) } }
    LeavingSheet(leaving, computer, { fonso -> home?.rows?.find { it.fonso == fonso }?.name }) { does ->
        when (val what = leaving.what) {
            Leaves.Phone -> core.command(Kind.Leave(does))
            is Leaves.Computer -> core.command(Kind.Unpair(does), computer = what.computer)
        }
    }
}

/**
 * The way to another computer, from inside of the app.
 *
 * @param knowsHow the person has just been told how a computer shows its code, so it begins with the camera.
 */
@Composable
internal fun AddsComputer(core: Core, navigator: Navigator, facts: AppFacts?, says: AndroidSays, putOff: PutOff, knowsHow: Boolean = false) = AddComputer(
    phone(says, putOff), facts?.accountComputers, facts?.unfinished.orEmpty(), { core.command(Kind.Joining(it)); navigator.back() }, rememberErrands(core, putOff), { navigator.back() }, isAgain = knowsHow,
    trouble = facts?.accountTrouble,
) { CodeCamera(it) }

/** A page of the stack: the home page, or one that lies on top of it. */
private sealed interface OnStack {
    val name: String

    data object Home : OnStack {
        override val name = "home"
    }

    data class Above(val page: Destination) : OnStack {
        override val name get() = page.name
    }
}

@Composable
private fun Ordinary(core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?, says: AndroidSays, putOff: PutOff) {
    val home by core.pages.home.collectAsStateWithLifecycle()
    val account by core.pages.account.collectAsStateWithLifecycle()
    val where by navigator.where.collectAsStateWithLifecycle()
    val withoutComputer = facts?.joining is JoinPage.NoComputer
    val inSettings = where.above.firstOrNull() is Destination.Settings
    val approvals = account?.facts?.approvals
    val checks = says.checks
    // Only once there's somebody for whom something could be approved. It goes by itself when the key is there. A demo needs no key.
    val isDemo by core.isDemo.collectAsStateWithLifecycle()
    val asksForApprovals = !withoutComputer && !inSettings && !isDemo && home?.rows?.isNotEmpty() == true && checks != null && putOff.isOpen(Question.Approvals) &&
        (approvals?.key == Key.ToSetUp || approvals?.key == Key.NoScreenLock || approvals?.key == Key.NoFinger || approvals?.key == Key.NoSensor)
    if (asksForApprovals) {
        val activity = LocalActivity.current
        ApprovalsScreen(approvals, checks, { core.command(Kind.Account(it)) }, {
            if (approvals.key == Key.NoFinger) activity?.opensFingerSettings() else activity?.opensLockSettings()
        }) {
            putOff.add(Question.Approvals)
            core.command(Kind.Account(OnAccount.LeaveSetUp))
        }
        return
    }
    val permissions = rememberPermissions(core, where.above)
    val bell = rememberBellPlace()
    val hiring = hiringSheet(core, open, where)
    val stack = remember(where.above, hiring) { listOf<OnStack>(OnStack.Home) + where.above.filter { it.isStackPage(hiring) && it !is Destination.Removal && it !is Destination.Step }.map(OnStack::Above) }
    val last = where.above.lastOrNull()
    val isHiringSheet = hiring != null && hiring == last
    val unconfirmed = facts?.computers?.singleOrNull()?.proof is Proof.NotAccepted && home?.rows?.isNotEmpty() != true
    // A pairing can finish while Settings is open. Leave its width alone until the person goes back to the home page.
    var settingsBeforePairing by rememberSaveable { mutableStateOf(false) }
    SideEffect {
        if (!inSettings || withoutComputer) settingsBeforePairing = inSettings && withoutComputer
    }
    val desk = (LocalWindowLayout.current as? WindowLayout.Desk)?.takeUnless {
        withoutComputer || inSettings && settingsBeforePairing || last?.coversDesk == true || facts?.stage == Stage.SignedOut || unconfirmed
    }
    val screens = (LocalContext.current.applicationContext as AlfonsoApplication).screens
    val makeupExit = screens.leavingMakeupAtDesk
    if (desk != null) DeskInput()
    UnderSheets(isCovered = where.isCovered || isHiringSheet || last is Destination.Removal || last is Destination.Step || makeupExit != null) {
        BackHandler(enabled = desk != null && where.above.isEmpty() && !where.isAll) { navigator.back() }
        DeskFrame(desk, rail = { AtDeskRail(core, navigator, open, home, where) }) {
            PageStack(stack, OnStack::name, { navigator.back() }) { page ->
                when (page) {
                    OnStack.Home -> if (facts != null && withoutComputer) {
                        val settings: (() -> Unit)? = if (facts.leaving == null) ({ navigator.opensSettingsBeforePairing() }) else null
                        UnderSheets(isCovered = last != null || facts.leaving != null) {
                            Joins(core, facts, says, putOff, NoComputerActions(settings, account?.facts?.deletion) { core.command(Kind.Account(it)) })
                        }
                    } else AtHome(core, navigator, open, facts, home, where.pane)
                    is OnStack.Above -> DeskPage(desk != null && !page.page.coversDesk) {
                        Above(page.page, page.page == last && where.sheet == null, core, navigator, open, facts, home, says, putOff, permissions)
                    }
                }
            }
        }
    }
    if (isHiringSheet && where.sheet == null) HiringPlace(hiring, isTop = true, asSheet = true, core, navigator, open)
    if (last is Destination.Removal && where.sheet == null) AtRemoval(core, navigator, permissions, says.means)
    AboveStep(where, core, navigator, home)
    if (where.sheet == Sheet.Bell) OpenBell(core, navigator, open, where.notices, bell)
    if (where.sheet == Sheet.Filter) OpenFilter(core, navigator, home)
    ProgramSheetOver(where.program, core, open, navigator)
    if (makeupExit != null) DeskMakeupExit(core, screens, makeupExit)
}
