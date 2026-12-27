package io.cortexkit.alfonso

import android.view.KeyEvent
import android.view.KeyboardShortcutGroup
import android.view.KeyboardShortcutInfo
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.ui.rememberHasDismissibleSurface
import io.cortexkit.alfonso.words.R

/** Registers shortcuts only while the ordinary desk frame is available. */
@Composable
internal fun DeskInput() {
    val activity = LocalActivity.current as? MainActivity ?: return
    val surface = rememberHasDismissibleSurface()
    val keys = remember(activity, surface) { DeskKeys(activity, surface) }
    DisposableEffect(activity, keys) {
        activity.deskKeys = keys
        onDispose { if (activity.deskKeys === keys) activity.deskKeys = null }
    }
}

internal class DeskKeys(private val activity: MainActivity, private val hasSurface: () -> Boolean) {
    private val app get() = activity.application as AlfonsoApplication
    private val navigator get() = app.screens.navigator

    fun pressed(event: KeyEvent): Boolean {
        if (app.screens.callPlace.isShown) return false
        val where = navigator.where.value
        val covered = where.sheet != null || hasSurface()
        if (event.keyCode == KeyEvent.KEYCODE_ESCAPE && event.hasNoModifiers() && covered) {
            if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) activity.onBackPressedDispatcher.onBackPressed()
            return true
        }
        if (covered || app.core.pages.verify.value?.page != null || app.core.pages.app.value?.facts?.leaving != null) return false
        if (!event.hasModifiers(KeyEvent.META_CTRL_ON) || event.action != KeyEvent.ACTION_DOWN) return false
        val action: () -> Unit = when (event.keyCode) {
            KeyEvent.KEYCODE_0 -> app.screens::showsAllAtDesk
            in KeyEvent.KEYCODE_1..KeyEvent.KEYCODE_9 -> {
                val row = app.core.pages.home.value?.rows?.getOrNull(event.keyCode - KeyEvent.KEYCODE_1) ?: return false
                ({ app.screens.picksAtDesk(row.fonso) })
            }
            KeyEvent.KEYCODE_B -> ({ navigator.open(Sheet.Bell) })
            KeyEvent.KEYCODE_F -> {
                if (where.above.isNotEmpty() || where.isAll || where.pane == Pane.Details) return false
                val fonso = app.core.pages.home.value?.facts?.chosen ?: return false
                val chat = app.core.pages.chat.value?.takeIf { app.screens.chats.isOf(it, fonso) } ?: return false
                ({ navigator.open(Destination.SearchInChat(fonso, chat.number)) })
            }
            else -> return false
        }
        if (event.repeatCount == 0) action()
        return true
    }

    fun listed(): KeyboardShortcutGroup {
        fun named(label: Int, code: Int, modifiers: Int = KeyEvent.META_CTRL_ON) = KeyboardShortcutInfo(activity.getString(label), code, modifiers)
        val shortcuts = buildList {
            add(named(R.string.history_all_fonsos, KeyEvent.KEYCODE_0))
            app.core.pages.home.value?.rows.orEmpty().take(9).forEachIndexed { at, row ->
                add(KeyboardShortcutInfo(row.name ?: activity.getString(R.string.fonso), KeyEvent.KEYCODE_1 + at, KeyEvent.META_CTRL_ON))
            }
            add(named(R.string.bell_title, KeyEvent.KEYCODE_B))
            add(named(R.string.chat_search, KeyEvent.KEYCODE_F))
            add(named(R.string.writing_send, KeyEvent.KEYCODE_ENTER))
            add(named(R.string.page_close, KeyEvent.KEYCODE_ESCAPE, 0))
        }
        return KeyboardShortcutGroup(activity.getString(R.string.menu_fonsos), shortcuts)
    }
}
