package io.cortexkit.alfonso.writing

import android.Manifest
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.pm.PackageManager
import android.net.Uri
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.core.net.toUri
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.exchange.Exchange
import io.cortexkit.alfonso.scan.CameraPermission
import io.cortexkit.alfonso.voice.MicrophonePermission

/** The phone can take a photo at all. */
internal fun hasCamera(activity: Activity?) = activity?.packageManager?.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY) == true

/**
 * Android's own pages for a photo, the camera and a file. What the person chooses there goes into the field by `exchange/`, also when this page
 * is gone by then.
 *
 * @param photosLeft so many more photos fit.
 * @return opens one of them.
 */
@Composable
internal fun rememberWays(writing: Writing, exchange: Exchange, photosLeft: Int): (Way) -> Unit {
    val activity = LocalActivity.current ?: return {}
    val field = remember(writing) { FileField.Draft(writing.field) }
    fun adds(files: List<Uri>) {
        if (files.isNotEmpty()) exchange.intoFields.add(field, writing.computer, files)
    }
    // The page for several can't be opened for one.
    val several = remember(photosLeft) { ActivityResultContracts.PickMultipleVisualMedia(photosLeft.coerceIn(2, 20)) }
    val photos = rememberLauncherForActivityResult(several) { adds(it) }
    val photo = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { adds(listOfNotNull(it)) }
    val files = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { adds(it) }

    // Android can make this page anew, or even the whole app, while its camera is open.
    var address by rememberSaveable { mutableStateOf<String?>(null) }
    val camera = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        val taken = address
        address = null
        if (result.resultCode == Activity.RESULT_OK && taken != null) exchange.intoFields.addFromCamera(field, writing.computer, taken.toUri())
    }
    fun opens(open: () -> Unit) = try {
        open()
    } catch (_: ActivityNotFoundException) {
        writing.remarks(Remark.NoApp)
    }
    fun takes() = exchange.prepareCamera({ writing.remarks(Remark.CameraFileNotMade) }) { next, intent ->
        address = next.toString()
        opens { camera.launch(intent) }
    }
    val asks = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { isGiven ->
        if (isGiven) takes() else CameraPermission.look(activity) { if (it == CameraPermission.RefusedForGood) writing.remarks(Remark.CameraOff) }
    }
    return { way ->
        when (way) {
            Way.Photo -> {
                val wanted = PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)
                opens { if (photosLeft == 1) photo.launch(wanted) else photos.launch(wanted) }
            }
            // That's a page of our own.
            Way.Draw -> Unit
            // Every type. What the chat can't take, the core says.
            Way.File -> opens { files.launch(arrayOf("*/*")) }
            Way.Camera -> CameraPermission.look(activity) {
                when (it) {
                    CameraPermission.Given -> takes()
                    CameraPermission.RefusedForGood -> writing.remarks(Remark.CameraOff)
                    CameraPermission.NeverAsked, CameraPermission.Refused -> asks.launch(Manifest.permission.CAMERA)
                }
            }
        }
    }
}

/**
 * Lets a button that is held ask for the microphone and tick, for as long as this is on the screen.
 *
 * @param cursor see [ForSpeaking.cursor].
 */
@Composable
internal fun SpeaksHere(speaking: Speaking, onTap: () -> Unit, cursor: () -> Long? = { null }) {
    val activity = LocalActivity.current ?: return
    val ticks = LocalHapticFeedback.current
    val tap by rememberUpdatedState(onTap)
    val place by rememberUpdatedState(cursor)
    fun looks() = MicrophonePermission.look(activity) { speaking.microphoneIs(isOff = it == MicrophonePermission.RefusedForGood) }
    val asks = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { isGiven -> if (isGiven) speaking.microphoneIs(isOff = false) else looks() }
    DisposableEffect(speaking, activity) {
        val here = object : ForSpeaking {
            override fun tapped() = tap()
            override fun cursor() = place()
            override fun ticks() = ticks.performHapticFeedback(HapticFeedbackType.LongPress)
            override fun asksForMicrophone() = MicrophonePermission.look(activity) {
                if (it == MicrophonePermission.RefusedForGood) speaking.microphoneIs(isOff = true) else asks.launch(Manifest.permission.RECORD_AUDIO)
            }
        }
        speaking.screen = here
        onDispose { if (speaking.screen === here) speaking.screen = null }
    }
}
