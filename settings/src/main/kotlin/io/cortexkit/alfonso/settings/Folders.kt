package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.PathStep
import io.cortexkit.alfonso.bridge.causes.Trouble as Cause
import io.cortexkit.alfonso.bridge.features.FolderRowWords
import io.cortexkit.alfonso.bridge.features.FolderSheetWords
import io.cortexkit.alfonso.bridge.features.FoldersPage
import io.cortexkit.alfonso.bridge.features.OnFolders
import io.cortexkit.alfonso.bridge.folders.Sheet
import io.cortexkit.alfonso.bridge.folders.SheetState
import io.cortexkit.alfonso.bridge.folders.State
import io.cortexkit.alfonso.bridge.folders.Tapped
import io.cortexkit.alfonso.bridge.folders.TappedState
import io.cortexkit.alfonso.bridge.folders.Trouble
import io.cortexkit.alfonso.bridge.folders.Why
import io.cortexkit.alfonso.bridge.folders.Row as Folder
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.things.troubleBrief
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.PhoneWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence

/**
 * The folders of a computer in which Fonsos may work.
 *
 * @param page null while the core has said nothing.
 * @param actions where the reason for a refused list can lead. The reason on a row leads nowhere.
 */
@Composable
fun FoldersScreen(page: FoldersPage?, does: (OnFolders) -> Unit, back: () -> Unit, actions: TroubleActions? = null) {
    val its = page?.its
    val hasRows = its != null && (its.workspaces.isNotEmpty() || its.projects.isNotEmpty() || its.tapped.isNotEmpty())
    val isComing = its == null || !hasRows && (its.isReading && its.trouble == null || its.trouble == Trouble.NotOffered && page.isStarting)
    // Until the core has said something, the page has the name of the row that leads to it.
    Page(page?.words?.title?.let { say(it) } ?: say(R.string.folders_title), back, say(R.string.page_back), hasCome = !isComing) {
        if (page == null || its == null || isComing) return@Page
        val words = page.words
        item("on") { OnComputer(say(PhoneWords.on(page.on))) }
        note(say(words.warning.applicationSentence()))
        val notes = words.notes
        val cause = page.trouble
        if (its.nothing && its.unreadable <= 0 && !hasRows && cause == null && notes.size == 1) return@Page item("nothing") { Empty(say(notes[0]), Sign.Folder) }
        if (cause != null || notes.isNotEmpty()) item("notes") {
            Card {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    // "Try again" stands below for every trouble, so the reason needs none of its own.
                    if (cause != null) TroubleLines(cause, actions, inCard = true)
                    for (note in notes) Paragraph(say(note), tone = Tone.Ink)
                    val retry = words.retry
                    if (retry != null && its.trouble.canBeTriedAgain) {
                        SmallButton(say(retry), { does(OnFolders.Look) }, if (its.isReading) Press.UnderWay else Press.Yes)
                    }
                }
            }
        }
        if (its.tapped.isNotEmpty()) item("tapped") { RowsCard { its.tapped.forEachIndexed { at, one -> TappedRow(one, page.causeOf(one, at), words.tapped[at]) } } }
        for ((heading, rows) in listOf(words.workspaces to its.workspaces, words.projects to its.projects)) {
            if (rows.isEmpty()) continue
            section(say(heading.applicationSentence()))
            rowsCard(rows, { it.key.text }) { row -> FolderRow(row, page.causeOf(row), words.rows.find { it.row == row.key }, does) }
        }
    }
    val sheet = its?.sheet
    val onSheet = page?.words?.sheet
    if (sheet != null && onSheet != null) FolderSheet(sheet, onSheet, does)
}

/** Why the last approval of a folder was refused, if its computer has said it. It takes the place of the app's own sentence. */
private fun FoldersPage.causeOf(row: Folder): Cause? = if (row.why == Why.Refused) rowTroubles.find { it.row == row.key }?.trouble else null

/** The same for an approval whose folder has no row anymore. [at] is its place in the page's list. */
private fun FoldersPage.causeOf(tapped: Tapped, at: Int): Cause? =
    if (tapped.state == TappedState.Ended(Why.Refused)) tappedTroubles.find { it.at == at.toLong() }?.trouble else null

/** Below the title of a page about a computer: which one. */
@Composable
internal fun OnComputer(words: Words) = Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 8.dp)) { Paragraph(words, isCentered = true) }

/** When the computer is away, the list is read by itself as soon as it's back, and one that is too old can't say it. */
private val Trouble?.canBeTriedAgain get() = when (this) {
    null, Trouble.Away, Trouble.NotOffered -> false
    Trouble.NoAnswer, Trouble.Refused, Trouble.Unreadable -> true
}

/** A row has room for the shortest words about a reason, and for the doubt whether it was done all the same. */
@Composable
private fun brief(cause: Cause, state: Words? = null): Words {
    val detail = listOfNotNull(cause.doubt?.let { say(it) }, state)
    val title = troubleBrief(cause)
    if (detail.isEmpty()) return title
    return if (cause.short == null) together(listOf(title) + detail) else dotted(listOf(title, together(detail)))
}

@Composable
private fun FolderRow(row: Folder, cause: Cause?, words: FolderRowWords?, does: (OnFolders) -> Unit) {
    val state = words?.state?.let { say(it) }
    val why = words?.why?.let { say(it) }
    // Approved, to be approved and what is under way stand at the end. Why it can't be approved is a sentence and stands below.
    val isSentence = row.state == State.CannotVerify || row.state is State.NotNow
    val below = when {
        cause != null -> brief(cause, state.takeIf { isSentence })
        isSentence -> listOfNotNull(why, state).takeIf { it.isNotEmpty() }?.let(::dotted)
        else -> why
    }
    val end = state?.takeUnless { isSentence }?.let { End.Value(it, if (row.state == State.ToApprove) Tone.Link else Tone.Soft) }
    val path = path(row.path)
    val name = row.name.written()
    Row(
        if (name.isEmpty()) path else own(name), path.takeIf { name.isNotEmpty() }, Start.ASign(Sign.Folder, Tone.Soft), end,
        onTap = { does(OnFolders.Press(row.key)) }.takeIf { row.state == State.ToApprove }, note = below,
        noteTone = if (why == null) Tone.Soft else Tone.Amber,
    )
}

@Composable
private fun TappedRow(tapped: Tapped, cause: Cause?, words: Sentence) {
    val name = tapped.name.written()
    val path = path(tapped.path)
    Row(if (name.isEmpty()) path else own(name), path.takeIf { name.isNotEmpty() }, Start.ASign(Sign.Folder, Tone.Soft), note = cause?.let { brief(it) } ?: say(words))
}

/** The last question before Fonsos may work in a folder. The computer checks after it who says yes. */
@Composable
private fun FolderSheet(sheet: Sheet, words: FolderSheetWords, does: (OnFolders) -> Unit) {
    val closes = { does(OnFolders.Dismiss) }
    val noYes = words.status?.let { say(it) }
    // Another folder stands there now, or one that nobody can be sure of. This sheet can never get a yes any more.
    val isOver = sheet.state == SheetState.Changed || sheet.state == SheetState.CannotVerify
    io.cortexkit.alfonso.ui.Sheet(
        closes, say(words.title),
        foot = {
            val press = when {
                sheet.state == SheetState.Ready -> Press.Yes
                sheet.state == SheetState.Reading && noYes != null -> Press.Unsure(noYes)
                // While the services of the computer are starting there's nothing to say yet, and still no yes.
                else -> Press.Not(noYes)
            }
            MainButton(say(words.approve), { does(OnFolders.Approve(sheet.id)) }, press)
            MainButton(say(if (isOver) R.string.page_close else R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        Card {
            if (sheet.name.isNotEmpty()) Paragraph(sheet.name.shown(), Letters.Title)
            Paragraph(sheet.path.flatMap { it.parts }.shown(), Letters.Body)
        }
        Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 16.dp)) { Paragraph(say(words.warning)) }
    }
}

/** With a code for each character that nobody could see, so that two paths that aren't the same never look so. */
private fun List<Part>.written(): String = joinToString("") {
    when (it) {
        is Part.Words -> it.text
        is Part.Code -> it.text
        is Part.Lookalike -> it.text
    }
}

private fun path(steps: List<PathStep>): Words = exact(steps.joinToString("") { it.parts.written() })
