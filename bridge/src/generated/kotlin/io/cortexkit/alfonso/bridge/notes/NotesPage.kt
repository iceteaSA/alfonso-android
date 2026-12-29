// Made by rust/phone-mirror from rust/phone-notes/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.notes

import io.cortexkit.alfonso.bridge.QuestionId

/** The document as the last round has seen it. */
data class LastCopy(
    /** The checksum of that version. */
    val version: String,
    /** The copy. */
    val copy: Copy,
)

/** Whether the document takes notes. */
enum class Takes {
    /** Yes. */
    Notes,

    /** It isn't a text. What was written nevertheless stays in the list. */
    NotText,

    /**
     * What was kept of this document's drafts was written by a newer app or is damaged. It stays as it is, and nothing
     * is written over it.
     */
    Unreadable,
}

/** Whether the earlier notes on the document are known. */
enum class Earlier {
    /** The computer is asked. */
    Looking,

    /** It has answered. */
    Known,

    /** It couldn't be asked, or its answer was of no use. It's tried again, and what was kept is shown. */
    Failed,

    /** The review that the page was opened from isn't there any more. */
    Gone,
}

/** Whether everything that was typed is on the storage. */
enum class Kept {
    /** Yes. */
    Yes,

    /** Not yet. */
    Soon,

    /** The storage has failed. It's tried again, and the words are only in memory so long. */
    Failed,
}

/** One note with everything that hangs on it. */
data class Row(
    /** Its name. */
    val key: NoteKey,
    /** Its kind. */
    val kind: Kind,
    /** Who has written it. */
    val author: Author,
    /** Where it stands. */
    val stands: Stands,
    /** Where its passage is in the version that is shown. */
    val place: Spot,
    /** The passage. `null` for a note on the whole document. */
    val quote: String?,
    /** Its words. */
    val text: String,
    /** The new wording of a change. */
    val wording: String?,
    /**
     * It has gone up when the app itself has put words into a field of this draft. **Only then the screen writes the
     * texts into its fields.** Otherwise they are what the screen has reported, perhaps a moment late.
     */
    val edition: Long,
    /** When the computer has taken it. */
    val at: Long?,
    /** Its answers, the oldest first, and then those that aren't sent. */
    val answers: List<AnswerRow>,
    /** The mark that the computer has. */
    val mark: Mark,
    /** The mark that the person has set and that isn't sent, or that the computer hasn't shown yet. */
    val ownMark: OwnMark?,
    /** Why the note itself was refused. */
    val problem: Problem?,
    /** It has nothing to send yet: no words, for example. */
    val isUnfinished: Boolean,
    /** Something in it is new to the person: the note itself, an answer or a mark of the Fonso. */
    val isNew: Boolean,
    /**
     * The note isn't in the document's present review any more. It's shown because the person has written something on
     * it.
     */
    val isGone: Boolean,
    /** It can be answered now. */
    val canAnswer: Boolean,
    /** It can be marked now. */
    val canMark: Boolean,
    /** The version that it was written on, for a passage that isn't in this one. */
    val before: Before?,
)

/** Where something is on its way from the person to the computer. */
enum class Stands {
    /** On this phone, and it can be changed. */
    Draft,

    /** In a set that goes to the computer. It can't be changed. */
    OnItsWay,

    /** The computer has it. */
    Sent,
}

/** Where a note's passage is. */
sealed interface Spot {
    /** Here. */
    data class At(val place: Place) : Spot

    /** The note is on the whole document. */
    data object Whole : Spot

    /** The passage isn't in this version, or it can't be told which one of several places it is. */
    data object NotInThisVersion : Spot

    /** No version is there yet to look in. */
    data object NoText : Spot
}

/** The version in which a passage can still be seen: "Show where this was". */
data class Before(
    /** Its [Version.number], to open its sheet. */
    val number: Long,
    /** Its checksum. */
    val version: String,
    /** What the computer has kept of it. `Notes::in_an_earlier_version` finds the passage in it. */
    val copy: Copy,
    /** The first and the last line of the passage there, as they were written down with the note. */
    val lines: Pair<Long, Long>?,
)

/** One answer to a note. */
data class AnswerRow(
    /** Its draft, as long as it isn't sent. */
    val draft: DraftId?,
    /** Who has written it. */
    val author: Author,
    /** Where it stands. */
    val stands: Stands,
    /** Its words. */
    val text: String,
    /** The same as [Row.edition], for the draft of an answer. */
    val edition: Long,
    /** When the computer has taken it. */
    val at: Long?,
    /** Why it was refused. */
    val problem: Problem?,
    /** It's new to the person. */
    val isNew: Boolean,
)

/** The mark that a note has on the computer. */
data class Mark(
    /** Which one. */
    val state: State,
    /** Why, for "won't fix". */
    val reason: String?,
    /** Who has set it, if anybody has. */
    val by: Author?,
    /** When. */
    val at: Long?,
)

/** A mark of the person that the computer hasn't shown yet. */
data class OwnMark(
    /** Which one. */
    val state: State,
    /** Where it stands. */
    val stands: Stands,
    /** Why it was refused. */
    val problem: Problem?,
)

/** The bar: everything about sending, in one value. */
data class Bar(
    /** All notes of the list, also those that aren't in this version. There is no other count of them. */
    val notes: Long,
    /**
     * So many of those that were sent are open, also ones that aren't in this version. A mark that isn't sent yet
     * changes nothing here.
     */
    val open: Long,
    /** So many answers of the Fonso are new to the person. */
    val newAnswers: Long,
    /** So much is on its way. */
    val onTheirWay: Count,
    /** So much goes with the next "Send". */
    val toSend: Count,
    /** So much can't go yet: a comment without words, or a new note while no version of the document is there. */
    val unfinished: Count,
    /** How the oldest set stands that is on its way. */
    val way: Way?,
    /** What was refused last, until it's fixed or sent again. */
    val notSent: NotSent?,
    /** Everything that was sent has been taken, just now or since the page was opened. */
    val isSent: Boolean,
)

/** How much of each kind. */
data class Count(
    /** Notes. */
    val notes: Long,
    /** Answers. */
    val answers: Long,
    /** Marks. */
    val marks: Long,
)

/** How a set stands that is on its way. */
sealed interface Way {
    /** It's being sent. */
    data object Sending : Way

    /** It goes as soon as the computer can be reached, and nobody has to do anything for it. */
    data class Waits(
        /** Its number, for one of the two ways to end it. */
        val number: SetNumber,
        /** What the person can do instead. */
        val end: WayOut,
        /** So much is in this set, and [Way.Waits.end] is about all of it and about nothing else. */
        val holds: Count,
        /** It isn't the computer that it waits for: "Juniper is moving to another computer." */
        val isMoving: Boolean,
    ) : Way

    /** It waits because the check for earlier notes has failed. `Event::TryNow` repeats the check. */
    data class NotChecked(
        /** Its number, for `Event::TakeBack`. */
        val number: SetNumber,
    ) : Way

    /** The notes went with a question's answer, and nobody knows whether it was recorded. The question says it. */
    data class Unsure(
        /** The number of the verdict. */
        val number: SetNumber,
        /** The question. */
        val question: QuestionId,
    ) : Way
}

/** How a person can end a set that waits. */
enum class WayOut {
    /** It surely never left. `Event::TakeBack` makes drafts of it again. */
    TakeBack,

    /**
     * It may have arrived, so its words must not come back as drafts: they would be sent twice. `Event::Delete` deletes
     * them.
     */
    Delete,
}

/** A set was refused, and nothing of it was taken. Everything in it is a draft again. */
data class NotSent(
    /** Why. */
    val problem: Problem,
    /** The refusal is about one draft, and that one has the problem, too. Otherwise it's about the whole set. */
    val isMarked: Boolean,
)

/** Why something couldn't be sent. */
sealed interface Problem {
    /** A text is too long. */
    data class TooLong(
        /** Which one, if the computer says so. */
        val what: io.cortexkit.alfonso.bridge.notes.TooLong?,
        /** The most bytes it may have. */
        val limit: Long?,
    ) : Problem

    /** The note isn't there any more. */
    data object NoteGone : Problem

    /** The review isn't there any more. The next "Send" looks for another one or begins one. */
    data object ReviewGone : Problem

    /** The computer doesn't know this mark. */
    data object MarkUnknown : Problem

    /** The attachment has changed since it was opened. It has to be opened again. */
    data object AttachmentChanged : Problem

    /** The document takes no notes. */
    data object NotText : Problem

    /** The computer couldn't tell which question the attachment is from. */
    data object WhichQuestion : Problem

    /** This phone couldn't write the set down, so it wasn't sent. */
    data object NotStored : Problem

    /** The question's answer was recorded, but the notes weren't with it. */
    data object NotWithTheAnswer : Problem

    /** The computer has refused it for another reason, which is its code. */
    data class Refused(val code: String) : Problem
}

/** Which text is too long. */
enum class TooLong {
    /** The words of a note or an answer. */
    Words,

    /** The new wording. */
    Wording,

    /** The quote. */
    Quote,
}
