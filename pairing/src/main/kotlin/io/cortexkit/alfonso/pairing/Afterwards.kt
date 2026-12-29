package io.cortexkit.alfonso.pairing

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.windowInsetsBottomHeight
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.HomeFacts
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.devices.Approvals
import io.cortexkit.alfonso.bridge.devices.Key
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.Failed
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.FullPage
import io.cortexkit.alfonso.ui.FullWords
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.DeviceWords
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.JoinWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R

// The pages before two more questions, once the first Fonso is there, and what stands in place of all pages while the app can show none.

/** Before Android asks whether the app may show notifications. */
@Composable
fun NotificationsScreen(asks: () -> Unit, later: () -> Unit) = FullPage(
    say(R.string.notifications_title),
    foot = {
        MainButton(say(R.string.notifications_turn_on), asks)
        MainButton(say(R.string.not_now), later, look = ButtonLook.Plain)
    },
) { FullWords(say(R.string.notifications_text)) }

/** Whether this phone can check the person the way an approval needs it. Only Android knows. */
sealed interface Checks {
    data class With(val means: Means) : Checks

    /** Android 10 takes nothing but a finger or a face for a signature, and the person has set up none. */
    data object NoFinger : Checks
}

/** Before this phone gets a key with which it can approve. */
@Composable
fun ApprovalsScreen(approvals: Approvals, checks: Checks, does: (OnAccount) -> Unit, opensSettings: () -> Unit, later: () -> Unit) {
    if (approvals.key == Key.NoSensor) return FullPage(
        say(R.string.approvals_no_sensor_title),
        foot = { MainButton(say(R.string.approvals_no_sensor_ok), later) },
    ) { FullWords(say(R.string.approvals_no_sensor)) }
    val lacks = when {
        approvals.key == Key.NoFinger -> say(R.string.approvals_no_finger)
        approvals.key == Key.NoScreenLock -> say(R.string.key_no_lock)
        checks == Checks.NoFinger -> say(R.string.approvals_fingerprint_text)
        else -> null
    }
    val title = when {
        approvals.key == Key.NoFinger -> say(JoinWords.approveWith(Means.Fingerprint))
        checks is Checks.With -> say(JoinWords.approveWith(checks.means))
        else -> say(R.string.approvals_fingerprint_title)
    }
    FullPage(
        title,
        foot = {
            Failure(approvals.line?.takeUnless { approvals.isSettingUp }?.let { say(DeviceWords.setUp(it)) })
            if (lacks != null) MainButton(say(R.string.open_settings), opensSettings)
            else MainButton(say(R.string.approvals_set_up), { does(OnAccount.SetUp) }, if (approvals.isSettingUp) Press.UnderWay else Press.Yes)
            MainButton(say(R.string.later), later, look = ButtonLook.Plain)
        },
    ) {
        FullWords(lacks ?: say(R.string.approvals_text))
    }
}

/** What stands in place of all pages: the app is opening, or it can't open what it has kept. */
@Composable
fun StageScreen(stage: Stage, offersRestart: Boolean, triesAgain: () -> Unit, restarts: () -> Unit) {
    val heading = AppWords.stage(stage)
    if (stage !is Stage.CantOpen) {
        return FullPage(null, foot = if (offersRestart) ({ MainButton(say(R.string.app_restart), restarts) }) else null) {
            if (heading != null) Waiting(say(heading.title), heading.text?.let { say(it) })
        }
    }
    FullPage(
        heading?.let { say(it.title) },
        foot = {
            MainButton(say(R.string.try_again), triesAgain)
            if (offersRestart) MainButton(say(R.string.app_restart), restarts, look = ButtonLook.Plain)
        },
    ) { heading?.text?.let { FullWords(say(it)) } }
}

/** The home page while it has no row: nobody has a Fonso yet, or they are still being looked for. */
@Composable
fun NoFonsoScreen(facts: HomeFacts, computer: ComputerName?) {
    val heading = HomeWords.empty(facts, computer)
    FullPage(null) { if (facts.namesRead || facts.offline) Empty(say(heading.title), words = heading.text?.let { say(it) }) else Waiting(say(heading.title)) }
}

/**
 * The same when the only computer doesn't trust this phone, so that no Fonso will ever come.
 *
 * "Show why" opens the page once more that stood there after the pairing.
 */
@Composable
fun NotConfirmedScreen(proof: Proof.NotAccepted, computer: ComputerName, signsOut: () -> Unit) {
    var showsWhy by rememberSaveable { mutableStateOf(false) }
    if (showsWhy) return PairedPage(Page.Paired(computer.name, proof), { showsWhy = false }, { signsOut() })
    val heading = JoinWords.proof(proof, computer) ?: return
    FullPage(null) {
        Failed(say(heading.title), say(JoinWords.notConfirmed(proof.why, computer))) { MainButton(say(R.string.proof_show_why), { showsWhy = true }, look = ButtonLook.Plain) }
    }
}

/**
 * Any page, with "Restart" below it while the core offers that. The page stays, and with it what was typed, because the core may still
 * come back by itself. [StageScreen] has the button on its own.
 */
@Composable
fun WithRestart(isOffered: Boolean, restarts: () -> Unit, page: @Composable () -> Unit) = Column(Modifier.fillMaxSize()) {
    // The box is there in both cases: in another place of the tree the page would begin anew.
    Box(Modifier.weight(1f).then(if (isOffered) Modifier.consumeWindowInsets(WindowInsets.navigationBars) else Modifier)) { page() }
    if (isOffered) {
        Spacer(Modifier.height(10.dp))
        MainButton(say(R.string.app_restart), restarts)
        Spacer(Modifier.windowInsetsBottomHeight(WindowInsets.navigationBars))
    }
}
