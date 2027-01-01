package io.cortexkit.alfonso.documents

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.OpenedNotes
import io.cortexkit.alfonso.bridge.TextStands
import io.cortexkit.alfonso.bridge.documents.Kind
import io.cortexkit.alfonso.bridge.documents.Page
import io.cortexkit.alfonso.bridge.documents.Sign as OfKind
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Trouble
import io.cortexkit.alfonso.bridge.notes.Field as InNote
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Menu
import io.cortexkit.alfonso.ui.OnPicture
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.ReadingPage
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Showing
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberMenuPlace
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.DocumentWords
import io.cortexkit.alfonso.words.NoteWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.ReadingWords
import kotlin.math.roundToInt
import kotlinx.coroutines.delay

/**
 * A document that a Fonso has made or named: a text, a picture, a PDF, a video, or something that another app has to open.
 *
 * @param paper null until the core has said something about it.
 * @param notes the notes on it. Null for something that takes none.
 * @param speaks the way to speak into the notes and the answers to them. Null where nobody can.
 */
@Composable
fun DocumentScreen(
    paper: Paper?, notes: Notes?, around: AroundPaper, files: PaperFiles, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit, speaks: SpokenFields<InNote>? = null,
) {
    if (paper == null) return NotYet(notes, around, goes)
    val page = paper.news.page
    val state = page.state
    when {
        state is State.Ready && state.kind is Kind.Picture -> PicturePage(paper, state.file, around, files, does, goes)
        // The small picture says that it's one, long before the large one is there.
        state == State.Loading && page.small != null -> PicturePage(paper, null, around, files, does, goes)
        state is State.Playing || state is State.Ready && state.kind == Kind.Video -> VideoPage(paper, around, files, does, goes)
        state is State.Ready && state.kind == Kind.Pdf -> PdfPage(paper, state.file, around, files, does, goes)
        state is State.Ready && (state.kind == Kind.Markdown || state.kind == Kind.Text || state.kind == Kind.Change) -> TextPage(paper, state.kind == Kind.Change, notes, around, does, goes, speaks)
        else -> OtherPage(paper, around, does, goes)
    }
}

/** Nothing has come of the document. When it's looked for by the notes on it, they can say why. */
@Composable
private fun NotYet(notes: Notes?, around: AroundPaper, goes: (ToPaper) -> Unit) = ReadingPage(null, { goes(ToPaper.Close) }, wayBack(around), isBack = around.isOfCall) {
    val opened = notes?.news?.opened
    val words = opened?.let { NoteWords.opened(it, around.computer) }
    if (opened is OpenedNotes.Cannot && words != null) InTheMiddle { Empty(say(R.string.notes_title), Sign.Quote, say(words)) }
    else if (around.isGone) InTheMiddle { Empty(say(R.string.reach_gone), Sign.File) }
    else ComesLate(words = words?.let { say(it) })
}

/** How the button is called that leaves the page. */
@Composable
internal fun wayBack(around: AroundPaper) = say(if (around.isOfCall) R.string.page_back else R.string.page_close)

/** What the bar says of a document. */
@Composable
internal fun showing(paper: Paper, around: AroundPaper): Showing {
    val page = paper.news.page
    val folder = paper.news.folder
    // The page of a call is about a file of the project, so its folder says more there than its computer and its size.
    if (folder != null) {
        val lines = (paper.news.text?.`is` as? TextStands.Lines)?.let { say(ReadingWords.lines(it.count)) }
        val about = listOfNotNull(folder.ifEmpty { null }?.let(::exact), lines)
        return Showing(Sign.File, page.name?.let { own(it) } ?: say(DocumentWords.unnamed(page)), if (about.isEmpty()) null else dotted(about))
    }
    val kind = (page.state as? State.Ready)?.kind ?: (page.state as? State.Large)?.kind
    return Showing(signOf(kind), page.name?.let { own(it) } ?: say(DocumentWords.unnamed(page)), say(DocumentWords.detail(page, around.computer)))
}

internal fun signOf(kind: Kind?): Sign = when (kind) {
    is Kind.Picture -> Sign.Picture
    Kind.Video -> Sign.Film
    Kind.AppPackage -> Sign.Box
    null, Kind.Markdown, Kind.Text, Kind.Change, Kind.Pdf -> Sign.File
    is Kind.Other -> when (kind.sign) {
        OfKind.Picture -> Sign.Picture
        OfKind.Video -> Sign.Film
        OfKind.Sound -> Sign.Loud
        OfKind.Page -> Sign.Globe
        OfKind.Archive -> Sign.Box
        OfKind.Pdf, OfKind.Office, OfKind.Text -> Sign.Text
        OfKind.Unknown -> Sign.File
    }
}

/** Everything that isn't shown here: what is on its way, what another app has to open, and what can't be had. */
@Composable
private fun OtherPage(paper: Paper, around: AroundPaper, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit) {
    val page = paper.news.page
    val state = page.state
    val handing = rememberHanding(paper, does, goes)
    fun document(what: OnDocument): () -> Unit = { does(OnPaper.Document(what)) }
    val foot: (@Composable () -> Unit)? = when (state) {
        is State.Large -> ({ MainButton(say(R.string.doc_load_all), document(OnDocument.LoadAll)) })
        is State.Ready -> ({
            // For something that installs an app the core says no, and only sharing is left.
            if (paper.news.offers?.mayBeOpened == true) MainButton(say(R.string.doc_open_with), handing::openWith, handing.press(Handing.Wanted.OpenWith))
            if (paper.news.offers != null) MainButton(say(R.string.written_share), handing::share, handing.press(Handing.Wanted.Share), ButtonLook.Plain)
        })
        is State.Leads -> ({ MainButton(say(R.string.written_open), { goes(ToPaper.Web(Target.Web(state.address, state.misled))) }, sign = Sign.Out) })
        State.BeingWritten -> ({ MainButton(say(R.string.try_again), document(OnDocument.TryAgain)) })
        is State.Failed -> if (state.canPass) ({ MainButton(say(R.string.try_again), document(OnDocument.TryAgain)) }) else null
        State.Loading, is State.Playing -> null
    }
    val showing = showing(paper, around)
    ReadingPage(
        showing, { goes(ToPaper.Close) }, wayBack(around), isBack = around.isOfCall,
        // "Share" stands in the bar of every document. Here it's one of the large buttons as well, because there's little else to do with it.
        actions = if (state !is State.Ready || paper.news.offers == null || around.isOfCall) null else ({
            RoundButton(Sign.Share, say(R.string.written_share), handing::share, handing.press(Handing.Wanted.Share))
        }),
        strip = formsOf(page, around, goes), foot = if (foot == null) null else ({ foot() }),
    ) {
        if (state == State.Loading) return@ReadingPage ComesLate(page)
        val sign = when (state) {
            is State.Failed -> if (state.trouble == Trouble.NotReachable) Sign.Away else Sign.Warning
            State.BeingWritten -> Sign.Film
            is State.Leads -> Sign.Link
            is State.Large -> signOf(state.kind)
            is State.Ready -> signOf(state.kind)
            State.Loading, is State.Playing -> Sign.File
        }
        val words = DocumentWords.state(page, around.computer) ?: (state as? State.Leads)?.let { DocumentWords.leads() }
        InTheMiddle(above = if (page.sourceIsGone) ({ SourceIsGone(page) }) else null) {
            Empty(showing.name, sign, words?.let { say(it) })
            if (state is State.Leads) Paragraph(io.cortexkit.alfonso.ui.exact(state.address), Letters.Code, Tone.Soft, isCentered = true)
        }
    }
}

/**
 * With large letters it's higher than the page, and then it scrolls.
 *
 * @param above stands at the top of the page. It can come later, so the content stays in the middle and goes down only when there's no room for both.
 */
@Composable
internal fun InTheMiddle(above: (@Composable () -> Unit)? = null, content: @Composable () -> Unit) = BoxWithConstraints(Modifier.fillMaxSize()) {
    val page = constraints.maxHeight
    Layout(
        {
            Box { above?.invoke() }
            Column(Modifier.padding(vertical = 16.dp), horizontalAlignment = Alignment.CenterHorizontally) { content() }
        },
        Modifier.verticalScroll(rememberScrollState()),
    ) { (first, second), room ->
        val over = first.measure(room)
        val middle = second.measure(room)
        val at = maxOf(((page - middle.height) / 2f).roundToInt(), over.height)
        layout(room.maxWidth, maxOf(page, at + middle.height)) {
            over.place(0, 0)
            middle.place((room.maxWidth - middle.width) / 2, at)
        }
    }
}

/** Nothing at first, because most documents come at once. Then the wheel, and how much of a large one is there. */
@Composable
internal fun ComesLate(page: Page? = null, words: io.cortexkit.alfonso.ui.Words? = null) {
    var isLate by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        delay(300)
        isLate = true
    }
    if (!isLate) return
    Column(Modifier.fillMaxSize().padding(top = 120.dp), Arrangement.spacedBy(12.dp), Alignment.CenterHorizontally) {
        Wheel(24.dp)
        (page?.let(DocumentWords::progress)?.let { say(it) } ?: words)?.let { Paragraph(it, Letters.Small) }
    }
}

/** The computer doesn't have the file any more. TalkBack says it when it comes while the page is open. */
@Composable
internal fun SourceIsGone(page: Page) {
    val gone = DocumentWords.sourceIsGone(page) ?: return
    Box(Modifier.padding(top = 12.dp).semantics { liveRegion = LiveRegionMode.Polite }) { Wash(null) { Paragraph(say(gone), tone = Tone.Ink) } }
}

/** What a call had found in this file isn't there any more. TalkBack says it as soon as it's known. */
@Composable
internal fun HasChanged() = Box(Modifier.padding(top = 4.dp).semantics { liveRegion = LiveRegionMode.Polite }) { Wash(null) { Paragraph(say(DocumentWords.hasChanged()), tone = Tone.Ink) } }

/** That the source is gone, on black, below the buttons at the top. */
@Composable
internal fun SourceIsGoneOnBlack(page: Page) {
    val gone = DocumentWords.sourceIsGone(page) ?: return
    Box(Modifier.fillMaxSize().padding(top = 130.dp, start = 24.dp, end = 24.dp), Alignment.TopCenter) {
        Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { OnPicture(say(gone)) }
    }
}

/** What stands above a document that is shown: that there's a newer one or none any more, and that it was still being written. */
@Composable
internal fun Notices(page: Page, around: AroundPaper, does: (OnPaper) -> Unit) = Column {
    SourceIsGone(page)
    val newer = DocumentWords.newer(page, around.computer)
    if (newer != null) Box(Modifier.padding(top = 12.dp)) {
        Wash(null) {
            Paragraph(say(newer), tone = Tone.Ink)
            TextLink(say(R.string.doc_show_newer), { does(OnPaper.Document(OnDocument.ShowNewer)) })
        }
    }
    val state = DocumentWords.state(page, around.computer)
    if (state != null) Box(Modifier.padding(start = 20.dp, end = 20.dp, top = 12.dp, bottom = 10.dp)) { Paragraph(say(state), Letters.Small) }
}

/** The way to the other form of the document, also while its source is still coming or can't be shown. Null when it's only a text, or when this phone shows no pages. */
internal fun formsOf(page: Page, around: AroundPaper, goes: (ToPaper) -> Unit): (@Composable () -> Unit)? = if (page.web != null && around.canShowPages) ({ Forms(goes) }) else null

/** The two forms of a page of the web, below its name. This is the page of its source. */
@Composable
private fun Forms(goes: (ToPaper) -> Unit) = Box(Modifier.padding(bottom = 4.dp)) {
    Chips(listOf(say(R.string.document_page), say(R.string.document_source)), setOf(1), { if (it == 0) goes(ToPaper.AsPage) })
}

/** The button in the bar that opens a menu with everything that can be done with the file. */
@Composable
internal fun MoreButton(paper: Paper, handing: Handing) {
    var isOpen by remember { mutableStateOf(false) }
    val at = rememberMenuPlace()
    val items = handing.items(paper)
    if (items.isEmpty()) return
    val isUnderWay = Handing.Wanted.entries.map(handing::press).firstOrNull { it == io.cortexkit.alfonso.ui.Press.UnderWay }
    RoundButton(Sign.More, say(R.string.document_more), { isOpen = true }, isUnderWay ?: io.cortexkit.alfonso.ui.Press.Yes, at = at)
    if (isOpen) Menu(items, at, { isOpen = false })
}

/** "Try again" in the middle of a page. */
@Composable
internal fun TryAgain(does: (OnPaper) -> Unit) = SmallButton(say(R.string.try_again), { does(OnPaper.Document(OnDocument.TryAgain)) })
