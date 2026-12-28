// Made by rust/phone-mirror from rust/phone-members/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.members

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.changes.Words
import io.cortexkit.alfonso.bridge.rooms.HubTrouble
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.RoomState
import io.cortexkit.alfonso.bridge.rooms.Rsvp

/** The page that is open. */
sealed interface Page {
    /** The sheet "New room". */
    data class NewRoom(val newRoomPage: NewRoomPage) : Page

    /** The room is made, or its computer holds the wish and brings it to the others by itself. The sheet closes. */
    data class Made(val made: io.cortexkit.alfonso.bridge.members.Made) : Page

    /** Everything about changing the open room. */
    data class Room(val roomPage: RoomPage) : Page
}

/** A room that was made. */
data class Made(
    /** The room. */
    val room: RoomId,
    /** The computer that has made it. */
    val computer: ComputerKey,
    /**
     * It's there, and its page can be opened. Otherwise it's on its way, and the list of rooms has it on top until
     * then.
     */
    val isThere: Boolean,
)

/**
 * Everything that the person has put into the sheet "New room". The page gives it to be kept, and [Open.NewRoom] takes
 * it back.
 */
data class Draft(
    /**
     * The title as it was typed. **The field on the screen takes it only when it opens:** while somebody types, this
     * can be a letter behind.
     */
    val title: Words?,
    /** Who can join. */
    val joins: Joins,
    /** Who comes along from the beginning, in the order in which they were chosen. */
    val fonsos: List<Named>,
    /** The computer that makes it. `null` as long as none has answered and the person has chosen none. */
    val computer: ComputerKey?,
)

/** Who can join a room. */
enum class Joins {
    /** "Invite only" */
    InviteOnly,

    /** "Open" */
    Open,
}

/** A Fonso by its name. */
data class Named(
    /** Which one. `null` when the computer says only the name. */
    val fonso: FonsoId?,
    /** Its name. `null` when nobody knows it. */
    val name: String?,
)

/** The sheet "New room". */
data class NewRoomPage(
    /** What the person has put in. */
    val draft: Draft,
    /** What is wrong with the title. Only after the first try to create it. */
    val titleIs: TitleIs?,
    /**
     * The computer that makes it now. It's the one of the draft, or the first one as long as none has answered. `null`
     * when none is paired.
     */
    val computer: ComputerKey?,
    /** The computers that can be chosen, in the order of pairing. With one, there's nothing to choose. */
    val computers: List<ComputerChoice>,
    /** The Fonsos that fit the search, by their names. */
    val fonsos: List<Choice>,
    /** The phone knows no Fonso by name, whatever the search says. */
    val knowsNobody: Boolean,
    /** It's on its way: "Creating…". Nothing can be changed. */
    val isCreating: Boolean,
    /**
     * "Create room" can be pressed. It can also when the title is wrong, and then it says so. It's pale while the room
     * is on its way, and for as long as the computer has said that it isn't ready or lets nobody make one from a phone.
     */
    val canCreate: Boolean,
    /** What has become of the last try, until the next one. */
    val ended: NotMade?,
)

/** What is wrong with a title. */
enum class TitleIs {
    /** There is none. */
    Empty,

    /** It has more than 120 characters. */
    TooLong,
}

/** A computer that can make the room. */
data class ComputerChoice(
    /** Which one. */
    val key: ComputerKey,
    /** It answers now. */
    val answers: Boolean,
    /** It surely lets nobody make a room from a phone. */
    val cannot: Boolean,
)

/** A Fonso that can be chosen. */
data class Choice(
    /** Which one. */
    val fonso: FonsoId,
    /** Its name. */
    val name: String,
    /** It's chosen. Always `false` where a tap on one invites it. */
    val isChosen: Boolean,
)

/** Why there's no room after a try. */
sealed interface NotMade {
    /** Surely nothing was made. Another try is a new tap. */
    data class Refused(
        /** Why. */
        val why: Refusal,
        /** Which Fonso the computer means, when that's certain. The computer itself never says it. */
        val whom: Named?,
    ) : NotMade

    /** Nobody knows whether it was made. If it was, the list of rooms shows it. */
    data object NotKnown : NotMade
}

/** Why something wasn't done. */
sealed interface Refusal {
    /** `title_empty` */
    data object TitleEmpty : Refusal

    /** `title_too_long` */
    data object TitleTooLong : Refusal

    /** `invalid_state` with a time, for a new room: the computer isn't connected to the hub of the shared rooms yet. */
    data object NotReady : Refusal

    /** `name_unknown`, `agent_unknown`: the computer doesn't know this Fonso. */
    data object NotKnownThere : Refusal

    /** `remote_invite_unavailable` */
    data object NotRightNow : Refusal

    /** `remote_invite_requires_shared_room`: the Fonso lives on another computer, and the room is only on this one. */
    data object NeedsSharedRoom : Refusal

    /** `forbidden` */
    data object NotAllowed : Refusal

    /** `terminal` */
    data object HasEnded : Refusal

    /** `invalid_state` without a time */
    data object RoomCannot : Refusal

    /** Any other code. */
    data object Other : Refusal

    /** The computer couldn't be reached, so nothing was changed. */
    data object NotSent : Refusal

    /** The phone couldn't write it down, so nothing was changed. The computer has nothing to do with it. */
    data class NotStored(
        /** The phone's storage is full. */
        val isFull: Boolean,
    ) : Refusal
}

/** Which sheet is open over the page of a room. */
enum class Look {
    /** None. */
    Nothing,

    /** The members, with "Room actions" below them. */
    Members,

    /** The Fonsos that aren't in it, to invite one. A tap on one leads back to the members by itself. */
    Invite,
}

/** Everything about changing a room. */
data class RoomPage(
    /** The room. */
    val room: RoomId,
    /**
     * The computer that it's read from, and to which every change goes. `null` as long as nobody has said anything of
     * the room.
     */
    val computer: ComputerKey?,
    /** Its title. */
    val title: String?,
    /** What kind of room it is. */
    val kind: RoomKind,
    /** How it stands. */
    val state: RoomState,
    /** The sheet over it. */
    val look: Look,
    /**
     * Everybody in it, as the room says it: the chair first, then by name, the person last. `null` until all of them
     * are known. **They may never be,** when the computer doesn't answer or doesn't offer its rooms, and whoever shows
     * this says why instead of waiting.
     */
    val members: List<MemberRow>?,
    /** Whom the person has invited and who isn't in it yet, by name. They stand above the members. */
    val inviting: List<Inviting>,
    /** The person's changes that were refused, with "Dismiss". They stand there, too. */
    val refused: List<RefusedChange>,
    /** Somebody can be invited. */
    val mayInvite: Boolean,
    /** Those who can be invited and fit the search, by name. Empty as long as [Look.Invite] isn't open. */
    val candidates: List<Choice>,
    /** Everybody whom the phone knows is in it, whatever the search says. */
    val everybodyIsIn: Boolean,
    /** "Leave room". */
    val leave: Act,
    /** "Adjourn room". */
    val end: Act,
    /** What has become of the last tap here. The one about a repair stands in [RoomPage.repair]. */
    val note: Note?,
    /** The repair of the room, for its own page. */
    val repair: Repair,
)

/** Whether something can be done. */
enum class Act {
    /** It isn't offered. */
    No,

    /** It is. */
    Offered,

    /** It's on its way, so it can't be tapped a second time. */
    UnderWay,
}

/** Somebody in the room. */
data class MemberRow(
    /** The same for the same member, and never the same for two. */
    val key: String,
    /** Which Fonso it is. `null` for a person, and for somebody whom the phone doesn't know. */
    val fonso: FonsoId?,
    /** The name. */
    val name: String?,
    /** It's the person: "You". */
    val isYou: Boolean,
    /** "Chair" */
    val isChair: Boolean,
    /** "Invited" or "Declined". */
    val rsvp: Rsvp,
    /** They are there. Whoever has left is still a member. */
    val isPresent: Boolean,
    /** "Remove". One at a time. */
    val remove: Act,
)

/** Somebody who was invited and isn't in it yet. */
data class Inviting(
    /** Who. */
    val whom: Named,
    /** What it waits for, if that isn't only the next moment. */
    val waitsFor: HubTrouble?,
)

/** A change that was refused. The computer lists it for a day, or until the person dismisses it. */
data class RefusedChange(
    /** The id under which it was sent, for [Did.Dismiss]. Without one it can't be dismissed. */
    val sendId: String?,
    /** What the person wanted: [Deed.Invite] or [Deed.Leave]. */
    val deed: Deed,
    /** Whom it was about. */
    val whom: Named?,
    /** Why not. */
    val why: Refusal,
)

/** What the person does with a room. */
enum class Deed {
    /** Somebody is invited. */
    Invite,

    /** Somebody is removed. */
    Remove,

    /** The person leaves. */
    Leave,

    /** The room ends for everybody. */
    End,
}

/** What has become of a tap. */
data class Note(
    /** What the person wanted. */
    val deed: Deed,
    /** Whom it was about. */
    val whom: Named?,
    /** How it went. */
    val how: How,
)

/** How a tap went. */
sealed interface How {
    /** It's done. In a [meeting][RoomKind.Meeting] somebody was invited, and in any other room added. */
    data object Done : How

    /** It was so already: they are a member, they aren't in it any more, or the room has ended. */
    data object Already : How

    /** It wasn't done. */
    data class Refused(val why: Refusal) : How

    /** Nobody knows it yet. It goes as soon as the room has said how it stands, whichever way that is. */
    data object NotKnown : How
}

/** The repair of a room. */
data class Repair(
    /** "Repair", beside the line that the room has stopped syncing. */
    val act: Act,
    /**
     * Its computer is copying the room again, as far as anybody knows. The room can be gone from the list meanwhile,
     * and its page stays as it is. After two minutes with the fault, "Repair" is there again instead.
     */
    val isRebuilding: Boolean,
    /** What has become of the last tap. */
    val ended: RepairEnd?,
)

/** What has become of a repair. */
sealed interface RepairEnd {
    /** The room lives only on its computer now, for good. */
    data object KeptLocal : RepairEnd

    /** The room doesn't need one. */
    data object NotNeeded : RepairEnd

    /** One is running already. */
    data object AlreadyRunning : RepairEnd

    /** It wasn't done. */
    data class Refused(val why: Refusal) : RepairEnd

    /** Nobody knows it yet, as with [How.NotKnown]. **Nothing went out a second time.** */
    data object NotKnown : RepairEnd
}
