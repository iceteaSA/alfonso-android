package io.cortexkit.alfonso.ui

import android.annotation.SuppressLint
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.text.contextmenu.data.TextContextMenuKeys
import androidx.compose.foundation.text.contextmenu.data.TextContextMenuSeparator
import androidx.compose.foundation.text.contextmenu.modifier.filterTextContextMenuComponents
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.AndroidClipboard
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.platform.Clipboard

/**
 * Whether the ways out of the app are open. **Whatever would ask Android for something, open another app or put something where another app finds it
 * looks here first.** They are closed for as long as the app shows its demo, in which nothing leaves the phone and nothing stays behind.
 *
 * - A button that is only for something outside isn't drawn while they are closed: [areOpen]. Compose draws anew when that changes.
 * - What can't be left out, such as a link in the middle of a sentence, asks [leads] when it's tapped. The person then reads why nothing opens.
 *
 * There is one for the whole process, as there is one core. So a door can ask it wherever it is, and none is forgotten because a page above it
 * hasn't handed the answer on.
 */
object WaysOut {
    private var isClosed by mutableStateOf(false)
    private var isAsked by mutableStateOf(false)

    /** What was cut or copied in a field with the keys of a real keyboard while the ways were closed. */
    private var kept: ClipEntry? = null

    val areOpen get() = !isClosed

    /** Somebody has tapped on something that leads outside, and has to read why it doesn't. The frame of the app says it and then [hasSaid]. */
    val says get() = isAsked

    fun closes() {
        isClosed = true
    }

    fun opens() {
        isClosed = false
        isAsked = false
        kept = null
    }

    fun hasSaid() {
        isAsked = false
    }

    /** For a door that somebody has just tapped: whether it may open. If not, the frame says why. */
    fun leads(): Boolean = areOpen.also { if (!it) isAsked = true }

    /**
     * Puts words on the clipboard. Other apps can read it, and some keyboards keep what was on it for days, so nothing goes there while the
     * ways are closed.
     *
     * @return whether they are there. If not, the frame has said why.
     */
    fun copies(context: Context, clip: ClipData): Boolean {
        if (!leads()) return false
        context.getSystemService(ClipboardManager::class.java).setPrimaryClip(clip)
        return true
    }

    /**
     * The clipboard of the fields while the ways are closed. What is cut there comes back with "paste", or a line would be lost, and Android never
     * hears of it. What the person has brought along from elsewhere can be pasted as always.
     */
    @SuppressLint("VisibleForTests") // The menu of a field ends the app with any other kind of clipboard.
    private class Inside(private val real: AndroidClipboard) : AndroidClipboard by real {
        override suspend fun getClipEntry(): ClipEntry? = kept ?: real.getClipEntry()

        override suspend fun setClipEntry(clipEntry: ClipEntry?) {
            kept = clipEntry
        }
    }

    @SuppressLint("VisibleForTests")
    internal fun clipboard(real: Clipboard): Clipboard = if (areOpen || real !is AndroidClipboard) real else Inside(real)

    /**
     * The menu over marked words without everything that hands them to somebody else. Android puts other apps into it, such as one that translates,
     * and also the ways to call a number or to open an address that is in the words.
     */
    internal fun Modifier.keepsWordsInside(): Modifier = if (areOpen) this else filterTextContextMenuComponents {
        it is TextContextMenuSeparator || it.key == TextContextMenuKeys.PasteKey || it.key == TextContextMenuKeys.SelectAllKey
    }
}
