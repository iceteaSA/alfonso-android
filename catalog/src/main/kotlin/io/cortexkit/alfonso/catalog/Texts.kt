package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.TextContent
import io.cortexkit.alfonso.bridge.install.TextState
import io.cortexkit.alfonso.bridge.packagewords.FileSays
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.rememberPieces
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.words.R

// What can be read behind a row of the review. Each lies over it, and the review stays where it was.

/** The author's longer account of a flow. */
@Composable
internal fun DetailsSheet(of: OfSheet, name: String, onClose: () -> Unit) {
    val at = of.sheet.review?.packages?.indexOfFirst { it.name == name } ?: return
    val words = of.page.words.review?.packages?.getOrNull(at) ?: return
    val flow = words.flow ?: return
    ListSheet(onClose, shared(flow.details), { RoundButton(Sign.Close, say(R.string.page_close), onClose) }, isAboutOne = true) {
        item("details") {
            RowsCard {
                Row(said(words.title), shared(words.version))
                flow.purpose?.let { Row(said(it)) }
                for (line in flow.account) ReviewFact(line)
            }
        }
    }
}

/**
 * The program of a flow, or what an update changes in the files of a package. Both can be very long, so only the lines in sight are made.
 */
@Composable
internal fun TextSheet(of: OfSheet) {
    val its = of.sheet.text ?: return
    val words = of.page.words.text ?: return
    val closes = { of.does(OnCatalog.CloseText) }
    val state = rememberPage(its.id.number)
    val content = of.page.text?.takeIf { it.id == its.id && its.state == TextState.Ready }?.content
    val lines = remember(content) { (content as? TextContent.Source)?.text?.shown() }
    val pieces = lines?.let { rememberPieces(it, state) }
    ListSheet(closes, shared(words.title), { RoundButton(Sign.Close, say(R.string.page_close), closes) }, state, isAboutOne = true) {
        item("name") {
            Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) {
                Paragraph(said(words.`package`), Letters.Code, Tone.Soft)
                words.language?.let { Paragraph(said(it), Letters.Small) }
            }
        }
        when {
            words.tryAgain != null -> item("failed") {
                Wash(null) {
                    words.state?.let { Paragraph(shared(it), tone = Tone.Ink) }
                    words.tryAgain?.let { SmallButton(shared(it), { of.does(OnCatalog.ReadAgain) }) }
                }
            }
            content is TextContent.Files -> {
                words.cut?.let { line -> item("cut") { Wash(null) { Paragraph(shared(line), tone = Tone.Ink) } } }
                words.filesTitle?.let { heading(it) }
                for ((at, file) in words.files.withIndex()) {
                    item("file $at", "file") { AFile(file) }
                    val contentLines = file.lines?.shown().orEmpty()
                    file.noLines?.let { line -> item("no lines $at") { Note(shared(line)) } }
                    if (contentLines.isNotEmpty()) textCard("lines $at", contentLines)
                }
                words.usedBy?.let { users(of, it, content.comparison.usedBy) }
            }
            pieces != null -> textCard("source", pieces)
            else -> item("loading") {
                words.state?.let { RowsCard { Row(shared(it), words.loaded?.let { amount -> shared(amount) }, Start.AWheel) } }
            }
        }
    }
}

/** One file, with its size and digest on both sides. */
@Composable
private fun AFile(file: FileSays) = RowsCard {
    Row(said(file.path), shared(file.mark))
    file.before?.let { ReviewFact(it) }
    file.after?.let { ReviewFact(it) }
}
