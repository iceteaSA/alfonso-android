package io.cortexkit.alfonso.asks

import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.words.Line

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.HistoryPage
import io.cortexkit.alfonso.bridge.features.OnHistory
import io.cortexkit.alfonso.bridge.history.Deletion
import io.cortexkit.alfonso.bridge.history.Effect
import io.cortexkit.alfonso.bridge.history.Empty
import io.cortexkit.alfonso.bridge.history.Missing
import io.cortexkit.alfonso.bridge.history.More
import io.cortexkit.alfonso.bridge.history.Named
import io.cortexkit.alfonso.bridge.history.Row
import io.cortexkit.alfonso.bridge.history.What
import io.cortexkit.alfonso.bridge.history.Who
import io.cortexkit.alfonso.bridge.history.Whose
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
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.rememberMenuPlace
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.HistoryWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.bridge.ComputerName as PairedName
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
 * @param means what the person confirms with that it's them.
 */
@Composable
fun HistoryScreen(page: HistoryPage?, means: Means, does: (OnHistory) -> Unit, goes: (ToHistory) -> Unit) {
    val list = rememberPage()
    val answer = page?.answer
    if (answer != null) {
        BackHandler { does(OnHistory.Close) }
        AnswerPage(answer, { does(OnHistory.Close) }, goes)
        return
    }
    val clock = clock()
    val words = remember(clock) { HistoryWords(clock) }
    val at = rememberMenuPlace()
    var isMenuOpen by rememberSaveable { mutableStateOf(false) }
    var picksComputer by rememberSaveable { mutableStateOf(false) }
    val its = page?.its
    val can = its?.canDelete.orEmpty()
    val hasPermissions = rememberOffers().has(AppPart.Permissions)
    Page(
        say(R.string.history_over), { goes(ToHistory.Back) }, say(R.string.page_back), state = list, hasCome = its != null,
        actions = if (can.isEmpty()) null else ({ RoundButton(Sign.More, say(R.string.history_more), { isMenuOpen = true }, at = at) }),
        pull = its?.let { Pull(say(R.string.quotas_refresh), it.isRefreshing) { does(OnHistory.Refresh) } },
    ) {
        if (page != null) list(page, hasPermissions, words, does, goes)
    }
    if (isMenuOpen) Menu(
        listOf(MenuItem(say(R.string.history_delete), Sign.Bin, tone = Tone.Brick) { can.singleOrNull()?.let { does(OnHistory.PressDelete(it.key)) } ?: run { picksComputer = true } }), at, { isMenuOpen = false },
    )
    if (picksComputer && can.isNotEmpty()) Sheet({ picksComputer = false }, say(R.string.history_delete)) {
        RowsCard { for (one in can) RowPart(one.shown(), end = End.Arrow, onTap = { picksComputer = false; does(OnHistory.PressDelete(one.key)) }) }
    }
    page?.question?.let { question ->
        val heading = words.question(question)
        Sheet(
            { does(OnHistory.Dismiss) }, say(heading.title), heading.text?.let { say(it) },
            foot = {
                MainButton(say(words.yes(means)), { does(OnHistory.Delete(question.id)) }, look = ButtonLook.Danger, sign = Sign.Finger)
                MainButton(say(R.string.cancel), { does(OnHistory.Dismiss) }, look = ButtonLook.Plain)
            },
        )
    }
}

private fun KeyedName.shown() = PairedName(name, mark).named()

/** @param hasPermissions what is allowed now stands beside it. Without that the history has no tabs, because one tab alone is none. */
private fun PageScope.list(page: HistoryPage, hasPermissions: Boolean, words: HistoryWords, does: (OnHistory) -> Unit, goes: (ToHistory) -> Unit) {
    val its = page.its
    if (hasPermissions) item("tabs") {
        Box(Modifier.padding(bottom = 6.dp)) { Tabs(listOf(say(R.string.history_allowed_now), say(R.string.history_title)), 1, { if (it == 0) goes(ToHistory.AllowedNow) }) }
    }
    item("choices") { Choices(page, words, does) }
    for (one in its.deletions) item("deletion ${one.computer.key.text}") { Became(one, words, does) }
    for (note in its.notes) item("note ${note.computer.key.text} ${note.why::class.simpleName}") {
        Column(Modifier.padding(start = 24.dp, end = 24.dp, bottom = 10.dp), Arrangement.spacedBy(2.dp)) {
            // Only the line below the title has a time in it.
            Fact(Sign.Computer, say(words.note(note, 0).title))
            timed { now -> words.note(note, now).run { text?.let { Timed(it, changesAt) } } }?.let { Box(Modifier.padding(start = 27.dp)) { Paragraph(it, Letters.Small) } }
        }
    }
    if (its.notes.any { it.why.mayHelpToPull }) item("pull") { Note(say(R.string.history_pull)) }
    empty(page, words, does)
    for (day in its.rows.byDay(words)) {
        item("day ${day.first().key.text}") { timed { now -> words.day(day.first(), now) }?.let { Section(it) } }
        rowsCard(day, { it.key.text }) { row -> Answered(row, page, words) { does(OnHistory.Open(row.key)) } }
    }
    if (its.more != More.None) item("more") {
        // This piece is only made when the end of the list is near.
        if (its.more == More.Can) LaunchedEffect(page) { does(OnHistory.More) }
        words.more(its.more)?.let { RowPart(say(it), start = Start.AWheel) }
    }
}

/** Reading once more changes nothing about a computer that is too old, or about an answer that is still on its way. */
private val Missing.mayHelpToPull get() = when (this) {
    Missing.Unreached, is Missing.Refused, Missing.Unreadable -> true
    Missing.NeedsUpdate, Missing.Reading, is Missing.Entries -> false
}

private fun PageScope.empty(page: HistoryPage, words: HistoryWords, does: (OnHistory) -> Unit) {
    val why = words.empty(page.its) ?: return
    item("empty") {
        if (page.its.isReading) return@item Waiting(say(why))
        EmptyPart(say(why), Sign.Clock, button = if (page.its.empty == Empty.NoneOfThese) ({ SmallButton(say(R.string.history_show_all), { does(OnHistory.ShowAll) }) }) else null)
    }
}

@Composable
private fun Choices(page: HistoryPage, words: HistoryWords, does: (OnHistory) -> Unit) {
    val its = page.its
    val by = rememberMenuPlace()
    val who = rememberMenuPlace()
    var open by rememberSaveable { mutableStateOf<Int?>(null) }
    Pickers {
        Picker(say(words.whose(its.choices.by)), { open = 0 }, by, say(R.string.history_answered_by))
        if (!its.isAboutOne) Picker(say(words.fonso(its.choices, its)), { open = 1 }, who)
    }
    when (open) {
        0 -> Menu(Whose.entries.map { MenuItem(say(words.whose(it)), isOn = it == its.choices.by) { does(OnHistory.ChooseBy(it)) } }, by, { open = null })
        1 -> Menu(
            listOf(MenuItem(say(R.string.history_all_fonsos), isOn = its.choices.fonso == null) { does(OnHistory.ChooseFonso(null)) }) +
                its.fonsos.map { one -> MenuItem(say(words.name(one)), isOn = one.id == its.choices.fonso) { does(OnHistory.ChooseFonso(one.id)) } },
            who, { open = null },
        )
    }
}

/** What became of deleting, until the person has read it. */
@Composable
private fun Became(deletion: Deletion, words: HistoryWords, does: (OnHistory) -> Unit) {
    val heading = words.deletion(deletion)
    val second = heading.text?.let { say(it) }
    RowsCard {
        if (deletion.isOver) ActionRow(say(heading.title), Action.Button(say(R.string.done)) { does(OnHistory.PutAway(deletion.computer.key)) }, second)
        else RowPart(say(heading.title), second, Start.AWheel)
    }
}

/** The rows of each day. Two days that lie beside each other never have the same name, whatever day it is now. */
private fun List<Row>.byDay(words: HistoryWords): List<List<Row>> {
    val days = ArrayList<ArrayList<Row>>()
    var name: Any? = null
    for (row in this) {
        val its = words.day(row, 0).words
        if (its != name) days += ArrayList<Row>()
        name = its
        days.last() += row
    }
    return days
}

@Composable
private fun Answered(row: Row, page: HistoryPage, words: HistoryWords, opens: () -> Unit) {
    val face = page.faceOf(row.who, row.forWhom)
    val start = when {
        row.what == What.HistoryDeleted -> Start.ASign(Sign.Bin, Tone.Soft, isAsWideAsFace = true)
        else -> Start.AFace(face, FaceSize.Small)
    }
    val look = if (row.given.effect == Effect.NotAllowed) MarkLook.Wrong else MarkLook.Strong
    val wording = row.wording
    val asked = wording.read("summary", excerpt = true) ?: when (val line = words.asked(row)) {
        is Line.Own -> wording.written("summary", line.text)
        is Line.Ours -> say(line)
    }
    val answer = wording.read("choice/answer", excerpt = true) ?: when (val line = words.answer(row.given)) {
        is Line.Own -> wording.written("choice/answer", line.text)
        is Line.Ours -> say(line)
    }
    val result = if (wording == null) say(words.result(row)) else dotted(listOfNotNull(answer, say(words.by(row)), words.computer(row)?.let { say(it) }))
    val asker = if (row.who is Who.Other && row.what is What.Request) {
        wording.read("subject/label", excerpt = true)?.let { dotted(listOfNotNull(it, words.forWhom(row)?.let { note -> say(note) })) }
    } else null
    RowPart(
        asked, asker ?: words.asker(row)?.let { say(it) }, start, End.Value(say(words.time(row))), opens,
        note = result, noteTone = Tone.Soft, noteMarks = listOf(Mark(answer, look)), isFromTop = true,
    )
}

/** The face of whoever asked, or of the first one that it's for. The page names each once. */
private fun HistoryPage.faceOf(who: Who, forWhom: List<Named>): FaceOf {
    val fonso = when (who) {
        is Who.Fonso -> who.named
        is Who.Worker -> who.of
        is Who.Other, Who.NotNamed -> forWhom.firstOrNull()
    }
    return faces.find { it.fonso == fonso?.id }?.face?.shown() ?: FaceOf(null)
}
