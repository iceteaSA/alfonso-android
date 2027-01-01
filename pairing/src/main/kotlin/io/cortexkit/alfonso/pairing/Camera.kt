package io.cortexkit.alfonso.pairing

import android.Manifest
import android.app.Activity
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.scan.CameraPermission
import io.cortexkit.alfonso.scan.Scanner
import io.cortexkit.alfonso.scan.ScannerState
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.FullPage
import io.cortexkit.alfonso.ui.FullWords
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Viewfinder
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

/**
 * What can come out of the page with the camera.
 *
 * @property reads the text of a code, unchanged. The core decides whether it's one of ours.
 */
class Scanning(val reads: (Secret) -> Unit, val pastes: () -> Unit, val opensSettings: () -> Unit)

/** How the page with the camera looks. It's the same page while the camera is still opening. */
internal enum class CameraIs { Looking, NotFree, NotAllowed, None }

/** The page as it's drawn, without a camera of its own. */
@Composable
internal fun ScanPage(camera: CameraIs, scanning: Scanning, picture: @Composable () -> Unit) = FullPage(say(R.string.scan_title)) {
    val isThere = camera == CameraIs.Looking || camera == CameraIs.NotFree
    when (camera) {
        CameraIs.Looking -> Unit
        CameraIs.NotFree -> FullWords(say(R.string.scan_not_free))
        CameraIs.NotAllowed -> FullWords(say(R.string.scan_not_allowed))
        CameraIs.None -> FullWords(say(R.string.scan_no_camera))
    }
    if (isThere) Viewfinder(camera = picture)
    Note(say(R.string.scan_text))
    if (camera == CameraIs.NotAllowed) MainButton(say(R.string.open_settings), scanning.opensSettings)
    MainButton(say(R.string.scan_paste), scanning.pastes, look = ButtonLook.Plain)
}

/**
 * The page with the real camera. It asks for the permission as soon as it's open: the page itself says what the camera is for, and stands
 * behind Android's question.
 */
@Composable
fun CodeCamera(scanning: Scanning) {
    val scanner = rememberCodeScanner(LocalActivity.current ?: return, scanning.reads)
    ScanPage(scanner.camera, scanning, scanner.picture)
}

/**
 * The camera, for a page that draws it in its own way.
 *
 * @property isAsking Android's question is open, so nobody has said no yet, whatever [camera] is.
 */
internal class CodeScanner(val camera: CameraIs, val isAsking: Boolean, val picture: @Composable () -> Unit)

/** Asks for the permission once, and runs the camera for as long as this is called. */
@Composable
internal fun rememberCodeScanner(activity: Activity, onRead: (Secret) -> Unit): CodeScanner {
    var right by remember { mutableStateOf<CameraPermission?>(null) }
    var scannerState by remember { mutableStateOf<ScannerState>(ScannerState.Off) }
    // The scanner says so only until it stops, and the way to the settings has to stay.
    var isRefused by remember { mutableStateOf(false) }
    var isDrawn by remember { mutableStateOf(false) }
    var isAsking by remember { mutableStateOf(false) }
    val reads by rememberUpdatedState(onRead)
    var isAnswered by remember { mutableStateOf(false) }
    fun checked(permission: CameraPermission) {
        if (permission == CameraPermission.Given) {
            isAnswered = true
            isRefused = false
        }
        // Nobody has refused anything while Android's first question is open.
        if (permission != CameraPermission.NeverAsked || isAnswered) right = permission
    }
    val asks = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        isAnswered = true
        CameraPermission.look(activity) {
            checked(it)
            isAsking = false
        }
    }

    LaunchedEffect(Unit) {
        // The camera's own view takes a cheap phone a moment to make, so the page is drawn first.
        withFrameNanos {}
        isDrawn = true
        CameraPermission.look(activity) {
            isAsking = it != CameraPermission.Given && it != CameraPermission.RefusedForGood
            checked(it)
            if (isAsking) asks.launch(Manifest.permission.CAMERA)
        }
    }
    LooksAgain(activity, ::checked)

    val scanner = if (isDrawn) remember(activity) {
        Scanner(
            activity,
            object : Scanner.Listener {
                override fun onText(text: String) = reads(Secret(text))
                override fun onState(state: ScannerState) {
                    scannerState = state
                    if (state == ScannerState.NotAllowed) isRefused = true
                }
            },
        )
    } else null
    if (scanner != null) DisposableEffect(scanner, right) {
        if (right == CameraPermission.Given) scanner.start()
        onDispose { scanner.stop() }
    }
    val camera = when {
        isRefused || right != null && right != CameraPermission.Given -> CameraIs.NotAllowed
        scannerState == ScannerState.NoCamera -> CameraIs.None
        scannerState == ScannerState.NotFree -> CameraIs.NotFree
        else -> CameraIs.Looking
    }
    return CodeScanner(camera, isAsking) { if (scanner != null) AndroidView({ scanner.view }) }
}

/** For a page that stands there because the camera may not be used: says so when that has changed in Android's settings. */
@Composable
internal fun WaitsForCamera(onAllowed: () -> Unit) {
    val activity = LocalActivity.current ?: return
    val allowed by rememberUpdatedState(onAllowed)
    LooksAgain(activity) { if (it == CameraPermission.Given) allowed() }
}

/** Somebody may have allowed or forbidden it in Android's settings, and comes back. */
@Composable
private fun LooksAgain(activity: Activity, then: (CameraPermission) -> Unit) {
    val life = LocalLifecycleOwner.current.lifecycle
    DisposableEffect(life, activity) {
        val watches = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) CameraPermission.look(activity, then)
        }
        life.addObserver(watches)
        onDispose { life.removeObserver(watches) }
    }
}
