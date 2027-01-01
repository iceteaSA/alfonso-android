package io.cortexkit.alfonso

import android.Manifest
import android.app.Activity
import android.app.KeyguardManager
import android.content.pm.PackageManager
import android.media.AudioManager
import android.os.Build
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleStartEffect
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.compose.currentStateAsState
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.CallReport
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.calls.AroundCall
import io.cortexkit.alfonso.calls.CallScreen
import io.cortexkit.alfonso.calls.FirstCallSheet
import io.cortexkit.alfonso.calls.OverTheApp
import io.cortexkit.alfonso.calls.SmallCall
import io.cortexkit.alfonso.calls.ToCall
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.TapWords
import io.cortexkit.alfonso.words.nameOf
import kotlinx.coroutines.delay

/** The small form of a call, above every page but the call's own. */
@Composable
internal fun CallAbove(core: Core, place: CallPlace) {
    val page = place.page ?: return
    if (place.isShown || place.isLocked || place.hasHungUp(page) || place.consent?.call == page.call) return
    SmallCall(page, faceOf(core, page), computerOf(core, page), { place.does(page.call, it) }, place::opens)
}

/** The page of a call over everything else that the app shows. */
@Composable
internal fun CallsOver(core: Core, navigator: Navigator, calls: CallsForCore, place: CallPlace, content: @Composable () -> Unit) {
    val call = place.page
    // While the page of a call goes, it still shows the call that it was about.
    var last by remember { mutableStateOf(call) }
    SideEffect { if (call != null) last = call }
    val activity = LocalActivity.current
    DisposableEffect(activity, call != null) {
        // The buttons at the side of the phone change how loud the call is.
        activity?.volumeControlStream = if (call == null) AudioManager.USE_DEFAULT_STREAM_TYPE else AudioManager.STREAM_VOICE_CALL
        onDispose {}
    }
    Questions(calls)
    OverTheApp(place.isShown, place.isLocked, place::closes, call = { (call ?: last)?.let { Shown(core, navigator, calls, it, place) } }) {
        content()
        Refused(core, place)
    }
    // The consent question stands over the chat, not over the temporary connecting page. Keep it hidden until the phone is unlocked.
    val question = place.consent
    if (!place.isLocked && question != null) key(question) {
        // A delayed press must answer the notice that was drawn, not the next one: another call, or another provider of the same call.
        FirstCallSheet(question, { place.agrees(question) }, { place.declines(question) })
    }
}

@Composable
private fun Shown(core: Core, navigator: Navigator, calls: CallsForCore, page: CallPage, place: CallPlace) {
    val activity = LocalActivity.current ?: return
    val sound by calls.soundWays.collectAsStateWithLifecycle()
    val isSpeaking by calls.speaks.collectAsStateWithLifecycle(initialValue = false)
    val hasHungUp = place.hasHungUp(page)
    if (hasHungUp) LaunchedEffect(page.call) {
        // As long as the core leaves such a page there. It doesn't answer, or it would have taken the page away itself by then.
        delay(LAST_WORDS)
        place.closes()
    }
    val life by LocalLifecycleOwner.current.lifecycle.currentStateAsState()
    val isSeen = life.isAtLeast(Lifecycle.State.STARTED) && !place.isLocked
    DisposableEffect(core, page.call, isSeen) {
        if (isSeen) core.says(CallReport.Shown(true))
        onDispose { if (isSeen) core.says(CallReport.Shown(false)) }
    }
    // Nothing waits for the answer: the names stand in the list as soon as Android tells them.
    val names = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {}
    val causeActions = rememberCauseActions(navigator)
    val opensCause = remember(causeActions, page.call, place) {
        causeActions?.let { actions ->
            actions.copy(step = { step, computer ->
                place.does(page.call, OnCall.Close)
                place.closes()
                actions.step(step, computer)
            })
        }
    }
    CallScreen(
        page, AroundCall(faceOf(core, page), computerOf(core, page), remember(sound) { sound.forPage() }, isSpeaking, hasHungUp, place.isLocked, opensCause), { place.does(page.call, it) },
        goes = {
            when (it) {
                ToCall.Below -> if (place.isLocked) activity.unlocks(place) else place.closes()
                ToCall.Settings -> activity.opensOwnSettings()
                is ToCall.Card -> activity.opensCard(it.card, page, place, navigator)
                ToCall.NamesHeadphones -> if (!place.isLocked && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && !activity.has(Manifest.permission.BLUETOOTH_CONNECT)) names.launch(Manifest.permission.BLUETOOTH_CONNECT)
                is ToCall.Sound -> sound.ways.find { way -> way.id == it.way.id }?.let(calls::choose)
            }
        },
    ) { AndroidView(calls::ownPicture) }
}

private fun Activity.has(permission: String) = checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

/** The card opens over whatever lies below, and the call that is over is put away, so that nothing of it is left behind the card. */
private fun Activity.opensCard(card: ApprovalKey, page: CallPage, place: CallPlace, navigator: Navigator) {
    fun opens() {
        place.does(page.call, OnCall.Close)
        navigator.open(Destination.Approval(card.computer, card.id))
        // The navigator says nothing when that card lies there already.
        place.closes()
    }
    if (place.isLocked) unlocks(place, ::opens) else opens()
}

/** Android asks for the code or the finger, and only then the page below may be seen. */
private fun Activity.unlocks(place: CallPlace, then: () -> Unit = {}) = getSystemService(KeyguardManager::class.java).requestDismissKeyguard(
    this,
    object : KeyguardManager.KeyguardDismissCallback() {
        override fun onDismissSucceeded() {
            place.looks(isPhoneLocked = false)
            place.closes()
            then()
        }
    },
)

/**
 * Android's questions for a call. They belong to the whole app and not to the page of the call: the one for the microphone comes while that page is
 * still opening, and without anybody who can ask, the call would end.
 */
@Composable
private fun Questions(calls: CallsForCore) {
    val microphone = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { calls.microphoneIsAnswered() }
    val camera = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { calls.cameraIsAnswered() }
    LifecycleStartEffect(calls, microphone, camera) {
        val asks = object : CallsForCore.Page {
            override fun askForMicrophone() = microphone.launch(Manifest.permission.RECORD_AUDIO)
            override fun askForCamera() = camera.launch(Manifest.permission.CAMERA)
        }
        calls.page = asks
        // The next activity can have come before this one goes.
        onStopOrDispose { if (calls.page === asks) calls.page = null }
    }
}

/** Why a call didn't even begin. There's no page of it that could say so. */
@Composable
private fun Refused(core: Core, place: CallPlace) {
    val (fonso, end) = place.refused ?: return
    val home by core.pages.home.collectAsStateWithLifecycle()
    val app by core.pages.app.collectAsStateWithLifecycle()
    val row = home?.rows?.find { it.fonso == fonso }
    val words = TapWords.end(end, row?.on?.let { app?.facts?.computers.orEmpty().nameOf(it) }, row?.name) ?: return
    Said(say(words), place::hasRead)
}

/** The core doesn't say how the Fonso of a call looks, only who it is. The notification of the call looks it up in the same way. */
@Composable
private fun faceOf(core: Core, page: CallPage): FaceOf {
    val home by core.pages.home.collectAsStateWithLifecycle()
    return remember(home, page.fonso) { home?.rows?.find { it.fonso == page.fonso }?.face?.shown() ?: FaceOf(null) }
}

@Composable
private fun computerOf(core: Core, page: CallPage): ComputerName? {
    val app by core.pages.app.collectAsStateWithLifecycle()
    return page.computer?.let { app?.facts?.computers?.nameOf(it) }
}

/** So long "Call ended" stands on the page, as it does when the core takes the page away. */
private const val LAST_WORDS = 2_000L
