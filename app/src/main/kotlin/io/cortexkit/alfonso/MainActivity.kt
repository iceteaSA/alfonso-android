package io.cortexkit.alfonso

import android.annotation.SuppressLint
import android.app.Activity
import android.app.KeyguardManager
import android.content.Context
import android.content.ActivityNotFoundException
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.view.View
import android.view.KeyEvent
import android.view.KeyboardShortcutGroup
import android.view.Menu
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.page.Pages
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.ui.AlfonsoLook
import io.cortexkit.alfonso.ui.LocalWindowLayout
import io.cortexkit.alfonso.ui.windowLayout

/** The only screen of the app. All pages live in it, see [AppScreens]. */
class MainActivity : ComponentActivity() {
    internal var deskKeys: DeskKeys? = null
    internal var hasSetupAndroidPage by mutableStateOf(false)
    private val setupAndroidPage = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { hasSetupAndroidPage = false }

    /** A chooser or system settings can stop this activity without the person leaving setup. */
    internal fun showsSetupAndroidPage(intent: Intent) {
        hasSetupAndroidPage = true
        try {
            setupAndroidPage.launch(intent)
        } catch (error: ActivityNotFoundException) {
            hasSetupAndroidPage = false
            throw error
        }
    }

    // Android lets every screen take the keys first. The library only marks its own version of this function as its own.
    @SuppressLint("RestrictedApi")
    override fun dispatchKeyEvent(event: KeyEvent): Boolean = deskKeys?.pressed(event) == true || super.dispatchKeyEvent(event)

    override fun onProvideKeyboardShortcuts(data: MutableList<KeyboardShortcutGroup>, menu: Menu?, deviceId: Int) {
        super.onProvideKeyboardShortcuts(data, menu, deviceId)
        deskKeys?.listed()?.let { data += it }
    }

    override fun attachBaseContext(newBase: Context) {
        super.attachBaseContext(newBase)
        (newBase.applicationContext as AlfonsoApplication).nightMode.overrides()?.let(::applyOverrideConfiguration)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        drawsBehindSystemBars()
        if (isWeakPhone()) asksForSixtyPictures()
        val app = application as AlfonsoApplication
        val screens = app.screens
        screens.goesOn(savedInstanceState)
        // Before anything is drawn.
        screens.callPlace.follows(::setShowWhenLocked)
        setContent {
            val size = LocalWindowInfo.current.containerSize
            val layout = with(LocalDensity.current) { windowLayout(size.width.toDp(), size.height.toDp()) }
            if (size.width > 0 && size.height > 0) SideEffect { screens.laysOut(layout) }
            val isDemo by app.core.isDemo.collectAsStateWithLifecycle()
            LaunchedEffect(isDemo) { if (!isDemo && app.nightMode.forgetsDemo()) recreate() }
            CompositionLocalProvider(LocalWindowLayout provides layout) {
                AlfonsoLook(screens.moments, screens.faces, above = { if (isDemo) DemoAbove(app.core) else CallAbove(app.core, screens.callPlace) }) {
                    WithOffers(app.core) {
                        CallsOver(app.core, screens.navigator, app.calls, screens.callPlace) { AppScreens(app.core, screens.navigator, screens.open, screens.says, screens.putOff, screens.lastTime) }
                    }
                }
            }
        }
        // An activity that Android has made anew gets its old intent again, and nobody has tapped anything then.
        if (savedInstanceState == null && intent.action == SHOW_CALL) screens.callPlace.opens()
        app.alerts.tapped(intent)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        val app = application as AlfonsoApplication
        if (!app.core.isDemo.value) return app.screens.keeps(outState)
        // Android keeps this when it ends the app, and the demo is over then. Nothing of it may come back, also no word in a field.
        if (!isChangingConfigurations) outState.clear()
    }

    /** A tapped alert, while this page is there already. */
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val app = application as AlfonsoApplication
        app.alerts.tapped(intent)
        if (intent.action == SHOW_CALL) app.screens.callPlace.opens()
    }

    /** The dialogs for files lie over this page, so what the person has chosen comes here. */
    @Deprecated("Android's newer way needs its launcher before the page starts, and the core orders these pages at any time.")
    @Suppress("DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        (application as AlfonsoApplication).androidPages.result(requestCode, resultCode, data)
    }

    override fun onStart() {
        super.onStart()
        val app = application as AlfonsoApplication
        app.screens.isUp = true
        app.screens.navigator.returnsToSetup()?.let { app.core.command(Kind.Account(OnAccount.SetupReturned(it))) }
        Pages.appShows = true
        if (!app.core.isDemo.value) app.exchange.shortcuts.again()
        app.screens.says.look()
        looksAtLock()
    }

    override fun onStop() {
        val app = application as AlfonsoApplication
        app.screens.isUp = false
        Pages.appShows = false
        app.screens.callPlace.isLeft()
        // Nobody sees the question before a call any more. A turn of the phone only makes this page anew.
        if (!isChangingConfigurations) app.screens.callPlace.run { consent?.let(::declines) }
        super.onStop()
        // While Android shows a page for the core, such as one for choosing a file, the person is about to come back with an answer. And a display
        // that has gone dark is still this app's. During a call the app goes on in the back, and a change of its icon could end both.
        val isBusy = app.core.sheets.value.isNotEmpty() || app.screens.callPlace.page != null
        val hasLeft = !isChangingConfigurations && !isBusy && getSystemService(PowerManager::class.java).isInteractive
        app.screens.navigator.setupWentBehind(hasLeft && !hasSetupAndroidPage)
        if (hasLeft && !app.core.isDemo.value) app.screens.settings.leaves()
    }

    /** Whoever unlocks the phone over the page of a call never leaves the page. Android's own page for it takes the focus, and gives it back. */
    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) looksAtLock()
    }

    private fun looksAtLock() {
        val app = application as AlfonsoApplication
        // Only a call lies over a locked phone, and the demo has none.
        if (!app.core.isDemo.value) app.screens.callPlace.looks(getSystemService(KeyguardManager::class.java).isKeyguardLocked)
    }
}

/**
 * Lets a window take the whole screen, also behind Android's bars. Android 15 and later do this by themselves, and so
 * both calls count as outdated there. Each one is still the only way on the Android it is made for.
 */
@Suppress("DEPRECATION")
internal fun Activity.drawsBehindSystemBars() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
        window.setDecorFitsSystemWindows(false)
        window.attributes = window.attributes.apply {
            layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
        }
    } else {
        // Android 10 knows only the old flags. "or" keeps the ones that the theme sets for dark icons in the bars.
        window.decorView.systemUiVisibility = window.decorView.systemUiVisibility or
            View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
            View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
            View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
    }
}
