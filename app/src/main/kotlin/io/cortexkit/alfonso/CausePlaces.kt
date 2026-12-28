package io.cortexkit.alfonso

import android.os.SystemClock
import android.view.ViewConfiguration
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.flows.allFlows
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.ui.things.TroubleActions

@Composable
internal fun rememberCauseActions(navigator: Navigator): TroubleActions? {
    val activity = LocalActivity.current ?: return null
    val app = activity.application as? AlfonsoApplication ?: return null
    val presses = remember(navigator) { CausePresses(SystemClock::uptimeMillis, ViewConfiguration.getDoubleTapTimeout().toLong()) }
    return remember(navigator, activity, app, presses) {
        val web: (String) -> Unit = { activity.opensInBrowser(it) }
        TroubleActions(
            step = { step, computer ->
                presses.once(step to computer) { navigator.openCause(step, computer?.let(::ComputerKey), app.screens.chats::showsModels, web) }
            },
            link = { address -> presses.once(address) { web(address) } },
            copy = activity::copies,
        )
    }
}

/** Use the navigator so OpenPages opens the corresponding core page just as it would from the menu. */
internal fun Navigator.openCause(step: Leads, computer: ComputerKey?, models: (FonsoId) -> Unit, web: (String) -> Unit) {
    when (step) {
        is Leads.SignIns -> open(Destination.SignIns(provider = step.provider?.let { SignInsAt.Provider(it, computer) }))
        Leads.Permissions -> open(Destination.Permissions())
        Leads.Automations -> open(Destination.Flows(allFlows))
        is Leads.Provider -> web(step.page)
        is Leads.InstallProgram -> if (computer != null) openProgram(ProgramPlace(computer, programOfCause(step.program)))
        is Leads.ChooseModel -> {
            val fonso = FonsoId(step.fonso)
            showChat(fonso)
            models(fonso)
            open(Sheet.Creature)
        }
        // The phone doesn't have a page for unlocking a vault.
        Leads.UnlockVault -> Unit
    }
}

private fun programOfCause(program: String): Program = when (program) {
    "claude-code" -> Program.ClaudeCode
    "antigravity" -> Program.Antigravity
    "opencode", "opencode2" -> Program.OpenCode
    "pi" -> Program.Pi
    "broca" -> Program.ModelRunner
    else -> Program.Other(program)
}

/** A second tap must not start another browser or reopen a panel before the first navigation is visible. */
internal class CausePresses(private val now: () -> Long, private val doubleTap: Long) {
    private var last: Pair<Any, Long>? = null

    fun once(target: Any, opens: () -> Unit) {
        val at = now()
        if (last?.let { it.first == target && at - it.second < doubleTap } == true) return
        last = target to at
        opens()
    }
}
