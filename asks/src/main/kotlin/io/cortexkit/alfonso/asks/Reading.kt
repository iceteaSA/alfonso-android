package io.cortexkit.alfonso.asks

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import io.cortexkit.alfonso.bridge.features.NoticesPage
import io.cortexkit.alfonso.bridge.notices.ReadUpTo
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.delay

/** How far "Mark all read" is. The link goes with the last unread notice, so TalkBack has to hear in another place that it's done. */
@Stable
internal class Reading {
    /** What the person has tapped for. As long as the page offers the same, the core hasn't taken it. */
    private var seen by mutableStateOf<List<ReadUpTo>?>(null)
    var isDone by mutableStateOf(false)
        private set

    fun begins(with: List<ReadUpTo>) {
        seen = with
        isDone = false
    }

    fun isTaken(page: NoticesPage?): Boolean = seen.let { it != null && page != null && page.its.readAll != it }

    fun ends() {
        seen = null
        isDone = true
    }

    fun wasSaid() {
        isDone = false
    }
}

@Composable
internal fun rememberReading(page: NoticesPage?): Reading {
    val reading = remember { Reading() }
    if (reading.isTaken(page)) LaunchedEffect(reading) { reading.ends() }
    if (reading.isDone) LaunchedEffect(reading) {
        delay(SAID)
        reading.wasSaid()
    }
    return reading
}

/** It draws nothing. TalkBack says the word by itself when it comes, and so this is always there. */
@Composable
internal fun SaysWhenDone(reading: Reading, modifier: Modifier) {
    val done = text(say(R.string.done_command))
    Box(modifier.semantics {
        liveRegion = LiveRegionMode.Polite
        if (reading.isDone) stateDescription = done
    })
}

/** For so many milliseconds TalkBack can find the word. A short message at the foot of a page stays as long. */
private const val SAID = 3_000L
