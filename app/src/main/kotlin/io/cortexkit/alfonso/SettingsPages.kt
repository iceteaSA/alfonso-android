package io.cortexkit.alfonso

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.core.net.toUri
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AccountFacts
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnAdding
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.OnRemoval
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.computers.At
import io.cortexkit.alfonso.bridge.computers.Page as VersionsPage
import io.cortexkit.alfonso.bridge.computers.Pulls
import io.cortexkit.alfonso.bridge.features.ComputerDevicesPage
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnAllComputers
import io.cortexkit.alfonso.bridge.features.OnComputerDevices
import io.cortexkit.alfonso.bridge.features.OpenRecovery
import io.cortexkit.alfonso.bridge.features.OnPrograms
import io.cortexkit.alfonso.bridge.features.OnRestore
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.SettingsPage
import io.cortexkit.alfonso.pairing.AllUnfinished
import io.cortexkit.alfonso.push.AlertPermission
import io.cortexkit.alfonso.settings.AccountCard
import io.cortexkit.alfonso.settings.Appearance
import io.cortexkit.alfonso.settings.BesideComputer
import io.cortexkit.alfonso.settings.ComputerScreen
import io.cortexkit.alfonso.settings.ComputersScreen
import io.cortexkit.alfonso.settings.DeletingScreen
import io.cortexkit.alfonso.settings.DevicesOnPage
import io.cortexkit.alfonso.settings.DiagnosticsScreen
import io.cortexkit.alfonso.settings.FoldersScreen
import io.cortexkit.alfonso.settings.LicensesScreen
import io.cortexkit.alfonso.settings.LookScreen
import io.cortexkit.alfonso.settings.NameEditor
import io.cortexkit.alfonso.settings.NotificationsPage
import io.cortexkit.alfonso.settings.OnComputer
import io.cortexkit.alfonso.settings.PartsScreen
import io.cortexkit.alfonso.settings.ProfileScreen
import io.cortexkit.alfonso.settings.ReachScreen
import io.cortexkit.alfonso.settings.SettingsFacts
import io.cortexkit.alfonso.settings.SettingsScreen
import io.cortexkit.alfonso.settings.StorageScreen
import io.cortexkit.alfonso.settings.ToComputer
import io.cortexkit.alfonso.settings.ToComputers
import io.cortexkit.alfonso.settings.ToNotifications
import io.cortexkit.alfonso.settings.ToSettings
import io.cortexkit.alfonso.settings.UpdatesScreen
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.ProfileWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.TapWords
import io.cortexkit.alfonso.words.nameOf
import kotlinx.coroutines.awaitCancellation

// The pages of settings/ in their places: what each gets from the core and from Android, and where its taps go.

@Composable
internal fun AllComputers(core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?, isTop: Boolean) = AtVersions(At.List, isTop, core, navigator, open) { versions, tells ->
    val unfinished = facts?.unfinished.orEmpty()
    val adds = rememberAdds(core, facts)
    ReopensRemoval(core, facts?.adding?.pendingRemoval, isTop)
    ComputersScreen(
        facts?.computers, if (unfinished.isEmpty()) null else ({ AllUnfinished(unfinished) { core.command(Kind.Joining(OnJoining.LookAgain(it))) } }),
        facts?.adding?.pressContinue.orEmpty(), facts?.adding?.pressContinueWords, facts?.adding?.run { listOfNotNull(pendingRemoval) + wantedRemovals }.orEmpty(), versions, tells,
    ) { to ->
        when (to) {
            ToComputers.Back -> navigator.back()
            is ToComputers.One -> navigator.open(Destination.Computer(to.computer))
            is ToComputers.PendingRemoval -> core.command(Kind.Adding(OnAdding.OpenPending(to.life)))
            ToComputers.Add -> adds?.invoke() ?: navigator.open(Destination.AddComputer)
            ToComputers.Updates -> navigator.open(Destination.Updates)
        }
    }
}

/**
 * The versions and updates of all computers, on one of the pages that show something of them. The core asks the computers only while one of these pages is in
 * front, so it hears when that's so.
 *
 * @param content gets them, and null in the demo: an invented computer has no versions.
 */
@Composable
private fun AtVersions(at: At, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, content: @Composable (VersionsPage?, (OnAllComputers) -> Unit) -> Unit) =
    AtFeature(core, open, versionsOfAll, core.pages.allComputers) { its, does ->
        val where by navigator.where.collectAsStateWithLifecycle()
        val isInFront = isTop && where.program == null && where.sheet == null
        val tells = remember(does) { { what: OnAllComputers -> does(Input.AllComputers(what)) } }
        if (its != null && isInFront) LaunchedEffect(its.number, at) {
            tells(OnAllComputers.Comes(at))
            try {
                awaitCancellation()
            } finally {
                tells(OnAllComputers.Leaves(at))
            }
        }
        content(its?.page?.takeIf { WaysOut.areOpen }, tells)
    }

/** Which version of each part of CortexKit runs on a computer. */
@Composable
internal fun PartsOf(page: Destination.Parts, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?) =
    AtVersions(At.Parts(page.computer), isTop, core, navigator, open) { versions, tells ->
        LeavesWhen(isTop && facts != null && facts.computers.none { it.key == page.computer }, navigator)
        PartsScreen(versions?.computers?.find { it.computer == page.computer }, versions?.pulls ?: Pulls.Not, tells) { navigator.back() }
    }

@Composable
internal fun UpdatesOfAll(isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?) =
    AtVersions(At.Updates, isTop, core, navigator, open) { versions, tells ->
        UpdatesScreen(versions?.updates, facts?.computers.orEmpty(), versions?.pulls ?: Pulls.Not, isTop, tells) { navigator.back() }
    }

@Composable
internal fun FoldersOf(page: Destination.Folders, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages) =
    AtFeature(core, open, foldersOf(page), core.pages.folders) { its, does ->
        LeavesWhen(isTop && its?.isOver == true, navigator)
        FoldersScreen(its?.page, { does(Input.Folders(it)) }, { navigator.back() }, rememberCauseActions(navigator))
    }

@Composable
internal fun ReachOf(page: Destination.Reach, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages) =
    AtFeature(core, open, reachOf(page), core.pages.reach) { its, does ->
        LeavesWhen(isTop && its?.isOver == true, navigator)
        ReachScreen(its?.page, { does(Input.Reach(it)) }, { navigator.back() })
    }

/** @param isGone what the page is about isn't there any more, such as a computer that was removed. Only for the page on top: "back" closes that one. */
@Composable
private fun LeavesWhen(isGone: Boolean, navigator: Navigator) {
    if (isGone) LaunchedEffect(Unit) { navigator.back() }
}

@Composable
internal fun OneComputer(page: Destination.Computer, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?, home: HomePage?) {
    val key = page.key
    val computer = facts?.computers?.find { it.key == key }
    LeavesWhen(isTop && facts != null && computer == null, navigator)
    val activity = LocalActivity.current
    var isCopied by remember { mutableStateOf(false) }
    var failure by remember { mutableStateOf<Sentence?>(null) }
    val where by navigator.where.collectAsStateWithLifecycle()
    val visible = isTop && where.program == null && where.sheet == null
    AtFeature(core, open, programsOn(page), core.pages.programs) { its, does ->
        AtFeature(core, open, restoreOn(page), core.pages.restore) { restore, ticks ->
            AtFeature(core, open, devicesOn(page), core.pages.computerDevices) { devices, tells -> AtVersions(At.Computer(key), isTop, core, navigator, open) { versions, reads ->
                if (devices != null) LaunchedEffect(devices.number, visible) {
                    tells(Input.ComputerDevices(OnComputerDevices.Visible(visible)))
                }
                // The same one for as long as the page is open with the core. What is typed into one that has been closed goes with it.
                val editor = open.keptWith(devicesOn(page), ::NameEditor) as? NameEditor ?: remember(key) { NameEditor() }
                val beside = BesideComputer(
                    home?.rows.orEmpty().filter { it.on == key }.map { it.name }, facts?.ownDevice, its?.page?.sheet?.takeIf { it.computer == key }, facts?.accountTrouble,
                    restore?.page?.takeIf { it.computer == key }, DevicesOnPage(key, devices?.page?.takeIf { it.computer == key }, devices?.number ?: 0, editor),
                    facts?.removal?.offers?.find { it.computer == key }, isInFront = isTop, versions = versions,
                )
                ComputerScreen(
                    computer, beside,
                    { what ->
                        when (what) {
                            is OnComputer.Program -> does(Input.Programs(OnPrograms.OpenSheet(key, what.program)))
                            is OnComputer.Press -> does(Input.Programs(OnPrograms.Press(what.page, what.button)))
                            is OnComputer.Tick -> ticks(Input.Restore(OnRestore.SetDone(what.run, what.id, what.done)))
                            is OnComputer.Devices -> devicesInput(what, key, devices?.page)?.let(tells)
                            is OnComputer.Versions -> reads(what.what)
                            OnComputer.Remove -> core.command(Kind.Unpair(OnLeaving.Ask), computer = key)
                            OnComputer.SeesRemoval -> core.removing(OnRemoval.SeesTheLine)
                            is OnComputer.RemoveFromAccount -> core.removing(OnRemoval.Open(what.number))
                            OnComputer.Check -> core.command(Kind.CheckComputer, computer = key)
                            is OnComputer.Alerts -> core.command(Kind.AlertsOf(what.on), computer = key) { end -> failure = TapWords.end(end, computer?.name, null) }
                        }
                    },
                    { to ->
                        when (to) {
                            ToComputer.Back -> navigator.back()
                            ToComputer.Scan -> navigator.open(Destination.ScanCode)
                            ToComputer.PairAgain -> navigator.open(Destination.AddComputer)
                            ToComputer.Folders -> navigator.open(Destination.Folders(key))
                            ToComputer.Reach -> navigator.open(Destination.Reach(key))
                            ToComputer.Parts -> navigator.open(Destination.Parts(key))
                            is ToComputer.Copy -> isCopied = activity?.copies(to.text) == true
                            is ToComputer.Web -> activity?.opensInBrowser(to.address)
                        }
                    },
                    rememberCauseActions(navigator),
                )
            } }
        }
    }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }
    // The switch is as it was before, and that's what counts. These words only say why.
    failure?.let { Said(say(it)) { failure = null } }
}

/** What goes to the core of a tap in the list of the devices: only what was done in this computer's list, on the page of this computer. */
internal fun devicesInput(what: OnComputer.Devices, here: ComputerKey, page: ComputerDevicesPage?): Input? =
    Input.ComputerDevices(what.what).takeIf { what.computer == here && page?.computer == here }

/** The settings of the app itself. */
@Composable
internal fun SettingsOf(at: Destination.Settings, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?) {
    val page = at.page
    val back: () -> Unit = { navigator.back() }
    val activity = LocalActivity.current ?: return
    val settings = (activity.application as AlfonsoApplication).screens.settings
    val signsInAgain = { core.command(Kind.Leave(OnLeaving.Ask)); Unit }
    if (WaysOut.areOpen && (page == SettingsPage.All || page == SettingsPage.Notifications)) LifecycleResumeEffect(settings) {
        settings.looksAtNotifications(activity)
        onPauseOrDispose {}
    }
    val tells: (OnAccount) -> Unit = { core.command(Kind.Account(it)) }
    val account by core.pages.account.collectAsStateWithLifecycle()
    when (page) {
        SettingsPage.All -> {
            val storage by core.pages.storage.collectAsStateWithLifecycle()
            LaunchedEffect(settings) { settings.looksAtLook() }
            val adds = rememberAdds(core, facts)
            SettingsScreen(firstPage(facts, account?.facts, storage?.facts?.sum, settings), tells) { to ->
                when (to) {
                    ToSettings.Back -> navigator.back()
                    ToSettings.Personalization -> navigator.open(Destination.Settings(SettingsPage.Personalization))
                    ToSettings.AddComputer -> adds?.invoke()
                    ToSettings.Look -> navigator.open(Destination.Settings(SettingsPage.LookAndFeel))
                    ToSettings.Notifications -> navigator.open(Destination.Settings(SettingsPage.Notifications))
                    ToSettings.Permissions -> activity.opensOwnSettings()
                    ToSettings.Recovery -> navigator.open(Destination.Recovery(OpenRecovery.File))
                    ToSettings.Licenses -> navigator.open(Destination.Settings(SettingsPage.Licenses))
                    ToSettings.RemovePhone, ToSettings.SignInAgain -> signsInAgain()
                    ToSettings.Storage -> navigator.open(Destination.Settings(SettingsPage.Storage))
                    ToSettings.Diagnostics -> navigator.open(Destination.Settings(SettingsPage.Diagnostics))
                    ToSettings.DeleteAccount -> navigator.open(Destination.Settings(SettingsPage.DeleteAccount))
                    ToSettings.Privacy -> activity.opensInBrowser(PRIVACY)
                    ToSettings.Terms -> activity.opensInBrowser(TERMS)
                }
            }
        }
        SettingsPage.Personalization -> {
            LaunchedEffect(settings) { settings.looksAtZones() }
            val words = remember(facts?.computers) { ProfileWords { facts?.computers?.nameOf(it) } }
            AtFeature(core, open, profileOf(at), core.pages.profile) { its, does ->
                LeavesWhen(isTop && its?.isOver == true, navigator)
                ProfileScreen(its?.page, its?.number ?: 0, words, settings.zones, { does(Input.Profile(it)) }, back)
            }
        }
        SettingsPage.LookAndFeel -> {
            LaunchedEffect(settings) { settings.looksAtLook() }
            LookScreen(settings.look, { settings.does(it, activity) }, back)
        }
        SettingsPage.Notifications -> NotificationsPage(settings.notifications(cantBeOpened = facts?.alertsCantReach == true)) { to ->
            when (to) {
                ToNotifications.Back -> navigator.back()
                ToNotifications.TurnOn -> if (settings.permission == AlertPermission.NotAsked) AlertPermission.ask(activity) else activity.startActivity(AlertPermission.settings(activity))
                is ToNotifications.Of -> activity.startActivity(AlertPermission.settings(activity, to.group))
                ToNotifications.SignInAgain -> signsInAgain()
            }
        }
        SettingsPage.Licenses -> {
            DisposableEffect(settings) {
                settings.looksAtLicenses()
                onDispose { settings.forgetsLicenses() }
            }
            LicensesScreen(settings.licenses, back)
        }
        SettingsPage.Storage -> StorageAt(core, facts, back)
        SettingsPage.Diagnostics -> DiagnosticsAt(core, activity, back)
        SettingsPage.DeleteAccount -> {
            val asking = account?.facts?.asking
            // The core has taken it away: the person has gone back from its first step, or somebody has asked for the deletion on another device.
            var wasThere by rememberSaveable { mutableStateOf(false) }
            if (asking != null) SideEffect { wasThere = true }
            LeavesWhen(isTop && asking == null && (wasThere || account?.facts?.deletion != null), navigator)
            DeletingScreen(asking, facts?.accountAddress?.text, account?.facts?.deletion, tells)
        }
    }
}

@Composable
private fun StorageAt(core: Core, facts: AppFacts?, back: () -> Unit) {
    val storage by core.pages.storage.collectAsStateWithLifecycle()
    var hasFailed by remember { mutableStateOf(false) }
    StorageScreen(
        storage?.facts, isFull = facts?.storageFull == true, hasFailed,
        clears = { rows ->
            hasFailed = false
            core.command(Kind.Clear(rows)) { end -> hasFailed = end != End.Done }
        },
        back,
    )
}

/** The connection log. Each opening of its page has a number, and what was read of one says nothing about another. */
@Composable
private fun DiagnosticsAt(core: Core, activity: Activity, back: () -> Unit) {
    val page by core.pages.record.collectAsStateWithLifecycle()
    val record = page?.facts
    val app = activity.application as AlfonsoApplication
    val read = remember(core, record?.number) { app.screens.settings.record(core, record?.number ?: 0) }
    LaunchedEffect(read.opens) {
        read.opens?.let(activity::startActivity)
        read.isOpened()
    }
    DiagnosticsScreen(record, read.pieces(record?.text?.pieces ?: 0), read.sharing, read::does, back)
}

/** What each service and app of CortexKit keeps and passes on. The app only opens it in the person's browser. */
internal const val PRIVACY = "https://cortexkit.io/privacy"

/** What everybody agrees to who signs in. */
internal const val TERMS = "https://cortexkit.io/terms"

private fun firstPage(facts: AppFacts?, account: AccountFacts?, stored: Long?, settings: AppSettings) = SettingsFacts(
    AccountCard(facts?.accountAddress?.text, facts?.ownName, facts?.accountTrouble, account?.deletion), settings.look?.appearance ?: Appearance.System,
    notifications = settings.notifications(cantBeOpened = facts?.alertsCantReach == true)?.areOn, stored,
    canDelete = account?.offersDeletion == true, version = "${BuildConfig.VERSION_NAME} (${BuildConfig.VERSION_CODE})",
    hasComputer = facts?.stage == Stage.Ready, addsComputer = facts?.adding?.offered == true,
)

internal fun Activity.opensInBrowser(address: String) = try {
    if (WaysOut.leads()) startActivity(Intent(Intent.ACTION_VIEW, address.toUri())) else Unit
} catch (_: ActivityNotFoundException) {
    // A phone without any browser. There's nothing to open, and nothing that would help.
}
