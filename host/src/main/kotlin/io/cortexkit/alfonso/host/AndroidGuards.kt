package io.cortexkit.alfonso.host

import android.Manifest
import android.app.Activity
import android.app.Application
import android.app.KeyguardManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle

/** Watches what stands between the app and something else: the screen lock, and the permission for the network at home. */
internal class AndroidGuards(private val application: Application, private val signals: PhoneSignals) {
    private val lock = application.getSystemService(KeyguardManager::class.java)

    /** See [Host.rests]. */
    @Volatile var isResting = false

    private val display = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = when {
            isResting -> Unit
            intent.action == Intent.ACTION_USER_PRESENT -> signals.lockIsOpen()
            // Without a screen lock, a dark display keeps nobody from using the app, so there is nothing to tell.
            else -> if (lock.isDeviceSecure) signals.displayIsDark() else Unit
        }
    }

    private val screens = object : Application.ActivityLifecycleCallbacks {
        /** Android's question about a permission lies over the screen, and so do the settings. After both, this comes. */
        override fun onActivityResumed(activity: Activity) {
            if (isResting) return
            signals.localNetworkIs(isLocalNetworkAllowed())
            looksAtTheLock()
        }

        override fun onActivityStarted(activity: Activity) = looksAtTheLock()
        override fun onActivityStopped(activity: Activity) = Unit
        override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
        override fun onActivityPaused(activity: Activity) = Unit
        override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
        override fun onActivityDestroyed(activity: Activity) = Unit
    }

    /** A call can bring the app to the front over a closed lock. */
    private fun looksAtTheLock() {
        if (!isResting && !lock.isKeyguardLocked) signals.lockIsOpen()
    }

    fun listen() {
        application.registerReceiver(display, IntentFilter(Intent.ACTION_SCREEN_OFF).apply { addAction(Intent.ACTION_USER_PRESENT) })
        application.registerActivityLifecycleCallbacks(screens)
    }

    fun stop() {
        application.unregisterReceiver(display)
        application.unregisterActivityLifecycleCallbacks(screens)
    }

    fun isLocalNetworkAllowed() = Build.VERSION.SDK_INT < Build.VERSION_CODES.CINNAMON_BUN ||
        application.checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED
}
