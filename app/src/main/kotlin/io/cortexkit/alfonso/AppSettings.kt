package io.cortexkit.alfonso

import android.app.Activity
import android.icu.util.TimeZone as Zones
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.push.AlertPermission
import io.cortexkit.alfonso.settings.Appearance
import io.cortexkit.alfonso.settings.IconFacts
import io.cortexkit.alfonso.settings.IconLook
import io.cortexkit.alfonso.settings.LicensesFacts
import io.cortexkit.alfonso.settings.LookFacts
import io.cortexkit.alfonso.settings.NotificationFacts
import io.cortexkit.alfonso.settings.OnLook
import io.cortexkit.alfonso.settings.readLicenses
import io.cortexkit.alfonso.ui.WaysOut
import java.util.concurrent.Executor

/**
 * What the settings show that no computer and no account knows: how the app looks, what Android allows it, and what it's made of. Each is asked
 * for when its page appears, on [worker].
 */
@Stable
internal class AppSettings(private val app: AlfonsoApplication, private val worker: Executor, private val main: Executor) {
    var look by mutableStateOf<LookFacts?>(null)
        private set
    var zones by mutableStateOf<io.cortexkit.alfonso.settings.Zones?>(null)
        private set
    var licenses by mutableStateOf<LicensesFacts?>(null)
        private set

    /** Whether Android shows notifications of this app. */
    var permission by mutableStateOf<AlertPermission?>(null)
        private set
    private var groups by mutableStateOf<Pair<Boolean, List<Pair<Group, Boolean>>>?>(null)

    /** @param cantBeOpened whether the core has lost the key that opens alerts, so that none can be shown. */
    fun notifications(cantBeOpened: Boolean): NotificationFacts? {
        val (canArrive, groups) = groups ?: return null
        return NotificationFacts(canArrive, isAllowed = (permission ?: return null) == AlertPermission.Allowed, groups, cantBeOpened)
    }

    /** @param number of the open page of the connection log. */
    fun record(core: Core, number: Long) = RecordRead(core, number, app.exchange.givingOut, worker, main)

    fun looksAtLook() = worker.execute { shows(app.nightMode.read(), hasFailed = false) }

    /** To be called whenever the person may have come from Android's settings or from its question. */
    fun looksAtNotifications(activity: Activity) {
        AlertPermission.look(activity) { permission = it }
        app.alerts.standing { canArrive, all -> groups = canArrive to all }
    }

    fun looksAtZones() = worker.execute {
        val here = Zones.getDefault().id
        // Without the short names of old, such as "EST5EDT", which no list for people has. The phone's own is there in any case.
        val all = Zones.getAvailableIDs(Zones.SystemTimeZoneType.CANONICAL_LOCATION, null, null).filter { '/' in it } + here
        val sorted = all.distinct().sorted()
        main.execute { zones = io.cortexkit.alfonso.settings.Zones(here, sorted) }
    }

    fun looksAtLicenses() = worker.execute {
        val read = try {
            app.assets.open("licenses.json").use(::readLicenses)
        } catch (_: java.io.IOException) {
            LicensesFacts.Failed
        }
        main.execute { licenses = read }
    }

    /** They are two megabytes, and the person has left their page. */
    fun forgetsLicenses() {
        licenses = null
    }

    fun does(what: OnLook, activity: Activity) = worker.execute {
        when (what) {
            is OnLook.Appears -> {
                val isToBeMadeAnew = app.nightMode.choose(what.appearance)
                shows(what.appearance, hasFailed = false)
                if (isToBeMadeAnew) main.execute(activity::recreate)
            }
            is OnLook.Icon -> shows(app.nightMode.read(), hasFailed = !app.icon.choose(IconColor.entries.first { it.id == what.look.id }))
            // Nothing in the app vibrates yet, so nothing offers it.
            is OnLook.Vibrates -> Unit
        }
    }

    private fun shows(appearance: Appearance, hasFailed: Boolean) {
        // The icon belongs to the phone and not to the demo, so nobody chooses it there.
        if (!WaysOut.areOpen) return main.execute { look = LookFacts(appearance, vibrates = null, icon = null) }
        val chosen = app.icon.present
        val offered = app.icon.choices.map { color -> IconLook.entries.first { it.id == color.id } }
        val icon = IconFacts(IconLook.entries.first { it.id == chosen.id }, offered, isWaiting = app.icon.aliasThatIsOn() != chosen.alias, hasFailed)
        main.execute { look = LookFacts(appearance, vibrates = null, icon) }
    }

    /** The person has left the app. Only now the icon changes, because some versions of Android end the app at that moment. */
    fun leaves() = worker.execute {
        val before = app.icon.aliasThatIsOn()
        app.icon.applyWhenLeaving()
        // Android shows the shortcuts of the icon that is on, and none of the one before.
        if (app.icon.aliasThatIsOn() != before) main.execute { app.exchange.shortcuts.again() }
    }
}
