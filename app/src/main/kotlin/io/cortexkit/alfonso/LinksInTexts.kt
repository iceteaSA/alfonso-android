package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.OpenLinkSheet

/**
 * The one door through which a web link in a text opens in the browser.
 *
 * It takes only the whole target, never a bare address, so a caller can't hand on an address and forget the question.
 * A target without `misled` opens at once as it always did. One with `misled` opens nothing until somebody presses
 * "Open ‹leads›" on the sheet, and that press opens the target's original address, never the one for reading.
 */
internal class LinksInTexts(private val follow: (String) -> Unit) {
    private val askedNow = mutableStateOf<Target.Web?>(null)
    val asked: State<Target.Web?> get() = askedNow

    /** A tap on a link in a text, or "Open" on its long-press menu. */
    fun open(target: Target.Web) {
        val misled = target.misled
        if (misled == null) follow(target.address) else askedNow.value = target
    }

    /** "Open ‹leads›" on the sheet. */
    fun openAnyway() {
        val target = askedNow.value ?: return
        askedNow.value = null
        follow(target.address)
    }

    /** "Cancel", Back or a tap beside the sheet. */
    fun cancel() {
        askedNow.value = null
    }

    /** Android makes the screen anew when the phone turns, and the question is still the same one then. */
    fun hostLeft(isChangingConfigurations: Boolean) {
        if (!isChangingConfigurations) cancel()
    }
}

/** The sheet of the one door, laid over whatever page asked for it. */
@Composable
internal fun LinksInTextsOver(app: AlfonsoApplication) {
    val door = app.linksInTexts
    val activity = LocalActivity.current
    DisposableEffect(door, activity) { onDispose { door.hostLeft(activity?.isChangingConfigurations == true) } }
    val target = door.asked.value ?: return
    val misled = target.misled ?: return
    OpenLinkSheet(
        says = misled.says,
        leads = misled.leads,
        address = misled.address,
        onOpen = door::openAnyway,
        onClose = door::cancel,
    )
}
