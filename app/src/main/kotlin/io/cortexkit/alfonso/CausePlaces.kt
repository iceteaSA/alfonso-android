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
import io.cortexkit.alfonso.bridge.outboxwords.Help
import io.cortexkit.alfonso.bridge.outboxwords.Step
import io.cortexkit.alfonso.flows.allFlows
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.OutboxActions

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

@Composable
internal fun rememberOutboxActions(navigator: Navigator): OutboxActions? {
    val activity = LocalActivity.current ?: return null
    val presses = remember(navigator) { CausePresses(SystemClock::uptimeMillis, ViewConfiguration.getDoubleTapTimeout().toLong()) }
    return remember(navigator, activity, presses) {
        OutboxActions({ help, computer ->
            navigator.outboxHelp(help, computer) { activity.opensInBrowser(it) }?.let { open -> { presses.once(help to computer, open) } }
        }, activity::copies)
    }
}

/** Use the existing pages; a reason is not a link when the phone cannot take the named step. */
internal fun Navigator.outboxHelp(help: Help, computer: ComputerKey?, web: (String) -> Unit): (() -> Unit)? = when (help) {
    is Help.Step -> when (help.step) {
        Step.SignInAgain, Step.OpenSignIns, Step.RemoveOneKey, Step.ReplaceKey -> ({ open(Destination.SignIns()) })
        Step.OpenPermissions -> ({ open(Destination.Permissions()) })
        Step.UpdateApp -> ({ web(STORE) })
        Step.OpenAutomations -> ({ open(Destination.Flows(allFlows)) })
        Step.OpenComputers -> ({ open(Destination.Computers) })
        else -> null
    }
    is Help.InstallProgram -> computer?.let { ({ openProgram(ProgramPlace(it, programOfCause(help.program))) }) }
    // Choosing the model needs the chat's Fonso. The existing program sheet installs but doesn't enable a program.
    Help.Models, Help.AllowProjectFiles, is Help.SwitchProgramOn, is Help.ChooseFolder -> null
}

/** Use the navigator so OpenPages opens the corresponding core page just as it would from the menu. */
internal fun Navigator.openCause(step: Leads, computer: ComputerKey?, models: (FonsoId) -> Unit, web: (String) -> Unit) {
    when (step) {
        is Leads.SignIns -> open(Destination.SignIns(provider = step.provider?.let { SignInsAt.Provider(it, computer) }))
        Leads.Permissions -> open(Destination.Permissions())
        Leads.Automations -> open(Destination.Flows(allFlows))
        Leads.Computers -> open(Destination.Computers)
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
