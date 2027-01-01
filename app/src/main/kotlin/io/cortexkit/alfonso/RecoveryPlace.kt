package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.keys.RecoveryScreen
import io.cortexkit.alfonso.keys.ToRecovery
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator

/** Making a recovery file for a computer, or opening one to see its 24 words. */
@Composable
internal fun RecoveryPlace(page: Destination.Recovery, isTop: Boolean, core: Core, navigator: Navigator, open: OpenPages, says: AndroidSays) {
    val activity = LocalActivity.current
    val app = activity?.application as? AlfonsoApplication
    val left = app?.androidPages?.leftBehind
    val copies = if (left != null) {
        val entries by left.collectAsStateWithLifecycle()
        remember(entries) { entries.map { it.name } }
    } else emptyList()
    AtFeature(core, open, recoveryOf(page), core.pages.recovery) { its, does ->
        // The page of a card ends by itself, also after its cross. Below another page it waits: "back" would close the one on top.
        val isOver = its?.isOver == true && isTop
        LaunchedEffect(isOver) { if (isOver) navigator.back() }
        RecoveryScreen(
            its?.page, says.means, { does(Input.Recovery(it)) },
            goes = { to ->
                when (to) {
                    ToRecovery.Back -> navigator.back()
                    is ToRecovery.Unfinished -> navigator.open(Destination.Recovery(to.card))
                    ToRecovery.LockSettings -> activity?.opensLockSettings()
                }
            },
            leftBehind = copies,
            sawLeftBehind = { app?.screens?.sawUnfinishedRecovery(page) },
            actions = rememberCauseActions(navigator),
        )
    }
}

/** Navigation outlives the activity, so remaking the activity mustn't count as leaving a warning behind. */
internal class RecoveryWarnings(private val areKnown: () -> Unit) {
    private var seenOn: Destination.Recovery? = null

    fun saw(page: Destination.Recovery) {
        seenOn = page
    }

    fun navigationChanged(pages: List<Destination>) {
        if (seenOn?.let { it !in pages } == true) {
            seenOn = null
            areKnown()
        }
    }
}
