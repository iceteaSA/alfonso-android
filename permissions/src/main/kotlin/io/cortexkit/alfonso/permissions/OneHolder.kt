package io.cortexkit.alfonso.permissions

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.LinkedHeading
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PermissionsWords
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.id
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/**
 * What one holder may do without asking, each with where it counts and the way to end it.
 *
 * @param page null while the core has said nothing about it.
 * @param words what the core says on it.
 * @param face the picture of the Fonso, if it's one that this phone knows.
 * @param row where the page begins, when another page has led to this permission.
 * @param headings the words above permissions that end with another one.
 */
@Composable
fun HolderScreen(
    page: HolderPage?, words: PermissionsWords?, face: Face?, row: RowKey?, does: (OnPermissions) -> Unit, goes: (ToPermissions) -> Unit, reasons: Reasons = NoReasons,
    headings: List<LinkedHeading> = emptyList(),
) {
    val state = rememberPage()
    val scope = rememberCoroutineScope()
    val holder = page?.holder
    val its = words?.holder
    val about = if (holder == null || its == null) null else holder.named(its.holder.title, face)
    val id = page?.shownId

    var isThere by rememberSaveable(row?.text) { mutableStateOf(row == null) }
    val place = if (isThere) null else row?.let { page?.placeOf(it) }
    if (place != null) LaunchedEffect(Unit) {
        state.goTo(place)
        isThere = true
    }
    // The same one for every page that comes, because each card takes it and would be made anew with another one.
    val now by rememberUpdatedState(page)
    val leads = remember(goes) {
        { other: OtherRow ->
            val here = now?.takeIf { it.holder.key == other.holder }?.placeOf(other.row)
            if (here == null) goes(ToPermissions.Holder(other.holder, other.row)) else scope.launch { state.goTo(here) }
            Unit
        }
    }
    Page(
        if (about == null) its?.let { say(it.holder.title) } else null, { goes(ToPermissions.Back) }, say(R.string.page_back),
        about, state = state, hasCome = page != null,
    ) {
        if (page == null || words == null || its == null) return@Page
        if (id != null) item("id") {
            Column(Modifier.padding(start = 24.dp, end = 24.dp, bottom = 14.dp)) {
                Paragraph(exact(id), Letters.Code, Tone.Soft)
                its.holder.note?.let { Paragraph(say(it), Letters.Meta, Tone.Soft) }
            }
        }
        said(page.said, words.said, reasons, does)
        for ((all, says) in page.confirmAll.zip(its.confirmAll)) item("confirm ${all.computer.key.text}") {
            RowsCard {
                ActionRow(
                    say(says.title), Action.Button(say(says.button)) { does(OnPermissions.PressConfirmAll(page.holder.key, all.computer.key)) },
                    says.count?.let { say(it) },
                )
            }
        }
        permissions(page.rows, words.rows, headings, reasons, does, leads)
        if (page.rows.isEmpty()) {
            // That no computer has answered yet is said by the wheel already.
            if (page.checkedAt == null && areBeingRead(page.notes)) return@Page item("reading") { Waiting(say(words.reading)) }
            its.empty?.let { item("empty") { Empty(say(it), Sign.Hand) } }
        }
        unknown(page.notes, words.notes, reasons)
    }
}

/** The id of the holder, where its name doesn't say who it is. */
private val HolderPage.shownId get() = if (holder.needsId) holder.key.id else null

/** The place of the card with this permission among the pieces of the page. Null when it isn't there any more. */
private fun HolderPage.placeOf(row: RowKey): Int? {
    val above = (if (shownId == null) 0 else 1) + said.size + confirmAll.size
    return together(rows, emptyList(), emptyList()).indexOfFirst { it.has(row) }.takeIf { it >= 0 }?.plus(above)
}
