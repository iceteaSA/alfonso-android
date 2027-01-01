package io.cortexkit.alfonso.documents

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.OnPicture
import io.cortexkit.alfonso.ui.ReadingPage
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.viewer.pdf.PdfPlace
import io.cortexkit.alfonso.viewer.pdf.PdfState
import io.cortexkit.alfonso.viewer.pdf.PdfView
import io.cortexkit.alfonso.words.DocumentWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

/** For so long the number of the page stays after the last movement. */
private const val STAYS = 1_200L

/** For so long the sentence that the file is gone lies over the sheets. */
private const val READS = 8_000L

/** A PDF. Another process reads it, and this page only has the pictures of its sheets. */
@Composable
internal fun PdfPage(paper: Paper, file: Stored, around: AroundPaper, files: PaperFiles, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit) {
    var state by remember(file) { mutableStateOf<PdfState>(PdfState.Closed) }
    var at by remember(file) { mutableStateOf<Pair<Int, Int>?>(null) }
    var isMoving by remember(file) { mutableStateOf(false) }
    // It opens with the number, so that somebody knows how long it is.
    val pages = (state as? PdfState.Open)?.pages
    if (pages != null) LaunchedEffect(pages) { if (at == null) at = 1 to pages }
    if (at != null && !isMoving) LaunchedEffect(at, isMoving) {
        delay(STAYS)
        at = null
    }
    PdfFrame(paper, state, at, around, does, goes) {
        PdfItself(file, files, { state = it }) { place, moves -> at = place ?: at; isMoving = moves }
    }
}

/** Everything around the sheets themselves. @param at the sheet in the middle and how many there are, while the person moves it. */
@Composable
internal fun PdfFrame(paper: Paper, state: PdfState, at: Pair<Int, Int>?, around: AroundPaper, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit, sheets: @Composable () -> Unit) {
    val handing = rememberHanding(paper, does, goes)
    val trouble = when (state) {
        PdfState.NeedsPassword -> R.string.pdf_password
        PdfState.NotAPdf, PdfState.NoPages, PdfState.Died, PdfState.Hung -> R.string.pdf_unreadable
        PdfState.Closed, PdfState.Opening, is PdfState.Open -> null
    }
    // The first lines of a sheet can't be moved out from under it, so it doesn't stay. Below the bar it would push the sheets down while somebody reads.
    var wasRead by rememberSaveable(paper.news.page.sourceIsGone) { mutableStateOf(!paper.news.page.sourceIsGone) }
    if (!wasRead) LaunchedEffect(Unit) {
        delay(READS)
        wasRead = true
    }
    ReadingPage(
        showing(paper, around), { goes(ToPaper.Close) }, say(R.string.page_close), actions = { MoreButton(paper, handing) }, isWide = true,
        foot = if (trouble == null || paper.news.offers?.mayBeOpened != true) null else ({ MainButton(say(R.string.doc_open_with), handing::openWith, handing.press(Handing.Wanted.OpenWith)) }),
    ) {
        if (trouble != null) return@ReadingPage InTheMiddle { Empty(paper.news.page.name?.let { own(it) } ?: say(R.string.doc_pdf), Sign.File, say(trouble)) }
        Box(Modifier.fillMaxSize(), Alignment.BottomCenter) {
            sheets()
            if (state is PdfState.Opening || state is PdfState.Closed) ComesLate()
            if (at != null) Box(Modifier.padding(bottom = 40.dp)) { OnPicture(say(DocumentWords.pdfPage(at.first, at.second))) }
            val white = (state as? PdfState.Open)?.unreadable ?: 0
            Column(Modifier.align(Alignment.TopCenter), horizontalAlignment = Alignment.CenterHorizontally) {
                if (!wasRead) SourceIsGone(paper.news.page)
                DocumentWords.pdfUnreadable(white)?.let { Box(Modifier.padding(12.dp)) { OnPicture(say(it)) } }
            }
        }
    }
}

@Composable
private fun PdfItself(file: Stored, files: PaperFiles, onState: (PdfState) -> Unit, onPlace: (place: Pair<Int, Int>?, isMoving: Boolean) -> Unit) {
    var kept by rememberSaveable { mutableStateOf<String?>(null) }
    val states by rememberUpdatedState(onState)
    val places by rememberUpdatedState(onPlace)
    var view by remember { mutableStateOf<PdfView?>(null) }
    AndroidView(
        { context ->
            PdfView(context).apply {
                listener = object : PdfView.Listener {
                    override fun onState(state: PdfState) = states(state)
                    override fun onPlace(place: PdfPlace) {
                        kept = place.written()
                        places(null, false)
                    }

                    override fun onMoving(page: Int, pages: Int) = places(page to pages, true)
                }
                view = this
            }
        },
        Modifier.fillMaxSize(), onRelease = { it.close() },
    )
    val shown = view ?: return
    LaunchedEffect(shown, file) {
        val opened = withContext(Dispatchers.IO) { files.open(file) }
        if (opened == null) files.isGone(file) else shown.open(opened, PdfPlace.read(kept) ?: PdfPlace())
    }
}
