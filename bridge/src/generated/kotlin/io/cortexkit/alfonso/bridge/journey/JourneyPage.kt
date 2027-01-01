// Made by rust/phone-mirror from rust/phone-journey/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.journey

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Older

/** What stands in "Setup" about a move to another computer. */
data class Page(
    /** Whose page it is. */
    val fonso: FonsoId,
    /** The row "Move to another computer…". `null` when it isn't there. */
    val row: Row?,
    /**
     * How the last start stands, until a move has begun. A refusal stays until the page is left or the person starts
     * again. When the sheet is closed, it stands at the row.
     */
    val start: Start?,
    /** Why the last stop has come to nothing. It stays as a refusal of a start does. */
    val stop: StopFailed?,
    /** The sheet, while it's open. It closes by itself when a move has begun. */
    val sheet: Sheet?,
    /** The move that runs, or how the one has ended that the person has seen running. */
    val card: Card?,
)

/** The row "Move to another computer…". */
data class Row(
    /** It opens the sheet. Otherwise the Fonso's computer doesn't answer, and the row rests. */
    val canOpen: Boolean,
)

/** A start and what has become of it. */
data class Start(
    /** The computer that the Fonso lives on and that was asked. */
    val from: ComputerName?,
    /** Where it was to go. `null` for a computer with no name. */
    val to: ComputerName?,
    /** How it stands. */
    val state: StartState,
)

/** How a start stands. */
sealed interface StartState {
    /** It's on its way, or the computer is asking the person whether it's them. The button turns. */
    data object Underway : StartState

    /**
     * Its answer was lost, and the computer is asked what has become of it. The button turns, too. It can take minutes,
     * because the computer may still be asking the person.
     */
    data object InDoubt : StartState

    /** "The move didn't start. Try again." */
    data object DidntStart : StartState

    /** It couldn't be written down on this phone, so it never left. */
    data class NotStored(
        /** The storage is full. */
        val isFull: Boolean,
    ) : StartState

    /** The computer has refused it. */
    data class Refused(val why: Refusal) : StartState
}

/** Why a computer doesn't start a move. */
sealed interface Refusal {
    /** `agent_busy`: the Fonso isn't idle. */
    data class Busy(val busy: io.cortexkit.alfonso.bridge.journey.Busy) : Refusal

    /** `not_holder`, `claim_integrity_failed`: it doesn't live on that computer any more. */
    data object MovedAway : Refusal

    /** `unknown_member`: the target isn't one of the person's computers any more. */
    data object TargetIsGone : Refusal

    /** `move_in_progress`: it's moving already. The page looks for that move. */
    data object MovesAlready : Refusal

    /**
     * `move_in_progress` with `late_import`: its last move has brought it to that computer, and this service there is
     * still taking in the data that it keeps for the Fonso. Nothing can be followed, and a few minutes later it can
     * move on. `null` when the service isn't named.
     */
    data class StillArrives(val service: String?) : Refusal

    /** `move_cap`: four others are moving there. */
    data object TooManyMoves : Refusal

    /** `participant_unavailable`: a service isn't ready. `null` when it isn't named. */
    data class NotReady(val service: String?) : Refusal

    /** `receiver_format_unsupported`: the target can't read what this service keeps. */
    data class TargetCannotRead(val service: String?) : Refusal

    /** `project_not_checked_out`: the target has no folder for the project with this name. */
    data class NoProjectFolder(val name: String?) : Refusal

    /** `workspace_not_checked_out`: the same for a workspace. */
    data class NoWorkspaceFolder(val name: String?) : Refusal

    /** `live_ref_cap`: it has too many chats. */
    data object TooManyChats : Refusal

    /** `operator_declined`: the person has said no when they were asked whether it's them. */
    data object Declined : Refusal

    /** `operator_presence_unavailable`: they couldn't be asked. */
    data object CouldntAsk : Refusal

    /** `hub_not_ready`: the computers aren't connected to each other. */
    data object NotConnected : Refusal

    /** `identity_log_disabled`: sharing between them is off. */
    data object SharingIsOff : Refusal

    /** `unknown_agent`, `gone`: that computer doesn't have the Fonso. */
    data object NotThere : Refusal

    /** Another code. The computer's own sentence is for "Details". */
    data class Other(val message: String?) : Refusal
}

/** What keeps a Fonso busy. */
sealed interface Busy {
    /** Its chat is writing a reply. */
    data object Writing : Busy

    /** One of its chats is still open. */
    data object ChatIsOpen : Busy

    /** The computer can't tell whether its chats are idle. */
    data object CannotTell : Busy

    /** This service is still working for it. */
    data class With(val service: String) : Busy

    /** Something is. */
    data object Something : Busy
}

/** The sheet "Move Juniper to another computer". */
data class Sheet(
    /** The computer that the Fonso would leave. */
    val from: ComputerName?,
    /** The computers. */
    val list: List,
    /** The chosen one. `null` when there's none that can be chosen. */
    val picked: Picked?,
)

/** The computers that the Fonso could go to. */
sealed interface List {
    /** "Reading your computers…" */
    data object Reading : List

    /**
     * At least one. **Room for everything that [Target.costs] can say of any of them has to be there from the
     * beginning,** so that nothing moves when another one is chosen.
     */
    data class Are(val targets: kotlin.collections.List<Target>) : List

    /** There's no other computer. */
    data object NoOther : List

    /** It isn't confirmed yet where the Fonso lives. */
    data object NotConfirmed : List

    /** It couldn't be read. With "Try again", as the one above. */
    data object Failed : List
}

/** One computer in the sheet. */
data class Target(
    /** Its id among the computers. */
    val member: String,
    /** Its name. `null`: "A computer with no name". */
    val name: ComputerName?,
    /** What stands below the name. */
    val says: Says,
    /** What it costs the person to choose it. */
    val costs: Costs,
)

/** What stands below the name of a computer. */
sealed interface Says {
    /** "Paired · can take it", or "Not paired with this phone · can take it". */
    data class CanTake(
        /**
         * This phone is paired with it, and it accepts the phone. **`null` when nobody can say it,** because a paired
         * computer has never said by which id the others know it. Then neither word stands there.
         */
        val isPaired: Boolean?,
    ) : Says

    /** It can take it, and doesn't answer. It can be chosen all the same. */
    data class NotConnected(
        /** When it was last heard from, in Unix milliseconds. */
        val lastAnswer: Long?,
    ) : Says

    /** It can't read what Magic Context keeps. This one and all below it are grey and can't be chosen. */
    data object CannotReadMemory : Says

    /** It can't read what this service keeps. */
    data class CannotRead(val service: String) : Says

    /** It doesn't run this service. */
    data class DoesntRun(val service: String) : Says

    /** It hasn't told what it can read, or it can't take it for another reason. */
    data object CannotTakeIt : Says
}

/** What a move to a computer costs the person. Each stands in amber above the button. */
data class Costs(
    /** It isn't connected, and until it is, the Fonso can't answer. */
    val isNotConnected: Boolean,
    /** After the move the Fonso can't be reached from this phone. */
    val outOfReach: OutOfReach?,
    /** It doesn't run these services, and what they keep waits there until it does. */
    val waitsFor: kotlin.collections.List<String>,
)

/** Why this phone can't reach a Fonso on a computer. */
sealed interface OutOfReach {
    /** It isn't paired with it, or the computer doesn't accept this phone any more. */
    data object NotPaired : OutOfReach

    /**
     * It may not be paired with it: a paired computer has never said by which id the others know it, and it could be
     * this one.
     */
    data object MaybeNotPaired : OutOfReach

    /** The two can't talk to each other until this one is updated. */
    data class TooOld(val older: Older) : OutOfReach
}

/** The chosen computer. */
data class Picked(
    /** Which one. */
    val member: String,
    /** Goes back with the tap on the button. It stands for this computer and what is said about it on the screen. */
    val stamp: Stamp,
    /** The button works. It doesn't while a start is on its way, or while the computer of the Fonso can't be asked. */
    val canStart: Boolean,
)

/** The card of a move. */
data class Card(
    /** What the computers call it. "Stop the move" names it. */
    val cut: String,
    /** The computer that the Fonso leaves. */
    val from: ComputerName?,
    /** The one that it goes to. */
    val to: ComputerName?,
    /** How it stands. */
    val state: CardState,
)

/** How a move stands. */
sealed interface CardState {
    /** "Moving to home-pc". */
    data class Moves(
        /** The five steps in their order. Empty as long as the computer that the Fonso leaves can't be asked. */
        val steps: kotlin.collections.List<Step>,
        /** It's stuck and waits for a repair. */
        val stuck: Stuck?,
        /** What stands below the steps. */
        val stop: Stop,
    ) : CardState

    /** The person has stopped it, and that is stuck. Only the computer itself can try it again. */
    data class StopIsStuck(
        /** The service that wouldn't undo its part. */
        val service: String?,
    ) : CardState

    /** The Fonso lives on the other computer now. */
    data class Moved(
        /**
         * This phone is paired with that computer, and it accepts the phone. When it isn't, the Fonso can't be reached
         * from here any more, and only "Add a computer" helps. It changes as soon as the computer is paired, also while
         * the card stands there. **`null` when nobody can say it,** as in [Says.CanTake].
         */
        val isPaired: Boolean?,
        /** What didn't come along, added up by service and reason. */
        val losses: kotlin.collections.List<Loss>,
        /** The computer's own words for whoever runs the services. For "Details" only. */
        val warnings: kotlin.collections.List<String>,
    ) : CardState

    /** The move has stopped, and the Fonso stays where it was. */
    data class Stopped(
        /** Why. */
        val why: WhyStopped,
        /** The computer's own words. For "Details" only. */
        val details: String?,
    ) : CardState
}

/** One line of the card. */
data class Step(
    /** What it says. */
    val what: StepIs,
    /** Its mark. */
    val mark: Mark,
    /** What stands below it. */
    val note: StepNote?,
)

/** The five lines. */
enum class StepIs {
    /** Pausing the Fonso and gathering what moves. */
    Gathers,

    /** Sealing it for the trip. */
    Seals,

    /** Waiting for the other computer to take it. */
    Waits,

    /** Handing the Fonso over. */
    HandsOver,

    /** Clearing the copy on the old computer. */
    Clears,
}

/** How far a line is. */
enum class Mark {
    /**
     * Nothing is known about it: it hasn't begun, the app doesn't know the step, or nobody can say at this moment how
     * far the move is.
     */
    None,

    /** It's done. */
    Done,

    /** It's under way. */
    Runs,

    /** It waits for something, and the note says for what. */
    Waits,

    /** "Didn't finish". */
    Failed,
}

/** Why a step waits. */
sealed interface StepNote {
    /** The other computer isn't connected. The line is "Waiting for home-pc" then. */
    data object NotConnected : StepNote

    /** This service gets ready. */
    data class GetsReady(val service: String) : StepNote

    /** It waits for this service. */
    data class WaitsFor(val service: String) : StepNote

    /** The other computer can't be reached. */
    data object CannotReachIt : StepNote

    /** It waits. */
    data object Waits : StepNote
}

/** Why a move is stuck. */
sealed interface Stuck {
    /** This service on the other computer couldn't take the Fonso over. */
    data class CouldntTakeOver(val service: String) : Stuck

    /** This service has answered in a way it shouldn't. */
    data class BrokeItsWord(val service: String) : Stuck

    /** Nobody says which service it was. */
    data object WaitsForRepair : Stuck
}

/** What stands below the steps. */
enum class Stop {
    /** Nothing. **Also when nobody knows at the moment where the Fonso is.** */
    Nothing,

    /** "Stop the move". */
    Offered,

    /** "Stopping the move…" */
    Underway,

    /** It can't be stopped any more. */
    TooLate,
}

/** Why a stop has come to nothing. */
data class StopFailed(
    /** The computer that was asked. */
    val from: ComputerName?,
    /** Why. */
    val why: StopRefusal,
)

/** Why a computer doesn't stop a move. */
enum class StopRefusal {
    /** `operator_declined`: the person has said no when they were asked whether it's them. */
    Declined,

    /** `operator_presence_unavailable`: they couldn't be asked. */
    CouldntAsk,

    /** `unknown_move`: the computer has no such move any more. */
    NoSuchMove,

    /** Another code, or it surely never arrived. */
    Failed,
}

/** Something that didn't come along. */
data class Loss(
    /** The service that keeps it. */
    val service: String,
    /** What has happened. */
    val what: Lost,
)

/** What has happened to a part of a Fonso. */
sealed interface Lost {
    /** The new computer doesn't run the service, so its part stayed on the old one. */
    data object StayedBehind : Lost

    /** The service there couldn't carry this many things. */
    data class NotCarried(val count: Long) : Lost
}

/** Why a move has stopped. */
sealed interface WhyStopped {
    /** The person has stopped it, on this device or another one. */
    data object ByPerson : WhyStopped

    /** It couldn't finish. */
    data object CouldntFinish : WhyStopped

    /** A service has refused it. */
    data class ByService(val service: String, val said: ServiceSaid) : WhyStopped
}

/** Why a service has refused a move. */
enum class ServiceSaid {
    /**
     * The receiving computer has data for the Fonso that the arriving copy lacks. Neither copy is known to be newer.
     */
    HasOtherData,

    /** It couldn't verify the data there. */
    CouldntVerify,

    /** It couldn't prepare the data for the move. */
    CouldntPrepare,

    /** Another reason. */
    Refused,
}
