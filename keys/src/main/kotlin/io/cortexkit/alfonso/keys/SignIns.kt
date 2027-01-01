package io.cortexkit.alfonso.keys

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.foundation.layout.Column
import io.cortexkit.alfonso.bridge.KeysReminder
import io.cortexkit.alfonso.bridge.features.OnSignIns
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.features.SignInsPage
import io.cortexkit.alfonso.bridge.signins.ComputerName
import io.cortexkit.alfonso.bridge.signins.Line
import io.cortexkit.alfonso.bridge.signins.Note
import io.cortexkit.alfonso.bridge.signins.Place
import io.cortexkit.alfonso.bridge.signins.Row
import io.cortexkit.alfonso.bridge.signins.Standing
import io.cortexkit.alfonso.ui.Crown
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.WashRow
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberOneTap
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.PermissionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SignInWords
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.computerName
import io.cortexkit.alfonso.words.then
import io.cortexkit.alfonso.bridge.ComputerName as PairedName

@Composable
internal fun signInWords(): SignInWords {
    val clock = clock()
    return remember(clock) { SignInWords(clock) }
}

/**
 * The sign-ins and keys of all computers.
 *
 * @param page null while the core has said nothing.
 * @param hasSecrets the secrets are beside them. Without them this list has no tabs, because one tab alone is none.
 * @param reminders one for each computer that was removed from the account and whose keys aren't all changed yet.
 * @param opensToChange gets the number of the one that was tapped.
 */
@Composable
fun SignInsScreen(
    page: SignInsPage?, does: (OnSignIns) -> Unit, goes: (ToKeys) -> Unit, hasSecrets: Boolean = true, programs: SignInPrograms? = null,
    reminders: List<KeysReminder> = emptyList(), opensToChange: (Long) -> Unit = {},
) {
    val list = page?.list
    val words = signInWords()
    val empty = page?.let { words.empty(it.list, it.search, it.vaultHolds.isNotEmpty()) }
    // Nobody has answered yet, and the wheel says so once for all computers.
    val isFirst = empty != null && list != null && list.isReading && list.notes.all { it is Note.NotYetRead }
    val pull = list?.let { Pull(say(R.string.quotas_refresh), it.isReading && !isFirst) { does(OnSignIns.Read) } }
    val state = rememberPage()
    var startedAtFocus by rememberSaveable { mutableStateOf(false) }
    val focus = remember(page?.focus, list, hasSecrets, isFirst, reminders.size) {
        list?.let { rows ->
            page.focus?.let { at ->
                // Search, optional tabs, reminders and timestamp, then the notes and one heading per group.
                var index = 1 + reminders.size + (if (hasSecrets) 1 else 0) + (if (rows.checkedAt == null) 0 else 1) + (if (isFirst) 0 else rows.notes.size)
                for (group in rows.groups) {
                    index++
                    val inGroup = group.rows.indexOfFirst { it.place == at }
                    if (inGroup >= 0) return@remember index + inGroup
                    index += group.rows.size
                }
            }
        }
        null
    }
    LaunchedEffect(focus) {
        if (focus != null && !startedAtFocus) {
            startedAtFocus = true
            state.holds(focus, 0)
        }
    }
    if (programs != null) TellsVisibleSignIns(state, list?.groups.orEmpty(), programs.inSight)
    Page(say(R.string.sign_ins_title), { goes(ToKeys.Back) }, say(R.string.page_back), pull = pull, state = state) {
        if (hasSecrets) item("lists") { TwoLists(isSecrets = false, goes) }
        if (page == null || list == null) return@Page
        item("search") { SearchField(say(R.string.sign_ins_search), page.search, { does(OnSignIns.Search(it)) }) }
        for (reminder in reminders) item("to change ${reminder.open}") {
            val tap = rememberOneTap(reminder)
            WashRow(say(reminder.words.title), say(reminder.words.text)) { tap.takes { opensToChange(reminder.open) } }
        }
        list.checkedAt?.let { at -> item("checked") { timed(isSteady = true) { now -> PermissionWords.checked(at, now) }?.let { Note(it) } } }
        if (!isFirst) unknown(list.notes)
        for (group in list.groups) {
            section(say(words.group(group.kind)))
            rowsCard(group.rows, { keyOf(it.place) }) {
                Column {
                    SignInRow(it, goes)
                    if (programs != null) ProgramsForSignIn(it, programs)
                }
            }
        }
        if (empty != null) item("empty") {
            if (isFirst) Waiting(say(empty)) else Empty(say(empty), if (page.search.isBlank()) Sign.Key else Sign.Search)
        }
        vaultHolds(page.vaultHolds, goes) { does(OnSignIns.RetryVault(it)) }
        // Among what a search has found it would look like one of the results.
        if (page.search.isBlank() && !isFirst) item("connections") {
            RowsCard { Row(say(R.string.conn_title_all), say(R.string.sign_ins_connections), end = End.Arrow, onTap = { goes(ToKeys.Connections) }) }
        }
    }
}

/** The way from one list to the other. Both stand below the same title. */
@Composable
internal fun TwoLists(isSecrets: Boolean, goes: (ToKeys) -> Unit) =
    Tabs(listOf(say(R.string.sign_ins_title), say(R.string.sign_ins_secrets)), if (isSecrets) 1 else 0, { goes(ToKeys.List(it == 1)) })

/** One sign-in or key, however many computers have it. */
@Composable
private fun SignInRow(row: Row, goes: (ToKeys) -> Unit) {
    val words = signInWords()
    val name = own(row.names.joinToString(" · "))
    val only = row.lines.singleOrNull()
    Row(
        name, timed { now -> words.line(row, now).let { line -> Timed(line.words.then(only?.let(words::onlyHere)), line.changesAt) } },
        Start.ATile(OnTile.AProvider(row.provider, name), standsOf(row.standing), if (row.standing == Standing.Works) say(words.standing(row.standing, null)) else null),
        row.plan?.let { End.Value(own(it.name)) + End.Arrow } ?: End.Arrow,
        // A change belongs to the vault of one computer, so the person chooses it first.
        { goes(ToKeys.Further(if (only == null) SignInsAt.Computers(row.place) else SignInsAt.One(only.place))) },
        note = words.trouble(row)?.let { say(it) },
    )
}

/** The same dot in the list and on the page of a sign-in. What is wrong stands beside it in words. */
internal fun standsOf(standing: Standing): Stands = when (standing) {
    Standing.Works -> Stands.Well
    Standing.SignedOut -> Stands.Off
    is Standing.Moving, is Standing.Condition, Standing.Unknown, Standing.KeyRefused, Standing.NeedsSignIn, Standing.Damaged -> Stands.Waits
}

/** The computers that have the same sign-in or key. Each has its own page, because a change belongs to one vault. */
@Composable
fun ComputersScreen(page: SignInsPage?, goes: (ToKeys) -> Unit) = Page(null, { goes(ToKeys.Back) }, say(R.string.page_back), hasCome = page != null) {
    val row = page?.row
    if (row == null) return@Page item("gone") { Empty(say(R.string.sign_in_gone), Sign.Key) }
    val name = row.names.joinToString(" · ")
    item("head") { Crown(OnTile.AProvider(row.provider, own(name)), own(name), dot = standsOf(row.standing), means = say(signInWords().standing(row.standing, name))) }
    item("computers") { RowsCard { for (line in row.lines) OnComputer(line, name, goes) } }
}

@Composable
private fun OnComputer(line: Line, name: String, goes: (ToKeys) -> Unit) {
    val words = signInWords()
    val change = line.change?.let { words.change(it, name, line.computer) }
    Row(
        say(computerName(line.computer.paired())), timed { now -> words.what(line.what, now) }, Start.ASign(Sign.Computer), End.Arrow,
        { goes(ToKeys.Further(SignInsAt.One(line.place))) }, note = (change ?: words.trouble(line, name))?.let { say(it) },
    )
}

/** What isn't known, by computer. It stands above what is known, because that can be old or not all of it. */
internal fun PageScope.unknown(notes: List<Note>) = rowsCard(notes.withIndex().toList(), { "unknown ${it.index}" }) { (_, note) ->
    val words = signInWords()
    val title = timed { now -> words.note(note, now).let { Timed(it.title, it.changesAt) } } ?: return@rowsCard
    Row(title, timed { now -> words.note(note, now).let { heading -> heading.text?.let { Timed(it, heading.changesAt) } } }, Start.ASign(signOf(note), Tone.Soft))
}

private fun signOf(note: Note) = when (note) {
    is Note.Silent -> Sign.Away
    is Note.PhoneAccessOff -> Sign.PhoneOff
    is Note.NotYetRead, is Note.CantRead, is Note.NotOffered, is Note.RowsUnreadable -> Sign.Computer
}

internal fun ComputerName.paired() = PairedName(name, mark)

/** Android keeps the places of a list as texts and can't keep a type of ours. */
internal fun keyOf(place: Place) = "${place.computer.text} ${place.id} ${place.nth}"
