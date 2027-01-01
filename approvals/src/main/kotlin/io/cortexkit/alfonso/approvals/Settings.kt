package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.ChangeRow
import io.cortexkit.alfonso.bridge.approval.ChangedBy
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.Signed
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.bridge.signed.Change
import io.cortexkit.alfonso.bridge.signed.Entry
import io.cortexkit.alfonso.bridge.signed.ModuleStart
import io.cortexkit.alfonso.bridge.signed.Policy
import io.cortexkit.alfonso.bridge.signed.Settings
import io.cortexkit.alfonso.ui.BeforeAndAfter
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.IdBelow
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.partName
import io.cortexkit.alfonso.bridge.approvalwords.AuthorWords
import io.cortexkit.alfonso.bridge.approvalwords.ChangeWords
import io.cortexkit.alfonso.bridge.approvalwords.ChangedByWords
import io.cortexkit.alfonso.bridge.approvalwords.EntryWords
import io.cortexkit.alfonso.bridge.approvalwords.PolicyWords
import io.cortexkit.alfonso.bridge.approvalwords.SettingValue
import io.cortexkit.alfonso.bridge.approvalwords.StartWords
import io.cortexkit.alfonso.bridge.approvalwords.SettingsWords as SharedSettings
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.words.applicationSentence
import androidx.compose.foundation.layout.Row as LayoutRow
import io.cortexkit.alfonso.bridge.sentences.Piece as SentencePiece

/**
 * The changes of a computer's settings, those that loosen a protection first. The computer says them in words, and nobody has signed the words. So
 * the path and the raw values are one press away, for all of them at once, and stand in place of words where there are none.
 *
 * Then everything else that a yes does: a part that this page left out would be one that nobody has allowed.
 */
internal fun PageScope.settings(signed: Signed, settings: Settings, isExact: Boolean, turnsExact: () -> Unit, faces: (String) -> Face?, shared: SharedSettings?) {
    val rows = signed.changes
    // The rows stand in the order of the core. A module begins a card each time it comes.
    var at = 0
    while (at < rows.size) {
        val module = moduleOf(rows[at], settings)
        val end = (at until rows.size).firstOrNull { moduleOf(rows[it], settings) != module } ?: rows.size
        val some = (at until end).toList()
        section(rows[at].words?.module?.let { own(it.written()) } ?: shared?.changes?.getOrNull(at)?.module?.let { say(it.applicationSentence()) } ?: say(partName(module)))
        rowsCard(some, { "change ${rows[it].change}" }) { position ->
            val row = rows[position]
            AChange(row, settings.changes.getOrNull(row.change.toInt()), isExact, faces, shared?.changes?.getOrNull(position), shared?.beforeAndAfter)
        }
        at = end
    }
    if (rows.any { it.words != null }) item("exact") {
        Column(Modifier.padding(horizontal = 22.dp)) { TextLink(shared?.exact?.let { say(it) } ?: say(R.string.settings_exact), turnsExact) }
    }
    also(settings, shared)
}

private fun moduleOf(row: ChangeRow, settings: Settings) = settings.changes.getOrNull(row.change.toInt())?.moduleId.orEmpty()

/** A sign that nobody can see is a code in it already. */
internal fun List<Part>.written() = joinToString("") {
    when (it) {
        is Part.Words -> it.text
        is Part.Code -> it.text
        is Part.Lookalike -> it.text
    }
}

/** Its value before and after stands in the two boxes once. What only explains that, such as the exact values and where they come from, stays quiet. */
@Composable
private fun AChange(
    row: ChangeRow, change: Change?, isExact: Boolean, faces: (String) -> Face?, shared: ChangeWords?, labels: Pair<Sentence, Sentence>?,
) = Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
    val words = row.words
    if (words != null) {
        Paragraph(shared?.title?.let { say(it) } ?: own(words.title.written()), Letters.Title)
        FromTo(shared?.from?.let { say(it) } ?: own(words.from.written()), shared?.to?.let { say(it) } ?: own(words.to.written()), labels)
    }
    if (change != null && (words == null || isExact)) {
        // Without the computer's words nothing else says which module it is, if the app has no name for it.
        Paragraph(if (words == null) exact(change.moduleId) + exact(change.path) else exact(change.path), Letters.Code, if (words == null) Tone.Ink else Tone.Soft)
        shared?.values?.let { (from, to) -> FromTo(value(from), value(to), labels.takeIf { words == null }) }
        shared?.sources?.let { (from, to) -> FromTo(say(from), say(to), isSmall = true) }
        shared?.applies?.let { Paragraph(say(it), Letters.Small) }
        change.projectId?.let { Fact(Sign.Folder, exact(it)) }
    }
    if (row.loosens) Fact(Sign.Warning, shared?.loosens?.let { say(it) } ?: say(R.string.settings_loosens), Tone.Amber)
    shared?.changedBy?.let { WhoChanged(row.changedBy, it, faces) }
}

/** Who changed it, as far as the computer knows. Nobody has signed that, so it decides nothing: it tells the person whom to ask. */
@Composable
private fun WhoChanged(by: ChangedBy?, words: ChangedByWords, faces: (String) -> Face?) = Column(Modifier.padding(top = 4.dp)) {
    words.authors.forEachIndexed { at, author -> AnAuthor(by?.authors?.getOrNull(at)?.who, author, faces) }
    // The names alone would say that nobody else had a part in it. So this is as easy to read as they are.
    words.others?.let { others ->
        Box(Modifier.padding(start = if (words.authors.isEmpty()) 0.dp else FACE + BESIDE_FACE).padding(vertical = 4.dp)) { Paragraph(say(others), Letters.Second, Tone.Ink) }
    }
}

/** One thing for TalkBack: what they did, the id where the name isn't enough, and what they wrote about their command. */
@Composable
private fun AnAuthor(who: Who?, words: AuthorWords, faces: (String) -> Face?) {
    val fonso = who?.fonso()
    LayoutRow(Modifier.semantics(mergeDescendants = true) {}.padding(vertical = 4.dp), Arrangement.spacedBy(BESIDE_FACE)) {
        Box(Modifier.size(FACE), Alignment.Center) {
            if (fonso != null) Face(faces(fonso.id)?.shown() ?: FaceOf(null), FaceSize.Choice)
            // A quick session has no Fonso.
            else SignOf(Sign.Bubble, 17.dp, Tone.Soft)
        }
        Column(Modifier.weight(1f).padding(top = 1.dp)) {
            Paragraph(say(words.line), Letters.Second, Tone.Ink, marks = listOfNotNull(nameIn(words.line)))
            fonso?.apart?.let { IdBelow(it) }
            // It can say anything. The quotation marks around it are in the app's own sentence.
            words.wrote?.let { Paragraph(say(it), Letters.Second, Tone.Soft) }
        }
    }
}

/** The name that a sentence is about, to be made strong. Null when the same letters stand before it already, because those would be marked instead. */
private fun nameIn(sentence: Sentence): Mark? {
    val at = sentence.pieces.indexOfFirst { it is SentencePiece.Name }
    val name = (sentence.pieces.getOrNull(at) as? SentencePiece.Name)?.text ?: return null
    val before = sentence.pieces.take(at).joinToString("") { (it as? SentencePiece.Words)?.text.orEmpty() }
    return if (name in before) null else Mark(own(name))
}

/** As wide as [FaceSize.Choice]. */
private val FACE = 22.dp
private val BESIDE_FACE = 10.dp

@Composable
private fun value(value: SettingValue): Words = when (value) {
    is SettingValue.App -> say(value.sentence)
    is SettingValue.Own -> exact(value.text)
}

/**
 * The value before and the one after it, as one thing for TalkBack.
 *
 * @param labels what stands above the two when they are what the page is about. Without them it's one quiet line, about something else on the page.
 */
@Composable
private fun FromTo(from: Words, to: Words, labels: Pair<Sentence, Sentence>? = null, isSmall: Boolean = false) {
    if (labels != null) return BeforeAndAfter(say(labels.first), from, say(labels.second), to, Modifier.padding(top = 10.dp, bottom = 4.dp))
    Column(Modifier.semantics(mergeDescendants = true) {}) {
        InLine {
            Paragraph(from, if (isSmall) Letters.Small else Letters.Second)
            SignOf(Sign.Arrow, 13.dp, Tone.Faint)
            Paragraph(to, if (isSmall) Letters.Small else Letters.Second, if (isSmall) Tone.Soft else Tone.Ink)
        }
    }
}

private fun PageScope.also(settings: Settings, words: SharedSettings?) {
    words?.safety?.let { (title, value) ->
        section(say(title.applicationSentence()))
        item("safety") { Card { Paragraph(say(value), Letters.Title) } }
    }
    settings.replaces?.let { one ->
        item("replaces") {
            Card {
                words?.replaces?.let { Fact(Sign.Warning, say(it), Tone.Amber) }
                Fact(Sign.Box, exact(one.moduleId))
                one.path?.let { Fact(Sign.File, exact(it)) }
                if (one.message.isNotBlank()) Paragraph(own(one.message), Letters.Code, Tone.Soft)
            }
        }
    }
    // Beside changed settings a policy only says what else comes along. Without any it's what the page is about.
    val labels = words?.beforeAndAfter.takeIf { settings.changes.isEmpty() }
    settings.policies.forEachIndexed { at, policy ->
        val said = words?.policies?.getOrNull(at)
        said?.title?.let { section(say(it.applicationSentence())) }
        item("policy $at") { APolicy(policy, said, labels) }
    }
    if (settings.starts.isNotEmpty()) section(words?.programsTitle?.let { say(it.applicationSentence()) } ?: say(R.string.settings_programs))
    settings.starts.forEachIndexed { at, start -> item("start $at") { AStart(start, words?.starts?.getOrNull(at)) } }
    if (settings.files.isNotEmpty()) {
        section(words?.filesTitle?.let { say(it.applicationSentence()) } ?: say(R.string.settings_files))
        rowsCard(settings.files.withIndex().toList(), { "file ${it.index}" }) { (at, file) ->
            val said = words?.files?.getOrNull(at)
            Row(said?.first?.let { say(it) }, exact("${file.folder}/${file.file}"), Start.ASign(Sign.File), over = said?.second?.let { say(it) })
        }
    }
    if (settings.projects.isNotEmpty()) {
        section(words?.projectsTitle?.let { say(it.applicationSentence()) } ?: say(R.string.folders_projects))
        item("projects") { Card { for (one in settings.projects) Fact(Sign.Folder, exact(one)) } }
    }
    settings.effect?.let { effect ->
        words?.effectsTitle?.let { section(say(it.applicationSentence())) }
        if (words?.effects?.isNotEmpty() == true) item("effect") {
            Card { for (one in words.effects) Fact(Sign.Clock, say(one)) }
        }
        rowsCard(effect.modules.withIndex().toList(), { "module ${it.index}" }) { (at, module) ->
            Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
                val said = words?.modules?.getOrNull(at)
                said?.first?.let { Paragraph(say(it), Letters.Title) }
                for (one in said?.second.orEmpty()) Paragraph(say(one))
                for (one in module.held) Paragraph(exact(one), Letters.Code, Tone.Soft)
            }
        }
        effect.programs.forEachIndexed { at, one ->
            item("back $at") {
                Card {
                    val said = words?.rollback?.getOrNull(at)
                    said?.title?.let { Paragraph(say(it), Letters.Title) }
                    Paragraph(own(one.input), Letters.Small)
                    said?.let { FromTo(value(it.approvedThen), value(it.onDiskNow)) }
                }
            }
        }
    }
    if (settings.notShown.isNotEmpty()) {
        section(words?.notShown?.let { say(it.applicationSentence()) } ?: say(R.string.settings_not_shown))
        item("not shown") { Card { for (one in settings.notShown) Fact(Sign.Warning, own(one), Tone.Ink) } }
    }
}

@Composable
private fun APolicy(policy: Policy, words: PolicyWords?, labels: Pair<Sentence, Sentence>?) = Card {
    words?.note?.let { Paragraph(say(it), Letters.Body) }
    when (policy) {
        is Policy.Declaration -> policy.entries.forEachIndexed { at, one -> AnEntry(one, words?.entries?.getOrNull(at), labels) }
        is Policy.OwnSettings -> policy.entries.orEmpty().forEachIndexed { at, one -> AnEntry(one, words?.entries?.getOrNull(at), labels) }
        is Policy.ReviewedProgram -> words?.programs?.let { (from, to) -> FromTo(value(from), value(to), labels) }
        is Policy.LayerFile -> Unit
    }
    val reason = when (policy) {
        is Policy.Declaration -> policy.reason
        is Policy.OwnSettings -> policy.reason
        is Policy.ReviewedProgram -> policy.reason
        is Policy.LayerFile -> null
    }
    if (!reason.isNullOrBlank()) Paragraph(own(reason), Letters.Small)
}

@Composable
private fun AnEntry(entry: Entry, words: EntryWords?, labels: Pair<Sentence, Sentence>?) = Column(Modifier.padding(vertical = 4.dp)) {
    Paragraph(exact(entry.path.joinToString(".")), Letters.Code)
    if (words != null) {
        val from = words.before?.let { value(it) }
        val to = words.after?.let { value(it) }
        if (from != null && to != null) FromTo(from, to, labels)
        else {
            words.title?.let { Paragraph(say(it), Letters.Small) }
            (from ?: to)?.let { Paragraph(it) }
        }
    }
}

@Composable
private fun AStart(start: ModuleStart, words: StartWords?) = Card {
    words?.title?.let { Paragraph(say(it), Letters.Title) }
    words?.note?.let { Paragraph(say(it)) }
    for ((at, one) in start.programs.withIndex()) {
        Paragraph(own(one.input), Letters.Small)
        val programs = words?.programs?.getOrNull(at)
        if (programs != null) for ((launch, tone) in listOf(programs.first to Tone.Soft, programs.second to Tone.Ink)) {
            Column(Modifier.padding(vertical = 4.dp)) {
                for (part in launch) Paragraph(value(part), if (part is SettingValue.Own) Letters.Code else Letters.Body, tone)
            }
        }
    }
}
