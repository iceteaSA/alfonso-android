// Made by rust/phone-mirror from rust/phone-core/src/documents.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.chat.AllOf
import io.cortexkit.alfonso.bridge.chat.FileOpens
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.documents.Page
import io.cortexkit.alfonso.bridge.documents.Small
import io.cortexkit.alfonso.bridge.documents.Window
import io.cortexkit.alfonso.bridge.notes.Document
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.question.Attachment
import io.cortexkit.alfonso.bridge.question.QuestionText
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.bridge.words.Align
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.TableRow

/**
 * Which document is opened.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OpenDocument {
    /** A picture of a chat, by its [PictureShows.opens]. */
    data class Named(val opening: io.cortexkit.alfonso.bridge.documents.Opening) : OpenDocument {
        override fun toString() = "Named(..)"
    }

    /** A link. */
    data class Linked(
        /** Where the link stands. */
        val from: LinkIn,
        /**
         * What the core has said about it: an [Opens.Document][io.cortexkit.alfonso.bridge.documents.Opens.Document].
         * Nothing else is a document.
         */
        val link: Opens,
    ) : OpenDocument {
        override fun toString() = "Linked(..)"
    }

    /**
     * A link on the board of a Fonso, or in what it says of itself. Nobody has asked its computer beforehand whether
     * it's there. When it isn't, the page says so.
     *
     * The core finds the computer: the one that has the Fonso at the moment of the tap, also when it has moved since
     * the board was read. The same path on another computer is another file, so while no paired computer has the Fonso,
     * a file is [Refused.Gone].
     */
    data class OnBoard(
        /** Whose board it is. */
        val fonso: FonsoId,
        /**
         * Where the link leads: a [Target.File][io.cortexkit.alfonso.bridge.words.Target.File] or a
         * [Target.Artifact][io.cortexkit.alfonso.bridge.words.Target.Artifact]. Nothing else is a document.
         */
        val target: io.cortexkit.alfonso.bridge.words.Target,
    ) : OpenDocument {
        override fun toString() = "OnBoard(..)"
    }

    /**
     * Something that hangs on a question, or on an entry of the talk about it. Both come from the question's page. An
     * address on the web is no document and opens in the browser.
     */
    data class Attached(
        /** The question. */
        val question: QuestionId,
        /** What hangs on it, as the page has it. */
        val attachment: Attachment,
    ) : OpenDocument {
        override fun toString() = "Attached(..)"
    }

    /** A file or a picture of a chat, from its row or from the page of a step. */
    data class InChat(
        /** The number of the page on which it stands. */
        val page: Long,
        /**
         * What the row says that a tap opens ([File.opens][io.cortexkit.alfonso.bridge.chat.File.opens]), unchanged.
         */
        val file: FileOpens,
    ) : OpenDocument {
        override fun toString() = "InChat(..)"
    }

    /**
     * A file that the page of a call names, at the line that was tapped. It's only the text, whatever kind of file it
     * is, and nothing here changes it. When the chat has moved to another computer since, it's [Refused.Gone].
     */
    data class InCall(
        /** The number of the page of the step. */
        val page: Long,
        /**
         * What that page says that a tap opens: an [Opens.File][io.cortexkit.alfonso.bridge.display.Opens.File],
         * unchanged but for the place in it. Nothing else is a file of a call.
         */
        val opens: io.cortexkit.alfonso.bridge.display.Opens,
    ) : OpenDocument {
        override fun toString() = "InCall(..)"
    }

    /**
     * "Show all" at a row of the open chat: a copy of what the row has at that moment. It stays when the chat moves on,
     * and it lies in memory only, so its [Page.state][io.cortexkit.alfonso.bridge.documents.Page.state] names
     * [Stored.Memory][io.cortexkit.alfonso.bridge.documents.Stored.Memory]. It can be copied and shared as text.
     * There's no "Open with…", no "Save" and no notes, because it's no file.
     *
     * When the row has gone meanwhile, the page doesn't open and the answer is [Refused.Gone]. Nothing is said then.
     */
    data class Whole(
        /** The number of the chat's page. */
        val page: Long,
        /** The row. */
        val row: String,
        /** What of it. */
        val what: AllOf,
    ) : OpenDocument {
        override fun toString() = "Whole(..)"
    }

    /**
     * A long block or a diagram on the open question. The copy stays in memory even if the question or its computer
     * goes away. As with [OpenDocument.Whole], a tap for a page or block that's no longer there is refused as
     * [Refused.Gone].
     */
    data class QuestionWhole(
        /** The number of the question's page. */
        val page: Long,
        /** The number in the question's contents. A block number can mean something else after the page changes. */
        val version: Long,
        /** Where on the page the words stand. */
        val text: QuestionText,
        /** The number of the block. */
        val block: Long,
        /** The way to a block inside of it, as in [Change][io.cortexkit.alfonso.bridge.words.Change]. */
        val within: List<Long>,
    ) : OpenDocument {
        override fun toString() = "QuestionWhole(..)"
    }

    /** A long block or a diagram from a post still on the room page. */
    data class RoomWhole(
        /** Which room holds it. */
        val room: RoomId,
        /** The number of the post in that room. */
        val seq: Long,
        /** The number of the block. */
        val block: Long,
        /** The way to a nested block, as in [Change][io.cortexkit.alfonso.bridge.words.Change]. */
        val within: List<Long>,
    ) : OpenDocument {
        override fun toString() = "RoomWhole(..)"
    }

    /** A long block or a diagram from a post still in the outbox. The open copy survives its arrival. */
    data class SentWhole(
        /** The command that sent the post, as the waiting row names it. */
        val command: MessageId,
        /** The number of the block. */
        val block: Long,
        /** The way to a nested block, as in [Change][io.cortexkit.alfonso.bridge.words.Change]. */
        val within: List<Long>,
    ) : OpenDocument {
        override fun toString() = "SentWhole(..)"
    }

    /** A long block or a diagram from a message still on the conversation page. */
    data class ThreadWhole(
        /** The number of the conversation page. */
        val page: Long,
        /** Which message in the conversation. */
        val message: String,
        /** The number of the block. */
        val block: Long,
        /** The way to a nested block, as in [Change][io.cortexkit.alfonso.bridge.words.Change]. */
        val within: List<Long>,
    ) : OpenDocument {
        override fun toString() = "ThreadWhole(..)"
    }

    /** The one that the page of the notes names, see [OpenedNotes.On]. */
    data class Noted(val document: Document) : OpenDocument {
        override fun toString() = "Noted(..)"
    }
}

/**
 * Where a link stands. **A file becomes a page of the web only with the rights of the Fonso that has named it,** so the
 * core works out from this in which session its computer has to read it. A screen never chooses that itself.
 */
sealed interface LinkIn {
    /** In this chat. */
    data class Chat(val chat: io.cortexkit.alfonso.bridge.documents.Chat) : LinkIn

    /** On the board of this Fonso. It's read in the session in which the Fonso runs now. */
    data class Board(val fonso: FonsoId) : LinkIn

    /** Anywhere else. A file from there is shown only as its text. */
    data object Elsewhere : LinkIn
}

/**
 * What the person does on the page of a document.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnDocument {
    /** The screen has scrolled near the end of the rows that it has. */
    data class Rows(
        /** The [DocumentText.number]. Asking for rows of another text does nothing. */
        val text: Long,
        /** Which ones it needs. */
        val from: RowsFrom,
    ) : OnDocument {
        override fun toString() = "Rows(..)"
    }

    /** "More above", see [TextStands.Lines]. */
    data class MoreAbove(
        /** Which text. */
        val number: Long,
    ) : OnDocument {
        override fun toString() = "MoreAbove(..)"
    }

    /** "More below". */
    data class MoreBelow(
        /** Which text. */
        val number: Long,
    ) : OnDocument {
        override fun toString() = "MoreBelow(..)"
    }

    /** Load all of a document that is too large to be shown here, for another app. */
    data object LoadAll : OnDocument

    /** "Try again". */
    data object TryAgain : OnDocument

    /** "Show the newer version", see [Page.newer][io.cortexkit.alfonso.bridge.documents.Page.newer]. */
    data object ShowNewer : OnDocument

    /**
     * The document is shown as the page of the web that it is, for the first time: it opens in this form, or the person
     * has changed to it. Only then its computer makes one. It's also "Try again" after
     * [WebState.Failed][io.cortexkit.alfonso.bridge.documents.WebState.Failed].
     */
    data object ShowWeb : OnDocument

    /** The person has confirmed that this page of the web may run fully. */
    data object RunFully : OnDocument

    /** Make the copy for another app: "Open with…" or "Share". See [DocumentNews.copy]. */
    data object Copy : OnDocument

    /**
     * "Copy" on a page that "Show all" has opened. The text comes in [DocumentNews.copied]. On any other page it does
     * nothing.
     */
    data object CopyText : OnDocument
}

/** Which rows of a text are needed. */
sealed interface RowsFrom {
    /** Those from this one on, itself included. */
    data class At(val row: Long) : RowsFrom

    /** Those right before this one, for a person who scrolls up. */
    data class Before(val row: Long) : RowsFrom
}

/**
 * The content of [View.Document].
 *
 * Everything in it is always there as a whole, except [DocumentText.rows], which has only the rows that are new.
 */
data class DocumentNews(
    /** Each input on this page gives it back, and `Cores::video` wants it. */
    val number: Long,
    /** The first batch of the page, and the first one after the screen has lost it. */
    val isWhole: Boolean,
    /**
     * The document and how far it is. The text itself is never in it. For a picture, a PDF and a video it names the
     * file.
     *
     * A [Stored.Folder][io.cortexkit.alfonso.bridge.documents.Stored.Folder] lies in the folder `documents` of
     * Android's cache folder for the app. When it isn't there or can't be read, say [Signal.DocumentGone].
     *
     * If it can also be a page of the web, [Page.web][io.cortexkit.alfonso.bridge.documents.Page.web] says how far that
     * is. Once it's [WebState.There][io.cortexkit.alfonso.bridge.documents.WebState.There], its files are had by their
     * numbers from `Cores::page_file`. The page is another one only when
     * [WebPage.entry][io.cortexkit.alfonso.bridge.documents.WebPage.entry] is another number. Which of the files are on
     * the phone already is as it was when the batch was made, and no batch comes for a change of nothing but that.
     */
    val page: Page,
    /**
     * The folder of the file as the call names it, for a page that [OpenDocument.InCall] has opened. Empty for a file
     * right in the folder of the project.
     */
    val folder: String?,
    /**
     * What another app would get, once all of it is there. "Save" needs nothing more: the file of the page is the
     * document.
     */
    val offers: Offers?,
    /** The copy for another app, since it was last asked for. */
    val copy: CopyIs,
    /** The text, for a document that is shown as one. */
    val text: DocumentText?,
    /** What was asked for with [OnDocument.CopyText]. It comes once. */
    val copied: Copied?,
)

/** What another app gets. */
data class Offers(
    /** The name for the file. It's harmless on every file system. */
    val name: String,
    /** The type for Android. It's never the one of an app package. */
    val mime: String,
    /** Whether "Open with…" may stand there. If not, the document can only be shared and saved. */
    val mayBeOpened: Boolean,
)

/** The copy of a document for another app. */
sealed interface CopyIs {
    /** Nobody has asked for one. */
    data object None : CopyIs

    /** It's being made. */
    data object Coming : CopyIs

    /** It's this file. Give it to the other app for reading, and nothing else. It's deleted after a day. */
    data class There(val path: String) : CopyIs

    /** The phone couldn't make it. Its storage is probably full. */
    data object NotMade : CopyIs
}

/** The text of a document. */
data class DocumentText(
    /** Every input about this text gives it back. */
    val number: Long,
    /** What there is of it. */
    val `is`: TextStands,
    /**
     * Rows that are new since the last batch, in the order in which they were asked for. The first ones come by
     * themselves.
     */
    val rows: List<TextRows>,
    /**
     * The colors of code in rows that have come before. A row never waits for them, and one without colors is never
     * named: a language that nobody knows, a line that is too long, or code with nothing in it to be told apart.
     */
    val colors: List<TextColors>,
)

/** Colors of the code in some rows of a text, as [Style.Ink][io.cortexkit.alfonso.bridge.words.Style.Ink]s. */
sealed interface TextColors {
    /** Of lines. */
    data class Lines(
        /** The number of the first one. */
        val first: Long,
        /** What lies over each. The places are those in the line. */
        val lines: List<LineColors>,
    ) : TextColors

    /** Of a piece of code in a block. */
    data class Code(
        /** The number of the block. */
        val block: Long,
        /** The way to a piece inside of it, as in [Change][io.cortexkit.alfonso.bridge.words.Change]. */
        val within: List<Long>,
        /** What lies over the piece. It had nothing before. */
        val inks: List<Styled>,
    ) : TextColors
}

/** What there is of a text. */
sealed interface TextStands {
    /** It's being read. */
    data object Coming : TextStands

    /** It's shown line by line. The lines are counted from one. */
    data class Lines(
        /** How many the text has. */
        val count: Long,
        /** The lines that can be asked for. */
        val section: Part,
        /** The line that the link points at, if the text has it. The screen begins there and marks it for a moment. */
        val line: Long?,
        /**
         * The page of a call has led here, and the line that it had found is neither at its place nor near it. The
         * screen says so above the text.
         */
        val hasChanged: Boolean,
    ) : TextStands

    /**
     * It's Markdown, drawn block by block like a Fonso's words. The blocks are counted from zero, and by these numbers
     * the notes name them, too.
     */
    data class Blocks(
        /** How many there are. */
        val count: Long,
    ) : TextStands

    /**
     * It's one long table, from "Show all". The rows are counted from zero, and the names of the columns stay above
     * them.
     */
    data class Table(
        /** How each column is set. */
        val columns: List<Align>,
        /** The names of the columns. */
        val head: List<StyledText>,
        /** How many rows there are. */
        val count: Long,
    ) : TextStands
}

/** Some rows of a text, at most 200 of them and at most 64 KB, but always at least one. */
sealed interface TextRows {
    /** Lines. */
    data class Lines(val window: Window) : TextRows

    /** Blocks of Markdown. */
    data class Blocks(
        /** The number of the first one. */
        val first: Long,
        /** The blocks, in the same form as the words of a chat. The texts of each are those that the notes count. */
        val blocks: List<Block>,
    ) : TextRows

    /** Rows of a table. */
    data class Table(
        /** The number of the first one. */
        val first: Long,
        /** The rows. */
        val rows: List<TableRow>,
    ) : TextRows
}

/** How a picture or video of a row stands. */
data class PictureShows(
    /** Its place, and what stands in it. */
    val small: Small,
    /** What a tap opens. */
    val opens: io.cortexkit.alfonso.bridge.documents.Opening,
)
