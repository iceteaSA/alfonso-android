package io.cortexkit.alfonso.flows

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Fonso
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.HeldAutomation
import io.cortexkit.alfonso.bridge.features.AutomationRefusal
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.FlowWords

/** What the pages need beside the lines, which name a Fonso and a computer only by their keys. As long as nobody is called another way, it's the same object. */
@Immutable
internal class Names(
    val words: FlowWords, private val all: Map<FonsoId, Fonso>, val changeExplanations: Map<AutomationKey, AutomationRefusal>,
    /** What waits for a restore review. */
    val held: Map<AutomationKey, HeldAutomation>,
    /** Why a flow in a list needs the person, or why it ended. */
    val rowExplanations: Map<AutomationKey, Trouble>,
) {
    fun face(of: FonsoId): FaceOf = all[of]?.face?.shown() ?: FaceOf(null)
}

@Composable
internal fun rememberNames(page: AutomationsPage?, computers: (ComputerKey) -> ComputerName?): Names {
    val clock = clock()
    val fonsos = page?.fonsos.orEmpty()
    val refusals = page?.changeExplanations.orEmpty()
    val held = page?.held.orEmpty()
    val rows = page?.rowExplanations.orEmpty()
    return remember(fonsos, computers, clock, refusals, held, rows) {
        val all = fonsos.associateBy { it.id }
        Names(FlowWords({ all[it]?.name }, computers, clock), all, refusals.associateBy { it.key }, held.associateBy { it.key }, rows.associate { it.key to it.trouble })
    }
}
