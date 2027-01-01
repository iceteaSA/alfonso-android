package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ApprovalCard
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Change
import io.cortexkit.alfonso.bridge.approval.Command
import io.cortexkit.alfonso.bridge.approval.Kind
import io.cortexkit.alfonso.bridge.approval.Comparison
import io.cortexkit.alfonso.bridge.approval.DryRun
import io.cortexkit.alfonso.bridge.approval.Fact
import io.cortexkit.alfonso.bridge.approval.Labeled
import io.cortexkit.alfonso.bridge.approval.OnlyDecline
import io.cortexkit.alfonso.bridge.approval.OpenedText
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Programs
import io.cortexkit.alfonso.bridge.approval.ProgramsAre
import io.cortexkit.alfonso.bridge.approval.Source
import io.cortexkit.alfonso.bridge.approval.State
import io.cortexkit.alfonso.bridge.approval.Target
import io.cortexkit.alfonso.bridge.approval.TextIs
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.approval.What
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Revealed
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.things.Allowed
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.ui.Fact as FactLine
import io.cortexkit.alfonso.bridge.approvalwords.Shown
import io.cortexkit.alfonso.bridge.approvalwords.ComparisonWords
import io.cortexkit.alfonso.bridge.approvalwords.Covers
import io.cortexkit.alfonso.bridge.approvalwords.SpendsFor
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.words.applicationSentence

/**
 * The page above its foot: the question, what it's about, what there is to choose and to read, and last what goes further than what was asked.
 *
 * @param end the key of the last piece of what a yes allows. What goes further, and has a button of its own, comes after it.
 *
 * Whatever a yes allows stands here unfolded. A part that isn't seen because it's closed would be one that nobody has allowed. Only an
 * automation's program is behind a row that opens it: hundreds of its lines would push the answers and what it may do out of sight.
 */
internal fun PageScope.approval(
    page: Page, text: OpenedText?, lines: List<Revealed>?, isExact: Boolean, turnsExact: () -> Unit, faces: (String) -> Face?, foot: Foot, taps: Taps,
    end: String, words: Shown, expanded: List<String>, unfolds: (String) -> Unit,
) {
    val what = page.what ?: return
    val media = words.media
    if (media != null) {
        mediaCard(page, words, media, faces)
        filedBy(words)
        endsHere(end)
        return
    }
    val unreadable = words.onlyDecline
    if (page.onlyDecline == OnlyDecline.NotReadable && unreadable != null) {
        item("unreadable request") { ApprovalNote(unreadable) }
        val title = what.title?.takeIf { it.isSeen }
        val prompt = what.prompt?.takeIf { it.isSeen && it.text != title?.text }
        if (title != null || prompt != null) item("question") { GivenQuestion(title, prompt) }
        val facts = facts(what)
        if (facts.isNotEmpty()) item("about") { RowsCard { for (fact in facts) Line(fact.label.cardWords(), fact.value.cardWords()) } }
        filedBy(words)
        endsHere(end)
        return
    }
    val signed = page.signed
    if (signed != null) signed(page, signed, isExact, turnsExact, faces, taps, end, words, expanded, unfolds)
    else {
        item("question") { Question(page, what, words, faces) }
        leftOut(words.leftOut)
        what.command?.let { item("command") { ACommand(it, words) } }
        val facts = facts(what)
        // What an automation may do, or what its update changes, stands above its facts then.
        val isSaidAbove = what.source != null && (what.comparison != null || what.capabilities.isNotEmpty())
        val open = if (isSaidAbove) emptyList() else facts
        val target = what.target?.takeIf { it.label.isSeen && !it.isNamed }
        if (target != null || open.isNotEmpty()) item("about") { About(target, open) }
        what.command?.reason?.takeIf { it.isSeen }?.let { reason -> item("reason") { InTheirWords(words.details.inTheirWords?.let { say(it) }, reason.cardWords()) } }
        what.note?.takeIf { note -> facts.none { it.value.text == note.text } }?.let { note -> item("note") { InTheirWords(words.details.inTheirWords?.let { say(it) }, note.cardWords()) } }
        toRead(page, text, lines, taps, words)
        page.sections.forEachIndexed { at, choosing -> choosing(choosing, words?.sections?.getOrNull(at), faces, taps, expanded, unfolds) }
        ticksAllow(page, taps, words)
        labeled("explanation", what.explanation, words.card)
        labeled("changes", what.changes, words.card)
        what.comparison?.let { comparison(it, words.details.comparison, words.card) }
        capabilities(what.capabilities, words?.details?.capabilities)
        labeled("preview", what.preview, words.card)
        what.dryRun?.let { trial(it, words?.details?.trial) }
        if (isSaidAbove && facts.isNotEmpty()) folded("details", { say(R.string.details) }, expanded, unfolds) { item("about details") { About(null, facts) } }
        what.source?.let { source(it, words.details.source, expanded, unfolds, words.card) }
        filedBy(words)
        folderChoice(words.folderChoice, page.state is State.Open || page.state == State.Away, taps)
        endsHere(end)
        page.programs?.let { programs(it, page, foot, taps, words) }
        dangerous(page, foot, words)
    }
}

/** The part of CortexKit that has filed the request, where the head names only the Fonso. */
private fun PageScope.filedBy(words: Shown) {
    words.head.filedBy?.let { note(say(it.applicationSentence())) }
}

/** Everything that a yes allows stands above this. */
internal fun PageScope.endsHere(end: String) = item(end) { Spacer(Modifier.height(1.dp)) }

internal val CardText.isSeen get() = text.isNotBlank()

/** A fact in which nothing stands is left out. */
private fun facts(what: What) = what.facts.filter { it.value.isSeen || it.label.isSeen }

/** What is asked for, how long there is for an answer, and what comes without one. */
@Composable
private fun Question(page: Page, what: What, words: Shown, faces: (String) -> Face?) {
    if (page.saysNothing && words.question == null) return Unreadable(page, words)
    Wash(null) {
        val title = words.question?.title?.let { say(it) } ?: what.title?.takeIf { it.isSeen }?.cardWords()
        val meaning = words.question?.line?.let { say(it) } ?: what.prompt?.takeIf { it.isSeen && it.text != what.title?.text }?.cardWords()
        if (title != null) Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(title, Letters.Large) }
        if (meaning != null) Paragraph(meaning, if (title == null) Letters.Body else Letters.Second, if (title == null) Tone.Ink else Tone.Soft)
        // The card itself says only “This Fonso” or “This sign-in”.
        for (one in words.spendsFor) SpendsFor(one, faces)
        for (warning in what.warnings) Paragraph(warning.cardWords(), Letters.Second, Tone.Amber)
        Times(page, words)
    }
}

/** Whose limit it is. */
@Composable
private fun SpendsFor(one: SpendsFor, faces: (String) -> Face?) = when (val covers = one.covers) {
    is Covers.Fonso -> FactLine(covers.id?.let(faces)?.shown() ?: FaceOf(null), say(one.title), Tone.Ink)
    is Covers.Project -> FactLine(Sign.Folder, say(one.title), Tone.Ink)
    is Covers.Workspace -> FactLine(Sign.Box, say(one.title), Tone.Ink)
    Covers.SignIn -> FactLine(Sign.Key, say(one.title), Tone.Ink)
    Covers.Everyone -> FactLine(Sign.Globe, say(one.title), Tone.Ink)
}

@Composable
private fun GivenQuestion(title: CardText?, prompt: CardText?) = Wash(null) {
    if (title != null) Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(title.cardWords(), Letters.Large) }
    if (prompt != null) Paragraph(prompt.cardWords(), if (title == null) Letters.Body else Letters.Second, if (title == null) Tone.Ink else Tone.Soft)
}

internal fun PageScope.capabilities(facts: List<Fact>, title: Sentence? = null) {
    if (facts.isEmpty()) return
    section(title?.let { say(it.applicationSentence()) } ?: say(R.string.approval_capabilities))
    item("capabilities") { RowsCard { for (fact in facts) Line(fact.label.cardWords(), fact.value.cardWords()) } }
}

internal fun PageScope.comparison(comparison: Comparison, words: ComparisonWords? = null, card: ApprovalCard? = null) {
    section(words?.title?.let { say(it.applicationSentence()) } ?: say(R.string.flow_what_changed))
    comparison.note?.let { cardText("comparison note", it, card) }
    item("comparison") {
        RowsCard {
            for ((at, row) in comparison.rows.withIndex()) {
                val said = words?.rows?.getOrNull(at)?.sentence
                val texts = when (val change = row.change) {
                    is Change.Changed -> listOfNotNull(change.before?.let { say(R.string.pkg_before) + it.cardWords() }, say(R.string.pkg_after) + change.after.cardWords())
                    is Change.Added -> listOf((said?.let { say(it) } ?: say(R.string.pkg_change_added)) + change.text.cardWords())
                    is Change.Removed -> listOf((said?.let { say(it) } ?: say(R.string.pkg_change_removed)) + change.text.cardWords())
                    is Change.Other -> change.list.map { it.cardWords() }
                }
                Line(row.label.cardWords(), io.cortexkit.alfonso.ui.dotted(texts))
            }
        }
    }
    words?.rest?.let { note(say(it.applicationSentence())) }
}

/** A card of which this version can say nothing but that it's there, and why it can only be declined. */
internal val Page.saysNothing: Boolean
    get() = onlyDecline != null && what?.let { it.title?.isSeen != true && it.prompt?.isSeen != true && it.kind != Kind.SandboxEscape } == true

@Composable
private fun Unreadable(page: Page, words: Shown) = Wash(null) {
    Box(Modifier.fillMaxWidth().padding(vertical = 6.dp), Alignment.Center) { SignOf(Sign.Devices, 30.dp, Tone.Amber) }
    if (page.onlyDecline != OnlyDecline.NoDecline) Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(R.string.approval_elsewhere), Letters.Large, isCentered = true) }
    words.onlyDecline?.let { Paragraph(say(it), isCentered = true) }
    Times(page, words)
}

@Composable
internal fun Times(page: Page, words: Shown) {
    // Once it's answered, no time counts any more.
    if (page.state is State.Settled || page.state is State.Gone || page.state == State.Unreadable) return
    words.end?.let { FactLine(Sign.Clock, say(it), Tone.Amber) }
    words.continueUntil?.let { FactLine(Sign.Timer, say(it), Tone.Amber) }
    val silence = page.silence as? io.cortexkit.alfonso.bridge.approval.Silence.Words
    if (silence != null) Paragraph(silence.text.cardWords(), Letters.Small)
    else words.silence?.let { Paragraph(say(it), Letters.Small) }
}

@Composable
private fun ACommand(command: Command, words: Shown) = Card {
    // All of it at once, because the end of a command that somebody allows mustn't stand out of sight.
    CodeBox(command.marked.lines.map { it.shown(markLookalikes = true) })
    words.lookalikes?.let { Paragraph(say(it), Letters.Second, Tone.Soft) }
    command.note?.let { Paragraph(it.cardWords(), Letters.Second, Tone.Soft) }
    if (command.folder.isSeen) Box(Modifier.padding(top = 6.dp)) { FactLine(Sign.Folder, exact(listOf(command.marked.folder.shown(markLookalikes = true)))) }
    if (command.shell.isSeen) FactLine(Sign.Terminal, exact(listOf(command.marked.shell.shown(markLookalikes = true))))
    words.details.keepsRunning?.let { FactLine(Sign.Again, say(it)) }
}

/** What somebody gives as their reason. It stands apart from what is known, in the letters in which a Fonso speaks. */
@Composable
internal fun InTheirWords(whose: Words?, text: Words) = Card {
    if (whose != null) Paragraph(whose, Letters.Small)
    Box(Modifier.padding(top = 4.dp)) { Paragraph(text, Letters.Voice) }
}

/** What a request is about, with every fact of the card. */
@Composable
private fun About(target: Target?, facts: List<Fact>) = RowsCard {
    if (target != null) {
        Box(Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) { FactLine(signOf(target.kind), target.label.cardWords(::wordsOf), Tone.Ink) }
    }
    for (fact in facts) Line(fact.label.cardWords(), fact.value.cardWords(::wordsOf))
}

/** An address or a path may break where it has a sign for it. In a sentence nothing of that is needed. */
internal fun wordsOf(text: String) = if (text.any(Char::isWhitespace)) own(text) else exact(text)

/** New sorts can come at any time, and then there's the sign of no particular thing. */
private fun signOf(kind: String) = when (kind) {
    "browser", "site", "website", "url" -> Sign.Globe
    "app", "service", "plugin", "package" -> Sign.Plug
    "file" -> Sign.File
    "folder", "path" -> Sign.Folder
    "email", "mail" -> Sign.Mail
    "sandbox_escape", "command", "shell" -> Sign.Terminal
    "flow" -> Sign.Flow
    else -> Sign.Box
}

// ---- What has to be read ----

private fun PageScope.toRead(page: Page, text: OpenedText?, lines: List<Revealed>?, taps: Taps, words: Shown?) {
    val toRead = page.text ?: return
    // The text is the computer's and stays English. What it says to protect the person, such as that a deletion can't be undone, stands here in
    // their language, and above it, so that nobody can get to the end without having passed it.
    val notes = words?.toRead?.notes.orEmpty()
    if (notes.isNotEmpty()) item("text notes") {
        Card { Column(verticalArrangement = Arrangement.spacedBy(8.dp)) { for (note in notes) Paragraph(say(note), Letters.Body) } }
    }
    words?.toRead?.label?.let { section(say(it.applicationSentence())) }
    val how = toRead.`is`
    when {
        text != null && lines != null && how is TextIs.Here -> textCard(textKey(how.text), lines)
        how == TextIs.Failed || how == TextIs.NotOnThisPhone -> item("text failed") {
            News {
                Card {
                    Paragraph(words?.toRead?.status?.let { say(it) } ?: say(R.string.text_not_opened), Letters.Body)
                    if (how == TextIs.Failed) SmallButton(words?.tryAgain?.let { say(it) } ?: say(R.string.try_again), taps::lookAgain)
                }
            }
        }
        else -> item("text opening") { RowsCard { Row(words?.toRead?.status?.let { say(it) } ?: say(R.string.text_opening), start = Start.AWheel) } }
    }
}

internal fun PageScope.labeled(key: String, text: Labeled?, card: ApprovalCard?) {
    if (text == null || !text.text.isSeen) return
    cardSection(key, text.label)
    cardText(key, text.text, card)
}

internal fun PageScope.trial(run: DryRun, title: Sentence? = null) {
    section(title?.let { say(it.applicationSentence()) } ?: say(R.string.approval_trial))
    item("trial") {
        Card {
            Paragraph(run.summary.cardWords(), Letters.Body)
            for (one in run.would) FactLine(Sign.Arrow, one.cardWords())
            for (one in run.problems) FactLine(Sign.Warning, one.cardWords(), Tone.Amber)
        }
    }
}

internal fun PageScope.source(source: Source, title: Sentence?, expanded: List<String>, unfolds: (String) -> Unit, card: ApprovalCard? = null) =
    folded("source", { title?.let { say(it.applicationSentence()) } ?: own(source.language) }, expanded, unfolds) {
        cardText("source", source.text, card, Letters.Code)
    }

/** A row that a tap opens, with what stands below it then. [expanded] also has the ids of accounts, so the key gets a name of its own. */
private fun PageScope.folded(
    key: String, title: @Composable () -> Words, expanded: List<String>, unfolds: (String) -> Unit, content: PageScope.() -> Unit,
) {
    val name = "row $key"
    val isOpen = name in expanded
    item(name) { RowsCard { Row(title(), end = End.Unfolds(isOpen), onTap = { unfolds(name) }) } }
    if (isOpen) content()
}

// ---- What there is to choose ----

private fun PageScope.ticksAllow(page: Page, taps: Taps, words: Shown?) {
    val ticks = page.ticksAllow ?: return
    words?.ticks?.title?.let { section(say(it.applicationSentence())) }
    item(ticksKey(page)) {
        val why = words?.ticks?.reason?.let { say(it) }
        when (ticks) {
            is TicksAllow.These -> Card { Allowed(ticks.permissions, words?.ticks?.permissions) }
            TicksAllow.Reading -> News { RowsCard { Row(why, start = Start.AWheel) } }
            TicksAllow.NotRead -> News {
                Card {
                    why?.let { Paragraph(it, Letters.Body) }
                    SmallButton(words?.tryAgain?.let { say(it) } ?: say(R.string.try_again), taps::lookAgain)
                }
            }
            is TicksAllow.CannotBeSigned -> why?.let { News { Card { FactLine(Sign.Warning, it, Tone.Ink) } } }
        }
    }
}

// ---- What goes further ----

private fun PageScope.programs(programs: Programs, page: Page, foot: Foot, taps: Taps, words: Shown?) {
    val programWords = words?.programs
    section(programWords?.title?.let { say(it.applicationSentence()) } ?: say(R.string.programs_from_now_on))
    item("programs") {
        RowsCard {
            Line(programWords?.project?.let { say(it) } ?: say(R.string.programs_project), exact(listOf(programs.markedProject.shown(markLookalikes = true))))
            ListedWords(programWords?.programs?.let { say(it) } ?: say(R.string.programs_programs), programs.markedPrograms.map { exact(listOf(it.shown(markLookalikes = true))) })
            programs.worktrees?.let { trees ->
                val folders = exact(trees.markedFolders.map { it.shown(markLookalikes = true) })
                val canChange = programs.are == ProgramsAre.Offered && page.state is State.Open
                val title = programWords?.worktrees?.let { say(it) } ?: say(R.string.programs_worktrees)
                if (canChange) Row(title, folders, Start.ACheck(trees.isTicked), onTap = { taps.worktrees(!trees.isTicked) })
                else if (trees.isTicked || programs.are != ProgramsAre.Allowed) Row(title, folders)
            }
        }
    }
    if (programs.are == ProgramsAre.Offered) for (one in foot.dangerous) item("option ${one.id}") { foot.Dangerous(one) }
    programWords?.note?.let { note ->
        item("programs warn") {
            Card { FactLine(Sign.Warning, say(note), if (programs.are == ProgramsAre.Offered) Tone.Brick else Tone.Ink) }
        }
    }
}

/** Several things without a space, each on lines of its own. */
@Composable
internal fun Listed(name: Words, things: List<String>) = ListedWords(name, things.map { exact(it) })

@Composable
private fun ListedWords(name: Words, things: List<Words>) = Column(Modifier.semantics(mergeDescendants = true) {}.padding(horizontal = 16.dp, vertical = 12.dp)) {
    Paragraph(name, Letters.Body)
    for (one in things) Paragraph(one, Letters.Code, Tone.Soft)
}

private fun PageScope.dangerous(page: Page, foot: Foot, words: Shown?) {
    if (foot.dangerous.isEmpty() || page.programs?.are == ProgramsAre.Offered) return
    section(words?.danger?.title?.let { say(it.applicationSentence()) } ?: say(R.string.offer_danger))
    words?.danger?.line?.let { note(say(it.applicationSentence())) }
    for (one in foot.dangerous) item("option ${one.id}") { foot.Dangerous(one) }
}
