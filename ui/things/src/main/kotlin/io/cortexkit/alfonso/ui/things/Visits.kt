package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.lifecycle.compose.LifecycleStartEffect

/**
 * Says once that the person has this page in front of them, and again each time that they come back to it: from a page above it, or from another app. For
 * something that the core looks up only while somebody could see it.
 *
 * @param isInFront no other page lies over it.
 * @param about what the page is about. With something else on it, it's another visit.
 */
@Composable
fun OnEachVisit(isInFront: Boolean, about: Any?, comes: () -> Unit) {
    val says by rememberUpdatedState(comes)
    if (isInFront) LifecycleStartEffect(about) {
        says()
        onStopOrDispose {}
    }
}
