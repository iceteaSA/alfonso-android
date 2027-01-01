package io.cortexkit.alfonso.keys

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.ProgramsPage
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.programs.ExplanationPlace
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.bridge.programs.Shown
import io.cortexkit.alfonso.bridge.signins.Group
import io.cortexkit.alfonso.bridge.signins.Row
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.rememberIsCovered
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.troubleBrief
import io.cortexkit.alfonso.words.ProgramWords
import io.cortexkit.alfonso.words.Line as WordsLine

class SignInPrograms(
    page: ProgramsPage?, val inSight: (List<Shown>) -> Unit, val opens: (ComputerKey, Program) -> Unit,
) {
    internal val rows = page?.signIns.orEmpty().associateBy { Shown.SignIn(it.computer, it.signIn) }
    internal val computers = page?.computers.orEmpty().toMap()
}

private fun Row.programRows() = lines.map { Shown.SignIn(it.place.computer, it.place.id) }

@Composable
internal fun TellsVisibleSignIns(state: PageState, groups: List<Group>, tells: (List<Shown>) -> Unit) {
    val covered = rememberIsCovered()
    val rows = remember(groups) { groups.flatMap { it.rows }.associate { keyOf(it.place) to it.programRows() } }
    val current = rememberUpdatedState(rows)
    val send = rememberUpdatedState(tells)
    LaunchedEffect(state, covered) {
        snapshotFlow { visibleSignIns(state.visibleKeys(), current.value, covered()) }.collect { send.value(it) }
    }
    DisposableEffect(state) { onDispose { send.value(emptyList()) } }
}

internal fun visibleSignIns(keys: List<Any>, rows: Map<String, List<Shown.SignIn>>, isCovered: Boolean): List<Shown> =
    if (isCovered) emptyList() else keys.filterIsInstance<String>().flatMap { rows[it].orEmpty() }.distinct()

@Composable
internal fun ProgramsForSignIn(row: Row, programs: SignInPrograms) {
    for (key in row.programRows()) {
        val needed = programs.rows[key] ?: continue
        val words = ProgramWords(programs.computers[key.computer])
        for (line in needed.needs.lines) ProgramNeeded(line, words, programs.opens)
    }
}

@Composable
internal fun ProgramNeeded(line: Line, words: ProgramWords, opens: (ComputerKey, Program) -> Unit, saved: Boolean = false) {
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp)) {
        val explanation = line.explanation
        val title = if (explanation?.place == ExplanationPlace.Heading) troubleBrief(explanation.trouble)
            else say(if (saved) words.forSavedSignIn(line) else words.line(line))
        Paragraph(title, Letters.Second)
        line.noInstall?.let { Paragraph(say(words.noInstall(it, line.program)), Letters.Second, Tone.Soft) }
        val reason = when (explanation?.place) {
            ExplanationPlace.Reason -> troubleBrief(explanation.trouble)
            ExplanationPlace.Heading -> null
            ExplanationPlace.Advice, null -> words.lineReason(line)?.takeUnless { explanation != null && it is WordsLine.Own }?.let { say(it) }
        }
        reason?.let { Paragraph(it, Letters.Second, Tone.Soft) }
        line.button?.let {
            // The same program can fail on two computers with the same words, and then only the button can tell them apart.
            val label = say(words.open(it))
            val retry = if (!saved && it == OpenWith.TryAgain && line.says is Says.Failed) dotted(listOf(label, say(words.retryComputer()))) else label
            SmallButton(retry, { opens(line.computer, line.program) })
        }
    }
}
