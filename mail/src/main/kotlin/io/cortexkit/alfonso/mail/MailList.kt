package io.cortexkit.alfonso.mail

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.mail.AssignedRow
import io.cortexkit.alfonso.bridge.mail.Button
import io.cortexkit.alfonso.bridge.mail.Content
import io.cortexkit.alfonso.bridge.mail.List as Assigned
import io.cortexkit.alfonso.bridge.mailrules.AssignedWords
import io.cortexkit.alfonso.bridge.mailrules.ListWords
import io.cortexkit.alfonso.bridge.mailrules.Note
import io.cortexkit.alfonso.bridge.mailrules.Reading
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Marked
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R

/** The addresses that the Fonso has. */
@Composable
internal fun ListPage(list: Assigned, words: ListWords, state: PageState, presses: Presses, back: () -> Unit) {
    fun on(which: (Assigned) -> Button?) = presses.on { page -> (page as? Content.List)?.list?.let(which) }
    val (told, full) = words.told?.let { say(it) } to words.full?.let { say(it) }
    val rows = list.rows.orEmpty().zip(words.rows)
    Page(say(words.title), back, say(R.string.page_back), state = state) {
        if (told != null) note(told)
        words.limit?.let { item("limit") { Wash(null) { Paragraph(say(it), tone = Tone.Ink) } } }
        words.reading?.let { item("reading") { Underway(it, list.reading == Reading.Now) } }
        // Always there, so that it's said when it comes, also on a page that is scrolled.
        item("note") {
            Column {
                val note = words.note
                if (note == null || list.note.isUnderWay) Failure(null) else Failure(say(note))
                if (note != null && list.note.isUnderWay) Underway(note, true)
                val (button, again) = list.checkAgain to words.checkAgain
                if (button != null && again != null) MainButton(say(again), { on { it.checkAgain } }, button.asPress, ButtonLook.Plain)
            }
        }
        rowsCard(rows, { (row, _) -> row.assignment.key.assignmentId }) { (row, its) -> AssignedAddress(row, its, ::on) }
        words.empty?.let { item("empty") { Empty(say(it), Sign.Mail) } }
        val again = words.tryAgain
        val tries = list.tryAgain
        if (again != null && tries != null) item("again") { MainButton(say(again), { on { it.tryAgain } }, tries.asPress, ButtonLook.Plain) }
        if (full != null) note(full)
        item("assign") {
            val press = list.assign.asPress
            MainButton(say(words.assign), { on { it.assign } }, if (press is Press.Not && full != null) Press.Not(full, isSaidElsewhere = true) else press, ButtonLook.Plain)
        }
    }
}

/** A line about how current the page is. With a wheel it says what the app is waiting for, and without one why the page is old. */
@Composable
private fun Underway(words: Sentence, turns: Boolean) =
    if (turns) RowsCard { Row(say(words), start = Start.AWheel) } else io.cortexkit.alfonso.ui.Note(say(words))

/** Whether the app itself still finds out what becomes of a change. */
internal val Note?.isUnderWay get() = this == Note.Changing || this == Note.Uncertain

@Composable
private fun AssignedAddress(row: AssignedRow, words: AssignedWords, on: ((Assigned) -> Button?) -> Unit) {
    val id = row.assignment.key.assignmentId
    fun its(page: Assigned) = page.rows?.find { it.assignment.key.assignmentId == id }
    val address = address(words.address)
    Column {
        // One that can't be opened now is still there to be read, so it isn't pale. It only leads nowhere.
        val opens: (() -> Unit)? = if (row.open.works) ({ on { its(it)?.open } }) else null
        val lines = words.lines.map { Marked(say(it.text), it.tone.asTone) }
        Row(address, start = row.assignment.mailbox.source.start, end = End.Arrow.takeIf { opens != null }, onTap = opens, more = lines)
        if (row.actions.isNotEmpty()) Box(Modifier.padding(start = BESIDE_TILE, end = 16.dp, bottom = 8.dp)) {
            InLine {
                for ((action, name) in row.actions.zip(words.actions)) SmallButton(
                    say(name), { on { page -> its(page)?.actions?.find { it.press == action.press } } }, action.asPress, about = address,
                )
            }
        }
    }
}

/** Where the words of a row with a tile begin. */
private val BESIDE_TILE = 66.dp
