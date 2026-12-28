@file:OptIn(ExperimentalLayoutApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.imeAnimationTarget
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalWindowInfo
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest

/**
 * Whether the person has sent the keyboard away, as Android's "Back" does, and the cursor is still in the field. Android leaves it there, so a
 * page on which nobody writes any more would look as if somebody did, and draw two pictures a second for a cursor that blinks.
 *
 * True as soon as the keyboard begins to go. A moment later the field gives the cursor up. Not at once, because somebody who changes from one
 * keyboard to another has none for a moment, and without a cursor the second one wouldn't come.
 *
 * It's never true with a real keyboard, for which no other one ever came, and not when the keyboard goes because another window lies over the page.
 */
@Composable
internal fun isKeyboardGone(isFocused: Boolean): Boolean {
    var isGone by remember { mutableStateOf(false) }
    val keyboard = WindowInsets.imeAnimationTarget
    val density = LocalDensity.current
    val window = LocalWindowInfo.current
    val focus = LocalFocusManager.current
    LaunchedEffect(isFocused, keyboard, density) {
        isGone = false
        if (!isFocused) return@LaunchedEffect
        var hasCome = false
        snapshotFlow { keyboard.getBottom(density) > 0 }.collectLatest { isThere ->
            if (isThere) {
                hasCome = true
                isGone = false
            } else if (hasCome && window.isWindowFocused) {
                isGone = true
                delay(CHANGES_KEYBOARD_MS)
                focus.clearFocus()
            }
        }
    }
    return isFocused && isGone
}

/** For what comes over a page: the field below gives up its cursor, or its keyboard would stand over what has just come. */
@Composable
internal fun LeavesFieldBelow() {
    val focus = LocalFocusManager.current
    LaunchedEffect(Unit) { focus.clearFocus() }
}

private const val CHANGES_KEYBOARD_MS = 1_000L
