package io.cortexkit.alfonso.catalog

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.OnComputer
import io.cortexkit.alfonso.bridge.catalog.Package
import io.cortexkit.alfonso.bridge.catalog.State
import io.cortexkit.alfonso.bridge.catalog.Used
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.features.PackagePage
import io.cortexkit.alfonso.bridge.install.State as RunState
import io.cortexkit.alfonso.bridge.install.UnderWay
import io.cortexkit.alfonso.bridge.packagewords.ButtonSays
import io.cortexkit.alfonso.bridge.packagewords.CatalogPackageSays
import io.cortexkit.alfonso.bridge.packagewords.ComputerSays
import io.cortexkit.alfonso.bridge.packagewords.Fact
import io.cortexkit.alfonso.bridge.packagewords.Line
import io.cortexkit.alfonso.bridge.packagewords.UnderWaySays
import io.cortexkit.alfonso.bridge.packagewords.UsersSays
import io.cortexkit.alfonso.bridge.packagewords.VersionSays
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Facts
import io.cortexkit.alfonso.ui.FonsoChips
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NamedFact
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PackageHead
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.revealed
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.words.R

/** One package and its standing on each computer. */
@Composable
fun PackageScreen(page: CatalogPage?, pictures: Pictures, fonsos: List<KnownFonso>, does: (OnCatalog) -> Unit, goes: (ToCatalog) -> Unit) {
    val its = page?.`package`
    val known = its?.its
    val words = page?.words?.`package`
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    var areAllShown by rememberSaveable { mutableStateOf(false) }
    Page(words?.title?.let { said(it) }, { goes(ToCatalog.Back) }, say(R.string.page_back), hasCome = its != null) {
        if (page == null || its == null) return@Page
        if (known == null || words == null) {
            for ((at, line) in page.words.missing.withIndex()) item("missing $at") {
                if (page.list.public.isReading && at == 0) Waiting(shared(line)) else Empty(shared(line), Sign.Box)
            }
            return@Page
        }
        item("head") { Head(known, words, pictures) }
        words.outside?.let { line -> item("outside") { Wash(null) { Paragraph(shared(line), tone = Tone.Ink) } } }
        for ((at, line) in words.public.withIndex()) item("public $at") { Note(shared(line)) }
        for ((at, pair) in its.underWay.zip(page.words.underWay).withIndex()) item("run $at") { ARun(pair.first, pair.second, does) }
        val isInstalled = known.row.used != Used.NotInstalled
        if (!isInstalled) item("facts") { FactsOf(words) }
        when (val button = words.button) {
            is ButtonSays.Review -> its.review?.let { asked -> item("button") { MainButton(shared(button.label), { does(OnCatalog.Review(asked)) }) } }
            is ButtonSays.Checking -> item("button") { MainButton(shared(button.label), {}, Press.UnderWay, ButtonLook.Quiet) }
            is ButtonSays.Not -> item("button") { Note(shared(button.label)) }
            ButtonSays.Nothing -> Unit
        }
        if (isInstalled) computers(known.computers, words, its, does) { open = it }
        words.users?.let { users(known, it, page, areAllShown, { areAllShown = true }, goes) }
        if (fonsos.isNotEmpty()) words.turnOn?.let { (label, _) ->
            item("turn on") { MainButton(shared(label), { open = TURNS_ON }, look = ButtonLook.Plain) }
        }
        if (isInstalled) {
            item("facts") { FactsOf(words) }
            words.remove?.let { line -> item("remove") { Note(shared(line)) } }
        }
    }
    val closesSheet = { open = null }
    if (open == TURNS_ON) words?.turnOn?.second?.let { TurnsOn(it, fonsos, closesSheet, goes) }
    else if (known != null && words != null) {
        val at = known.computers.indexOfFirst { it.computer.key.text == open }
        words.computers.getOrNull(at)?.let { OneComputer(known.computers[at], it, closesSheet) }
    }
}

private const val TURNS_ON = "turns on"

@Composable
private fun Head(known: Package, words: CatalogPackageSays, pictures: Pictures) {
    val summary = when (val line = words.summary) {
        is Line.Own -> revealed(line.text)
        is Line.Prose -> line.prose.shown()
        else -> emptyList()
    }
    PackageHead(pictures.sign(known.row.kind, known.row.picture), said(words.title), words.by?.let { publisher(it) }, said(words.name), shared(words.kind), summary)
    (words.summary as? Line.Ours)?.let { Note(shared(it.sentence)) }
    words.version?.let { Note(shared(it)) }
}

@Composable
private fun ARun(run: UnderWay, words: UnderWaySays, does: (OnCatalog) -> Unit) = RowsCard {
    val start = if (run.isInstalling) Start.AWheel else Start.ASign(if (run.state is RunState.Saved) Sign.Good else Sign.Warning, if (run.state is RunState.Saved) Tone.Moss else Tone.Amber)
    Row(shared(words.title), shared(words.state), start, End.Arrow, { does(OnCatalog.Review(run.asked)) })
}

@Composable
private fun FactsOf(words: CatalogPackageSays) {
    if (words.facts.isNotEmpty()) Facts(words.facts.mapNotNull { fact(it) })
    words.tools?.let { tools ->
        Section(shared(tools.title))
        if (tools.facts.isNotEmpty()) Facts(tools.facts.mapNotNull { fact(it) })
        tools.note?.let { Note(shared(it)) }
    }
}

@Composable
internal fun fact(fact: Fact): NamedFact? = lines(fact.values.map { said(it) })?.let { NamedFact(shared(fact.label), it) }

private fun PageScope.computers(computers: List<OnComputer>, words: CatalogPackageSays, its: PackagePage, does: (OnCatalog) -> Unit, onOpen: (String) -> Unit) {
    if (computers.isEmpty()) return
    heading(words.onComputers)
    rowsCard(computers.zip(words.computers), { "computer ${it.first.computer.key.text}" }) { (one, says) ->
        val more = says.trouble != null || says.versions.isNotEmpty() || says.check.isNotEmpty() || says.chosen != null
        Row(shared(says.name), shared(says.state), startOf(one.state), if (more) End.Arrow else null, if (more) ({ onOpen(one.computer.key.text) }) else null,
            note = says.seen?.let { shared(it) }, noteTone = Tone.Soft)
    }
    for ((key, asked) in its.approvals) {
        val review = words.computers.getOrNull(computers.indexOfFirst { it.computer.key == key })?.review ?: continue
        item("approve ${key.text}") { MainButton(shared(review), { does(OnCatalog.Review(asked)) }, look = ButtonLook.Plain) }
    }
}

private fun startOf(state: State): Start = when (state) {
    is State.Ready -> Start.ASign(Sign.Good, Tone.Moss)
    State.NeedsApproval -> Start.ASign(Sign.Shield, Tone.Amber)
    is State.NotReady -> Start.ASign(Sign.Clock, Tone.Amber)
    State.NotAvailable -> Start.ASign(Sign.Bad, Tone.Soft)
    State.NotInstalled, State.Unknown -> Start.ASign(Sign.Ring, Tone.Soft)
    State.Offline -> Start.ASign(Sign.Away, Tone.Soft)
}

private fun PageScope.users(known: Package, words: UsersSays, page: CatalogPage, areAllShown: Boolean, onAll: () -> Unit, goes: (ToCatalog) -> Unit) {
    heading(words.title)
    if (known.users.fonsos.isNotEmpty()) item("chips") {
        val shown = remember(known.users.fonsos, words.fonsos, page.faces, areAllShown) {
            known.users.fonsos.zip(words.fonsos).take(if (areAllShown) Int.MAX_VALUE else CHIPS_AT_FIRST)
                .map { (one, name) -> chipOf(one.id.text, (name as? Line.Own)?.text ?: one.name, page.faces.faceOf(one.id.text)) }
        }
        val more = if (shown.size < known.users.fonsos.size) shared(words.showAll) else null
        FonsoChips(shown, { goes(ToCatalog.Fonso(FonsoId(it))) }, more, onAll)
    }
    rowsCard(known.users.projects.zip(words.projects), { "project ${it.first.id}" }) { (_, name) -> Row(said(name), start = Start.ASign(Sign.Folder)) }
    for ((at, line) in words.computers.withIndex()) item("personal $at") { Note(shared(line)) }
}

/** Versions and the last update check for one computer, even when nothing sortable is known. */
@Composable
private fun OneComputer(one: OnComputer, words: ComputerSays, onClose: () -> Unit) =
    ListSheet(onClose, shared(words.name), { RoundButton(Sign.Close, say(R.string.page_close), onClose) }, isAboutOne = true) {
        item("state") { RowsCard { Row(shared(words.state), words.seen?.let { shared(it) }, startOf(one.state)) } }
        words.trouble?.let { line -> item("trouble") { Wash(null) { Paragraph(shared(line), tone = Tone.Ink) } } }
        for ((at, version) in words.versions.withIndex()) item("version $at") { AVersion(version) }
        for ((at, check) in words.check.withIndex()) item("check $at") {
            Note(shared(check.first))
            check.second?.let { Note(said(it)) }
        }
        words.chosen?.let { line -> item("chosen") { RowsCard { Row(shared(line)) } } }
    }

@Composable
private fun AVersion(words: VersionSays) = RowsCard {
    Row(said(words.version), words.title?.let { said(it) }, end = End.Value(shared(words.selection)), note = shared(words.state), noteTone = Tone.Soft)
    words.by?.let { Row(said(it.name), seal = it.certified?.let { label -> shared(label) }) }
    for (line in words.update) Row(shared(line))
    words.cameByItself?.let { Row(shared(it)) }
    words.needed?.let { (label, names) -> Row(shared(label), lines(names.map { said(it) })) }
    for (line in words.memory) Row(said(line))
    for (source in words.github) Row(shared(source.label), lines(source.values.map { said(it) }))
    words.users?.let { users ->
        Row(shared(users.title), lines(users.fonsos.map { said(it) } + users.projects.map { said(it) } + users.computers.map { shared(it) }))
    }
}

/** Each row leads to the Fonso's own settings. Nothing is turned on in this sheet. */
@Composable
private fun TurnsOn(title: Sentence, fonsos: List<KnownFonso>, onClose: () -> Unit, goes: (ToCatalog) -> Unit) =
    ListSheet(onClose, shared(title), { RoundButton(Sign.Close, say(R.string.page_close), onClose) }, isAboutOne = true) {
        rowsCard(fonsos, { "fonso ${it.id.text}" }) { one ->
            Row(one.of, end = End.Arrow, onTap = { onClose(); goes(ToCatalog.MadeOf(one.id)) })
        }
    }
