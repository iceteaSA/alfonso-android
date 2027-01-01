package io.cortexkit.alfonso.push

import android.app.Activity
import android.app.Application
import android.content.ComponentCallbacks2
import android.content.Intent
import android.content.res.Configuration
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import io.cortexkit.alfonso.bridge.AlertsAre
import io.cortexkit.alfonso.bridge.Came
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Notifications
import io.cortexkit.alfonso.bridge.OnDisplay
import io.cortexkit.alfonso.bridge.PushAddress
import io.cortexkit.alfonso.bridge.alertFile
import io.cortexkit.alfonso.bridge.alerts.Gone
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.bridge.alerts.Show
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.alerts.Ticket
import io.cortexkit.alfonso.host.saysLowMemory
import io.cortexkit.alfonso.host.unwrapKey
import java.io.File
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/**
 * The alerts of the app: what Google brings, what stands on the screen, and what a tap opens. There is one in the process.
 *
 * `Application.onCreate` makes it, gives it to `startCore`, and then calls [begin] with the core. Until then it does nothing.
 *
 * **A message needs no core.** Google starts a process for it, [AlertService] hands it over, and what it needs lies in a file of its own.
 * A core that runs in the same process hears of it afterwards.
 *
 * The screens give two functions, [isSeen] and [open], and hand each intent of the start page to [tapped].
 *
 * @param appVersion the one that `startCore` gets, too.
 * @param project null in a build without alerts.
 * @param startPage the page that a tap opens.
 */
class PhoneAlerts(
    private val application: Application,
    appVersion: String,
    project: GoogleProject?,
    startPage: Class<out Activity>,
) : Notifications {
    /**
     * Whether the person has exactly this in front of them: the page of this question or approval, or the post itself. A room that is scrolled
     * far up, or lies behind another page, hasn't shown a post. An alert about it then doesn't show.
     *
     * It's called on another thread than the main one, only while a screen of the app is in front, and must only read what is ready.
     */
    @Volatile var isSeen: (Target) -> Boolean = { false }

    /**
     * Gets the ticket and target of a tap on the main thread, including one that came before the function was set. Navigation keeps
     * the ticket until the page can open, and ignores repeated taps of the same ticket.
     */
    var open: ((Ticket, Target) -> Unit)? = null
        set(value) {
            field = value
            if (value != null) tapped.also { tapped = null }?.let { value(it.first, it.second) }
        }

    /** The last one that nobody has taken yet. Only the main thread has it. */
    private var tapped: Pair<Ticket, Target>? = null
    private val replaced = mutableSetOf<Ticket>()

    private val main = Handler(Looper.getMainLooper())
    private val file = alertFile(application, appVersion)
    private val key = OpenedKey { unwrapKey(application, it) }
    private val display = AndroidDisplay(application, File(application.cacheDir, "pictures"), startPage)
    private val desk = AlertDesk(file, display, key, AroundHere())
    private val google: Google = Firebase(application, project, ::note)

    /** Whatever doesn't come on Google's own thread is done on this one, in its order. It's there only while there's something to do. */
    private val worker = ThreadPoolExecutor(1, 1, 5, TimeUnit.SECONDS, LinkedBlockingQueue()) { Thread(it, "alerts") }
        .apply { allowCoreThreadTimeOut(true) }

    @Volatile private var core: Core? = null

    /** How many screens the person can touch. There are two for a moment when one follows another. */
    @Volatile private var screens = 0

    /** Where Google finds this app, once it has said so in this process. */
    @Volatile private var address: String? = null

    /** What the core has heard last. Only for not saying the same twice, so it counts from its last look on. */
    @Volatile private var told: AlertsAre? = null

    /** To be called once, on the main thread, before the first screen. */
    fun begin(core: Core) {
        this.core = core
        ofThisProcess = this
        application.registerComponentCallbacks(memory)
        application.registerActivityLifecycleCallbacks(life)
    }

    /**
     * The start page was opened with this intent. To be called for each one, also when Android makes the page anew and gives it the old one:
     * the ticket isn't used up until navigation says so. **Nothing else of an intent may ever decide what is opened,** because any app
     * can start that page.
     */
    fun tapped(intent: Intent?) {
        val ticket = Ticket(ticketOf(intent) ?: return)
        worker.execute {
            val target = file.tap(ticket) ?: return@execute
            main.post {
                if (ticket in replaced) return@post
                val open = open
                if (open != null) {
                    open(ticket, target)
                } else if (tapped?.first != ticket) {
                    tapped?.first?.let(::replacesTap)
                    tapped = ticket to target
                }
            }
        }
    }

    /** The page has opened or a later tap has taken its place. */
    fun wasOpened(ticket: Ticket) = worker.execute { file.wasOpened(ticket) }

    private fun replacesTap(ticket: Ticket) {
        // A lookup of the old ticket may already be on its way to the main thread. Discard it until deletion has run.
        replaced += ticket
        worker.execute {
            file.wasOpened(ticket)
            main.post { replaced -= ticket }
        }
    }

    /**
     * For the page of the settings about it: whether anything can come to this phone at all, and which groups the person has left on.
     *
     * @param then is called on the main thread.
     */
    fun standing(then: (canArrive: Boolean, groups: List<Pair<Group, Boolean>>) -> Unit) = worker.execute {
        val canArrive = google.isThere()
        val groups = display.groups()
        main.post { then(canArrive, groups) }
    }

    // ---- From Google ----

    /** On a thread that may wait. Returns when the alert is on the screen. */
    internal fun arrived(came: Came) {
        val language = application.getString(io.cortexkit.alfonso.words.R.string.app_language)
        desk.arrived(came, language)?.let { core?.hears(it) }
    }

    internal fun isAt(address: String) {
        this.address = address
        worker.execute { tellWhatIsNew() }
    }

    // ---- For the core ----

    override fun look(then: (OnDisplay) -> Unit) = worker.execute {
        val display = desk.look {
            howTheyStand().also {
                told = it
                // At each start and each return: Google may give another address by now, and an old registration ends after a while.
                if (it !is AlertsAre.NotAvailable && it !is AlertsAre.NotAllowed) google.register()
            }
        }
        then(display)
    }

    override fun show(show: Show, receipt: Long) = worker.execute { desk.show(show, receipt) }
    override fun takeAway(gone: List<Gone>) = worker.execute { desk.takeAway(gone) }
    override fun takeAllAway() {
        worker.submit { desk.takeAllAway() }.get()
    }

    // ---- How alerts stand ----

    /** Null when Google has yet to say where it finds this app. */
    private fun howTheyStand(): AlertsAre? = when {
        !google.isThere() -> AlertsAre.NotAvailable
        !display.isAllowed() -> AlertsAre.NotAllowed
        else -> address?.let { AlertsAre.Address(PushAddress(it)) }
    }

    /** The person comes back from Android's question or from its settings, or Google has said something. */
    private fun tellWhatIsNew() {
        // No alert ever comes to a demo, so neither Android nor Google is asked about them. The next core of the real app looks by itself.
        if (core?.isDemo?.value == true) return
        val now = try {
            howTheyStand()
        } catch (e: RuntimeException) {
            return note("how alerts stand: ${e.javaClass.name}")
        }
        if (now == told) return
        told = now
        if (now == null) google.register() else core?.alertsAre(now)
    }

    private val life = object : Application.ActivityLifecycleCallbacks {
        override fun onActivityResumed(activity: Activity) {
            screens++
            worker.execute { tellWhatIsNew() }
        }

        override fun onActivityPaused(activity: Activity) {
            screens--
        }

        override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
        override fun onActivityStarted(activity: Activity) = Unit
        override fun onActivityStopped(activity: Activity) = Unit
        override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
        override fun onActivityDestroyed(activity: Activity) = Unit
    }

    private val memory = object : ComponentCallbacks2 {
        override fun onTrimMemory(level: Int) {
            if (saysLowMemory(level)) key.forget()
        }

        @Deprecated("Android 14 and newer don't call it any more, older ones do.")
        override fun onLowMemory() = key.forget()
        override fun onConfigurationChanged(newConfig: Configuration) = Unit
    }

    private inner class AroundHere : Around {
        override fun steady() = SystemClock.elapsedRealtime()
        override fun timeOfDay() = System.currentTimeMillis()
        override fun pause(milliseconds: Long) = Thread.sleep(milliseconds)
        override fun isSeen(target: Target) = screens > 0 && this@PhoneAlerts.isSeen(target)
        override fun note(line: String) = this@PhoneAlerts.note(line)
    }

    private fun note(line: String) {
        Log.i("alfonso-alerts", line)
    }

    internal companion object {
        /** Null in a process that has no core, such as the one of a single page. */
        @Volatile var ofThisProcess: PhoneAlerts? = null
            private set
    }
}
