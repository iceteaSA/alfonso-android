package io.cortexkit.alfonso

import android.app.Application
import android.content.ComponentName
import android.content.Intent
import android.content.res.Configuration
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Sizes
import io.cortexkit.alfonso.bridge.startCore
import io.cortexkit.alfonso.exchange.Exchange
import io.cortexkit.alfonso.page.Pages
import io.cortexkit.alfonso.push.GoogleProject
import io.cortexkit.alfonso.push.PhoneAlerts
import io.cortexkit.alfonso.sheets.AndroidPages
import io.cortexkit.alfonso.words.R as Words
import kotlin.math.roundToInt

/** Holds the one core of the app. Screens come and go, and it stays. In the processes of single pages there is none. */
open class AlfonsoApplication : Application() {
    /** Which invented computers stand in the place of real ones. Null in the released app. A test of the whole app says another one. */
    protected open val world: String? get() = BuildConfig.WORLD

    /** The project at Google through which alerts come. A test has none. */
    protected open val project: GoogleProject? get() = BuildConfig.FIREBASE?.let { (number, id, app, key) -> GoogleProject(number, id, app, key) }

    lateinit var core: Core
        private set

    /** What Google brings, and what a tap on it opens. */
    lateinit var alerts: PhoneAlerts
        private set

    /** The pages of the web that a document can be. */
    lateinit var webPages: WebPages
        private set

    /** The one door for a web link in a text, with the sheet it asks with. */
    internal val linksInTexts by lazy { LinksInTexts { address -> exchange.follow(this, address) } }

    /** The form in which somebody reports what a Fonso wrote. */
    internal val reports = Reports()

    /** Everything that comes in from other apps and goes out to them. */
    lateinit var exchange: Exchange
        private set

    /** The color of the app's icon. Whoever changes it tells [Exchange.shortcuts] afterwards. */
    val icon by lazy { AppIcon(this) }

    /** Light or dark, as the person wants the app. */
    internal val nightMode by lazy { NightMode(this) }

    /** What Android shows over the app for the core: the check of the person, and the ways to sign in. */
    lateinit var androidPages: AndroidPages
        private set

    /** Sends what waits while the app is closed, see [jobsForWhatWaits]. Null in the processes without a core. */
    internal var whatWaits: WhatWaits? = null
        private set

    /** What a page needs of the recorder and of the calls. The core orders both, whatever page is shown. */
    lateinit var recorder: RecorderForCore
        private set
    lateinit var calls: CallsForCore
        private set

    /** What the pages of [MainActivity] need, and what outlives it. */
    internal lateinit var screens: Screens
        private set

    override fun onCreate() {
        super.onCreate()
        // Before the first screen, because the core counts the screens that start. Android also starts the app only for an alert. Then none
        // of this opens a file.
        val version = "${BuildConfig.VERSION_NAME} (${BuildConfig.VERSION_CODE})"
        alerts = PhoneAlerts(this, version, project, MainActivity::class.java)
        core = startCore(
            this, version, alerts, pictureSizes(resources.displayMetrics.density), world,
            appLanguage = { getString(Words.string.app_language) },
        ) ?: return
        whatWaits = jobsForWhatWaits(this, core, send = { then -> core.command(Kind.SendWhatWaits) { then() } }, end = core::workEnds)
        alerts.begin(core)
        recorder = recorderFor(this, core)
        calls = callsFor(this, core)
        // Whoever shares something from another app gets no question there that began in this one. And before the lock with a call, nobody is asked
        // anything: it may be a stranger.
        androidPages = AndroidPages(this, core, BuildConfig.GOOGLE_CLIENT) { it !is ShareActivity && !screens.callPlace.isLocked }
        webPages = WebPages(core)
        Pages.files = webPages
        Pages.onScreen = core::isShownElsewhere
        exchange = Exchange(
            context = this,
            core = core,
            shareWindow = ComponentName(this, ShareActivity::class.java),
            isShareOffered = BuildConfig.OFFERS_SHARE,
            entry = { icon.component(this) },
            // The page of the Fonso can't be opened yet. So a tap on the start screen opens the app, which finds the name here later.
            opens = { Intent(Intent.ACTION_VIEW, null, this, MainActivity::class.java).putExtra(FONSO, it.text) },
        )
        // After everything that it uses.
        screens = Screens(this, core)
        recorder.page = HeardByFields(screens.writings)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        if (::core.isInitialized) core.appLanguageChanged()
    }
}

/** In an intent for [MainActivity]: the Fonso that was tapped on the start screen. */
internal const val FONSO = "fonso"

/** How large the core draws the Fonsos' pictures: as large as the largest place in which the screens show each of them, see `FaceSize`. */
private fun pictureSizes(density: Float): Sizes {
    fun pixels(size: Int) = (size * density).roundToInt().toLong()
    return Sizes(
        // The board shows the picture of the dock, and larger than the dock itself does.
        dock = pixels(96),
        // What a question, a sheet or the creature's panel is about.
        sheet = pixels(56),
        // Every row, and the small faces in lines and posts.
        list = pixels(38),
        call = pixels(250),
        look = pixels(148),
    )
}
