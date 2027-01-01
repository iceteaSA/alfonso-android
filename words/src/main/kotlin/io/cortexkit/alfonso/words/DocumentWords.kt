package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.bridge.OmissionReason
import io.cortexkit.alfonso.bridge.PageOmission
import io.cortexkit.alfonso.bridge.documents.Kind
import io.cortexkit.alfonso.bridge.documents.NoPage
import io.cortexkit.alfonso.bridge.documents.Page
import io.cortexkit.alfonso.bridge.documents.PageTrouble
import io.cortexkit.alfonso.bridge.documents.Shows
import io.cortexkit.alfonso.bridge.documents.Sign
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Trouble
import io.cortexkit.alfonso.bridge.documents.WebPage
import io.cortexkit.alfonso.bridge.documents.WebState

/** The words for the page of a document, for small pictures, and for a page of the web that a Fonso has made. */
object DocumentWords {
    /** What stands in place of the document, or below it while it plays. Null when it's simply shown. */
    fun state(page: Page, computer: ComputerName?): Sentence? = when (val state = page.state) {
        State.Loading -> say(R.string.doc_loading)
        is State.Large -> say(if (state.mayBeOpened) R.string.doc_large else R.string.doc_large_share)
        is State.Playing -> if (state.isStuck) say(R.string.doc_stuck, computer.calledComputer()) else null
        State.BeingWritten -> say(R.string.doc_being_written)
        is State.Ready -> when (state.kind) {
            is Kind.Other -> say(R.string.doc_other_app)
            Kind.AppPackage -> say(R.string.doc_app_package)
            is Kind.Picture, Kind.Markdown, Kind.Text, Kind.Change, Kind.Pdf, Kind.Video -> if (state.growing) say(R.string.doc_growing) else null
        }
        // It opens in the browser like any other link.
        is State.Leads -> null
        is State.Failed -> trouble(state.trouble, page.size, computer)
    }

    /** Above the address of a document that is only a link. */
    fun leads(): Sentence = say(R.string.web_link)

    private fun trouble(why: Trouble, size: Long?, computer: ComputerName?): Sentence = when (why) {
        Trouble.Gone -> say(R.string.doc_gone)
        Trouble.Denied -> say(R.string.doc_denied, computer.calledComputer())
        Trouble.TooLarge -> size?.let { say(R.string.doc_too_large_at, sized(it)) } ?: say(R.string.doc_too_large)
        Trouble.NotReachable -> say(R.string.doc_not_reachable, computer.calledComputer())
        Trouble.KeepsChanging -> say(R.string.doc_keeps_changing)
        Trouble.Damaged -> say(R.string.doc_damaged)
        Trouble.NotStored -> say(R.string.doc_not_stored)
        Trouble.NotOffered -> say(R.string.doc_not_offered, computer.calledComputer())
        Trouble.Unpaired -> say(R.string.doc_unpaired, computer.calledComputer())
        is Trouble.Refused -> say(R.string.doc_refused, computer.calledComputer())
    }

    // What became of a file that goes out of the app.

    fun saved(): Sentence = say(R.string.document_saved)
    fun notSaved(isFull: Boolean): Sentence = say(if (isFull) R.string.document_not_saved_full else R.string.document_not_saved)

    /** The copy for another app couldn't be written, or it's gone again. */
    fun notHanded(): Sentence = say(R.string.copy_not_made)

    /** All of a text was copied, or the end of it, or it's too long for that. */
    fun copied(copied: Copied): Sentence = StepWords.copied(copied) ?: say(R.string.copied)
    fun notCopied(bytes: Long): Sentence = say(R.string.copy_too_large, sized(bytes))

    /** The line below the name: "home-pc · 637 bytes". */
    fun detail(page: Page, computer: ComputerName?): Sentence = computerName(computer).then(page.size?.let(::size))

    /** The same for a page of the web: "home-pc · 4 files, 212 KB". */
    fun detail(page: WebPage, computer: ComputerName?): Sentence {
        val files = count(R.plurals.file_count, page.files.size.toLong())
        return computerName(computer).then(say(R.string.list_comma, Filling.Words(files), sized(page.files.sumOf { it.size })))
    }

    /** How much of it has come: "84 of 231 MB". Null when nobody knows how large it is. */
    fun progress(page: Page): Sentence? = page.size?.takeIf { it > 0 && page.loaded in 1..<it }?.let { loaded(page.loaded, it) }

    /** Where somebody is in a PDF: "1 of 2". */
    fun pdfPage(page: Int, pages: Int): Sentence = say(R.string.step_place, number(page.toLong()), number(pages.toLong()))

    /** That some sheets of a PDF stay white. Null when all are drawn. */
    fun pdfUnreadable(pages: Int): Sentence? = if (pages > 0) count(R.plurals.pdf_pages_unreadable, pages.toLong()) else null

    /** That the computer has another version by now. Beside it stands "Show the newer version". */
    fun newer(page: Page, computer: ComputerName?): Sentence? = if (page.newer && !page.sourceIsGone) say(R.string.doc_newer, computer.calledComputer()) else null

    /** Above a file that a call has named: what the call had found in it isn't there any more. */
    fun hasChanged(): Sentence = say(R.string.doc_changed_since)

    /**
     * Above a document whose file has gone from its computer while the page was open. Null as long as it's there. A newer version of it was seen before that
     * and can't be shown any more, so [newer] says nothing then.
     */
    fun sourceIsGone(page: Page): Sentence? = if (page.sourceIsGone) say(R.string.doc_source_gone) else null

    /** Stands in the place of a name that nobody has said: what it is, as far as that's known. */
    fun unnamed(page: Page): Sentence {
        val state = page.state
        return kind(
            when {
                page.web != null -> Kind.Other(Sign.Page)
                state is State.Ready -> state.kind
                state is State.Large -> state.kind
                else -> Kind.Other(Sign.Unknown)
            },
        )
    }

    /** What a document is, for one without a name and for somebody who hears its sign. */
    fun kind(kind: Kind): Sentence = when (kind) {
        is Kind.Picture -> say(R.string.doc_picture)
        Kind.Markdown, Kind.Text -> say(R.string.doc_text)
        Kind.Change -> say(R.string.doc_change)
        Kind.Pdf -> say(R.string.doc_pdf)
        Kind.Video -> say(R.string.doc_video)
        Kind.AppPackage -> say(R.string.doc_app)
        is Kind.Other -> when (kind.sign) {
            Sign.Picture -> say(R.string.doc_picture)
            Sign.Video -> say(R.string.doc_video)
            Sign.Sound -> say(R.string.doc_sound)
            Sign.Pdf -> say(R.string.doc_pdf)
            Sign.Page -> say(R.string.doc_page)
            Sign.Office -> say(R.string.doc_office)
            Sign.Archive -> say(R.string.doc_archive)
            Sign.Text -> say(R.string.doc_text)
            Sign.Unknown -> say(R.string.attachment_file)
        }
    }

    /** What stands in the place of a small picture that isn't there. Null when it is, and as long as nobody knows. */
    fun small(shows: Shows, isVideo: Boolean): Sentence? = when (shows) {
        Shows.Nothing, is Shows.Picture -> null
        is Shows.Large -> say(R.string.picture_tap, sized(shows.bytes))
        Shows.NotThere -> say(if (isVideo) R.string.doc_video else R.string.doc_picture)
    }

    /**
     * Why a page of the web isn't shown: the reason that stands below "This page can't be shown." and "Couldn't prepare this page.".
     * Null when there's none to give.
     */
    fun web(state: WebState, computer: ComputerName?): Sentence? = when (state) {
        WebState.NotAsked, WebState.Preparing, is WebState.There -> null
        is WebState.Refused -> noPage(state.why, computer)
        is WebState.Failed -> when (state.why) {
            PageTrouble.Busy -> say(R.string.web_busy, computer.calledComputer())
            PageTrouble.FilesUnreadable -> say(R.string.web_files_unreadable)
            PageTrouble.NoCopy -> say(R.string.web_no_copy, computer.calledComputer())
            PageTrouble.NotReachable -> say(R.string.doc_not_reachable, computer.calledComputer())
            PageTrouble.Damaged -> say(R.string.web_damaged)
            PageTrouble.NotStored -> say(R.string.doc_not_stored)
            PageTrouble.Other -> say(R.string.web_failed, computer.calledComputer())
        }
    }

    private fun noPage(why: NoPage, computer: ComputerName?): Sentence = when (why) {
        NoPage.SessionUnknown -> say(R.string.web_session_unknown, computer.calledComputer())
        NoPage.NotOffered -> say(R.string.web_not_offered)
        NoPage.NotReadable -> say(R.string.web_not_readable)
        NoPage.TooLarge -> say(R.string.web_too_large)
        NoPage.NotAPage -> say(R.string.web_not_a_page)
        NoPage.NotConnected -> say(R.string.web_not_connected)
        NoPage.WhichSession -> say(R.string.web_which_session, computer.calledComputer())
        NoPage.NotUnderstood -> say(R.string.web_not_understood, computer.calledComputer())
        NoPage.ReaderRefused -> say(R.string.web_reader_refused, computer.calledComputer())
        NoPage.NotPaired -> say(R.string.web_not_paired, computer.calledComputer())
        NoPage.QuestionGone -> say(R.string.web_question_gone)
        NoPage.ArtifactGone -> say(R.string.web_artifact_gone, computer.calledComputer())
        is NoPage.OnlyALink -> say(if (why.onAQuestion) R.string.web_link_attached else R.string.web_link)
        NoPage.NotOnTheQuestion -> say(R.string.web_not_on_question)
        // Which rule it breaks says nothing to a person.
        is NoPage.NotAccepted -> say(R.string.web_not_accepted, computer.calledComputer())
        NoPage.Unpaired -> say(R.string.doc_unpaired, computer.calledComputer())
        is NoPage.Other -> say(R.string.web_failed, computer.calledComputer())
    }

    /**
     * What is missing on a page that is shown. Null when nothing is.
     *
     * Of a path only the name of the file is said. It stands between quotation marks, because whoever has written the page can call a
     * file whatever they like.
     */
    fun leftOut(page: WebPage): Sentence? {
        val files = page.leftOut
        if (files.size == 1) return alone(files[0])
        val named = files.take(NAMED).map<_, Filling> { Filling.Words(listed(it)) }
            .reduceOrNull { all, next -> words(R.string.list_comma, all, next) } ?: return null
        val all = number(files.size.toLong())
        return if (files.size <= NAMED) say(R.string.left_out_many, all, named)
        else say(R.string.left_out_more, all, named, number((files.size - NAMED).toLong()))
    }

    private fun file(omission: PageOmission): Filling {
        val path = omission.path.substringBefore('?').trimEnd('/')
        return quoted(path.substringAfterLast('/')) ?: Filling.Quoted("…")
    }

    /** The only file that is missing, and why. */
    private fun alone(omission: PageOmission): Sentence = say(
        when (omission.reason) {
            OmissionReason.Denied -> R.string.left_out_one_denied
            OmissionReason.Missing -> R.string.left_out_one_missing
            OmissionReason.NotInAttachment -> R.string.left_out_one_not_attached
            OmissionReason.NotRelative -> R.string.left_out_one_not_in_folder
            OmissionReason.OverFileLimit -> R.string.left_out_one_too_large
            OmissionReason.OverTotalLimit -> R.string.left_out_one_page_too_large
            OmissionReason.OverCountLimit -> R.string.left_out_one_too_many
            OmissionReason.DepthLimit -> R.string.left_out_one_too_deep
            OmissionReason.Deadline -> R.string.left_out_one_too_long
            OmissionReason.Remote -> R.string.left_out_one_remote
            OmissionReason.SourceMissing -> R.string.left_out_one_source_missing
            OmissionReason.SourceChanged -> R.string.left_out_one_source_changed
            OmissionReason.SourceUnavailable -> R.string.left_out_one_source_unread
            is OmissionReason.Other -> R.string.left_out_one_other
        },
        file(omission),
    )

    /** One of several, with the reason in brackets. */
    private fun listed(omission: PageOmission): Sentence = say(
        when (omission.reason) {
            OmissionReason.Denied -> R.string.left_out_file_denied
            OmissionReason.Missing -> R.string.left_out_file_missing
            OmissionReason.NotInAttachment -> R.string.left_out_file_not_attached
            OmissionReason.NotRelative -> R.string.left_out_file_not_in_folder
            OmissionReason.OverFileLimit -> R.string.left_out_file_too_large
            OmissionReason.OverTotalLimit -> R.string.left_out_file_page_too_large
            OmissionReason.OverCountLimit -> R.string.left_out_file_too_many
            OmissionReason.DepthLimit -> R.string.left_out_file_too_deep
            OmissionReason.Deadline -> R.string.left_out_file_too_long
            OmissionReason.Remote -> R.string.left_out_file_remote
            OmissionReason.SourceMissing -> R.string.left_out_file_source_missing
            OmissionReason.SourceChanged -> R.string.left_out_file_source_changed
            OmissionReason.SourceUnavailable -> R.string.left_out_file_source_unread
            is OmissionReason.Other -> R.string.left_out_file_other
        },
        file(omission),
    )

    /** With more names the line would be longer than the page that it stands below. The others are only counted. */
    private const val NAMED = 3
}
