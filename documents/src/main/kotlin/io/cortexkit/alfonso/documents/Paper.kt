package io.cortexkit.alfonso.documents

import android.graphics.drawable.Drawable
import android.os.ParcelFileDescriptor
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DocumentNews
import io.cortexkit.alfonso.bridge.DocumentPage
import io.cortexkit.alfonso.bridge.NoteRow
import io.cortexkit.alfonso.bridge.NotesNews
import io.cortexkit.alfonso.bridge.NotesPage
import io.cortexkit.alfonso.bridge.Offers
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.OnNotes
import io.cortexkit.alfonso.bridge.OpenVersion
import io.cortexkit.alfonso.bridge.TextColors
import io.cortexkit.alfonso.bridge.TextRows
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.notes.Version
import io.cortexkit.alfonso.bridge.words.Target

/**
 * The document that is open, as the core says it.
 *
 * @property opening another one for each opening of a document and for each core. What the hand has done on the page belongs to it.
 * @property rows and [inks] everything that has come of its text, see [DocumentPage]. A piece in which nothing is new is the same object as before.
 */
@Immutable
data class Paper(val opening: String, val news: DocumentNews, val rows: List<TextRows>, val inks: List<TextColors.Lines>)

/** @param canGiveOut whether the file may go to another app or into the phone's own folders. Without it the page has no button for that. */
fun DocumentPage.shown(canGiveOut: Boolean = true) = Paper("$core $number", if (canGiveOut) news else news.copy(offers = null), rows, inks)

/** The notes on it. @property opening as in [Paper]. */
@Immutable
data class Notes(val opening: String, val news: NotesNews, val notes: List<NoteRow>, val versions: List<Version>, val open: OpenVersion? = null)

/** @param version the page of an earlier version. It lies over these notes, or over others that were open before. */
fun NotesPage.shown(version: io.cortexkit.alfonso.bridge.VersionPage?) =
    Notes("$core $number", news, notes, versions, version?.takeIf { it.core == core && it.number == number }?.open)

/**
 * What the page is told about the world around the document.
 *
 * @property computer the name of the one that it comes from. Null when it isn't paired any more.
 * @property fonso the name of the one who gets the notes.
 * @property isLastCopy the document isn't there any more, and this is the copy that was kept with the last notes.
 * @property canShowPages this phone has a web view. Without one a page of the web has only its source.
 * @property isOfCall it's a file that the page of a call has named. That page lies below, and here the file is only shown: nothing is done with it.
 * @property isGone nothing will come any more, because what it stood in isn't there now. Then the page says so in place of its wheel.
 */
@Immutable
data class AroundPaper(val computer: ComputerName?, val fonso: String?, val isLastCopy: Boolean = false, val canShowPages: Boolean = true, val isGone: Boolean = false, val isOfCall: Boolean = false)

/** What a person wants from the core on this page. */
sealed interface OnPaper {
    data class Document(val what: OnDocument) : OnPaper
    data class Notes(val what: OnNotes) : OnPaper
}

/** Where something on this page leads. */
sealed interface ToPaper {
    data object Close : ToPaper

    /** The copy that the core has made goes to another app that the person chooses. */
    data class Share(val path: String, val offers: Offers?) : ToPaper
    data class OpenWith(val path: String, val offers: Offers) : ToPaper

    /** The file itself, to a place that the person chooses, or among the phone's pictures. */
    data class Save(val file: Stored, val offers: Offers) : ToPaper

    /** An address on the web, in the browser through the question door. */
    data class Web(val target: Target.Web) : ToPaper

    /** The document as the page of the web that it is. Another process shows it, so it's a page of the app. */
    data object AsPage : ToPaper
}

/**
 * The files of the document. Everything here can wait for the storage, so nothing of it is called on the main thread, but for [isGone].
 */
@Stable
interface PaperFiles {
    /** Opens a file for reading. Null when it isn't there any more. */
    fun open(file: Stored): ParcelFileDescriptor?

    /**
     * A picture, not larger than is needed.
     *
     * @param most how many pixels its longer side needs at most. A photo of 50 megapixels as it is would take 200 MB.
     */
    fun picture(file: Stored, most: Int): Drawn

    /** The bytes of a video that is still coming. Null when the core has none. */
    fun video(): Bytes?

    /** The file wasn't there. The core brings it again. */
    fun isGone(file: Stored)

    /** Fills an array with the bytes from a place on, and gives back how many. -1 behind the last one. */
    fun interface Bytes {
        fun fill(into: ByteArray, at: Long): Int
    }

    sealed interface Drawn {
        /** Whoever draws it is the only one who has it, so it's another picture only when it's another object. */
        @Immutable
        class Here(val picture: Drawable) : Drawn
        data object Gone : Drawn

        /** It's there and no picture that this phone knows. */
        data object Unreadable : Drawn
    }
}
