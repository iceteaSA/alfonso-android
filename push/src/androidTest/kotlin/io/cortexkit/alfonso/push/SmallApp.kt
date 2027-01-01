package io.cortexkit.alfonso.push

import android.app.Activity
import android.app.Application
import android.content.Intent
import android.os.Bundle
import android.util.Log
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Sizes
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.startCore
import java.util.Collections
import java.util.concurrent.atomic.AtomicInteger

internal const val VERSION = "test"

/** An app like the real one, as far as alerts are concerned. Its core lives in the demo's world. */
class SmallApp : Application() {
    internal lateinit var alerts: PhoneAlerts
    internal lateinit var core: Core

    override fun onCreate() {
        super.onCreate()
        alerts = PhoneAlerts(this, VERSION, null, StartPage::class.java)
        val sizes = Sizes(dock = 96, sheet = 72, list = 48, call = 250, look = 148)
        core = startCore(this, VERSION, alerts, sizes, "story") ?: return
        alerts.begin(core)
    }
}

/** An empty page that remembers what tapped alerts have led to. `scripts/alerts-on-phone.py` reads the lines. */
class StartPage : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        arrives(intent)
        val alerts = (application as SmallApp).alerts
        alerts.open = { ticket, target ->
            opened += target
            alerts.wasOpened(ticket)
            Log.i("alfonso-alerts-test", "opened ${target.javaClass.simpleName}")
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        arrives(intent)
    }

    private fun arrives(intent: Intent) {
        last = intent
        (application as SmallApp).alerts.tapped(intent)
        starts.incrementAndGet()
    }

    override fun onResume() {
        super.onResume()
        isInFront = true
    }

    override fun onPause() {
        super.onPause()
        isInFront = false
    }

    override fun onRequestPermissionsResult(request: Int, permissions: Array<String>, results: IntArray) {
        if (request == AlertPermission.REQUEST) answers.incrementAndGet()
    }

    override fun onStart() {
        super.onStart()
        page = this
    }

    companion object {
        val opened: MutableList<Target> = Collections.synchronizedList(ArrayList())
        val starts = AtomicInteger()
        val answers = AtomicInteger()
        @Volatile var last: Intent? = null
        @Volatile var page: StartPage? = null
        @Volatile var isInFront = false
    }
}
