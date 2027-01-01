package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.ui.DemoLine
import io.cortexkit.alfonso.ui.LeavesNoPicture
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.flow.combine

// The demo, as far as the frame of the app has to do with it: its way in, the line above it, and what is closed for as long as it lasts. Its
// computers are invented by the core, and no page knows of them. A page only asks `WaysOut` before it leads out of the app.

/** "Look around first". Main thread. */
internal fun Core.looksAround() {
    // Before the first page of the demo is there, so that none of them finds a way out.
    WaysOut.closes()
    if (!beginDemo()) WaysOut.opens()
}

/**
 * Closes the ways out of the app when a demo begins and opens them when it's over, for as long as the process lives. On the main thread.
 *
 * @param then hears of each beginning and each end.
 */
internal suspend fun Core.closesWaysInDemo(then: (isDemo: Boolean) -> Unit) {
    var was = false
    // The second one rises with each beginning and each end. A demo that was over before anybody has looked would otherwise never be heard of.
    combine(isDemo, leftAccounts) { _, _ -> }.collect {
        val now = isDemo.value
        if (now) WaysOut.closes() else WaysOut.opens()
        if (now != was) then(now)
        was = now
    }
}

/** The line above every page of the demo. It stands in the frame, so no page can forget it. */
@Composable
internal fun DemoAbove(core: Core) {
    LeavesNoPicture()
    // The last thread of the demo's core is waited for, and until then its pages are still there.
    var isLeaving by remember { mutableStateOf(false) }
    DemoLine(say(R.string.demo_notice), say(R.string.demo_leave), isLeaving) {
        isLeaving = true
        core.endDemo()
    }
}

/** Why something that somebody has tapped doesn't open. It's the sentence of the line, because the reason is the same. */
@Composable
internal fun SaysWhyInside() {
    if (WaysOut.says) Said(say(R.string.demo_notice)) { WaysOut.hasSaid() }
}
