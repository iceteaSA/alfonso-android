package io.cortexkit.alfonso

import android.content.ActivityNotFoundException
import android.content.Intent
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.core.net.toUri
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnPrograms
import io.cortexkit.alfonso.bridge.programs.Button
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.settings.ProgramSheet
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.words.ProgramWords

/**
 * The sheet about one program, over whichever form or panel asked for it. What lies underneath stays open and as it was:
 * nothing closes the form of a hire, the sheet of a move or the panel of a creature, so typed words and chosen rows stay.
 */
@Composable
internal fun ProgramSheetOver(program: ProgramPlace?, core: Core, open: OpenPages, navigator: Navigator) {
    if (program == null) return
    val its = open.programsOver ?: return
    AtFeature(core, open, its, core.pages.programs) { page, does ->
        if (page == null || page.opening != open.openingOf(its)) return@AtFeature
        val content = page.page ?: return@AtFeature
        val sheet = content.sheet?.takeIf { it.computer == program.computer && it.program == program.program }
        var wasShown by remember(program, page.opening) { mutableStateOf(false) }
        val closed = remember(program, page.opening) { booleanArrayOf(false) }
        val opening = page.opening
        DisposableEffect(its.about, opening, program) {
            onDispose {
                // An alert can leave the sheet without pressing a button. If its feature stays open, the core still needs the close.
                if (its.isPart && !closed[0] && navigator.where.value.program != program && open.openingOf(its) == opening) {
                    val latest = core.pages.programs.value?.takeIf { it.opening == opening && !it.isOver }
                    val id = latest?.page?.sheet?.takeIf { it.computer == program.computer && it.program == program.program }?.id
                    if (id != null) core.tellsPrograms(opening, OnPrograms.Press(id, Button.Close))
                }
            }
        }
        LaunchedEffect(program, page.number) {
            // A standalone sheet was opened with its feature. A chat or a sign-in may have had that feature open already.
            if (its.isPart && sheet == null && !wasShown) core.tellsPrograms(opening, OnPrograms.OpenSheet(program.computer, program.program))
        }
        LaunchedEffect(program, sheet, content.computers) {
            if (sheet != null) wasShown = true
            else if (wasShown || !its.isPart || content.computers.none { it.first == program.computer }) navigator.closeProgram()
        }
        if (sheet == null) return@AtFeature
        val computer = remember(content.computers, sheet.computer) { content.computers.firstOrNull { it.first == sheet.computer }?.second }
        val activity = LocalActivity.current
        ProgramSheet(
            sheet, ProgramWords(computer),
            { button ->
                does(Input.Programs(OnPrograms.Press(sheet.id, button)))
                // Closing the feature closes its sheet in the core as well, and frees the form below at once.
                if (button == Button.Close || button == Button.NotNow || button == Button.Done) {
                    closed[0] = true
                    navigator.closeProgram()
                }
            },
            { address ->
                if (activity != null) try {
                    if (WaysOut.leads()) activity.startActivity(Intent(Intent.ACTION_VIEW, address.toUri()))
                } catch (_: ActivityNotFoundException) {
                    // A phone without a browser has no page for the terms; the sheet stays as it is.
                }
            },
            rememberCauseActions(navigator),
        )
    }
}

/** A screen reports what changed now, not what was visible when somebody put a finger down. */
internal fun Core.tellsPrograms(opening: Long, what: OnPrograms) {
    val page = pages.programs.value?.takeIf { it.opening == opening && !it.isOver } ?: return
    command(Kind.Feature(OnFeature.Input(page.number, Input.Programs(what))))
}
