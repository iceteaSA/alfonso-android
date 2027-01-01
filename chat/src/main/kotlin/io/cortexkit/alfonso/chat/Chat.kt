package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ChatPage
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.chat.AllOf
import io.cortexkit.alfonso.bridge.chat.ArrivalOpens
import io.cortexkit.alfonso.bridge.chat.Change
import io.cortexkit.alfonso.bridge.chat.Facts
import io.cortexkit.alfonso.bridge.chat.FileOpens
import io.cortexkit.alfonso.bridge.chat.Opens
import io.cortexkit.alfonso.bridge.chat.PeerThread
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.bridge.documents.Opens as LinkOpens

// What goes into the page of a chat and comes out of it.

/** The core's page of a chat, in a form that a test can make. What each member means stands at [ChatPage]. */
@Immutable
interface ChatShown {
    val number: Long
    val rows: List<Row>
    val facts: Facts
    val pictures: Map<String, List<PictureShows>>
    val faces: Map<FonsoId, Face>
    val links: Map<Target, LinkOpens>

    /** The steps from the page on the screen to this one. Null when the screen has to begin anew. */
    fun changesFrom(shown: ChatShown?): List<Change>?

    /** The place to go to, if one was named after the page on the screen. */
    fun opensFrom(shown: ChatShown?): Opens?
}

private class OfCore(val page: ChatPage) : ChatShown {
    override val number get() = page.number
    override val rows get() = page.rows
    override val facts get() = page.batch.facts
    override val pictures get() = page.pictures
    override val faces get() = page.faces
    override val links get() = page.links
    override fun changesFrom(shown: ChatShown?) = page.changesFrom((shown as? OfCore)?.page)
    override fun opensFrom(shown: ChatShown?) = page.opensFrom((shown as? OfCore)?.page)
}

fun ChatPage.shown(): ChatShown = OfCore(this)

/**
 * What the chat has to know and the core says on other pages. As long as nothing in it is new, it has to be the same object.
 *
 * @property name of the Fonso. Null while this phone doesn't know it.
 * @property computer where it runs, for the sentences about it.
 * @property waiting how many things wait for the person, for the bell.
 * @property looksFor the message or the call that the person has asked for last, whatever names it. When the chat gets there, it has a color for a moment.
 * @property on the key of that computer, for what is offered there. Null when nobody knows it.
 */
@Immutable
data class AroundChat(
    val fonso: FonsoId, val name: String?, val face: FaceOf, val computer: ComputerName?,
    val waiting: Long, val looksFor: String? = null, val on: ComputerKey? = null,
)

/**
 * What exists beside the chat in this app. What doesn't isn't offered: nothing grey, and nothing that is still to come.
 *
 * @property calls the Fonso can be called just now.
 * @property quotes words can be put above the message field.
 * @property takesBackWaiting "Edit" and "Delete" for a message that has reached its computer and waits there. Not in a chat that can only be read.
 * @property reports marked words of a reply can be reported to CortexKit.
 */
@Immutable
data class OfferedInChat(val calls: Boolean, val quotes: Boolean, val takesBackWaiting: Boolean, val reports: Boolean = false)

/** What the person does in a chat. */
sealed interface OnChatPage {
    data class Chat(val what: OnChat) : OnChatPage

    /** With a message that is still on this phone. */
    data class Message(val id: MessageId, val what: OnMessage) : OnChatPage

    /** They have read what became of something that they wanted. */
    data object HasReadRemark : OnChatPage
}

/** Where a chat leads. */
sealed interface ToChat {
    data object Bell : ToChat
    data object Search : ToChat
    data object Call : ToChat

    /** The models that the Fonso can run with, in the panel of its creature. */
    data object Models : ToChat

    /** Into Android's clipboard. */
    data class Copy(val text: String) : ToChat {
        override fun toString() = "Copy(..)"
    }

    /** These words stand above the message field then. */
    data class Quote(val text: String) : ToChat {
        override fun toString() = "Quote(..)"
    }

    /** To the form in which marked words of a reply are reported. @property words exactly what is marked, and nothing around it. */
    data class Report(val words: String) : ToChat {
        override fun toString() = "Report(..)"
    }
    data class File(val file: FileOpens) : ToChat

    /** A set of changes, by the artifact in which they are. */
    data class Changes(val artifact: String) : ToChat
    data class Link(val target: Target) : ToChat
    data class Web(val address: String) : ToChat
    data class Fonso(val fonso: FonsoId) : ToChat
    data class Question(val question: QuestionId) : ToChat
    data class Approval(val approval: ApprovalId) : ToChat

    /** The page of a step, by the name of its call. A voice call and the message of a module have one, too. */
    data class Step(val call: String) : ToChat

    /** The conversation of this Fonso with another one. */
    data class Thread(val thread: PeerThread) : ToChat

    /** Where something leads that has reached the Fonso. */
    data class Arrival(val opens: ArrivalOpens) : ToChat

    /** Everything of something of which only the beginning is there. @property row its key. */
    data class Whole(val row: String, val all: AllOf) : ToChat
}
