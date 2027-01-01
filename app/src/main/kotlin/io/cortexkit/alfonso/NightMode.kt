package io.cortexkit.alfonso

import android.app.UiModeManager
import android.content.Context
import android.content.res.Configuration
import android.content.res.Resources
import android.os.Build
import androidx.core.content.edit
import io.cortexkit.alfonso.settings.Appearance
import io.cortexkit.alfonso.ui.WaysOut

/**
 * Light or dark, or as the rest of the phone. It's kept in a file of its own and not in the database of the app's Rust part, because the first
 * thing that is drawn has it already, long before that part has opened anything.
 */
internal class NightMode(private val context: Context) {
    private val file by lazy { context.getSharedPreferences("look", Context.MODE_PRIVATE) }

    /** What somebody has chosen in the demo. It's only for the demo and only in memory, and the look of the real app stays as it is. */
    @Volatile private var inDemo: Appearance? = null

    /** Reads a file, so not on the main thread. */
    fun read(): Appearance = inDemo ?: file.getString(APPEARANCE, null).let { saved -> Appearance.entries.find { it.name == saved } } ?: Appearance.System

    /**
     * Android then makes the screens anew by itself. Before Android 12 it can't, and whoever calls this has to do it.
     *
     * @return whether that is so.
     */
    fun choose(appearance: Appearance): Boolean {
        if (!WaysOut.areOpen) {
            inDemo = appearance
            return true
        }
        file.edit(commit = true) { putString(APPEARANCE, appearance.name) }
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return true
        val mode = when (appearance) {
            // For one app this doesn't mean "by the time of day", but as the phone is.
            Appearance.System -> UiModeManager.MODE_NIGHT_AUTO
            Appearance.Light -> UiModeManager.MODE_NIGHT_NO
            Appearance.Dark -> UiModeManager.MODE_NIGHT_YES
        }
        // Android remembers it, and even the empty window before the first page has the right color.
        context.getSystemService(UiModeManager::class.java).setApplicationNightMode(mode)
        return false
    }

    /** The demo is over. Returns whether it had a look of its own, and then the screen has to be made anew. */
    fun forgetsDemo(): Boolean = (inDemo != null).also { inDemo = null }

    /**
     * What a screen has to be told before it draws anything: the look that was chosen in the demo, and on an old Android also that of the app, which it
     * doesn't remember. Null when there's nothing to tell.
     */
    fun overrides(): Configuration? {
        inDemo?.let { return configuration(if (it == Appearance.System) Resources.getSystem().configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK else it.mode) }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) return null
        // The start of the process has begun to read the file (Screens.kt), so this waits for a few letters at most. Without them the screen
        // would begin in the wrong colors.
        val chosen = read()
        return if (chosen == Appearance.System) null else configuration(chosen.mode)
    }

    private val Appearance.mode get() = if (this == Appearance.Dark) Configuration.UI_MODE_NIGHT_YES else Configuration.UI_MODE_NIGHT_NO

    /** A new configuration says that letters have their ordinary size. 0 means that nothing is said about them. */
    private fun configuration(mode: Int) = Configuration().apply { fontScale = 0f; uiMode = mode }

    private companion object {
        const val APPEARANCE = "appearance"
    }
}
