package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.ChoiceKind
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.install.Prose
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.bridge.install.UsedBy
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.bridge.packagewords.AccessSays
import io.cortexkit.alfonso.bridge.packagewords.ChangeSays
import io.cortexkit.alfonso.bridge.packagewords.ChoicesSays
import io.cortexkit.alfonso.bridge.packagewords.Fact
import io.cortexkit.alfonso.bridge.packagewords.Line
import io.cortexkit.alfonso.bridge.packagewords.NotesSays
import io.cortexkit.alfonso.bridge.packagewords.PackageSays
import io.cortexkit.alfonso.bridge.packagewords.PluginSays
import io.cortexkit.alfonso.bridge.packagewords.ReviewSays
import io.cortexkit.alfonso.bridge.packagewords.UsedBySays
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.ChipOf
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FonsoChips
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MayRow
import io.cortexkit.alfonso.ui.NewIn
import io.cortexkit.alfonso.ui.NewsCard
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PackageHead
import io.cortexkit.alfonso.ui.PackageSign
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Revealed
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TickLine
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.revealed
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.Allowed
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.R

/** What needs to be read before the decision, followed by the publisher's own release notes. */
internal fun PageScope.overview(of: OfSheet, toDetails: (Any) -> Unit) {
    val review = of.page.words.review
    val sheet = of.sheet
    item("head") { Head(of, withSummary = sheet.asked.what !is What.Update) }
    review?.let { outside(it) }
    for (box in of.words.access) item("box ${box.`package`}") {
        MoreAccess(box, sheet.access.any { it.`package` == box.`package` && it.ticked }) {
            of.does(OnCatalog.TickAccess(sheet.version, box.`package`, it))
        }
    }
    news(of)
    if (of.words.state.isNotEmpty()) item("state") {
        if (of.words.isBusy) RowsCard { for (words in of.words.state) Row(shared(words), start = Start.AWheel) }
        else Wash(null) {
            for (words in of.words.state) Paragraph(shared(words), tone = Tone.Ink)
            for (line in of.words.about) Paragraph(said(line), Letters.Code)
        }
    }
    review ?: return
    first(review)
    review.noMoreAccess?.let { line -> item("no more access") { RowsCard { Row(shared(line), start = Start.ASign(Sign.Good, Tone.Moss)) } } }
    for ((at, words) in review.packages.withIndex()) {
        val known = sheet.review?.packages?.getOrNull(at) ?: continue
        if (words.flow == null && words.plugin == null && words.approval == null && at == 0) continue
        item("facts $at", "facts") { RowsCard { PackageContent(words, showNames = known.name != sheet.asked.name, onlyNews = true) } }
        words.plugin?.let { actions(at, it) }
    }
    for ((at, words) in review.packages.withIndex()) words.notes?.let { notes ->
        item("notes $at", "notes") { Notes(notes, words.name.takeIf { review.packages.size > 1 }) }
    }
    review.noNotes?.let { line -> item("no notes") { Card { Paragraph(shared(line)) } } }
    val choices = review.choices.filter { it.options.isNotEmpty() }
    if (choices.isNotEmpty() || review.usedBy != null) item("more") {
        RowsCard {
            for (list in choices) Row(said(list.title), end = End.Arrow, onTap = { toDetails(keyOf(list, list.options.first().id)) })
            review.usedBy?.let { Row(shared(it.title), end = End.Arrow, onTap = { toDetails(USERS) }) }
        }
    }
}

/** The boxes follow the heading and any warning about outside publishers. */
internal fun placeOfBoxes(of: OfSheet): Int = if (of.page.words.review?.outside == null) 1 else 2

internal fun PageScope.details(of: OfSheet, onDetails: (String) -> Unit) {
    val review = of.page.words.review ?: return
    outside(review)
    news(of)
    first(review)
    if (of.sheet.asked.what is What.Update) review.summary?.let { line -> item("summary") { Card { Paragraph(said(line)) } } }
    for ((at, words) in review.packages.withIndex()) {
        val known = of.sheet.review?.packages?.getOrNull(at) ?: continue
        item("package ${known.name}", "package") {
            RowsCard {
                PackageContent(words, showNames = true, onlyNews = false)
                words.flow?.let { flow ->
                    Row(shared(flow.details), end = End.Arrow, onTap = { onDetails(known.name) })
                    Row(shared(flow.source), end = End.Arrow, onTap = { of.does(OnCatalog.OpenSource(of.sheet.version, known.name)) })
                }
                words.compare?.let { (label, why) ->
                    if (why == null) Row(shared(label), end = End.Arrow, onTap = { of.does(OnCatalog.OpenFiles(of.sheet.version, known.name)) })
                    else Row(shared(label), shared(why))
                }
            }
        }
        words.plugin?.let { actions(at, it) }
    }
    for ((at, section) in review.sections.withIndex()) item("text $at") {
        Card {
            Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                Paragraph(said(section.title), Letters.Title)
                for (line in section.packages) Paragraph(shared(line), Letters.Small)
                for (line in section.text.shown()) Paragraph(line, Letters.Second)
            }
        }
    }
    review.signIns?.let { need ->
        heading(need.title)
        rowsCard(need.rows.withIndex().toList(), { "need ${it.index}" }) { (_, row) ->
            Row(said(row.first), lines(row.second.map { shared(it) }), Start.ASign(Sign.Key))
        }
        item("need note") { Note(shared(need.note)) }
    }
    for (list in review.choices) choices(of, list)
    ticksAllow(of)
    review.usedBy?.let { users(of, it, of.sheet.review?.update?.usedBy) }
    of.words.end?.let { line -> item("end") { Note(shared(line)) } }
}

private fun PageScope.news(of: OfSheet) {
    of.words.news?.let { line -> item("line") { Wash(null) { Paragraph(shared(line), tone = Tone.Ink) } } }
    of.words.changed?.let { changed -> item("changed") {
        Wash(shared(changed.words)) {
            Paragraph(shared(changed.title), Letters.Title)
            for ((name, aspects) in changed.packages) {
                Paragraph(said(name), Letters.Second, Tone.Ink)
                for (line in aspects) Paragraph(shared(line), Letters.Small)
            }
        }
    } }
}

internal fun Prose.shown(): List<Revealed> = paragraphs.map { it.shown() }

internal fun Line?.paragraphs(): List<Revealed> = when (this) {
    is Line.Prose -> prose.shown()
    is Line.Own -> revealed(text)
    else -> emptyList()
}

@Composable
internal fun Head(of: OfSheet, withSummary: Boolean = true) {
    val asked = of.sheet.asked
    val review = of.page.words.review
    val at = of.sheet.review?.packages?.indexOfFirst { it.name == asked.name } ?: -1
    val its = review?.packages?.getOrNull(at)
    val row = of.page.list.rows.find { it.id.name == asked.name } ?: of.page.`package`?.its?.row?.takeIf { it.id.name == asked.name }
    val summary = review?.summary.takeIf { withSummary }
    PackageHead(PackageSign(signOf(asked.kind), of.pictures.of(row?.picture)), said(of.words.`package`), its?.by?.let { publisher(it) }, said(of.words.name), summary = summary.paragraphs())
    (summary as? Line.Ours)?.let { Note(shared(it.sentence)) }
}

@Composable
private fun MoreAccess(words: AccessSays, ticked: Boolean, onTick: (Boolean) -> Unit) = Wash(null) {
    Paragraph(shared(words.title), Letters.Title)
    for (right in words.rights) {
        Paragraph(shared(right.words), tone = Tone.Ink)
        for (name in right.exact) Paragraph(exact(name), Letters.Code, Tone.Soft)
    }
    TickLine(shared(words.allow), ticked, onTick)
}

private fun PageScope.first(review: ReviewSays) {
    for ((at, line) in review.notes.withIndex()) item("review note $at") { Note(shared(line)) }
    review.notChecked?.let { words -> item("not checked") {
        Wash(shared(words.title)) { for (line in words.lines) Paragraph(shared(line), tone = Tone.Ink) }
    } }
    if (review.flaws.isNotEmpty()) item("flaws") {
        Wash(null) { for (line in review.flaws) Paragraph(shared(line), tone = Tone.Ink) }
    }
    for ((at, one) in review.packages.withIndex()) {
        val warnings = one.flow?.warnings.orEmpty() + one.plugin?.warnings.orEmpty()
        if (warnings.isNotEmpty()) item("warnings $at") {
            Wash(if (review.packages.size > 1) said(one.name) else null) { for (line in warnings) Paragraph(said(line), Letters.Second) }
        }
    }
}

private fun PageScope.outside(review: ReviewSays) = review.outside?.let { words ->
    item("outside") {
        Wash(null, Sign.Warning) {
            Paragraph(shared(words.words), tone = Tone.Ink)
            for (name in words.packages) Paragraph(said(name), Letters.Code, Tone.Soft)
        }
    }
}

/** A release note is a publisher's statement, not part of what the computer checked. */
@Composable
private fun Notes(words: NotesSays, name: Line?) = NewsCard(
    shared(words.title), shared(words.by),
    words.versions.map { (version, prose) -> NewIn(said(version), prose.flatMap { it.shown() }) },
    name?.let { said(it) }, words.missing?.let { shared(it) },
)

@Composable
private fun PackageContent(words: PackageSays, showNames: Boolean, onlyNews: Boolean) {
    if (showNames) {
        Row(said(words.title), shared(words.kind), end = End.Value(shared(words.status)))
        Row(said(words.name), shared(words.version))
        Row(said(words.by.name), seal = words.by.certified?.let { shared(it) })
        if (!onlyNews) words.summary?.let { Row(said(it)) }
    }
    words.approval?.let { Row(shared(it), start = Start.ASign(Sign.Shield, Tone.Amber)) }
    if (!onlyNews) {
        for (line in words.parents) Row(shared(line))
        words.skills?.let { ReviewFact(it, Sign.Book) }
        words.checksum?.let { ReviewFact(it) }
    }
    words.flow?.let { flow ->
        flow.purpose?.let { Row(said(it)) }
        if (!onlyNews || flow.changes.isEmpty()) {
            ReviewFact(flow.canRead, Sign.Eye)
            ReviewFact(flow.canChange, Sign.Pen)
            for ((label, value) in flow.more) MayRow(said(label), listOf(said(value)))
        }
        for (change in flow.changes) Compared(change)
        for (line in flow.access) Row(shared(line), start = Start.ASign(Sign.Warning, Tone.Amber))
        flow.news?.let { ReviewFact(it) }
    }
    words.plugin?.let { plugin ->
        plugin.noService?.let { Row(shared(it)) }
        plugin.service?.let { service ->
            Row(said(service.name), over = shared(service.title), note = service.toolsNote?.let { shared(it) }, noteTone = Tone.Soft)
            ReviewFact(service.address)
            for (tool in service.tools) ReviewFact(tool)
        }
        plugin.signIns?.let { ReviewFact(it, Sign.Key) }
        plugin.keepsAccess?.let { Row(shared(it)) }
    }
}

@Composable
internal fun ReviewFact(fact: Fact, sign: Sign? = null) = MayRow(shared(fact.label), fact.values.map { said(it) }, sign)

@Composable
private fun Compared(words: ChangeSays) {
    Row(said(words.title), words.name?.let { said(it) }, end = End.Value(shared(words.mark)))
    words.before?.let { ReviewFact(it) }
    words.after?.let { ReviewFact(it) }
    for (line in words.also) Row(shared(line))
}

private fun PageScope.actions(at: Int, plugin: PluginSays) {
    plugin.scopes?.let { scopes ->
        heading(scopes.title)
        rowsCard(scopes.rows.withIndex().toList(), { "scope $at ${it.index}" }) { (_, row) ->
            Row(said(row.title), said(row.scope), end = row.mark?.let { End.Value(shared(it)) })
        }
        item("account note $at") { Note(shared(scopes.note)) }
    }
    plugin.changes?.let { (title, rows) ->
        heading(title)
        rowsCard(rows.withIndex().toList(), { "change $at ${it.index}" }) { (_, row) -> Compared(row) }
    }
}

private fun keyOf(choices: ChoicesSays, id: String) = "choice ${choices.key} $id"

private fun PageScope.choices(of: OfSheet, choices: ChoicesSays) {
    val sheet = of.sheet
    val choosing = sheet.choosing.find { it.list == choices.key }
    val kind = sheet.review?.choices?.find { it.key == choices.key }?.kind
    val onlyHere = of.words.onlyHere.filter { it.list == choices.key }.associateBy { it.choice }
    item("heading ${choices.key}") { io.cortexkit.alfonso.ui.Section(said(choices.title)) }
    for ((at, line) in choices.packages.withIndex()) item("package ${choices.key} $at") { Note(shared(line)) }
    choices.note?.let { line -> item("note ${choices.key}") { Note(said(line)) } }
    val canChoose = !sheet.choicesAreFixed && sheet.state == State.Reviewing
    rowsCard(choices.options, { keyOf(choices, it.id) }) { one ->
        val isOn = one.id in choosing?.chosen.orEmpty()
        val face = if (kind == ChoiceKind.Fonsos) Start.AFace((of.page.faces.faceOf(one.id) ?: Face(null, null)).shown()) else null
        Row(said(one.title), one.mark?.let { said(it) }, face, End.Check(isOn),
            if (canChoose) ({ of.does(OnCatalog.Choose(sheet.version, choices.key, one.id, !isOn)) }) else null,
            note = onlyHere[one.id]?.let { shared(it.words) }, noteTone = Tone.Soft)
    }
    item("limit ${choices.key}") { Note(shared(choices.limit)) }
}

/** The last disclosure must come into view before the yes can be given. */
private fun PageScope.ticksAllow(of: OfSheet) {
    val sheet = of.sheet
    val words = of.words.ticks ?: return
    words.words.title?.let { heading(it) }
    val key = sheet.rows?.let { "$ALLOWS ${it.id.number}" } ?: ALLOWS
    item(key) {
        when (val ticks = sheet.ticksAllow) {
            is TicksAllow.These -> Card {
                words.count?.let { Paragraph(shared(it), Letters.Body) }
                if (sheet.rows?.onASheet != true) Allowed(ticks.permissions, words.words.permissions)
            }
            TicksAllow.Reading -> words.words.reason?.let { RowsCard { Row(shared(it), start = Start.AWheel) } }
            TicksAllow.NotRead -> Card {
                words.words.reason?.let { Paragraph(shared(it), Letters.Body) }
                SmallButton(say(R.string.try_again), { of.does(OnCatalog.ReadTicksAgain) })
            }
            else -> words.words.reason?.let { Card { Paragraph(shared(it), tone = Tone.Ink) } }
        }
    }
    for ((at, line) in words.tooMany.withIndex()) item("too many $at") { Note(shared(line)) }
}

private const val USERS = "users"

internal fun PageScope.users(of: OfSheet, words: UsedBySays, usedBy: UsedBy?) {
    heading(words.title)
    val uses = usedBy?.users.orEmpty()
    // Keep an individual row for a use whose removal differs from the others.
    val usual = uses.groupingBy { it.detach }.eachCount().maxByOrNull { it.value }?.key
    val names = words.fonsos.toMap()
    rowsCard(uses.filter { it.detach != usual }, { "use ${it.fonso} ${it.`package`}" }) {
        Row(of.chip(it.fonso, names[it.fonso]).of, exact(it.`package`), End.Value(say(if (it.detach == "auto") R.string.pkg_detach_auto else R.string.pkg_detach_other)))
    }
    if (words.fonsos.isNotEmpty()) item(USERS) {
        var all by rememberSaveable { mutableStateOf(false) }
        val fonsos = if (all) words.fonsos else words.fonsos.take(CHIPS_AT_FIRST)
        FonsoChips(fonsos.map { (id, name) -> of.chip(id, name) }, null, if (fonsos.size < words.fonsos.size) shared(words.showAll) else null) { all = true }
    }
    words.note?.let { line -> item("users note") { Note(shared(line)) } }
}

private fun OfSheet.chip(id: String, name: Line?) = nameOf(id)?.let { ChipOf(id, it) } ?: chipOf(id, (name as? Line.Own)?.text, page.faces.faceOf(id))
