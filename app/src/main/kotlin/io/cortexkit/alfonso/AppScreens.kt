package io.cortexkit.alfonso

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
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
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.compose.currentStateAsState
import io.cortexkit.alfonso.asks.rememberBellPlace
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.AddingDestination
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.AppPage
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.KeysToChange
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Leaves
import io.cortexkit.alfonso.bridge.LeavingStep
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnAdding
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.OnRemoval
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.PendingAddRemoval
import io.cortexkit.alfonso.bridge.addcomputerpage.Title as AddTitle
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.exchange.GivingOut
import io.cortexkit.alfonso.keys.KeysToChangeScreen
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.pairing.AddComputer
import io.cortexkit.alfonso.pairing.AddingSheet
import io.cortexkit.alfonso.pairing.ApprovalsScreen
import io.cortexkit.alfonso.pairing.CodeCamera
import io.cortexkit.alfonso.pairing.INSTALL
import io.cortexkit.alfonso.pairing.JoiningScreen
import io.cortexkit.alfonso.pairing.LeavingSheet
import io.cortexkit.alfonso.pairing.NetworkRight
import io.cortexkit.alfonso.pairing.NoComputerActions
import io.cortexkit.alfonso.pairing.OfferOver
import io.cortexkit.alfonso.pairing.RemovingSheet
import io.cortexkit.alfonso.pairing.StageScreen
import io.cortexkit.alfonso.pairing.ThisPhone
import io.cortexkit.alfonso.pairing.ToJoining
import io.cortexkit.alfonso.pairing.UnpairedRemoval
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
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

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
    val shown = app
    val accountPage by core.pages.account.collectAsStateWithLifecycle()
    val verify by core.pages.verify.collectAsStateWithLifecycle()
    val where by navigator.where.collectAsStateWithLifecycle()
    val life by LocalLifecycleOwner.current.lifecycle.currentStateAsState()
    val facts = shown?.facts
    val application = LocalContext.current.applicationContext as AlfonsoApplication
    val activity = LocalActivity.current
    val deletion = accountPage?.facts?.deletion?.stands
    val isDeleting = deletion != null && deletion !is DeletionStands.Cancelled
    val isSetupCovered = life != Lifecycle.State.RESUMED || (activity as? MainActivity)?.hasSetupAndroidPage == true || restart || facts.isTooOld() || verify?.page != null || facts?.removal?.page != null ||
        facts?.adding?.page != null || application.linksInTexts.asked.value != null || application.screens.callPlace.isShown
    val request = accountPage?.facts?.setupRequest
    val visit = accountPage?.facts?.setupVisit
    LaunchedEffect(facts, sheets, isDeleting, isSetupCovered, request, visit, account) {
        navigator.stands(facts, sheets.isNotEmpty(), isDeleting, isSetupCovered, request, visit)
    }
    // It says what the next start of the app begins with, and that's never the demo.
    LaunchedEffect(facts) { if (!core.isDemo.value) lastTime.stands(facts) }
    val goesOn = facts?.computers?.any { it.reach == Reach.Answering } == true || application.screens.callPlace.page != null
    // With another account nothing may be left of the fields and places of the one before.
    WithTooOld(facts.isTooOld(), goesOn, { activity?.let { application.exchange.follow(it, STORE) } }) { key(account) {
        val stage = facts?.stage ?: Stage.Starting
        // It takes nothing away from the page below, and leaving goes before it.
        val offer = facts?.offer?.takeIf { facts.stage == Stage.Ready && facts.joining == null && facts.leaving == null && facts.removal.page == null && facts.adding.page == null }
        UnderSheets(isCovered = offer != null || facts?.leaving != null || facts?.removal?.page != null || facts?.adding?.page != null || verify?.page != null) {
            if (stage == Stage.Starting || stage is Stage.CantOpen) {
                BeforeCore(stage, restart, lastTime) { StageScreen(stage, restart, { core.command(Kind.KeysAgain) }, core::restart) }
            } else WithRestart(restart, core::restart) {
                if (facts?.joining != null && facts.joining !is JoinPage.NoComputer && (where.above.isEmpty() || !navigator.isOverSetup)) Joins(core, facts, says, putOff)
                else Ordinary(core, navigator, open, facts, says, putOff)
            }
        }
        if (offer != null) OfferOver(offer) { core.command(Kind.Joining(it)) }
        val adding = shown?.facts?.adding?.page
        if (adding != null) key(shown.core) {
            val waits = adding.waitsToBeDrawn
            val inFront = life == Lifecycle.State.RESUMED
            var acknowledged by remember(adding.life, waits, inFront) { mutableStateOf(false) }
            val report by application.reports.open
            val link by application.linksInTexts.asked
            // A card about another device's computer can come by itself. The bell leads to it, so it's the only sheet of the app over which it opens.
            val isOverSheet = adding.kind != AddTitle.Removing && where.sheet != null && where.sheet != Sheet.Bell
            // After the acknowledgement, a signing prompt can be this sheet's own check.
            val covered = waits && ((!acknowledged && sheets.isNotEmpty()) || isOverSheet ||
                verify?.page != null || facts?.removal?.page != null || facts?.leaving != null ||
                report != null || link != null || application.screens.callPlace.isShown ||
                isDeleting || restart || facts.isTooOld() || (activity as? MainActivity)?.hasSetupAndroidPage == true)
            if (!covered) AddingSheet(adding, says.means, { core.command(Kind.Adding(it)) })
            LaunchedEffect(adding.life, waits, inFront, covered) {
                if (!inFront || !waits) return@LaunchedEffect
                if (!covered) {
                    // Let the removal sheet draw before a system prompt can cover it.
                    withFrameNanos { }
                    withFrameNanos { }
                }
                acknowledged = !covered
                core.command(Kind.Adding(OnAdding.Shown(adding.life, !covered)))
            }
        }
        GoesFromAdding(core, navigator, isInFront = life == Lifecycle.State.RESUMED, isOverSetup = facts?.joining is JoinPage.NoComputer)
        // Here and not on the page that has opened it: that one closes when its computer is gone, and the last computer takes every page with it. Signing out
        // comes after it and lies over it, because it can begin while this one can't be closed yet.
        if (shown?.facts?.removal?.page != null) key(shown.core) { Removes(core, shown.facts, navigator) }
        if (shown?.facts?.leaving != null) key(shown.core) { Leaves(core, shown) }
        VerifyPlace(core, says)
        ReportOver(application.reports)
        LinksInTextsOver(application)
        SaysWhyInside()
    } }
}

/** The services of CortexKit no longer know this version of the app. */
internal fun AppFacts?.isTooOld() = (this?.accountTrouble as? AccountTrouble.NoCommonVersion)?.older == Older.ThisApp

/** Google Play opens it, and a browser on a phone without it. */
internal const val STORE = "https://play.google.com/store/apps/details?id=io.cortexkit.alfonso"

@Composable
private fun Joins(
    core: Core, facts: AppFacts, says: AndroidSays, putOff: PutOff, noComputer: NoComputerActions? = null, removal: UnpairedRemoval? = null,
    send: (Kind) -> Unit = { core.command(it) },
) {
    val goes = rememberErrands(putOff, overSetup = noComputer != null, send = send)
    JoiningScreen(
        facts.joining ?: return, phone(says, putOff), facts.accountComputers, facts.unfinished, facts.signedOut, facts.lost,
        { if (noComputer?.canAct?.invoke() != false) send(Kind.Joining(it)) }, { if (noComputer?.canAct?.invoke() != false) goes(it) }, facts.accountTrouble, noComputer, removal, looksAround = if (facts.offersDemo) core::looksAround else null,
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
private fun rememberErrands(putOff: PutOff, overSetup: Boolean = false, send: (Kind) -> Unit): (ToJoining) -> Unit {
    val activity = LocalActivity.current ?: return {}
    val sends by rememberUpdatedState(send)
    var isCopied by remember { mutableStateOf(false) }
    // Whatever the answer is, the page isn't shown again. `host/` hears of the answer when the activity is in front again, and tells the core.
    val main = activity as? MainActivity
    val network = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        if (overSetup) main?.hasSetupAndroidPage = false
        putOff.add(Question.Network)
    }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }
    return remember(putOff, activity, network, overSetup) {
        { errand ->
            when (errand) {
                ToJoining.ShareLink -> activity.shares(ADDRESS)
                ToJoining.CopyLink -> isCopied = activity.copies(ADDRESS)
                is ToJoining.CopyCommand -> isCopied = activity.copies(errand.text)
                ToJoining.Paste -> sends(Kind.Joining(OnJoining.Scanned(Secret(activity.pasted()))))
                // An older Android doesn't ask, and there the page before the question never comes.
                ToJoining.AskForNetwork -> if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.CINNAMON_BUN) {
                    if (overSetup) main?.hasSetupAndroidPage = true
                    network.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
                }
                ToJoining.NoNetwork -> putOff.add(Question.Network)
                ToJoining.Settings -> activity.opensOwnSettings(overSetup)
                ToJoining.SignOut -> sends(Kind.Leave(OnLeaving.Ask))
                ToJoining.HasRead -> sends(Kind.ForgetLost)
                ToJoining.Privacy -> activity.opensInBrowser(PRIVACY)
                ToJoining.Terms -> activity.opensInBrowser(TERMS)
            }
        }
    }
}

private const val ADDRESS = "https://$INSTALL"

private fun Activity.shares(address: String) =
    (application as AlfonsoApplication).exchange.givingOut.share(address, INSTALL) { if (it is GivingOut.Result.Opens) opensAndroidPage(it.page, overSetup = true) }

@Composable
private fun Leaves(core: Core, shown: AppPage) {
    val facts = shown.facts
    val leaving = facts.leaving ?: return
    val home by core.pages.home.collectAsStateWithLifecycle()
    val computer: (ComputerKey) -> ComputerName? = remember(facts.computers) { { facts.computers.nameOf(it) } }
    LeavingSheet(leaving, computer, { fonso -> home?.rows?.find { it.fonso == fonso }?.name }) { does ->
        when (val what = leaving.what) {
            Leaves.Phone -> {
                val step = leaving.step
                if (step is LeavingStep.Reviewed && does == OnLeaving.Yes) core.command(Kind.RemovePhone(step.review), seen = shown)
                else core.command(Kind.Leave(does))
            }
            is Leaves.Computer -> core.command(Kind.Unpair(does), computer = what.computer)
        }
    }
}

@Composable
private fun Removes(core: Core, facts: AppFacts, navigator: Navigator) {
    val removal = facts.removal
    val home by core.pages.home.collectAsStateWithLifecycle()
    // Without a computer there's no page of the sign-ins and keys, because no vault is left that it could show.
    val opensKeys = if (facts.computers.isEmpty()) null else ({ closes: OnRemoval ->
        core.command(Kind.Removing(closes)) { end -> if (end == End.Done) navigator.open(Destination.SignIns()) }
        Unit
    })
    RemovingSheet(removal.page ?: return, removal.lost, { fonso -> home?.rows?.find { it.fonso == fonso }?.name }, { core.removing(it) }, opensKeys)
}

/**
 * Opens the sheet on which a computer is added with one code. Null as long as the account's service doesn't offer that: then every way to a new computer
 * leads to the pairing by six digits.
 */
@Composable
internal fun rememberAdds(core: Core, facts: AppFacts?): (() -> Unit)? {
    val pending = facts?.adding?.pendingRemoval
    if (pending != null) return { core.command(Kind.Adding(OnAdding.OpenPending(pending.life))) }
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    if (facts?.adding?.offered != true) return null
    return remember(core, context, scope) {
        var opens: Job? = null
        {
            // Reading the names of the countries takes a moment. A second tap during that time opens nothing more.
            if (opens?.isActive != true) opens = scope.launch {
                val countries = withContext(Dispatchers.Default) { context.countries() }
                core.command(Kind.Adding(OnAdding.Open(camera = context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY), countries)))
            }
        }
    }
}

/** A removal that needs a decision meets the person once on entering this page. */
@Composable
internal fun ReopensRemoval(core: Core, pending: PendingAddRemoval?, isTop: Boolean) {
    var opened by remember { mutableStateOf<Long?>(null) }
    if (pending?.reopenOnEntry == true && isTop && opened != pending.life) {
        LaunchedEffect(core, pending.life) {
            opened = pending.life
            core.command(Kind.Adding(OnAdding.OpenPending(pending.life)))
        }
    }
}

/**
 * Goes where a button of that sheet has led. The core names the place, and it can take it back as long as nobody has gone there. So with the app behind
 * another one it's left where it is, until the person comes back.
 */
@Composable
private fun GoesFromAdding(core: Core, navigator: Navigator, isInFront: Boolean, isOverSetup: Boolean) {
    val activity = LocalActivity.current ?: return
    val wanted by core.addingPlace.collectAsStateWithLifecycle()
    val place = wanted ?: return
    LaunchedEffect(place, isInFront) {
        if (!isInFront || !core.takeAddingPlace(place)) return@LaunchedEffect
        when (val to = place.destination) {
            AddingDestination.AndroidSettings -> activity.opensOwnSettings(isOverSetup)
            AddingDestination.Computers -> navigator.open(Destination.Computers)
            is AddingDestination.Computer -> navigator.open(Destination.Computer(to.computer))
        }
    }
}

/** What was refused isn't sent again: something else is on the page by then, and the person decides anew. */
internal fun Core.removing(what: OnRemoval) {
    command(Kind.Removing(what))
}

private fun removalOf(core: Core, facts: AppFacts?, isInFront: Boolean): UnpairedRemoval? =
    facts?.removal?.let { UnpairedRemoval(it.offers, isInFront, { core.removing(OnRemoval.SeesTheLine) }, { number -> core.removing(OnRemoval.Open(number)) }) }

/**
 * The way to another computer, from inside of the app.
 *
 * @param knowsHow the person has just been told how a computer shows its code, so it begins with the camera.
 */
@Composable
internal fun AddsComputer(core: Core, navigator: Navigator, facts: AppFacts?, says: AndroidSays, putOff: PutOff, isTop: Boolean, knowsHow: Boolean = false) {
    ReopensRemoval(core, facts?.adding?.pendingRemoval, isTop)
    AddComputer(
        phone(says, putOff), facts?.accountComputers, facts?.unfinished.orEmpty(), { core.command(Kind.Joining(it)); navigator.back() }, rememberErrands(putOff) { core.command(it) }, { navigator.back() }, isAgain = knowsHow,
        trouble = facts?.accountTrouble, removal = removalOf(core, facts, isTop),
    ) { CodeCamera(it) }
}

/** A page of the stack: the home page, or one that lies on top of it. */
private sealed interface OnStack {
    val name: String

    data object Home : OnStack {
        override val name = "home"
    }

    data class Above(val page: Destination) : OnStack {
        override val name get() = page.name
    }

    /** The keys that a removed computer had. The core has it open, and not the [Navigator]: nothing leads there but what the core has offered. */
    data object KeysToChange : OnStack {
        override val name = "keys to change"
    }
}

/**
 * The open list of keys, as long as the person is still where they were when it opened. An alert or the desk's list can lead somewhere else meanwhile,
 * and then it closes, because it would lie over the page that they want to see. Null as well once the person has gone back and only the last tick is
 * still being written.
 */
@Composable
private fun keysToChange(core: Core, facts: AppFacts?, where: Where): KeysToChange? {
    val list = facts?.removal?.list ?: return null
    val close = list.close ?: return null
    val at = remember { where }
    if (where == at) return list
    LaunchedEffect(close) { core.removing(OnRemoval.List(close)) }
    return null
}

@Composable
private fun Ordinary(core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?, says: AndroidSays, putOff: PutOff) {
    val home by core.pages.home.collectAsStateWithLifecycle()
    val account by core.pages.account.collectAsStateWithLifecycle()
    val where by navigator.where.collectAsStateWithLifecycle()
    val withoutComputer = facts?.joining is JoinPage.NoComputer
    val inSettings = where.above.firstOrNull() is Destination.Settings
    val overSetup = where.above.isNotEmpty() && navigator.isOverSetup
    val approvals = account?.facts?.approvals
    val checks = says.checks
    // Only once there's somebody for whom something could be approved. It goes by itself when the key is there. A demo needs no key.
    val isDemo by core.isDemo.collectAsStateWithLifecycle()
    val asksForApprovals = !withoutComputer && !overSetup && !inSettings && !isDemo && home?.rows?.isNotEmpty() == true && checks != null && putOff.isOpen(Question.Approvals) &&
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
    val keys = keysToChange(core, facts, where)
    val stack = remember(where.above, keys != null) {
        listOf<OnStack>(OnStack.Home) + where.above.filter { it !is Destination.Removal && it !is Destination.Step }.map(OnStack::Above) +
            if (keys == null) emptyList() else listOf(OnStack.KeysToChange)
    }
    // It's still seen while it moves away, and the core has forgotten it by then.
    val lastKeys = remember { arrayOfNulls<KeysToChange>(1) }
    if (keys != null) lastKeys[0] = keys
    val back: () -> Unit = {
        val close = keys?.close
        if (close != null) core.removing(OnRemoval.List(close)) else navigator.back()
    }
    val last = where.above.lastOrNull()
    val unconfirmed = facts?.computers?.singleOrNull()?.proof is Proof.NotAccepted && home?.rows?.isNotEmpty() != true
    // A pairing can finish while Settings is open. Leave its width alone until the person goes back to the home page.
    var settingsBeforePairing by rememberSaveable { mutableStateOf(false) }
    SideEffect {
        if (!inSettings || withoutComputer) settingsBeforePairing = inSettings && withoutComputer
    }
    val desk = (LocalWindowLayout.current as? WindowLayout.Desk)?.takeUnless {
        withoutComputer || overSetup || inSettings && settingsBeforePairing || last?.coversDesk == true || facts?.stage == Stage.SignedOut || unconfirmed
    }
    var pendingSetupInputs by remember { mutableIntStateOf(0) }
    val setupCanAct = remember(navigator) { { navigator.where.value.above.isEmpty() } }
    val sendSetup = remember(core, navigator) {
        { kind: Kind ->
            if (kind is Kind.Leave || kind is Kind.Joining && (kind.what is OnJoining.Confirm || kind.what is OnJoining.Scanned)) {
                // The core hasn't shown the sign-out question or the pairing yet.
                navigator.setupWaits(false)
                pendingSetupInputs++
                core.command(kind) { pendingSetupInputs-- }
            } else core.command(kind)
            Unit
        }
    }
    val screens = (LocalContext.current.applicationContext as AlfonsoApplication).screens
    val makeupExit = screens.leavingMakeupAtDesk
    if (desk != null) DeskInput()
    UnderSheets(isCovered = where.isCovered || last is Destination.Removal || last is Destination.Step || makeupExit != null) {
        BackHandler(enabled = desk != null && where.above.isEmpty() && !where.isAll) { navigator.back() }
        DeskFrame(desk, rail = { AtDeskRail(core, navigator, open, home, where, facts?.hasVaultHold == true) }) {
            PageStack(stack, OnStack::name, back) { page ->
                when (page) {
                    OnStack.Home -> if (facts != null && withoutComputer) {
                        val settings: (() -> Unit)? = if (facts.leaving == null) ({ navigator.opensSettingsBeforePairing() }) else null
                        val covered = last != null || facts.leaving != null || facts.removal.page != null || facts.adding.page != null || keys != null
                        val adds = rememberAdds(core, facts)
                        UnderSheets(isCovered = covered) {
                            val actions = NoComputerActions(settings, account?.facts?.deletion, covered || pendingSetupInputs != 0, navigator::setupWaits, setupCanAct, adds, facts.adding.before.takeIf { adds != null }) {
                                if (setupCanAct()) core.command(Kind.Account(it))
                            }
                            Joins(core, facts, says, putOff, actions, removalOf(core, facts, isInFront = last == null && keys == null), sendSetup)
                        }
                    } else AtHome(core, navigator, open, facts, home, where.pane)
                    is OnStack.Above -> DeskPage(desk != null && !page.page.coversDesk) {
                        Above(page.page, page.page == last && where.sheet == null && keys == null, core, navigator, open, facts, home, says, putOff, permissions)
                    }
                    OnStack.KeysToChange -> DeskPage(desk != null) { lastKeys[0]?.let { list -> KeysToChangeScreen(list) { core.removing(OnRemoval.List(it)) } } }
                }
            }
        }
    }
    if (last is Destination.Removal && where.sheet == null) AtRemoval(core, navigator, permissions, says)
    AboveStep(where, core, navigator, home)
    if (where.sheet == Sheet.Bell) OpenBell(core, navigator, open, where.notices, bell)
    if (where.sheet == Sheet.Filter) OpenFilter(core, navigator, home)
    ProgramSheetOver(where.program, core, open, navigator)
    if (makeupExit != null) DeskMakeupExit(core, screens, makeupExit)
}
