package io.cortexkit.alfonso.settings

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnRecord
import io.cortexkit.alfonso.bridge.RecordFacts
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

/** A piece of the connection log. */
sealed interface PieceOfRecord {
    /** It has whole lines. */
    data class Lines(val lines: List<String>) : PieceOfRecord

    /** It couldn't be read. */
    data object Failed : PieceOfRecord
}

/** Making the file that is shared. */
enum class Sharing { No, UnderWay, Failed }

/**
 * The connection log, for somebody who is asked why a computer can't be reached. What is in it stands on the page before it can be shared.
 *
 * @param record null while the core has said nothing.
 * @param pieces the file that would be shared, so that a person can look at all of it before. It's too long to be read at once, so each piece is null
 *   until [does] has asked for it.
 */
@Composable
fun DiagnosticsScreen(record: RecordFacts?, pieces: List<PieceOfRecord?>, sharing: Sharing, does: (OnRecord) -> Unit, back: () -> Unit) {
    var isLooking by rememberSaveable { mutableStateOf(false) }
    val text = record?.text
    if (isLooking && text != null) {
        val closes = { isLooking = false }
        BackHandler(onBack = closes)
        return RecordPage(pieces, { does(OnRecord.Piece(it.toLong())) }, closes)
    }
    Page(say(R.string.set_diagnostics), back, say(R.string.page_back), hasCome = text != null) {
        if (text == null) return@Page
        if (text.lines == 0L) return@Page item("empty") { Card { Paragraph(say(R.string.diag_empty)) } }
        item("record") {
            RowsCard { Row(say(R.string.diag_log), say(R.string.diag_last), Start.ASign(Sign.Pulse), note = say(R.string.diag_nothing_sent), noteTone = Tone.Soft) }
        }
        section(say(R.string.diag_included))
        item("included") {
            RowsCard {
                Row(say(R.string.diag_attempts))
                Row(say(R.string.diag_computers), end = End.Value(say(R.string.diag_names_hidden)))
                Row(say(R.string.diag_networks))
                Row(say(R.string.diag_requests))
            }
        }
        note(say(R.string.diag_not_included))
        item("look") { RowsCard { Row(say(R.string.diag_preview), start = Start.ASign(Sign.Text), end = End.Arrow, onTap = { isLooking = true }) } }
        // At the end and not at the foot: whoever shares it has passed what is in it.
        item("share") {
            MainButton(say(R.string.diag_share), { does(OnRecord.Share) }, if (sharing == Sharing.UnderWay) Press.UnderWay else Press.Yes, sign = Sign.Share)
        }
        item("failed") { Failure(if (sharing == Sharing.Failed) say(R.string.diag_share_failed) else null) }
    }
}

/** Every line that would go out. */
@Composable
private fun RecordPage(pieces: List<PieceOfRecord?>, asks: (Int) -> Unit, back: () -> Unit) = Page(say(R.string.diag_preview), back, say(R.string.page_back)) {
    val hasLines = pieces.any { it is PieceOfRecord.Lines }
    pieces.forEachIndexed { number, piece ->
        when (piece) {
            null -> item("piece $number") { Unread { asks(number) } }
            PieceOfRecord.Failed -> item("piece $number") { Box(Modifier.padding(horizontal = 22.dp, vertical = 3.dp)) { Paragraph(say(if (hasLines) R.string.diag_missing else R.string.diag_failed)) } }
            is PieceOfRecord.Lines -> piece.lines.forEachIndexed { at, line ->
                item("$number $at") { Box(Modifier.padding(horizontal = 22.dp, vertical = 3.dp)) { Paragraph(own(line), Letters.Code) } }
            }
        }
    }
}

/** Higher than the screen of a phone, so that only the piece that somebody comes to is read, and not all of them at once. */
@Composable
private fun Unread(asks: () -> Unit) {
    LaunchedEffect(Unit) { asks() }
    Box(Modifier.fillMaxWidth().height(1_000.dp), Alignment.TopCenter) { Wheel(24.dp) }
}
