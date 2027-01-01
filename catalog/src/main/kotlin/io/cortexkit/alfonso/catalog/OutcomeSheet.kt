package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.Here
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.words.R

/** What became of a yes. "Installed" stands here only when a computer has said it. */
@Composable
internal fun OutcomeSheet(of: OfSheet) {
    val state = of.sheet.state
    val closes = { of.does(OnCatalog.CloseSheet) }
    val words = of.words
    val lines = words.state
    Sheet(closes, shared(words.title), foot = { Buttons(of, closes) }) {
        Head(of, withSummary = false)
        if (state is State.Saved) Said(lines)
        else {
            lines.firstOrNull()?.let { line ->
                if (words.isBusy) RowsCard { Row(shared(line), start = Start.AWheel) }
                else Wash(null) {
                    Paragraph(shared(line), tone = Tone.Ink)
                    for (one in words.about) Paragraph(said(one), Letters.Code, Tone.Soft)
                }
            }
            Said(lines.drop(1))
        }
        if (words.computers.isNotEmpty()) {
            Section(of.page.words.`package`?.onComputers?.let { shared(it) } ?: say(R.string.cat_on_computers))
            val known = (state as? State.Saved)?.saved?.computers.orEmpty()
            RowsCard {
                for ((at, pair) in words.computers.withIndex()) Row(shared(pair.first), shared(pair.second), known.getOrNull(at)?.second?.let(::startOf))
            }
        }
        words.news?.let { Said(listOf(it)) }
    }
}

@Composable
private fun Said(lines: List<Sentence>) {
    if (lines.isEmpty()) return
    Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) { for (words in lines) Paragraph(shared(words), Letters.Second) }
}

private fun startOf(here: Here): Start = when (here) {
    Here.Ready -> Start.ASign(Sign.Good, Tone.Moss)
    is Here.Waiting -> Start.ASign(Sign.Clock, Tone.Amber)
    Here.NeedsApproval -> Start.ASign(Sign.Shield, Tone.Amber)
    Here.NotAvailable -> Start.ASign(Sign.Bad, Tone.Soft)
    Here.NotKnown -> Start.ASign(Sign.Ring, Tone.Soft)
    Here.Offline -> Start.ASign(Sign.Away, Tone.Soft)
}

@Composable
private fun Buttons(of: OfSheet, onClose: () -> Unit) {
    val state = of.sheet.state
    val isAsking = state is State.NoReply && state.isAsking
    of.words.checkAgain?.let {
        MainButton(shared(it), { of.does(OnCatalog.CheckAgain) }, if (isAsking) Press.UnderWay else Press.Yes)
    }
    MainButton(shared(of.words.close), onClose, look = if (state is State.Saved) ButtonLook.Dark else ButtonLook.Plain)
}
