package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.OnProject
import io.cortexkit.alfonso.bridge.features.ProjectPage
import io.cortexkit.alfonso.bridge.packagewords.ListSays
import io.cortexkit.alfonso.bridge.packagewords.ProjectSays
import io.cortexkit.alfonso.bridge.packagewords.SheetSays
import io.cortexkit.alfonso.bridge.project.Choice
import io.cortexkit.alfonso.bridge.project.Ending
import io.cortexkit.alfonso.bridge.project.FactOfFolders
import io.cortexkit.alfonso.bridge.project.FactOfListOfMember
import io.cortexkit.alfonso.bridge.project.Step
import io.cortexkit.alfonso.bridge.project.Subject
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.fonso
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.R

/**
 * One project on one computer: its folders, who works there, its kind and the memory pack that looks after what it remembers.
 *
 * A tap on a kind or a pack changes nothing. It asks the computer what it would mean, and the sheet says that before the yes.
 *
 * @param page null while the core has said nothing.
 * @param onFonso leads to the page of a Fonso that works there.
 */
@Composable
fun ProjectScreen(page: ProjectPage?, means: Means?, does: (OnProject) -> Unit, onFonso: (FonsoId) -> Unit, onBack: () -> Unit) {
    val its = page?.page
    val words = page?.words?.page
    var chooses by rememberSaveable { mutableStateOf(Chooses.Nothing) }
    // A step that came back from the computer opens its sheet by itself. One that was put aside stays closed until somebody asks for it.
    var isAside by rememberSaveable { mutableStateOf(false) }
    Page(words?.title?.let { said(it) }, onBack, say(R.string.page_back), hasCome = page != null) {
        if (page == null || its == null || words == null) return@Page
        words.gone?.let { return@Page item("gone") { Empty(shared(it), Sign.Folder) } }
        if (its.step != null && isAside) words.status?.let { (status, show) ->
            item("status") { NeedsAttention(shared(status), shared(show)) { isAside = false } }
        }
        section(say(R.string.scope_project))
        item("project") {
            RowsCard {
                Line(say(R.string.flow_computer), say(ComputerName(its.computer, page.mark).named().name))
                val kindTap = if (its.kinds == null) null else ({ chooses = Chooses.Kind })
                val packTap = if (its.packs == null) null else ({ chooses = Chooses.Pack })
                Row(shared(words.kind.label), said(words.kind.value), end = kindTap?.let { End.Value(shared(words.change), Tone.Link) }, onTap = kindTap)
                Row(shared(words.pack.label), said(words.pack.value), end = packTap?.let { End.Value(shared(words.change), Tone.Link) }, onTap = packTap,
                    note = lines(words.pack.notes.map { shared(it) }), noteTone = Tone.Soft)
                words.pack.by?.let { Row(said(it.name), seal = it.certified?.let { label -> shared(label) }) }
            }
        }
        words.kind.note?.let { line -> item("older kind") { Note(shared(line)) } }
        words.onlyThere?.let { line -> item("only there") { Note(shared(line)) } }
        words.back?.let { back -> item("back") { MainButton(shared(back), { its.back?.let { does(OnProject.Choose(it)); isAside = false } }, if (its.mayChoose) Press.Yes else Press.UnderWay, ButtonLook.Plain) } }
        folders(its.folders, words)
        members(page, words, onFonso)
    }
    if (page == null || its == null || words == null || its.isGone) return
    val chooseFrom = when (chooses) {
        Chooses.Nothing -> null
        Chooses.Kind -> its.kinds?.let { page.words.kinds?.let { words -> it to words } }
        Chooses.Pack -> its.packs?.let { page.words.packs?.let { words -> it to words } }
    }
    if (chooseFrom != null) ChooseSheet(chooseFrom.first, chooseFrom.second, its.mayChoose, { chooses = Chooses.Nothing }) {
        chooses = Chooses.Nothing
        isAside = false
        does(OnProject.Choose(it))
    }
    val step = its.step
    if (step != null && !isAside && (step as? Step.Ended)?.ending != Ending.Saved) {
        page.words.sheet?.let { ChangeSheet(step, it, does) { isAside = true } }
    }
}

private enum class Chooses { Nothing, Kind, Pack }

@Composable
private fun NeedsAttention(title: Words, button: Words, onTap: () -> Unit) =
    RowsCard { Row(title, start = Start.ASign(Sign.Warning, Tone.Amber), end = End.Value(button, Tone.Link), onTap = onTap) }

private fun PageScope.folders(folders: FactOfFolders, words: ProjectSays) {
    val paths = when (folders) {
        FactOfFolders.Reading -> emptyList()
        is FactOfFolders.Is -> folders.value.paths
        is FactOfFolders.CantRead -> folders.last?.paths.orEmpty()
    }
    heading(words.folders.first)
    rowsCard(paths, { "folder $it" }) { Row(exact(it)) }
    words.folders.second?.let { line -> item("folders note") { Note(shared(line)) } }
}

private fun PageScope.members(page: ProjectPage, words: ProjectSays, onFonso: (FonsoId) -> Unit) {
    val members = when (val fact = page.page.members) {
        FactOfListOfMember.Reading -> emptyList()
        is FactOfListOfMember.Is -> fact.value
        is FactOfListOfMember.CantRead -> fact.last.orEmpty()
    }
    heading(words.fonsos.first)
    val roles = page.words.roles.toMap()
    rowsCard(members, { "member ${it.id.text}" }) { member ->
        val known = page.fonsos.find { it.id == member.id }
        val pause = known?.pause
        val second = if (pause == null) roles[member.id]?.let { shared(it) }
            else say(HomeWords.pauseLine(pause)).saidAs(say(HomeWords.pauseSentence(pause)))
        Row(fonso(member.name, known?.face ?: Face(null, null)), second, End.Arrow, { onFonso(member.id) })
    }
    words.fonsos.second?.let { line -> item("fonsos note") { Note(shared(line)) } }
}

/** The kinds, or the packs. The one that counts now is marked, and a tap on it does nothing. */
@Composable
private fun ChooseSheet(from: List<Choice>, words: ListSays, mayChoose: Boolean, onClose: () -> Unit, onChoose: (Subject) -> Unit) = ListSheet(
    onClose, shared(words.title), { RoundButton(Sign.Close, shared(words.cancel), onClose) }, isAboutOne = true,
) {
    item("pick") { Note(shared(words.note)) }
    rowsCard(from.zip(words.choices).withIndex().toList(), { "choice ${it.index}" }) { (_, pair) ->
        val (choice, says) = pair
        val notes = listOfNotNull(says.summary?.let { said(it) }, says.name?.let { said(it) }, says.by?.let { said(it.name) }) + says.notes.map { shared(it) }
        Row(
            said(says.title), notes.firstOrNull(), Start.AChoice(choice.isCurrent), onTap = { if (!choice.isCurrent) onChoose(choice.subject) },
            press = if (mayChoose) Press.Yes else Press.UnderWay, note = lines(notes.drop(1)), noteTone = Tone.Soft, seal = says.by?.certified?.let { shared(it) },
        )
    }
}

/** What a change means, the yes, and what became of it. Nothing has changed before the computer has said so. */
@Composable
private fun ChangeSheet(step: Step, words: SheetSays, does: (OnProject) -> Unit, onAside: () -> Unit) {
    // While a yes is on its way it can't be taken back, but the page can be used. What is over is put away for good.
    val isUnderWay = step is Step.Sending || step is Step.NotKnown
    val closes = { if (isUnderWay) onAside() else does(OnProject.Dismiss) }
    Sheet(closes, shared(words.title), foot = { Buttons(step, words, does, closes) }) {
        words.pack?.let { pack ->
            RowsCard {
                Row(shared(pack.label), said(pack.value), start = Start.ASign(Sign.Brain), note = lines(pack.notes.map { shared(it) }))
                pack.by?.let { Row(said(it.name), seal = it.certified?.let { label -> shared(label) }) }
                words.name?.let { Row(said(it)) }
            }
        }
        if (words.meaning.isNotEmpty()) Wash(null) { for (one in words.meaning) Paragraph(shared(one), tone = Tone.Ink) }
        val how = words.state ?: return@Sheet
        if (words.isBusy) RowsCard { Row(shared(how), start = Start.AWheel) }
        else Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp), Arrangement.spacedBy(5.dp)) { Paragraph(shared(how), Letters.Second, Tone.Ink) }
    }
}

@Composable
private fun Buttons(step: Step, words: SheetSays, does: (OnProject) -> Unit, onClose: () -> Unit) {
    words.yes?.let { label -> when (step) {
        is Step.Ask -> Seen(step.question.id) { seen -> MainButton(shared(label), { does(OnProject.Confirm(seen())) }) }
        is Step.Sending -> MainButton(shared(label), {}, Press.UnderWay)
        else -> Unit
    } }
    words.check?.let { label -> when (step) {
        is Step.CantCheck -> MainButton(shared(label), { does(OnProject.Choose(step.subject)) })
        is Step.NotKnown -> MainButton(shared(label), { does(OnProject.CheckStatus) }, if (step.isLooking) Press.UnderWay else Press.Yes)
        else -> Unit
    } }
    MainButton(shared(words.close), onClose, look = ButtonLook.Plain)
}
