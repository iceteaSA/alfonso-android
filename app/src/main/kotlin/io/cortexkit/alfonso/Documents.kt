package io.cortexkit.alfonso

import android.content.Intent
import android.graphics.ImageDecoder
import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.DocumentPage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.NotesPage
import io.cortexkit.alfonso.bridge.Offers
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenedNotes
import io.cortexkit.alfonso.bridge.Page
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.documents.Form
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.documents.Trouble
import io.cortexkit.alfonso.bridge.documents.WebState
import io.cortexkit.alfonso.bridge.notes.Copy
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.documents.OnPaper
import io.cortexkit.alfonso.documents.PaperFiles
import io.cortexkit.alfonso.exchange.GivingOut
import io.cortexkit.alfonso.exchange.Saved
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.page.PageEvents
import io.cortexkit.alfonso.page.PageOpening
import io.cortexkit.alfonso.page.PageState
import io.cortexkit.alfonso.page.PageWish
import io.cortexkit.alfonso.page.Pages
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.words.DocumentWords
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.computerName
import io.cortexkit.alfonso.words.nameOf
import io.cortexkit.alfonso.words.isFromRight
import io.cortexkit.alfonso.words.textsOf
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.launch

/**
 * What the document on top wants of Android and of other apps, and the page of the web that it can be. [OpenPages] opens it with the core. It outlives the
 * activity, because all of this goes on while Android makes that one anew. Main thread, but for [files].
 */
internal class Documents(private val application: AlfonsoApplication, private val core: Core, private val navigator: Navigator) {
    private val exchange get() = application.exchange

    /** One opening. What the core has said before it belongs to the document that was there then. */
    private class Opened(val page: Destination, val before: List<Pair<Int, Long>>) {
        var web: PageOpening? = null
        var hasShownWeb = false
        var wantsSource = false

        /** What the page of the web wants, while the copy for another app is being made. */
        var shares: DocumentPage? = null
    }

    private var opened: Opened? by mutableStateOf(null)
    private val saidNow = MutableStateFlow<Sentence?>(null)

    /** What the page has to say about something that was done with the file. */
    val said: StateFlow<Sentence?> get() = saidNow

    /** Opens Android's page for saving. There's none while the activity is made anew. */
    var chooses: ((Intent, File) -> Unit)? = null

    val files: PaperFiles = FilesOfCore(core)

    init {
        CoroutineScope(application.mainExecutor.asCoroutineDispatcher()).apply {
            launch { navigator.where.collect { follows(it.above.lastOrNull()) } }
            launch { core.pages.notes.collect { page -> if (page != null && isOf(page, page.number)) finds(page) } }
            launch { combine(core.pages.document, core.pages.notes) { document, notes -> document to notes }.collect { (document, notes) -> document?.let { lastCopy(it, notes) } } }
            launch {
                var before: DocumentPage? = null
                core.pages.document.collect {
                    if (it != null) {
                        it.copiedSince(before)?.let(::copies)
                        if (isOf(it, it.number)) {
                            shows(it)
                            shares(it)
                        }
                    }
                    before = it
                }
            }
        }
    }

    /** Whether this page of the core belongs to this place. One that was there before the place was opened is that of another document. */
    fun isOf(page: Page, number: Long, place: Destination? = null) = opened?.let { (place == null || it.page == place) && page.core to number !in it.before } == true

    private fun follows(page: Destination?) {
        if (opened?.page == page) return
        val was = opened
        opened = null
        saidNow.value = null
        was?.web?.close()
        if (page !is Destination.Document && page !is Destination.Notes) return
        opened = Opened(page, listOfNotNull(core.pages.document.value?.let { it.core to it.number }, core.pages.notes.value?.let { it.core to it.number }))
    }

    /** The notes were opened from an alert, and the core has found the document that they are on. */
    private fun finds(page: NotesPage) {
        val place = opened?.page as? Destination.Notes ?: return
        val on = page.news.opened as? OpenedNotes.On ?: return
        navigator.turnsInto(Destination.Document(OpenDocument.Noted(on.document), place.open))
    }

    /** The document has gone from its computer. The one that was kept with the last notes takes its place, so that these have something to stand on. */
    private fun lastCopy(document: DocumentPage, notes: NotesPage?) {
        val place = opened?.page as? Destination.Document ?: return
        if (place.isLastCopy || notes == null || !isOf(document, document.number) || !isOf(notes, notes.number)) return
        if ((document.news.page.state as? State.Failed)?.trouble != Trouble.Gone) return
        val kept = notes.news.about.lastCopy?.copy as? Copy.Stored ?: return
        val source = Source.Artifact(document.news.page.computer, kept.artifact)
        navigator.turnsInto(Destination.Document(OpenDocument.Linked(LinkIn.Elsewhere, Opens.Document(source, null, kept.bytes, document.news.page.name)), place.notes, isLastCopy = true))
    }

    /** Hands a tap to the core, with the number of the page that the person saw. As long as nothing of this document has come, there's nothing to tap on. */
    fun does(what: OnPaper) {
        val (page, input) = when (what) {
            is OnPaper.Document -> core.pages.document.value?.takeIf { isOf(it, it.number) }?.number to PageInput.Document(what.what)
            is OnPaper.Notes -> core.pages.notes.value?.takeIf { isOf(it, it.number) }?.number to PageInput.Notes(what.what)
        }
        if (page != null) core.command(Kind.OnPage(page, input))
    }

    fun hasRead() {
        saidNow.value = null
    }

    // ---- Out to other apps ----

    // The pages of the demo have no button for these three.
    fun share(path: String, offers: Offers?) = if (!WaysOut.leads()) Unit else exchange.givingOut.share(File(path), offers, ::given)
    fun openWith(path: String, offers: Offers) = if (!WaysOut.leads()) Unit else exchange.givingOut.open(File(path), offers, ::given)

    private fun given(result: GivingOut.Result) {
        when (result) {
            // From here and not from the activity, because a page of the web can lie over that one.
            is GivingOut.Result.Opens -> application.startActivity(result.page.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            is GivingOut.Result.Not -> saidNow.value = DocumentWords.notHanded()
        }
    }

    fun save(file: Stored, offers: Offers) {
        if (!WaysOut.leads()) return
        val place = core.placeOf(file) ?: return
        val saving = exchange.saving
        if (saving.isForGallery(offers.mime)) saving.intoGallery(place, offers.name, offers.mime, ::saved) else chooses?.invoke(saving.dialog(offers.name), place)
    }

    /** The person has chosen a place. @param file null when nobody knows any more what it was for. */
    fun saves(place: Uri, file: File?) = exchange.saving.run { if (file == null) forget(place) else at(place, file, ::saved) }

    private fun saved(result: Saved) {
        saidNow.value = when (result) {
            Saved.Done -> DocumentWords.saved()
            is Saved.Not -> DocumentWords.notSaved(result.why == io.cortexkit.alfonso.exchange.NotSaved.StorageFull)
        }
    }

    private fun copies(copied: Copied) {
        if (!WaysOut.leads()) return
        when (copied) {
            is Copied.Text -> {
                val isCopied = exchange.copy(copied.text)
                saidNow.value = if (!isCopied) DocumentWords.notCopied(copied.text.length.toLong()) else DocumentWords.copied(copied)
            }
            is Copied.TooLarge -> saidNow.value = DocumentWords.copied(copied)
        }
    }

    // ---- A page of the web ----

    /** The person wants to see it as the page that it is, and not its source. */
    fun showsAsPage() {
        val page = core.pages.document.value?.takeIf { isOf(it, it.number) } ?: return
        val now = opened ?: return
        if (now.web == null) begins(now, page)
    }

    fun canShowPages() = Pages.canShow(application)

    private fun shows(page: DocumentPage) {
        val now = opened ?: return
        val web = page.news.page.web ?: return
        if (!now.hasShownWeb && now.web == null && web.opens == Form.Page) begins(now, page)
        val opening = now.web ?: return
        val computer = computerOf(page)
        val texts = textsOf(application.resources)
        fun why() = DocumentWords.web(web.state, computer)?.let(texts::write)
        opening.says(DocumentWords.sourceIsGone(page.news.page)?.let(texts::write))
        when (val state = web.state) {
            WebState.NotAsked, WebState.Preparing -> tells(opening, web.state, PageState.Preparing)
            is WebState.There -> application.webPages.show(
                opening, page, state.page, DocumentWords.leftOut(state.page)?.let(texts::write), texts.write(DocumentWords.detail(state.page, computer)),
            )
            is WebState.Refused -> tells(opening, web.state, PageState.Refused(why()))
            is WebState.Failed -> tells(opening, web.state, PageState.Failed(why()))
        }
    }

    private var told: Pair<Long, WebState>? = null

    /** Each state that the page of the web is told makes its screen anew, so it's never told the same one twice. */
    private fun tells(opening: PageOpening, state: WebState, says: PageState) {
        val now = opening.number to state
        if (told == now) return
        told = now
        opening.show(says)
    }

    private fun begins(now: Opened, page: DocumentPage) {
        // On a phone without a web view only the source can be shown.
        if (!canShowPages()) {
            now.hasShownWeb = true
            return
        }
        now.hasShownWeb = true
        now.wantsSource = false
        val texts = textsOf(application.resources)
        val name = texts.write(computerName(computerOf(page)))
        now.web = Pages.open(application, page.news.page.name ?: texts.write(DocumentWords.unnamed(page.news.page)), name, name, isFromRight(application.resources), OfPage(now), isOfDemo = core.isDemo.value)
        does(OnPaper.Document(OnDocument.ShowWeb))
    }

    private inner class OfPage(private val now: Opened) : PageEvents {
        override fun wish(wish: PageWish) {
            if (opened !== now) return
            when (wish) {
                PageWish.SOURCE -> now.wantsSource = true
                PageWish.LEAVE_DEMO -> core.endDemo()
                PageWish.TRY_AGAIN -> does(OnPaper.Document(OnDocument.ShowWeb))
                PageWish.FULLY -> does(OnPaper.Document(OnDocument.RunFully))
                PageWish.SHARE -> {
                    now.shares = core.pages.document.value
                    does(OnPaper.Document(OnDocument.Copy))
                }
                PageWish.SAVE -> {
                    val news = core.pages.document.value?.news ?: return
                    save((news.page.state as? State.Ready)?.file ?: return, news.offers ?: return)
                }
            }
        }

        override fun closed() {
            now.web = null
            // Whoever closes the page of the web is done with the document. What lies behind it is only its source.
            if (opened === now && !now.wantsSource) navigator.back()
        }
    }

    private fun shares(page: DocumentPage) {
        val now = opened ?: return
        val asked = now.shares ?: return
        when (val copy = page.news.copy) {
            CopyIs.None, CopyIs.Coming -> return
            is CopyIs.There -> share(copy.path, page.news.offers)
            // It can still be the failure of an earlier try. That of this one comes with a newer revision.
            CopyIs.NotMade -> if (page.revision == asked.revision) return
        }
        now.shares = null
    }

    fun computerOf(page: DocumentPage): ComputerName? = core.pages.app.value?.facts?.computers?.nameOf(page.news.page.computer)
}

/** The files of the core's folder, and the bytes of the video that is open. */
private class FilesOfCore(private val core: Core) : PaperFiles {
    override fun open(file: Stored): ParcelFileDescriptor? = try {
        core.placeOf(file)?.let { ParcelFileDescriptor.open(it, ParcelFileDescriptor.MODE_READ_ONLY) }
    } catch (_: FileNotFoundException) {
        null
    }

    override fun picture(file: Stored, most: Int): PaperFiles.Drawn {
        val place = core.placeOf(file)?.takeIf { it.isFile } ?: return PaperFiles.Drawn.Gone
        return try {
            PaperFiles.Drawn.Here(
                ImageDecoder.decodeDrawable(ImageDecoder.createSource(place)) { decoder, info, _ ->
                    val longer = maxOf(info.size.width, info.size.height)
                    if (longer > most) decoder.setTargetSize(maxOf(1, info.size.width * most / longer), maxOf(1, info.size.height * most / longer))
                },
            )
        } catch (_: FileNotFoundException) {
            PaperFiles.Drawn.Gone
        } catch (_: IOException) {
            PaperFiles.Drawn.Unreadable
        }
    }

    override fun video(): PaperFiles.Bytes? = core.pages.document.value?.let(core::video)?.let { PaperFiles.Bytes(it::fill) }
    override fun isGone(file: Stored) = core.documentIsGone(file)
}
