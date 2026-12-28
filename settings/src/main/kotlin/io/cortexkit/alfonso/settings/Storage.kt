package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.StorageFacts
import io.cortexkit.alfonso.bridge.StorageRow
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.size

/** The words of a row. */
private class About(val title: Int, val text: Int)

private fun StorageRow.about() = when (this) {
    StorageRow.Chats -> About(R.string.store_chats, R.string.store_chats_text)
    StorageRow.Files -> About(R.string.store_pictures, R.string.store_pictures_text)
    StorageRow.RoomsAndBoards -> About(R.string.store_rooms, R.string.store_rooms_text)
    StorageRow.Creatures -> About(R.string.store_creatures, R.string.store_creatures_text)
    StorageRow.WaitingToSend -> About(R.string.store_waiting, R.string.store_waiting_text)
    StorageRow.Record -> About(R.string.store_logs, R.string.store_logs_text)
}

/**
 * What the app keeps on the phone.
 *
 * @param facts null while the core has said nothing.
 * @param isFull the phone has no room left, and the last attempt to write something has failed.
 * @param hasFailed the last "Clear" has deleted nothing.
 * @param clears deletes these rows. All of it comes again from the computers when it's needed.
 */
@Composable
fun StorageScreen(facts: StorageFacts?, isFull: Boolean, hasFailed: Boolean, clears: (List<StorageRow>) -> Unit, back: () -> Unit) {
    var isAsking by rememberSaveable { mutableStateOf(false) }
    val press = if (facts?.isClearing == true) Press.UnderWay else Press.Yes
    Page(say(R.string.set_storage), back, say(R.string.page_back), hasCome = facts != null) {
        if (facts == null) return@Page
        if (isFull) item("full") { Wash(null) { Paragraph(say(R.string.app_storage_full), tone = Tone.Ink) } }
        if (hasFailed && !facts.isClearing) item("failed") { Wash(null) { Paragraph(say(R.string.store_clear_failed), tone = Tone.Ink) } }
        item("total") {
            Card {
                Paragraph(facts.sum.shown(), Letters.Full)
                Paragraph(say(R.string.store_kept))
            }
        }
        item("rows") {
            RowsCard {
                for (row in facts.rows) {
                    val about = row.row.about()
                    val title = say(about.title)
                    val text = say(about.text)
                    // The others have a button, and all of them stand in one card.
                    if (!row.canBeCleared) Row(title, row.bytes.shown(), note = text, noteTone = Tone.Soft, titleLetters = Letters.BesideButton)
                    else ActionRow(
                        title, Action.Button(say(R.string.store_clear), press, ButtonLook.DangerPlain) { clears(listOf(row.row)) }, row.bytes.shown(),
                        note = text, noteTone = Tone.Soft,
                    )
                }
            }
        }
        item("all") { MainButton(say(R.string.store_clear_all), { isAsking = true }, press, ButtonLook.DangerPlain) }
    }
    if (isAsking) Sheet(
        { isAsking = false }, say(R.string.store_ask_all), say(R.string.store_ask_all_text),
        foot = {
            MainButton(say(R.string.store_clear_all), { isAsking = false; clears(facts?.rows.orEmpty().filter { it.canBeCleared }.map { it.row }) }, look = ButtonLook.Danger)
            MainButton(say(R.string.cancel), { isAsking = false }, look = ButtonLook.Plain)
        },
    )
}

@Composable
private fun Long?.shown() = say(if (this == null) COUNTING else size(this))

private val COUNTING = io.cortexkit.alfonso.words.Sentence(R.string.store_counting, null, emptyList())
