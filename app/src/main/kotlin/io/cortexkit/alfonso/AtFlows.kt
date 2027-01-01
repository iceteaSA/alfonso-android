package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.programs.Page as ProgramPage
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.secrets.Sheet as SecretSheet
import io.cortexkit.alfonso.flows.FlowsArea
import io.cortexkit.alfonso.flows.LastFlows
import io.cortexkit.alfonso.flows.RunScreen
import io.cortexkit.alfonso.flows.ToFlows
import io.cortexkit.alfonso.flows.ToRun
import io.cortexkit.alfonso.keys.KeyFileResult
import io.cortexkit.alfonso.keys.KeyFiles
import io.cortexkit.alfonso.keys.PickKeyFile
import io.cortexkit.alfonso.keys.ServiceKeySheet
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.FlowKey
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.words.Line as WordsLine
import io.cortexkit.alfonso.words.nameOf
import io.cortexkit.alfonso.words.textsOf

/** The list of the flows, a kind, a template, what is paused or what was removed: whichever [place] says, and over it the place for a key that a flow waits for. */
@Composable
internal fun AtFlows(core: Core, navigator: Navigator, open: OpenPages, facts: AppFacts?, place: Destination.Flows, isTop: Boolean) {
    val computers: (ComputerKey) -> ComputerName? = remember(facts?.computers) { { facts?.computers.orEmpty().nameOf(it) } }
    val last = remember { open.keptWith(itsFlows, ::LastFlows) as LastFlows? ?: LastFlows() }
    AtFeature(core, open, itsFlows, core.pages.automations) { page, does ->
        FlowsArea(place.view, page?.page, last, isTop, page?.number ?: 0, computers, { does(Input.Automations(it)) }, rememberCauseActions(navigator)) {
            when (it) {
                ToFlows.Back -> navigator.back()
                is ToFlows.Deeper -> navigator.open(Destination.Flows(it.view))
                is ToFlows.Approval -> navigator.open(Destination.Approval(it.computer, it.id))
                is ToFlows.AddKey -> navigator.turnsInto(place.copy(key = FlowKey(it.computer, it.key.provider, it.key.connection.text)))
            }
        }
    }
    val key = place.key ?: return
    val its = remember(key) { keyOf(key) }
    val activity = LocalActivity.current
    val android = (activity?.application as? AlfonsoApplication)?.androidPages
    AtFeature(core, open, its, core.pages.secrets) { page, does ->
        val opening = page?.opening?.takeIf { it == open.openingOf(its) }
        val kept = remember(opening) { if (opening == null) null else open.keptWith(its, ::KeptWithKey) as? KeptWithKey }
        val picker = if (activity == null || android == null || opening == null) null else PickKeyFile { most, accepts, says ->
            val isOpen = { open.openingOf(its) == opening && core.pages.secrets.value?.let { it.opening == opening && !it.isOver } == true }
            android.chooseKeyFile(activity, most, isOpen, accepts, { says(KeyFileResult.Reading) }, { says(KeyFileResult.Closed) }) { name, bytes ->
                says(if (name == null || bytes == null) KeyFileResult.Unreadable else KeyFileResult.Read(name, bytes))
            }
        }
        val programPage by core.pages.programs.collectAsStateWithLifecycle()
        val where by navigator.where.collectAsStateWithLifecycle()
        val saving = (page?.page?.sheet as? SecretSheet.Service)?.servicePage
        val over = open.programsOver
        val sheet = programPage?.takeIf { over != null && it.opening == open.openingOf(over) && !it.isOver }?.page?.sheet
        // Soon after the save the core stops asking what is installed. Only the sheet of the program hears of an installation that took longer.
        if (kept != null && saving?.isSaved == true && sheet != null && sheet.page == ProgramPage.Ready && sheet.computer == saving.computer.key &&
            where.above.lastOrNull() == place && where.program == ProgramPlace(sheet.computer, sheet.program)
        ) LaunchedEffect(kept, sheet.computer, sheet.program) {
            kept.installed = kept.installed + (sheet.computer to sheet.program)
        }
        ServiceKeySheet(
            page?.page,
            { does(Input.Secrets(it)) },
            { navigator.turnsInto(place.copy(key = null)) },
            { computer, program -> navigator.openProgram(ProgramPlace(computer, program)) },
            kept?.files, picker,
            takesFile = { typed ->
                // A dialog can return to a new activity. Use the current page of the same form, not the one that drew the button.
                val latest = core.pages.secrets.value
                if (opening != null && open.openingOf(its) == opening && latest != null && latest.opening == opening && !latest.isOver) {
                    core.command(Kind.Feature(OnFeature.Input(latest.number, Input.Secrets(typed))))
                }
            },
            readyPrograms = kept?.installed.orEmpty(),
        )
    }
}

/** What is kept for as long as the place for one key is open. */
private class KeptWithKey {
    val files = KeyFiles()

    /** The programs whose sheet has said "ready" meanwhile. */
    var installed by mutableStateOf(emptySet<Pair<ComputerKey, Program>>())
}

/** The picture of how a consult or a campaign ran. */
@Composable
internal fun AtRun(core: Core, navigator: Navigator, open: OpenPages, run: Destination.Run) {
    val its = remember(run) { runOf(run) }
    val resources = LocalResources.current
    val texts = remember(resources) { textsOf(resources) }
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
