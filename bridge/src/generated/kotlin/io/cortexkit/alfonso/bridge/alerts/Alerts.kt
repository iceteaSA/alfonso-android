// Made by rust/phone-mirror from rust/phone-alerts/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.alerts

import io.cortexkit.alfonso.bridge.causes.NoticeText

/**
 * A notification that has to go.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Gone(
    /** Its tag. */
    val tag: String,
    /**
     * The ticket that it carries. When the notification with this tag carries another one or none, a new alert has
     * taken its place meanwhile, and that one stays.
     */
    val ticket: Ticket,
) {
    override fun toString() = "Gone(..)"
}

/**
 * Something that has come and concerns what the core has open.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Tells {
    /** An alert of the account itself. */
    data object Account : Tells

    /** An alert about answers in the review with this id. */
    data class Review(val review: String) : Tells {
        override fun toString() = "Review(..)"
    }

    /** An alert that another device has added a computer. */
    data object Additions : Tells
}

/**
 * A notification.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Show(
    /** The name of the notification. A later one with the same name takes its place. */
    val tag: String,
    /** Which of the groups it belongs to. */
    val group: Group,
    /** The title. */
    val title: AlertText,
    /** The text. It can have several lines. */
    val text: AlertText,
    /** The text for a locked screen on which the person hides content. The title is "Alfonso" there. */
    val publicText: AlertText,
    /**
     * The file with the finished picture of that Fonso, by its name in the folder of the pictures. It can be gone or
     * broken by now.
     */
    val face: String?,
    /** What the notification carries for a tap. Without one, a tap opens the app where it was. */
    val ticket: Ticket?,
    /**
     * What it's about, and so what a tap with its ticket opens. It's for whoever has to know whether the person has
     * just that on the screen. **It never goes into the notification,** see [Ticket].
     */
    val target: Target?,
    /** How many milliseconds Android leaves it on the screen, independent of the phone's date. */
    val timeout: Long?,
    /** It stands there without a sound and without lighting up the screen. */
    val quiet: Boolean,
) {
    override fun toString() = "Show(..)"
}

/**
 * An alert can carry somebody's own words, a service's read phrases, or a sentence that Android writes.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface AlertText {
    /** A sentence supplied by the app's resources. */
    data class Fixed(val fixed: io.cortexkit.alfonso.bridge.alerts.Fixed) : AlertText {
        override fun toString() = "Fixed(..)"
    }

    /** A question, message or excerpt kept in the words of its author. */
    data class Written(
        /** The words with nothing added. */
        val text: String,
    ) : AlertText {
        override fun toString() = "Written(..)"
    }

    /** Phrases read in the app's language, with the original where a phrase did not replace it. */
    data class Read(
        /** The rendered service phrases. */
        val text: NoticeText,
        /** The title to use if the reader did not replace it. */
        val writtenTitle: String,
        /** The body to use if the reader did not replace it. */
        val writtenBody: String?,
    ) : AlertText {
        override fun toString() = "Read(..)"
    }
}

/**
 * The values that can go into a notification's fixed sentence. Android supplies the sentence and its grammar.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Fixed {
    /** The app's name, used as the default alert title. */
    data object App : Fixed

    /** The account has a security action to review. */
    data object Security : Fixed

    /** A computer was added to the account. */
    data object ComputerAdded : Fixed

    /** A question or approval needs the person to decide. */
    data object Decision : Fixed

    /** A question has changed. */
    data object Update : Fixed

    /** The person was mentioned in a room. */
    data object Mention : Fixed

    /** A new notice, without identifying its sender or content. */
    data object Notice : Fixed

    /** New notices, without identifying their senders or content. */
    data object Notices : Fixed

    /** The computer is waiting for a confirmation. */
    data object Confirmation : Fixed

    /** Something from a later version that this app does not know. */
    data object Something : Fixed

    /** Who mentioned the person and in which room. */
    data class InRoom(
        /** The Fonso's name. */
        val name: String,
        /** The room's name. */
        val room: String,
    ) : Fixed {
        override fun toString() = "InRoom(..)"
    }

    /** How many questions a form has in its first or a later round. */
    data class AForm(
        /** The title the author wrote. */
        val title: String,
        /** The number of questions in this round. */
        val questions: Long,
        /** The person has seen an earlier round. */
        val isLater: Boolean,
    ) : Fixed {
        override fun toString() = "AForm(..)"
    }

    /** An update, with the question that it is about. */
    data class OnQuestion(
        /** The original question. */
        val question: String,
        /** A short passage of the update. */
        val excerpt: String,
    ) : Fixed {
        override fun toString() = "OnQuestion(..)"
    }

    /** The repository approval, without the repository's details. */
    data class Repository(
        /** The Fonso that needs it, if known. */
        val name: String?,
    ) : Fixed {
        override fun toString() = "Repository(..)"
    }

    /** The settings approval, without the settings being changed. */
    data object Settings : Fixed

    /** Who wants their command to run outside its sandbox, never the command itself. */
    data class EscapeBy(
        /** Who asks, with no command details. */
        val asker: Asker,
    ) : Fixed {
        override fun toString() = "EscapeBy(..)"
    }

    /** A kind of approval that may show a second line about the request. */
    data class Approve(
        /** The kind of request. */
        val kind: ApprovalKind,
        /** The optional subject on its own line. */
        val subject: String?,
    ) : Fixed {
        override fun toString() = "Approve(..)"
    }

    /** A reply about one or more review notes on a file. */
    data class Replied(
        /** The file the notes are on. */
        val file: String,
        /** The number of notes replied to. */
        val notes: Long,
    ) : Fixed {
        override fun toString() = "Replied(..)"
    }

    /** The count and first two known senders of notices. */
    data class NoticesFrom(
        /** How many notices there are. */
        val count: Long,
        /** The first two senders, when known. */
        val names: List<String>,
        /** There are more senders than the two named. */
        val hasMore: Boolean,
    ) : Fixed {
        override fun toString() = "NoticesFrom(..)"
    }

    /** A message to a Fonso that could not be sent. */
    data class UnsentTo(
        /** The intended recipient, if named. */
        val name: String?,
    ) : Fixed {
        override fun toString() = "UnsentTo(..)"
    }
}

/**
 * Types of approval whose alert can include the request's subject.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class ApprovalKind {
    /** Use a secret. */
    Secret,

    /** Install an automation. */
    Automation,

    /** Open a view. */
    View,

    /** Give consent on this phone. */
    OnThisPhone,

    /** The phone does not know the kind. */
    Other,
}

/**
 * Who wants a command to run outside its sandbox.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Asker {
    /** A worker, sometimes with its Fonso's name. */
    data class Worker(
        /** The Fonso whose worker asks. */
        val of: String?,
    ) : Asker {
        override fun toString() = "Worker(..)"
    }

    /** A Fonso acting directly. */
    data class Fonso(
        /** The Fonso that asks. */
        val name: String?,
    ) : Asker {
        override fun toString() = "Fonso(..)"
    }
}

/** The groups of notifications, which the person can switch off one by one. */
enum class Group {
    /** Questions and forms. */
    Asks,

    /** Approvals, confirmations and what concerns the account. */
    Approvals,

    /** Everything that only tells something. */
    Notices,
}
