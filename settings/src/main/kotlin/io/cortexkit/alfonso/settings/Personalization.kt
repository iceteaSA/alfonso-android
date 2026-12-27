package io.cortexkit.alfonso.settings

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnProfile
import io.cortexkit.alfonso.bridge.features.ProfilePage
import io.cortexkit.alfonso.bridge.profile.Change
import io.cortexkit.alfonso.bridge.profile.Known
import io.cortexkit.alfonso.bridge.profile.Lines
import io.cortexkit.alfonso.bridge.profile.Locked
import io.cortexkit.alfonso.bridge.profile.Place
import io.cortexkit.alfonso.bridge.profile.ReplyLength
import io.cortexkit.alfonso.bridge.profile.SaveId
import io.cortexkit.alfonso.bridge.profile.SavedEnd
import io.cortexkit.alfonso.bridge.profile.Scope
import io.cortexkit.alfonso.bridge.profile.ScopeKind
import io.cortexkit.alfonso.bridge.profile.Technical
import io.cortexkit.alfonso.bridge.profile.ValueOfReplyLength
import io.cortexkit.alfonso.bridge.profile.ValueOfTechnical
import io.cortexkit.alfonso.bridge.profile.ValueOfText
import io.cortexkit.alfonso.bridge.profile.What
import io.cortexkit.alfonso.ui.DiscardChanges
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Option
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.ProfileWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

/**
 * Android's time zones.
 *
 * @property here the phone's own.
 * @property all in the order of their names. Android reads them from a file, so whoever makes this isn't on the main thread.
 */
data class Zones(val here: String, val all: List<String>)

/**
 * What every Fonso knows about the person, with the list of what they know in each workspace and project behind it.
 *
 * @param page null while the core has said nothing.
 * @param number the page's own number. With another one, a new core has made it, and that one knows nothing of a save.
 * @param words with the names of the paired computers.
 * @param zones null until they are read.
 */
@Composable
fun ProfileScreen(page: ProfilePage?, number: Long, words: ProfileWords, zones: Zones?, does: (OnProfile) -> Unit, back: () -> Unit) {
    var showsKnown by rememberSaveable { mutableStateOf(false) }
    var editing by rememberSaveable(stateSaver = KEEPS) { mutableStateOf<What?>(null) }
    val edits = { what: What -> editing = what }
    // The page about zones takes the place of this one, because its list is far too long for a sheet.
    if (editing == What.TimeZone && page != null) {
        val saving = rememberSaving(page.its.saved?.id, page.its.saving, number, { editing = null }, does)
        return ZonePage(page, saving, words, zones) { editing = null }
    }
    if (showsKnown) {
        val closes = { showsKnown = false; does(OnProfile.ShowsKnown(false)) }
        BackHandler(onBack = closes)
        KnownPage(page?.known, words, edits, closes)
    } else {
        ProfileItself(page, words, edits, { showsKnown = true; does(OnProfile.ShowsKnown(true)) }, back)
    }
    val what = editing ?: return
    if (page == null) return
    val saving = rememberSaving(page.its.saved?.id, page.its.saving, number, { editing = null }, does)
    val closes = { editing = null }
    when (what) {
        What.Technical -> ChoiceSheet(what, page, saving, words, Technical.entries, { words.technical(it) }, { Change.Technical(it) }, closes) { (it.technical.value as? ValueOfTechnical.Is)?.value }
        What.ReplyLength -> ChoiceSheet(what, page, saving, words, ReplyLength.entries, { words.length(it) }, { Change.ReplyLength(it) }, closes) { (it.replyLength.value as? ValueOfReplyLength.Is)?.value }
        else -> TextSheet(what, page, saving, words, closes)
    }
}

@Composable
private fun ProfileItself(page: ProfilePage?, words: ProfileWords, edits: (What) -> Unit, showsKnown: () -> Unit, back: () -> Unit) {
    val its = page?.its
    val lines = its?.lines
    // Nothing is known yet, and there's nothing to say about it but that it's on its way.
    val isComing = its == null || lines == null && its.locked == null && its.notRead.isEmpty()
    Page(say(R.string.profile_title), back, say(R.string.page_back), hasCome = !isComing) {
        if (its == null || isComing) return@Page
        note(say(R.string.profile_note))
        notes(words.notes(its))
        if (lines == null) return@Page
        val canChange = its.locked == null
        fun PageScope.card(vararg rows: What, last: (@Composable () -> Unit)? = null) = item(rows[0].toString()) {
            RowsCard {
                for (what in rows) {
                    val row = words.row(what)
                    // Why none of them can be changed is said once, above all of them.
                    Row(say(row.title), row.text?.let { say(it) }, end = shown(what, lines, words).let { if (canChange) it + End.Arrow else it }, onTap = { edits(what) }.takeIf { canChange })
                }
                last?.invoke()
            }
        }
        card(What.Name, What.Called, What.Pronouns)
        card(What.Technical, What.ReplyLength, What.TimeZone) {
            Row(say(R.string.profile_knows), say(R.string.profile_knows_text), end = End.Value(say(words.known(lines))) + End.Arrow, onTap = showsKnown)
        }
    }
}

@Composable
private fun shown(what: What, lines: Lines, words: ProfileWords): End.Value = End.Value(
    when (what) {
        What.Name -> say(words.value(lines.name))
        What.Called -> say(words.value(lines.called))
        What.Pronouns -> say(words.value(lines.pronouns))
        What.Technical -> say(words.value(lines.technical))
        What.ReplyLength -> say(words.value(lines.replyLength))
        What.TimeZone -> say(words.zone(lines.timeZone))
        is What.Knows -> say(words.known(lines))
    },
)

private fun PageScope.notes(all: List<Sentence>) {
    if (all.isNotEmpty()) item("notes") { Wash(null) { for (one in all) Paragraph(say(one), tone = Tone.Ink) } }
}

@Composable
private fun KnownPage(known: Known?, words: ProfileWords, edits: (What) -> Unit, back: () -> Unit) {
    val isComing = known == null || known.isReading && known.places.isEmpty() && known.notRead.isEmpty() && known.away.isEmpty()
    Page(say(R.string.profile_knows), back, say(R.string.page_back), hasCome = !isComing) {
        if (known == null || isComing) return@Page
        note(say(R.string.profile_knows_note))
        notes(words.notes(known))
        for ((kind, heading) in listOf(ScopeKind.Workspace to R.string.folders_workspaces, ScopeKind.Project to R.string.folders_projects)) {
            val places = known.places.filter { it.scope.kind == kind }
            if (places.isEmpty()) continue
            section(say(heading))
            rowsCard(places, { "$kind ${it.scope.id}" }) { place -> KnownRow(place, words) { edits(What.Knows(place.scope)) } }
        }
    }
}

@Composable
private fun KnownRow(place: Place, words: ProfileWords, edits: () -> Unit) {
    // While it's saved, the line itself says so.
    val locked = place.locked?.takeIf { it != Locked.Saving }
    val press = if (locked != null) Press.Not(say(words.locked(locked))) else Press.Yes
    val name = if (place.name.isNullOrBlank()) exact(place.scope.id) else say(words.place(place))
    Row(name, say(words.value(place.text)), end = End.Arrow, onTap = edits.takeIf { place.locked != Locked.Saving }, press = press)
}

// ---- Saving ----

/** One "Save" of a sheet. */
private class Saving(private val begins: (Change) -> Unit, val isUnderWay: Boolean) {
    fun save(change: Change) {
        if (!isUnderWay) begins(change)
    }
}

/**
 * Follows a save from its tap to its end. A tap has no number of its own, so its end is the next one that's another than the last one before
 * the tap.
 *
 * @param closes it's done, or nobody knows of it any more.
 */
@Composable
private fun rememberSaving(last: SaveId?, now: SaveId?, number: Long, closes: () -> Unit, does: (OnProfile) -> Unit): Saving {
    var before by remember { mutableStateOf<Pair<SaveId?, Long>?>(null) }
    LaunchedEffect(last, number) {
        val (id, page) = before ?: return@LaunchedEffect
        // A new core has made the page, and no end will ever come for what the last one was told.
        if (page != number) closes()
        if (last != id) before = null
    }
    val isUnderWay = before != null || now != null
    return remember(last, number, isUnderWay, does) { Saving({ before = last to number; does(OnProfile.Save(it)) }, isUnderWay) }
}

private data class Result(val wrong: Words? = null, val isUnconfirmed: Boolean = false)

/** What became of the last save of this form, as long as nothing was changed since. Closes the form when it's done. */
@Composable
private fun result(what: What, page: ProfilePage, words: ProfileWords, saving: Saving, isTouched: Boolean, closes: () -> Unit): Result {
    // What was saved before this sheet was opened is no news here.
    val first = rememberSaveable { page.its.saved?.id.toString() }
    val saved = page.its.saved?.takeIf { it.what == what && it.id.toString() != first } ?: return Result()
    val sentence = words.saved(saved.end)
    if (sentence == null) LaunchedEffect(saved.id) { closes() }
    if (saving.isUnderWay || isTouched) return Result()
    return Result(sentence?.let { say(it) }, saved.end == SavedEnd.NotConfirmed)
}

@Composable
private fun SaveButton(saves: () -> Unit, saving: Saving, page: ProfilePage, words: ProfileWords, canSave: Boolean = true) {
    val locked = page.its.locked?.takeIf { it != Locked.Saving }
    val press = when {
        saving.isUnderWay -> Press.UnderWay
        // The computer has gone while the sheet was open.
        locked != null -> Press.Not(say(words.locked(locked)))
        else -> Press.Yes
    }
    if (canSave) MainButton(say(R.string.makeup_save), saves, press)
}

@Composable
private fun TextSheet(what: What, page: ProfilePage, saving: Saving, words: ProfileWords, closes: () -> Unit) {
    val lines = page.its.lines
    val place = (what as? What.Knows)?.let { knows -> page.known?.places?.find { it.scope == knows.scope } }
    val line = when (what) {
        What.Name -> lines?.name
        What.Called -> lines?.called
        What.Pronouns -> lines?.pronouns
        else -> place?.text
    }
    val present = rememberSaveable { (line?.value as? ValueOfText.Is)?.value.orEmpty() }
    var typed by rememberSaveable { mutableStateOf(present) }
    var saved by rememberSaveable { mutableStateOf<String?>(null) }
    val saves = {
        saved = typed
        saving.save(
            when (what) {
                What.Name -> Change.Name(typed)
                What.Called -> Change.Called(typed)
                What.Pronouns -> Change.Pronouns(typed)
                is What.Knows -> Change.Knows(what.scope, typed)
                What.Technical, What.ReplyLength, What.TimeZone -> error("a choice and not a text")
            },
        )
    }
    val row = words.row(what)
    val result = result(what, page, words, saving, isTouched = typed != saved, closes)
    Sheet(
        closes, place?.let { say(words.place(it)) } ?: say(row.title), isHeld = saving.isUnderWay,
        foot = { SaveButton(saves, saving, page, words) }, isUnkept = { typed != present && !result.isUnconfirmed },
    ) {
        val label = say(if (what is What.Knows) R.string.profile_knows else NAMES.getValue(what))
        val typing = if (what == What.Name || what == What.Called) Typed.Name else Typed.Words
        Field(label, typed, { typed = it }, row.text?.let { say(it) }, result.wrong, typed = typing, press = if (saving.isUnderWay) Press.UnderWay else Press.Yes, isKept = true, onDone = saves, isFirst = true)
    }
}

/** The same words as at the row, because the label is what TalkBack says of the field. */
private val NAMES = mapOf(What.Name to R.string.profile_name, What.Called to R.string.profile_called, What.Pronouns to R.string.profile_pronouns)

@Composable
private fun <T : Enum<T>> ChoiceSheet(
    what: What, page: ProfilePage, saving: Saving, words: ProfileWords, all: List<T>, name: (T) -> Sentence, change: (T) -> Change, closes: () -> Unit, present: (Lines) -> T?,
) {
    val before by rememberSaveable { mutableStateOf(page.its.lines?.let(present)?.ordinal) }
    var chosen by rememberSaveable { mutableStateOf(before) }
    var saved by rememberSaveable { mutableStateOf<Int?>(null) }
    val row = words.row(what)
    val result = result(what, page, words, saving, isTouched = chosen != saved, closes)
    val saves = {
        saved = chosen
        chosen?.let { saving.save(change(all[it])) } ?: Unit
    }
    Sheet(
        closes, say(row.title), row.text?.let { say(it) }, isHeld = saving.isUnderWay,
        foot = { SaveButton(saves, saving, page, words, canSave = chosen != null) }, isUnkept = { chosen != before && !result.isUnconfirmed },
    ) {
        for (one in all) Option(say(name(one)), one.ordinal == chosen, { if (!saving.isUnderWay) chosen = one.ordinal })
        result.wrong?.let { Wrong(it) }
    }
}

@Composable
private fun Wrong(words: Words) = Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(words, Letters.Small, Tone.Brick) }

@Composable
private fun ZonePage(page: ProfilePage, saving: Saving, words: ProfileWords, zones: Zones?, closes: () -> Unit) {
    val present by rememberSaveable { mutableStateOf((page.its.lines?.timeZone?.value as? ValueOfText.Is)?.value) }
    var chosen by rememberSaveable { mutableStateOf(present) }
    var saved by rememberSaveable { mutableStateOf<String?>(null) }
    var search by rememberSaveable { mutableStateOf("") }
    val result = result(What.TimeZone, page, words, saving, isTouched = chosen != saved, closes)
    var asks by rememberSaveable { mutableStateOf(false) }
    val leaves = {
        if (!saving.isUnderWay) {
            if (chosen != present && !result.isUnconfirmed) asks = true else closes()
        }
    }
    BackHandler(onBack = leaves)
    val saves = {
        saved = chosen
        saving.save(Change.TimeZone(chosen))
    }
    Page(
        say(R.string.profile_zone), leaves, say(R.string.page_close), isOver = true, hasCome = zones != null,
        foot = {
            result.wrong?.let { Wrong(it) }
            SaveButton(saves, saving, page, words, canSave = chosen != null && zones != null)
        },
    ) {
        if (zones == null) return@Page
        item("search") { SearchField(say(R.string.zone_search), search, onType = { search = it }) }
        item("here") {
            RowsCard { Row(say(R.string.profile_this_zone), exact(readable(zones.here)), Start.AChoice(chosen == zones.here), onTap = { chosen = zones.here }) }
        }
        val wanted = search.trim()
        val found = if (wanted.isEmpty()) zones.all else zones.all.filter { readable(it).contains(wanted.replace('_', ' '), ignoreCase = true) }
        if (found.isEmpty()) note(say(R.string.search_nothing))
        // The zone of this phone has its mark above, and two marks would look like two zones.
        rowsCard(found, { it }) { zone -> Row(exact(readable(zone)), start = Start.AChoice(chosen == zone && zone != zones.here), onTap = { chosen = zone }) }
    }
    if (asks) DiscardChanges({ asks = false }) { if (asks) { asks = false; closes() } }
}

/** "America/New York". The file of the zones has no spaces in it. */
private fun readable(zone: String) = zone.replace('_', ' ')

/** Which row is being changed, for Android to keep when it makes the activity anew. */
private val KEEPS = Saver<What?, List<String>>(
    save = { what ->
        when (what) {
            null -> emptyList()
            What.Name -> listOf("name")
            What.Called -> listOf("called")
            What.Pronouns -> listOf("pronouns")
            What.Technical -> listOf("technical")
            What.ReplyLength -> listOf("length")
            What.TimeZone -> listOf("zone")
            is What.Knows -> listOf("knows", what.scope.kind.name, what.scope.id)
        }
    },
    restore = { parts ->
        when (parts.firstOrNull()) {
            "name" -> What.Name
            "called" -> What.Called
            "pronouns" -> What.Pronouns
            "technical" -> What.Technical
            "length" -> What.ReplyLength
            "zone" -> What.TimeZone
            "knows" -> What.Knows(Scope(ScopeKind.valueOf(parts[1]), parts[2]))
            else -> null
        }
    },
)
