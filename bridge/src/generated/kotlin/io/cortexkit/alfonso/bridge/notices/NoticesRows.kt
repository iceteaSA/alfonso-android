// Made by rust/phone-mirror from rust/phone-notices/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.notices

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.NoticeText
import io.cortexkit.alfonso.bridge.causes.Paragraph
import io.cortexkit.alfonso.bridge.changes.MuteScope
import io.cortexkit.alfonso.bridge.changes.MuteTime

/** Names a notice. **Two computers count both from 1,** so the number alone names nothing. */
data class NoticeKey(
    /** The computer that has it. */
    val computer: ComputerKey,
    /** Its number there. */
    val id: Long,
)

/** Names a mute, in the same way. */
data class MuteKey(
    /** The computer that has it. */
    val computer: ComputerKey,
    /** Its number there. */
    val id: Long,
)

/** Who has sent a notice. A creature is the drawn picture by which a person knows a Fonso, one of their agents. */
sealed interface Who {
    /** A Fonso, with its creature. */
    data class Fonso(
        /** Which one. */
        val id: FonsoId,
        /** Its name on this phone, or the one that the computer has for it. */
        val name: String,
    ) : Who

    /** An automation, with the creature of the Fonso that it's about. */
    data class Automation(
        /** Its name. */
        val name: String,
        /** That Fonso. */
        val about: FonsoId?,
    ) : Who

    /** The computer itself. It speaks as the app: "Alfonso". */
    data object App : Who

    /** Somebody else, such as a module. */
    data class Other(
        /** The name. */
        val name: String,
    ) : Who
}

/** A notice in the list. */
data class Row(
    /** Which one. */
    val key: NoticeKey,
    /** Who has sent it. */
    val who: Who,
    /** Its title. `null` for a sentence that a Fonso has said: then [Row.text] has it. */
    val title: String?,
    /** The beginning of its body as one paragraph. */
    val text: String?,
    /** The title and body made from the service's phrases, if they could be read. */
    val read: NoticeText?,
    /** The plain text falls back to English, not to the app's chosen language. */
    val filedInEnglish: Boolean,
    /**
     * It's a sentence that the Fonso has said in its chat. It has three lines in bold type, and everything else two.
     */
    val isSaid: Boolean,
    /** It's urgent. */
    val isUrgent: Boolean,
    /** The person hasn't read it. */
    val isUnread: Boolean,
    /** The matter is settled. */
    val resolved: Resolved?,
    /** What it brings along. */
    val attachments: List<Attachment>,
    /** When it has changed last, by the time of day. */
    val updatedAt: Long,
)

/** The matter of a notice is settled. */
data class Resolved(
    /** What its sender says to that. */
    val words: String?,
    /** The same made from the service's phrases, if there are some. */
    val read: List<Paragraph>?,
)

/** Something that a notice brings along. */
data class Attachment(
    /** What it's called. `null` when nothing readable is known: "Attachment". */
    val title: String?,
    /** Where a tap leads. */
    val leads: LeadsTo,
    /** Its type, if the sender has said it. */
    val mime: String?,
)

/** Where an attachment leads. */
sealed interface LeadsTo {
    /** An address of the web, which is `http` or `https`. */
    data class Web(val address: String) : LeadsTo

    /** Something that the computer keeps under an id. */
    data class Artifact(
        /** The computer. */
        val computer: ComputerKey,
        /** The id. */
        val id: String,
    ) : LeadsTo

    /** A file. */
    data class File(
        /** The computer. */
        val computer: ComputerKey,
        /** The Fonso in whose folder a path without a beginning is looked for. */
        val fonso: FonsoId?,
        /** The path. */
        val path: String,
    ) : LeadsTo

    /** An address that this app doesn't open. */
    data object Nowhere : LeadsTo
}

/** A notice in full. */
data class Full(
    /** It as in the list. */
    val row: Row,
    /** Its whole body, in plain text of several lines. */
    val body: String?,
    /** When it was made, by the time of day. `null` when the computer hasn't said it. */
    val createdAt: Long?,
    /** Which notices like it can be muted. `null` without "Mute notices like this". */
    val mute: CanMute?,
)

/** Which notices can be muted with one. At least one of the two is there, and the kind is chosen at first. */
data class CanMute(
    /** All of its kind. */
    val kind: NoticeKind?,
    /** All of its sender. */
    val sender: Boolean,
)

/** A kind of notices of one sender. */
data class NoticeKind(
    /**
     * What it's about, as "stuck work". `null` when nobody has a readable name for it: "Some notices". **The computer's
     * own key for it is never shown.**
     */
    val label: String?,
)

/** The notice that is open in the place of the list. */
sealed interface Opened {
    /** It's still being looked for. */
    data object Looking : Opened

    /** Its computer can't be read, so nobody knows whether it's there. It opens as soon as it's found. */
    data class CantBeRead(
        /** The computer. */
        val computer: ComputerName,
    ) : Opened

    /** Here it is. */
    data class Here(val full: Full) : Opened
}

/** Notices that the person doesn't want to see for a while. */
data class Muted(
    /** Which mute. */
    val key: MuteKey,
    /** Whose notices. */
    val who: Who,
    /** Those of this kind, or `null` for all of them. */
    val kind: NoticeKind?,
    /** Until when, by the time of day. `null` until the person takes it back. */
    val until: Long?,
    /** The person has taken it back, and the computer hasn't said so yet. */
    val isEnding: Boolean,
)

/** Something that the person has to be told. It stays until they do something else. */
sealed interface Told {
    /** The notice isn't there any more. */
    data object NotThere : Told

    /** Notices can't be muted with that choice. */
    data object NotMuted : Told

    /** The computer has refused a change for some other reason. */
    data object NotChanged : Told

    /** The computer couldn't be reached, so nothing was changed. */
    data class NotSent(
        /** The computer. */
        val computer: ComputerName,
    ) : Told
}

/**
 * How far the notices of one computer are read with "Mark all read".
 *
 * The page says it, and a tap on the words gives back what stood there when they were drawn. So a notice that comes
 * while the finger is still down stays unread.
 */
data class ReadUpTo(
    /** The computer. */
    val computer: ComputerKey,
    /** When the newest of all notices that it has served had changed last, by its own clock. */
    val through: Long,
)

/** The page. */
data class Page(
    /** The notices of all computers, the newest first. */
    val rows: List<Row>,
    /** The first unread ones of them, three at most. */
    val firstUnread: List<Row>,
    /**
     * What "Mark all read" stands for: one for each computer with an unread notice among the [Page.rows]. Empty without
     * one.
     */
    val readAll: List<ReadUpTo>,
    /** There are older ones at a computer that can be asked. */
    val more: Boolean,
    /** A computer is being read for the first time, or older notices are on their way. */
    val loading: Boolean,
    /** The mutes of all computers. */
    val muted: List<Muted>,
    /** The computers whose list can't be read just now. What was read of them before stays. */
    val unreadFrom: List<ComputerName>,
    /** Every computer that has notices at all was read, and there's none. */
    val empty: Boolean,
    /** The open one. */
    val open: Opened?,
    /** What became of the last thing that the person did. */
    val told: Told?,
)

/** What the person does. */
sealed interface Does {
    /** They tap a notice, or an alert about it. It's looked for when the list doesn't have it. */
    data class Open(val notice: NoticeKey) : Does

    /** They go back to the list. */
    data object Back : Does

    /** "Mark all read", with the [Page.readAll] that they saw. */
    data class ReadAll(val upTo: List<ReadUpTo>) : Does

    /** "Dismiss". */
    data class Dismiss(val notice: NoticeKey) : Does

    /** "Mute", for the notices like this one. */
    data class Mute(
        /** The notice. */
        val notice: NoticeKey,
        /** Which ones are like it. */
        val scope: MuteScope,
        /** For how long. */
        val time: MuteTime,
    ) : Does

    /** "Unmute". */
    data class Unmute(val mute: MuteKey) : Does

    /** "More notices". */
    data object More : Does
}
