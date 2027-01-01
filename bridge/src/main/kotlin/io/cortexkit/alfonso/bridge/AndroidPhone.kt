package io.cortexkit.alfonso.bridge

import android.app.Activity
import android.app.Application
import android.content.pm.PackageManager
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.os.SystemClock
import android.provider.Settings
import android.util.Log
import io.cortexkit.alfonso.bridge.question.DecimalMark
import io.cortexkit.alfonso.host.Answer
import io.cortexkit.alfonso.host.Host
import io.cortexkit.alfonso.host.Question
import io.cortexkit.alfonso.host.Signal
import java.io.File
import java.text.DecimalFormatSymbols
import java.util.concurrent.CountDownLatch

/** The real phone. */
internal class AndroidPhone(
    private val application: Application,
    private val forgetPictures: () -> Unit,
    onSignal: (Signal) -> Unit,
) : Phone {
    private val host = Host(application, onSignal)

    // Read once: it can't change while the process lives.
    private val starts by lazy { Settings.Global.getInt(application.contentResolver, Settings.Global.BOOT_COUNT, 0) }

    override fun awake() = SystemClock.uptimeMillis()
    override fun steady() = SystemClock.elapsedRealtime()
    override fun timeOfDay() = System.currentTimeMillis()
    override fun starts() = starts

    @Suppress("PLATFORM_CLASS_MAPPED_TO_KOTLIN") // Kotlin's own class can't wait.
    override fun wait(lock: Any, until: Long?) {
        lock as Object
        if (until == null) lock.wait() else (until - awake()).let { if (it > 0) lock.wait(it) }
    }

    override fun ask(question: Question, then: (Answer) -> Unit) = host.ask(question, then)

    override fun isShownElsewhere(isShown: Boolean) = host.isShownElsewhere(isShown)
    override fun isWorking(works: Boolean) = host.isWorking(works)
    override fun rests(rests: Boolean) = host.rests(rests)

    override fun deleteTheOld(keys: List<String>) {
        forgetPictures()
        val left = CountDownLatch(keys.size)
        // One that can't be deleted now stays for ever and costs nothing: nobody knows its name any more.
        for (key in keys) host.ask(Question.DeleteKey(key)) { left.countDown() }
        left.await()
    }

    /** Not `exit`: that runs the last wishes of all native code first, and could wait for the thread that hangs. */
    override fun end() = Process.killProcess(Process.myPid())
}

/**
 * Makes the one core of the process. To be called in `Application.onCreate`, on the main thread, before the first screen. **It begins with
 * the first screen, just before that is made, or with the first command.** A process that Android has started for an alert opens nothing.
 *
 * **Null in every process but the app's own.** Android makes the application anew in each of them, for example in the one that shows a
 * page of a Fonso. A second core there would open the same files, count itself as the app in front, and hand its keys to a process that
 * was made to have none. So whoever gets null does nothing else either.
 *
 * @param notifications the app's notifications.
 * @param sizes how large the pictures are on the display as it is now. The look of the app decides it.
 * @param world which way of the test world to play: `story`, `still`, `empty` or `chance:` with a number. Only a debug build has
 *   one, in the place of real computers, and every other build ignores it. The demo that a person can begin is another one.
 * @param appLanguage reads the language marker from the app's resource table.
 * @param forgetPictures drops all pictures that the app has in memory. It's called on a thread of the core, when the phone has left
 *   its account.
 */
fun startCore(
    application: Application,
    appVersion: String,
    notifications: Notifications,
    sizes: Sizes,
    world: String? = null,
    appLanguage: (() -> String)? = null,
    forgetPictures: () -> Unit = {},
): Core? {
    if (Application.getProcessName() != application.packageName) return null
    val main = Handler(Looper.getMainLooper())
    val folder = coreFolder(application)
    val setup = Core.Setup(
        folder = folder,
        own = Core.Folders(
            store = File(folder, "store"),
            alerts = alertsFolder(folder),
            cache = application.cacheDir,
            outgoing = File(application.filesDir, "outgoing"),
            voice = File(application.filesDir, "voice"),
        ),
        demoFolder = File(application.cacheDir, "demo"),
        sizes = sizes,
        decimalMark = if (DecimalFormatSymbols.getInstance().decimalSeparator == ',') DecimalMark.Comma else DecimalMark.Point,
        appVersion = appVersion,
        hasMicrophone = application.packageManager.hasSystemFeature(PackageManager.FEATURE_MICROPHONE),
        world = world,
        notifications = notifications,
        appLanguage = appLanguage,
    ) { main.post(it) }
    lateinit var core: Core
    // Nothing is signalled before the core has asked for the state of the phone, and that is after `start`.
    val phone = AndroidPhone(application, forgetPictures) { core.signal(it) }
    // The same name as in the lines of the Rust side.
    core = Core({ NativeLibrary }, phone, setup) { Log.i("alfonso-core", it) }
    application.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
        // The first sign of a screen, before any code of ours runs for it. So the core is on its way while the screen is being made.
        override fun onActivityPreCreated(activity: Activity, savedInstanceState: Bundle?) {
            application.unregisterActivityLifecycleCallbacks(this)
            core.start()
        }

        override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
        override fun onActivityStarted(activity: Activity) = Unit
        override fun onActivityResumed(activity: Activity) = Unit
        override fun onActivityPaused(activity: Activity) = Unit
        override fun onActivityStopped(activity: Activity) = Unit
        override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
        override fun onActivityDestroyed(activity: Activity) = Unit
    })
    return core
}
