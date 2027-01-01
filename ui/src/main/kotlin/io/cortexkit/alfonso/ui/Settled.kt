package io.cortexkit.alfonso.ui

import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalView
import kotlinx.coroutines.delay

/** So long nobody can have read what has just come, in milliseconds. */
private const val JUST_COME = 1_000L

/**
 * Whether something that has come by itself has stood for a moment. A finger that was on its way to a button of the page before must not allow
 * anything here. So for its first second a tap does nothing, and nothing looks different.
 *
 * @param about what the person has to have read. When it changes, the moment begins anew.
 */
@Composable
fun rememberSettled(about: Any?): State<Boolean> {
    val settled = remember(about) { mutableStateOf(false) }
    LaunchedEffect(settled) {
        delay(JUST_COME)
        settled.value = true
    }
    return settled
}

/** Two taps of one hand come closer to each other than this, in milliseconds. */
private const val SECOND_TAP = 1_000L

/** See [rememberOneTap]. */
@Stable
class OneTap internal constructor() {
    internal var isTaken by mutableStateOf(false)

    /** Does it, unless something was tapped here a moment ago. */
    fun takes(does: () -> Unit) {
        if (isTaken) return
        isTaken = true
        does()
    }
}

/**
 * Lets the first of two quick taps through, and not the second one. A page still stands there for a moment after a tap, until the core has made the
 * next one, and a finger that taps twice would send the same thing again.
 *
 * It counts for one page and for a second at most. So a tap that has led to nothing doesn't lock the page.
 *
 * @param page what the person sees. With another one they can tap at once.
 */
@Composable
fun rememberOneTap(page: Any?): OneTap {
    val tap = remember(page) { OneTap() }
    if (tap.isTaken) LaunchedEffect(tap) {
        delay(SECOND_TAP)
        tap.isTaken = false
    }
    return tap
}

/** The screen doesn't go dark for as long as this is there: the person is reading something on another screen, or walking there. */
@Composable
fun KeepsScreenOn() {
    val view: View = LocalView.current
    DisposableEffect(view) {
        view.keepScreenOn = true
        onDispose { view.keepScreenOn = false }
    }
}
