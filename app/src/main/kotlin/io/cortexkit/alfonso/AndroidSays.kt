package io.cortexkit.alfonso

import android.Manifest
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.hardware.biometrics.BiometricManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.ApprovalCheck
import io.cortexkit.alfonso.bridge.PhoneSpeech
import io.cortexkit.alfonso.pairing.Checks
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.words.Means
import java.util.concurrent.Executor

/**
 * What the pages of the first run want to know from Android. Asking takes Android a moment each time, so it happens on [worker], once for each
 * return to the app: whatever a person changes in the settings, they come back from there.
 */
@Stable
internal class AndroidSays(
    private val context: Context, private val worker: Executor, private val main: Executor, private val speaks: (PhoneSpeech) -> Unit,
) {
    var isNetworkAllowed by mutableStateOf(true)
        private set

    /** Null until it's known. */
    var checks by mutableStateOf<Checks?>(null)
        private set

    /**
     * How this phone checks the person. Null until Android has said it, and on one with Android 10 that has neither a finger nor a face set up. The
     * core hears the same, so where no button can show the sign of the check, its words say that a check comes.
     */
    val means get() = (checks as? Checks.With)?.means

    fun look() = worker.execute {
        // In the demo nobody asks Android for anything. Once it's over, this is called again.
        if (WaysOut.areOpen) asks()
    }

    private fun asks() {
        val network = Build.VERSION.SDK_INT < Build.VERSION_CODES.CINNAMON_BUN ||
            context.checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED
        val checks = checks()
        main.execute {
            isNetworkAllowed = network
            if (this.checks != checks) {
                val check = when ((checks as? Checks.With)?.means) {
                    Means.Fingerprint -> ApprovalCheck.Fingerprint
                    Means.Face -> ApprovalCheck.Face
                    Means.ScreenLock -> ApprovalCheck.ScreenLock
                    null -> null
                }
                speaks(PhoneSpeech(check))
            }
            this.checks = checks
        }
    }

    private fun checks(): Checks {
        val manager = context.getSystemService(BiometricManager::class.java)
        @Suppress("DEPRECATION") // Android 10 has only this one, and there it means a strong finger or face.
        val answer = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) manager.canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_STRONG) else manager.canAuthenticate()
        val hasFinger = context.packageManager.hasSystemFeature(PackageManager.FEATURE_FINGERPRINT)
        return when {
            answer == BiometricManager.BIOMETRIC_SUCCESS -> Checks.With(if (hasFinger) Means.Fingerprint else Means.Face)
            // Newer versions take the screen lock for a signature as well.
            Build.VERSION.SDK_INT >= Build.VERSION_CODES.R -> Checks.With(Means.ScreenLock)
            else -> Checks.NoFinger
        }
    }
}

/** What was copied last, or nothing. Android shows it only to the app in front, and tells the person that it was read. */
internal fun Activity.pasted(): String =
    getSystemService(ClipboardManager::class.java).primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.text?.toString().orEmpty()

/** Returns whether the person has to be told. From Android 13 on Android does it itself. */
internal fun Activity.copies(text: String): Boolean {
    if (!WaysOut.copies(this, ClipData.newPlainText(null, text))) return false
    return Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU
}

/** This app's page in Android's settings. */
internal fun Activity.opensOwnSettings(overSetup: Boolean = false) =
    opensAndroidPage(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)), overSetup)

/** Where a person sets up a finger, a face or a screen lock. */
internal fun Activity.opensLockSettings(overSetup: Boolean = false) = opensAndroidPage(Intent(Settings.ACTION_SECURITY_SETTINGS), overSetup)

/** Some Android 10 devices only expose enrollment through the security page. */
@Suppress("DEPRECATION") // ACTION_BIOMETRIC_ENROLL isn't available on Android 10.
internal fun Activity.opensFingerSettings(overSetup: Boolean = false) = try {
    opensAndroidPage(Intent(Settings.ACTION_FINGERPRINT_ENROLL), overSetup)
} catch (_: ActivityNotFoundException) {
    opensLockSettings(overSetup)
}

internal fun Activity.opensAndroidPage(intent: Intent, overSetup: Boolean) {
    if (!WaysOut.leads()) return
    if (overSetup && this is MainActivity) showsSetupAndroidPage(intent) else startActivity(intent)
}
