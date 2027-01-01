package io.cortexkit.alfonso.permissions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row as Across
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HolderWords
import io.cortexkit.alfonso.bridge.LinkedHeading
import io.cortexkit.alfonso.bridge.ListWords
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PermissionWords
import io.cortexkit.alfonso.bridge.PermissionsForm
import io.cortexkit.alfonso.bridge.PermissionsFound
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.PermissionsWords
import io.cortexkit.alfonso.bridge.WentBackWords
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.HolderRow
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.permissions.WentBackNotice
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.id
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence
import io.cortexkit.alfonso.bridge.permissions.Page as Holders

/** Where the pages of the permissions lead. */
sealed interface ToPermissions {
    data object Back : ToPermissions

    /** What was answered before, the other tab of the same page. */
    data object History : ToPermissions

    /**
     * What one holder may do.
     *
     * @property row the one that somebody wants to see there: the refusal that keeps another permission from counting.
     */
    data class Holder(val key: HolderKey, val row: RowKey? = null) : ToPermissions
}

/**
 * Who may do something without asking, and the search through all of it.
 *
 * @param shown [PermissionsShown.Holders] or [PermissionsShown.Search]. Null while the core has said nothing.
 * @param words what the core says on it.
 * @param faces the pictures of the Fonsos that this phone knows. The rows of the core have none.
 * @param headings the words above permissions that end with another one, for what a search has found.
 */
@Composable
fun PermissionsScreen(
    shown: PermissionsShown?, words: PermissionsWords?, faces: Map<FonsoId, Face>, does: (OnPermissions) -> Unit, goes: (ToPermissions) -> Unit, reasons: Reasons = NoReasons,
    headings: List<LinkedHeading> = emptyList(),
) {
    val page = (shown as? PermissionsShown.Holders)?.page
    val found = (shown as? PermissionsShown.Search)?.found
    val list = words?.list
    // The same one for every page that comes, because each card takes it and would be made anew with another one.
    val leads = remember(goes) { { other: OtherRow -> goes(ToPermissions.Holder(other.holder, other.row)) } }
    val hasHistory = rememberOffers().has(AppPart.History)
    Page(list?.title?.let { say(it) } ?: say(R.string.history_over), { goes(ToPermissions.Back) }, say(R.string.page_back), hasCome = page != null || found != null) {
        if (hasHistory) item("tabs") {
            Box(Modifier.padding(bottom = 6.dp)) {
                Tabs(listOf(say(R.string.history_allowed_now), say(R.string.history_title)), 0, { if (it == 1) goes(ToPermissions.History) })
            }
        }
        if (list == null) return@Page
        // Two sentences in one piece, so that nothing new stands between them.
        item("intro") { Note(list.checked?.let { say(list.intro).below(say(it)) } ?: say(list.intro)) }
        for ((notice, says) in page?.wentBack.orEmpty().zip(list.wentBack)) item("went back ${notice.computer.key}") { WentBackCard(notice, says, does) }
        // It stays the same piece in both forms, so that somebody can go on writing while the list below becomes another one.
        item("search") {
            SearchField(
                say(list.search), found?.text.orEmpty(),
                onType = { does(OnPermissions.Look(if (it.isBlank()) PermissionsForm.Holders else PermissionsForm.Search(it))) },
            )
        }
        said(page?.said ?: found?.said.orEmpty(), words.said, reasons, does)
        if (page != null) holders(page, list, faces, goes)
        if (found != null) found(found, list, words.rows, headings, faces, reasons, does, goes, leads)
        // That no computer has answered yet is said by the wheel already.
        val isReading = page != null && page.holders.isEmpty() && !page.nothing && areBeingRead(page.notes)
        if (isReading) item("reading") { Waiting(say(words.reading)) } else unknown(page?.notes ?: found?.notes.orEmpty(), words.notes, reasons)
    }
}

@Composable
private fun WentBackCard(notice: WentBackNotice, says: WentBackWords, does: (OnPermissions) -> Unit) {
    Card {
        Across(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(Modifier.padding(top = 2.dp)) { SignOf(Sign.Warning, 18.dp, Tone.Amber) }
            Column {
                Paragraph(say(says.notice))
                says.dismiss?.let { Button44(say(it), { does(OnPermissions.DismissWentBack(notice.computer.key, notice.noticedAtMs)) }) }
            }
        }
    }
}

private fun PageScope.holders(page: Holders, words: ListWords, faces: Map<FonsoId, Face>, goes: (ToPermissions) -> Unit) {
    val (fonsos, others) = page.holders.zip(words.holders).partition { (holder) -> holder.key.isOfFonsos }
    for ((heading, holders) in listOf(words.fonsos to fonsos, words.others to others)) {
        if (holders.isEmpty()) continue
        section(say(heading.applicationSentence()))
        rowsCard(holders, { "holder ${keyOf(it.first.key)}" }) { (holder, says) -> HolderLine(holder, says, faces[holder.key.fonso], goes) }
    }
    if (page.holders.isEmpty()) words.empty?.let { item("empty") { Empty(say(it), Sign.Hand) } }
}

private fun PageScope.found(
    found: PermissionsFound, list: ListWords, words: List<PermissionWords>, headings: List<LinkedHeading>, faces: Map<FonsoId, Face>, reasons: Reasons, does: (OnPermissions) -> Unit, goes: (ToPermissions) -> Unit,
    leads: (OtherRow) -> Unit,
) {
    if (found.found.isEmpty()) list.empty?.let { item("empty") { Empty(say(it), Sign.Search) } }
    for ((one, says) in found.found.zip(list.holders)) {
        val holder = one.holder
        item("holder ${keyOf(holder.key)}") { RowsCard { HolderLine(holder, says, faces[holder.key.fonso], goes) } }
        permissions(one.rows, words, headings, reasons, does, leads)
    }
}

/** One row of the first level. For a Fonso its number stands below the name, for a group at the end. */
@Composable
private fun HolderLine(holder: HolderRow, says: HolderWords, face: Face?, goes: (ToPermissions) -> Unit) {
    val leads = { goes(ToPermissions.Holder(holder.key)) }
    val count = say(says.count)
    val fonso = holder.named(says.title, face)
    if (fonso != null) return Row(fonso, count, End.Arrow, leads)
    val sign = Start.ASign(signOf(holder.key), Tone.Soft, isAsWideAsFace = true)
    val name = say(says.title)
    val id = if (holder.needsId) holder.key.id?.let(::exact) else null
    if (holder.key.isOfFonsos) Row(name, id ?: count, sign, End.Arrow, leads, note = if (id == null) null else count, noteTone = Tone.Soft)
    else Row(
        name, id, sign, End.Value(own(holder.count.toString()), Tone.Faint) + End.Arrow, leads,
        note = says.note?.let { say(it) }, noteTone = Tone.Soft,
    )
}

/** Whether a holder stands under "Fonsos": one, all of them, or all that work in a project. */
private val HolderKey.isOfFonsos get() = when (this) {
    is HolderKey.Fonso, is HolderKey.FonsoAndWorkers, HolderKey.AnyFonso, is HolderKey.Project -> true
    HolderKey.Modules, is HolderKey.Installed, HolderKey.Programs, HolderKey.Flows, HolderKey.Yours, HolderKey.Others -> false
}

/** The Fonso itself, for its face. */
val HolderKey.fonso: FonsoId? get() = when (this) {
    is HolderKey.Fonso -> fonso
    is HolderKey.FonsoAndWorkers -> fonso
    else -> null
}

private fun signOf(holder: HolderKey) = when (holder) {
    is HolderKey.Fonso, is HolderKey.FonsoAndWorkers, HolderKey.AnyFonso -> Sign.People
    is HolderKey.Project -> Sign.Folder
    HolderKey.Modules -> Sign.Gear
    is HolderKey.Installed -> Sign.Plug
    HolderKey.Programs -> Sign.Computer
    HolderKey.Flows -> Sign.Flow
    HolderKey.Yours -> Sign.Person
    HolderKey.Others -> Sign.Key
}

/** A text of its own for each holder. Android keeps the places of a list as texts and can't keep a type of ours. */
private fun keyOf(holder: HolderKey): String = when (holder) {
    is HolderKey.Fonso -> "fonso ${holder.fonso.text}"
    is HolderKey.FonsoAndWorkers -> "workers ${holder.fonso.text}"
    is HolderKey.Project -> "project ${holder.folder}"
    is HolderKey.Installed -> "installed ${holder.text}"
    HolderKey.AnyFonso -> "any"
    HolderKey.Modules -> "modules"
    HolderKey.Programs -> "programs"
    HolderKey.Flows -> "flows"
    HolderKey.Yours -> "yours"
    HolderKey.Others -> "others"
}

/** No computer has answered since the page was opened, and none has said that it can't. */
internal fun areBeingRead(notes: List<Note>) = notes.all { it is Note.NotYetRead }
