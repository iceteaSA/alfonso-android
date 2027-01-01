package io.cortexkit.alfonso.asks

import io.cortexkit.alfonso.ui.dotted

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.AboutHistory
import io.cortexkit.alfonso.bridge.features.AnswerByline
import io.cortexkit.alfonso.bridge.features.HistoryLines
import io.cortexkit.alfonso.bridge.features.HistoryPage
import io.cortexkit.alfonso.bridge.features.HistoryRowWords
import io.cortexkit.alfonso.bridge.features.OnHistory
import io.cortexkit.alfonso.bridge.history.Deleting
import io.cortexkit.alfonso.bridge.history.Deletion
import io.cortexkit.alfonso.bridge.history.EntryWording
import io.cortexkit.alfonso.bridge.history.Note as Missed
import io.cortexkit.alfonso.bridge.history.Effect
import io.cortexkit.alfonso.bridge.history.Missing
import io.cortexkit.alfonso.bridge.history.More
import io.cortexkit.alfonso.bridge.history.Named
import io.cortexkit.alfonso.bridge.history.Row
import io.cortexkit.alfonso.bridge.history.What
import io.cortexkit.alfonso.bridge.history.Who
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.MarkLook
import io.cortexkit.alfonso.ui.Menu
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Picker
import io.cortexkit.alfonso.ui.Pickers
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.rememberMenuPlace
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Clock
import io.cortexkit.alfonso.words.HistoryWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.bridge.permissions.ComputerName as KeyedName
import io.cortexkit.alfonso.ui.Empty as EmptyPart
import io.cortexkit.alfonso.ui.Row as RowPart

/** Where the history leads. */
sealed interface ToHistory {
    data object Back : ToHistory

    /** The other tab: what is allowed now. */
    data object AllowedNow : ToHistory

    /** What this Fonso may do. */
    data class Permissions(val fonso: FonsoId) : ToHistory
}

/**
 * The history of answers: who allowed what, when, and from where. One answer lies over the list, and the list stays where it was.
 *
 * @param page null while the core has said nothing yet.
 * @param means how this phone checks the person before a history is deleted. Null as long as nobody knows it.
 * @param actions what the links in a computer's reason do.
 */
@Composable
fun HistoryScreen(page: HistoryPage?, means: Means?, does: (OnHistory) -> Unit, goes: (ToHistory) -> Unit, actions: TroubleActions? = null) {
    val list = rememberPage()
    val answer = page?.answer
    if (answer != null) {
        BackHandler { does(OnHistory.Close) }
        AnswerPage(answer, { does(OnHistory.Close) }, goes)
        return
    }
    val clock = clock()
    val words = page?.words
    val at = rememberMenuPlace()
    var isMenuOpen by rememberSaveable { mutableStateOf(false) }
    val its = page?.its
    val can = its?.canDelete.orEmpty()
    val hasPermissions = rememberOffers().has(AppPart.Permissions)
    Page(
        say(R.string.history_over), { goes(ToHistory.Back) }, say(R.string.page_back), state = list, hasCome = its != null,
        actions = if (can.isEmpty()) null else ({ RoundButton(Sign.More, say(R.string.history_more), { isMenuOpen = true }, at = at) }),
        pull = its?.let { Pull(say(R.string.quotas_refresh), it.isRefreshing) { does(OnHistory.Refresh) } },
    ) {
        if (page != null) list(page, hasPermissions, clock, does, goes, actions)
    }
    if (isMenuOpen) Menu(
        can.zip(words?.delete.orEmpty()).map { (computer, words) -> MenuItem(say(words), Sign.Bin, tone = Tone.Brick) { does(OnHistory.PressDelete(computer.key)) } },
        at, { isMenuOpen = false },
    )
    val question = page?.question
    val asks = words?.question
    if (question != null && asks != null) Sheet(
        { does(OnHistory.Dismiss) }, say(asks.title), asks.paragraphs.map { say(it) }.reduceOrNull { above, below -> above.below(below) },
        foot = {
            MainButton(say(asks.button), { does(OnHistory.Delete(question.id)) }, look = ButtonLook.Danger, check = means)
            MainButton(say(R.string.cancel), { does(OnHistory.Dismiss) }, look = ButtonLook.Plain)
        },
    )
}

/** @param hasPermissions what is allowed now stands beside it. Without that the history has no tabs, because one tab alone is none. */
private fun PageScope.list(
    page: HistoryPage, hasPermissions: Boolean, clock: Clock, does: (OnHistory) -> Unit, goes: (ToHistory) -> Unit, actions: TroubleActions?,
) {
    val its = page.its
    val words = page.words
    if (hasPermissions) item("tabs") {
        Box(Modifier.padding(bottom = 6.dp)) { Tabs(listOf(say(R.string.history_allowed_now), say(words.title)), 1, { if (it == 0) goes(ToHistory.AllowedNow) }) }
    }
    item("choices") { Choices(page, does) }
    for ((one, says) in its.deletions.zip(words.deletions)) item("deletion ${one.computer.key.text}") { Became(one, says, does, page.reasonOf(one), actions) }
    for ((note, says) in its.notes.zip(words.notes)) item("note ${note.computer.key.text} ${note.why::class.simpleName}") {
        Column(Modifier.padding(start = 24.dp, end = 24.dp, bottom = 10.dp), Arrangement.spacedBy(2.dp)) {
            Fact(Sign.Computer, say(says.title))
            says.text?.let { Box(Modifier.padding(start = 27.dp)) { Paragraph(say(it), Letters.Small) } }
            page.reasonOf(note)?.let { Box(Modifier.padding(start = 27.dp)) { TroubleLines(it, actions, inCard = true) } }
        }
    }
    words.pull?.takeIf { its.notes.any { it.why.mayHelpToPull } }?.let { item("pull") { Note(say(it)) } }
    empty(page, does)
    for (day in its.rows.zip(words.rows).byDay(clock)) {
        val first = day.first().first
        item("day ${first.key.text}") { timed { now -> clock.dayName(first.at, now) }?.let { Section(it) } }
        rowsCard(day, { it.first.key.text }) { (row, says) -> Answered(row, says, page, clock) { does(OnHistory.Open(row.key)) } }
    }
    if (its.more != More.None) item("more") {
        // This piece is only made when the end of the list is near.
        if (its.more == More.Can) LaunchedEffect(page) { does(OnHistory.More) }
        words.older?.let { RowPart(say(it), start = Start.AWheel) }
    }
}

/** Why answers of this computer are missing, by its own word or by that of the way to it. Only these two notes can have a reason. */
private fun HistoryPage.reasonOf(note: Missed): Trouble? = when (note.why) {
    Missing.Unreached, is Missing.Refused -> reason(AboutHistory.Note, note.computer)
    Missing.NeedsUpdate, Missing.Unreadable, Missing.Reading, is Missing.Entries -> null
}

/** Why it wasn't deleted. */
private fun HistoryPage.reasonOf(deletion: Deletion): Trouble? = if (deletion.state is Deleting.Refused) reason(AboutHistory.Deletion, deletion.computer) else null

private fun HistoryPage.reason(about: AboutHistory, computer: KeyedName): Trouble? = troubles.find { it.about == about && it.computer == computer.key }?.trouble

/** Reading once more changes nothing about a computer that is too old, or about an answer that is still on its way. */
private val Missing.mayHelpToPull get() = when (this) {
    Missing.Unreached, is Missing.Refused, Missing.Unreadable -> true
    Missing.NeedsUpdate, Missing.Reading, is Missing.Entries -> false
}

private fun PageScope.empty(page: HistoryPage, does: (OnHistory) -> Unit) {
    val why = page.words.empty ?: return
    val all = page.words.showAll
    item("empty") {
        if (page.its.isReading) return@item Waiting(say(why))
        EmptyPart(say(why), Sign.Clock, button = if (all != null) ({ SmallButton(say(all), { does(OnHistory.ShowAll) }) }) else null)
    }
}

@Composable
private fun Choices(page: HistoryPage, does: (OnHistory) -> Unit) {
    val its = page.its
    val words = page.words
    val by = rememberMenuPlace()
    val who = rememberMenuPlace()
    var open by rememberSaveable { mutableStateOf<Int?>(null) }
    Pickers {
        words.by.find { (whose, _) -> whose == its.choices.by }?.let { (_, says) -> Picker(say(says), { open = 0 }, by, say(words.answeredBy)) }
        if (!its.isAboutOne) Picker(say(words.fonso), { open = 1 }, who)
    }
    when (open) {
        0 -> Menu(words.by.map { (whose, says) -> MenuItem(say(says), isOn = whose == its.choices.by) { does(OnHistory.ChooseBy(whose)) } }, by, { open = null })
        1 -> Menu(
            listOf(MenuItem(say(words.allFonsos), isOn = its.choices.fonso == null) { does(OnHistory.ChooseFonso(null)) }) +
                its.fonsos.zip(words.fonsos).map { (one, name) -> MenuItem(say(name), isOn = one.id == its.choices.fonso) { does(OnHistory.ChooseFonso(one.id)) } },
            who, { open = null },
        )
    }
}

/** What became of deleting, until the person has read it. */
@Composable
private fun Became(deletion: Deletion, says: HistoryLines, does: (OnHistory) -> Unit, reason: Trouble?, actions: TroubleActions?) {
    val second = says.text?.let { say(it) }
    RowsCard {
        // One piece, because the reason belongs to the row above it and no line parts them.
        Column {
            if (deletion.isOver) ActionRow(say(says.title), Action.Button(say(R.string.done)) { does(OnHistory.PutAway(deletion.computer.key)) }, second)
            else RowPart(say(says.title), second, Start.AWheel)
            if (reason != null) Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) { TroubleLines(reason, actions, inCard = true) }
        }
    }
}

/** The rows of each day. Two days that lie beside each other never have the same name, whatever day it is now. */
private fun List<Pair<Row, HistoryRowWords>>.byDay(clock: Clock): List<List<Pair<Row, HistoryRowWords>>> {
    val days = ArrayList<ArrayList<Pair<Row, HistoryRowWords>>>()
    var name: Any? = null
    for (one in this) {
        val its = clock.dayName(one.first.at, 0).words
        if (its != name) days += ArrayList<Pair<Row, HistoryRowWords>>()
        name = its
        days.last() += one
    }
    return days
}

@Composable
private fun Answered(row: Row, says: HistoryRowWords, page: HistoryPage, clock: Clock, opens: () -> Unit) {
    val face = page.faceOf(row.who, row.forWhom)
    val start = when {
        row.what == What.HistoryDeleted -> Start.ASign(Sign.Bin, Tone.Soft, isAsWideAsFace = true)
        else -> Start.AFace(face, FaceSize.Small)
    }
    val look = if (row.given.effect == Effect.NotAllowed) MarkLook.Wrong else MarkLook.Strong
    val wording = row.wording
    // The computer's own words stand there as long as it has some.
    val asked = says.title?.let { say(it) } ?: wording.read("summary", excerpt = true) ?: wording.written("summary", row.asked?.text.orEmpty())
    val answer = says.answer?.let { say(it) } ?: wording.read("choice/answer", excerpt = true) ?: wording.written("choice/answer", row.given.answer?.text.orEmpty())
    val asker = says.asker.map { it.words(wording) }
    RowPart(
        asked, asker.takeIf { it.isNotEmpty() }?.let(::dotted), start, End.Value(say(HistoryWords.time(row.at, clock))), opens,
        note = dotted(listOf(answer, say(says.by))), noteTone = Tone.Soft, noteMarks = listOf(Mark(answer, look)), isFromTop = true,
    )
}

/** Who asked, or whom it was for. A name that only the computer knows stands as it was written. */
@Composable
internal fun AnswerByline.words(wording: EntryWording?): Words = when (this) {
    is AnswerByline.Words -> say(sentence)
    is AnswerByline.AsWritten -> wording.written("subject/label", text)
}

/** The face of whoever asked, or of the first one that it's for. The page names each once. */
private fun HistoryPage.faceOf(who: Who, forWhom: List<Named>): FaceOf {
    val fonso = when (who) {
        is Who.Fonso -> who.named
        is Who.Worker -> who.of
        is Who.Part, is Who.Other, Who.NotNamed -> forWhom.firstOrNull()
    }
    return faces.find { it.fonso == fonso?.id }?.face?.shown() ?: FaceOf(null)
}
