package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.programs.Page as ProgramPage
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.secrets.Sheet as SecretSheet
import io.cortexkit.alfonso.flows.FlowsArea
import io.cortexkit.alfonso.flows.LastFlows
import io.cortexkit.alfonso.flows.RunScreen
import io.cortexkit.alfonso.flows.ToFlows
import io.cortexkit.alfonso.flows.ToRun
import io.cortexkit.alfonso.keys.ServiceKeySheet
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.FlowKey
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.words.Line as WordsLine
import io.cortexkit.alfonso.words.nameOf
import io.cortexkit.alfonso.words.textsOf

/** The list of the flows, a group, a template, or what was removed: whichever [place] says, and over it the place for a key that a flow waits for. */
@Composable
internal fun AtFlows(core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?, place: Destination.Flows, isTop: Boolean) {
    val computers: (ComputerKey) -> ComputerName? = remember(facts?.computers) { { facts?.computers.orEmpty().nameOf(it) } }
    val last = remember { open.keptWith(itsFlows, ::LastFlows) as LastFlows? ?: LastFlows() }
    AtFeature(core, open, itsFlows, core.pages.automations) { page, does ->
        FlowsArea(place.view, page?.page, last, isTop, page?.number ?: 0, computers, { does(Input.Automations(it)) }) {
            when (it) {
                ToFlows.Back -> navigator.back()
                is ToFlows.Deeper -> navigator.open(Destination.Flows(it.view))
                is ToFlows.AddKey -> navigator.turnsInto(place.copy(key = FlowKey(it.computer, it.key.provider, it.key.connection.text)))
            }
        }
    }
    val key = place.key ?: return
    val its = remember(key) { keyOf(key) }
    AtFeature(core, open, its, core.pages.secrets) { page, does ->
        val programPage by core.pages.programs.collectAsStateWithLifecycle()
        val where by navigator.where.collectAsStateWithLifecycle()
        val ready = open.keptWith(its, ::InstalledForSavedKey) as? InstalledForSavedKey
        val saving = (page?.page?.sheet as? SecretSheet.Service)?.servicePage
        val over = open.programsOver
        val sheet = programPage?.takeIf { over != null && it.opening == open.openingOf(over) && !it.isOver }?.page?.sheet
        // Soon after the save the core stops asking what is installed. Only the sheet of the program hears of an installation that took longer.
        if (ready != null && saving?.isSaved == true && sheet != null && sheet.page == ProgramPage.Ready && sheet.computer == saving.computer.key &&
            where.above.lastOrNull() == place && where.program == ProgramPlace(sheet.computer, sheet.program)
        ) LaunchedEffect(ready, sheet.computer, sheet.program) {
            ready.programs = ready.programs + (sheet.computer to sheet.program)
        }
        ServiceKeySheet(
            page?.page,
            { does(Input.Secrets(it)) },
            { navigator.turnsInto(place.copy(key = null)) },
            { computer, program -> navigator.openProgram(ProgramPlace(computer, program)) },
            readyPrograms = ready?.programs.orEmpty(),
        )
    }
}

/** The programs whose sheet has said "ready" since the place for this key was opened. */
private class InstalledForSavedKey {
    var programs by mutableStateOf(emptySet<Pair<ComputerKey, Program>>())
}

/** The picture of how a consult or a campaign ran. */
@Composable
internal fun AtRun(core: Core, navigator: Navigator, open: OpenPages, run: Destination.Run) {
    val its = remember(run) { runOf(run) }
    val context = LocalContext.current
    val texts = remember(context.resources) { textsOf(context.resources) }
    AtFeature(core, open, its, core.pages.run) { page, does ->
        RunScreen(page?.page, { does(Input.Run(it)) }) {
            when (it) {
                ToRun.Back -> navigator.back()
                // The run's page names the Fonso that started it; Destination.Run has it too.
                is ToRun.Chat -> {
                    val owner = page?.page?.by?.id ?: run.fonso
                    if (owner != null) {
                        val title = when (val t = it.title) {
                            is WordsLine.Own -> t.text
                            is WordsLine.Ours -> texts.write(t.sentence)
                        }
                        openWorkTranscript(navigator, run.computer, it.transcript, title, owner)
                    }
                }
            }
        }
    }
}
