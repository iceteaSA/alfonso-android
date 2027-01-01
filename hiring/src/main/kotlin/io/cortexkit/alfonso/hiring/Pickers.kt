package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.features.ComputerToPick
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.Picker
import io.cortexkit.alfonso.bridge.features.PickerPage
import io.cortexkit.alfonso.bridge.features.PickerRow
import io.cortexkit.alfonso.bridge.features.Picks
import io.cortexkit.alfonso.bridge.features.PlaceToMake
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FaceOf as ShownFace
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence

/** The projects or the workspaces. Which rows there are, in which order and with which words comes from the core, also for what is typed. */
@Composable
internal fun PlacePicker(page: PickerPage, faces: List<FaceOf>, does: (OnHiring) -> Unit) {
    val byFonso = remember(faces) { faces.associate { it.fonso to it.face.shown() } }
    var typed by rememberSaveable(page.picker) { mutableStateOf(page.typed) }
    var naming by rememberSaveable(page.picker) { mutableIntStateOf(0) }
    val closes: () -> Unit = { does(OnHiring.Look(null)) }
    val list = rememberPage()
    // The best match stands first, so the list has to begin there again.
    LaunchedEffect(page.typed) { list.beginsAnew() }
    ListSheet(
        closes, say(page.picker.title), state = list, actions = { close -> RoundButton(Sign.Close, say(R.string.page_close), close) },
        above = {
            key(naming) {
                SearchField(say(page.hint), typed, {
                    typed = it
                    does(OnHiring.Search(it))
                }, isFirst = naming > 0)
            }
        },
    ) {
        page.line?.let { note(say(it.applicationSentence())) }
        page.sections.forEachIndexed { at, section ->
            section.title?.let { section(say(it.applicationSentence())) }
            rowsCard(section.rows, { "$at:${it.picks.key}" }) { row ->
                PickerLine(row, row.head?.let { byFonso[it] ?: ShownFace(null) }) {
                    if (row.picks == Picks.Name) naming++ else {
                        row.picks.input?.let(does)
                        closes()
                    }
                }
            }
        }
        if (page.line == null && page.sections.isEmpty()) note(say(HiringWords.nothingThere(page.typed)))
        // The line in place of the rows says already that they are still read or can't be, so only a computer that is away has something to add.
        for (computer in page.computers) if (page.line == null || computer.cannotHire || computer.read == ReadNow.Away) HiringWords.computerPlaceNote(computer)?.let { why ->
            item("computer:${computer.key.text}") { Note(say(why)) }
        }
    }
}

@Composable
private fun PickerLine(row: PickerRow, head: ShownFace?, picks: () -> Unit) {
    val title = say(row.title)
    val detail = row.detail?.let { say(it) }
    val without = (row.picks as? Picks.Make)?.value == PlaceToMake.LikeTheFonso
    val makes = row.picks == Picks.Name || (row.picks is Picks.Make && !without)
    Row(
        // Whoever only listens hears what is left out, and whose picture stands at the end.
        if (detail == null || row.showsDetail) title else title.saidAs(title + detail),
        second = detail?.takeIf { row.showsDetail },
        tone = if (makes) Tone.Link else Tone.Ink,
        start = Start.ASign(when {
            makes -> Sign.Plus
            without -> Sign.Unassigned
            row.picks is Picks.Project -> Sign.Folder
            else -> Sign.People
        }, if (makes) Tone.Link else Tone.Soft),
        end = head?.let { face -> End.AFace(face).let { if (row.isChosen) it + End.Tick(true) else it } } ?: End.Tick(true).takeIf { row.isChosen },
        onTap = picks,
    )
}

private val Picker.title get() = when (this) {
    Picker.Project -> R.string.hire_project_label
    Picker.Workspace -> R.string.hire_workspace_label
}

private val Picks.key get() = when (this) {
    is Picks.Project -> "project:$id"
    is Picks.Workspace -> "workspace:$id"
    is Picks.WorkspaceHead -> "head:$id"
    Picks.Name -> "name"
    is Picks.Make -> "make:$value"
}

private val Picks.input: OnHiring? get() = when (this) {
    is Picks.Project -> OnHiring.Project(id)
    is Picks.Workspace -> OnHiring.Workspace(id)
    is Picks.WorkspaceHead -> OnHiring.WorkspaceHead(id)
    Picks.Name -> null
    is Picks.Make -> OnHiring.Make(value)
}

/** The computers that can hire there. */
@Composable
internal fun ComputerPicker(computers: List<ComputerToPick>, picks: (OnHiring) -> Unit, closes: () -> Unit) =
    ListSheet(closes, say(R.string.hire_computer), actions = { close -> RoundButton(Sign.Close, say(R.string.page_close), close) }) {
        rowsCard(computers, { it.key.text }) { computer ->
            Row(say(HiringWords.computerName(computer.name)), start = Start.AChoice(computer.isChosen), onTap = { picks(OnHiring.Computer(computer.key)) })
        }
    }
