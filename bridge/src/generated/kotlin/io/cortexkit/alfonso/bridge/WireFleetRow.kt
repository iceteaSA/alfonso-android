// Made by rust/phone-mirror from rust/phone-wire/src/fleet_row.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Whether a Fonso is at work, as its computer last saw it. */
sealed interface Activity {
    /** It is in a turn. */
    data object Busy : Activity

    /** It isn't in a turn. */
    data object Idle : Activity

    /** The computer can't tell: no session runs, or it has seen no turn since it started. */
    data object Unknown : Activity

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : Activity
}

/** A part of the row that a computer reads as one, and can fail to read. */
sealed interface RowGroup {
    /** [FleetRow.board] and [FleetRow.latestActivityMs]. */
    data object Board : RowGroup

    /** [FleetRow.pendingAskCount] and [FleetRow.latestActivityMs]. */
    data object Asks : RowGroup

    /** [FleetRow.work]. */
    data object Work : RowGroup

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : RowGroup
}

/** Who holds a Fonso back, or its notices. */
sealed interface HoldLayer {
    /** The person turned on Do not disturb for all Fonsos. */
    data object UserFleet : HoldLayer

    /** The person turned on Do not disturb for this Fonso. */
    data object UserAgent : HoldLayer

    /** The Fonso turned it on itself. */
    data object AgentSelf : HoldLayer

    /** Nothing is delivered to the Fonso at all; [Hold.heldBy] says why. */
    data object MoveHold : HoldLayer

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : HoldLayer
}

/** Why nothing is delivered to a Fonso. */
sealed interface HoldHolder {
    /** The person put it to sleep. */
    data object Person : HoldHolder

    /** Its computer restarts something it needs. */
    data object Restart : HoldHolder

    /** It is moving. */
    data object Move : HoldHolder

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : HoldHolder
}

/** Why a computer let go of a Fonso's session. */
sealed interface ReleaseReason {
    /** Another computer holds the Fonso. */
    data object HeldElsewhere : ReleaseReason

    /** It moved away. */
    data object Moved : ReleaseReason

    /** It was deleted. */
    data object Deleted : ReleaseReason

    /** It was merged into another Fonso. */
    data object Merged : ReleaseReason

    /** The computer lost the record that the session was its own. */
    data object RegistrationLost : ReleaseReason

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : ReleaseReason
}

/** How a move of a Fonso from one harness to another stands. */
sealed interface SwitchState {
    /** Under way. */
    data object Running : SwitchState

    /** Finished. */
    data object Done : SwitchState

    /** Stopped before anything moved; the Fonso carries on as before. */
    data object Aborted : SwitchState

    /** Too far to go back and unable to go on; the Fonso stays paused. */
    data object Stuck : SwitchState

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : SwitchState
}

/** The place a Fonso has in its workspace. */
sealed interface Seat {
    /** It leads the workspace. */
    data object WorkspaceHead : Seat

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : Seat
}

/** When a waiting plan is taken over by itself. */
sealed interface PlanApplies {
    /** When the runner next builds its prompt cache anew. */
    data object Rebuild : PlanApplies

    /** With the next run. */
    data object NextRun : PlanApplies

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : PlanApplies
}

/** When a waiting plan is taken over, more exactly than [PlanApplies]. Where both are given, this one counts. */
sealed interface ApplyMode {
    /** Whenever it costs nothing. */
    data object FreePoints : ApplyMode

    /** When the runner next shortens its context. */
    data object NextView : ApplyMode

    /** With the next run. */
    data object NextRun : ApplyMode

    /** It has been asked for and is taken with the next run. */
    data object Now : ApplyMode

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : ApplyMode
}

/**
 * What a Fonso is doing, as the computer that was asked sees it.
 *
 * `null` in a field means that the computer didn't say. For a count this is never zero: a computer leaves a count out
 * when it can't tell.
 */
data class FleetRow(
    /** The Fonso. */
    val agentId: String,
    /** The project it works in. */
    val project: Project?,
    /** The session it lives in on this computer. `null` if none runs here. */
    val residence: Session?,
    /** The computer's record that it let go of the Fonso's session. */
    val releasedHere: ReleasedHere?,
    /** Its board: the status line it wrote and its lanes. */
    val board: Board?,
    /** The newest of its questions to the person and its board's last change, in Unix milliseconds. */
    val latestActivityMs: Long?,
    /** How many of its questions wait for the person. `null` if the computer can't tell. */
    val pendingAskCount: Long?,
    /** How many of its notices the person hasn't read. `null` if the computer doesn't count them. */
    val unreadNoticeCount: Long?,
    /** Whether it is at work. */
    val activity: Activity,
    /** When that last changed, in Unix milliseconds. */
    val activityAtMs: Long?,
    /** The work it has given to others that runs now. */
    val work: RunningWork?,
    /**
     * The parts the computer couldn't read this time. Their fields hold the last value it could read, if this list was
     * held before, and are `null` otherwise.
     */
    val unavailableGroups: List<RowGroup>,
    /** The holds in force. Empty if there are none. */
    val holds: List<Hold>,
    /** Its open move to another harness. */
    val switch: HarnessSwitch?,
    /** The Fonso that hired it into its project. */
    val supervisorAgentId: String?,
    /** The head of its workspace that it reports to. */
    val reportsTo: ReportLink?,
    /** The Fonsos that report to it. `null` if the computer didn't look, which isn't the same as nobody. */
    val reports: List<ReportLink>?,
    /** Its place in its workspace. */
    val seat: Seat?,
    /** The workspace it has that place in. */
    val workspace: Workspace?,
    /** A newer plan that waits until its runner takes it. */
    val plan: WaitingPlan?,
    /** Why it takes no turns, although it should. `null` as soon as it does again. */
    val held: Held?,
    /** The last turn of its chat on this computer ended in an error. `null` as soon as one ends well. */
    val lastTurnFailed: LastTurnFailed?,
    /**
     * Members that were there and can't be read, by their name on the wire; their fields above are `null`. Only members
     * a row can do without are treated so. `board.lanes` means that one lane or more is missing in [Board.lanes].
     */
    val leftOut: List<String>,
)

/** Whether a Fonso that takes no turns waits, or couldn't begin. */
sealed interface HeldState {
    /** It waits for something and goes on by itself. [HeldState.Other] counts as this, too. */
    data object Waiting : HeldState

    /** Its chat couldn't start. Its computer tries it again. */
    data object Failed : HeldState

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : HeldState
}

/** Why a Fonso takes no turns. */
data class Held(
    /** Whether it waits or couldn't begin. */
    val state: HeldState,
    /**
     * The computer's word for the reason, such as `waiting_for_permission`. Empty where it has none: the sentence says
     * enough.
     */
    val code: String,
    /** A finished sentence for the person. */
    val text: String,
    /** The approval for which it waits, as long as that is open. */
    val cardId: String?,
    /** Only `fonso_admission_wait` distinguishes a restored chat from a first start with the same status code. */
    val admissionReason: String?,
)

/** How the last turn of a Fonso's chat failed. One that waits, was stopped or was cancelled doesn't count. */
data class LastTurnFailed(
    /** When, in Unix milliseconds. The next failure has another moment. */
    val atMs: Long,
    /** How many have failed one after another. */
    val inARow: Long,
    /** The word for the reason, by whoever provides the model. */
    val code: String?,
    /** Their sentence. It isn't written for the person, so it stands only in the chat and never on the home page. */
    val message: String?,
)

/** The project a Fonso works in. */
data class Project(
    /** The project's id. */
    val id: String,
    /** Its name, if the computer knows one. */
    val name: String?,
    /**
     * The folder it works in on that computer, as a whole path. If the computer doesn't say which one of the project's
     * folders it is, the first of them. `null` if it names none.
     */
    val folder: String?,
    /** The repository it pushes to, if it has one. */
    val repository: Repository?,
)

/** A code repository. */
data class Repository(
    /** Such as `github.com`. */
    val host: String,
    /** The account or organization. */
    val owner: String,
    /** The repository's name. */
    val name: String,
)

/** The session a Fonso lives in. */
data class Session(
    /** The program the session runs in, as the computer calls it. */
    val harness: String,
    /**
     * The computer's word for the session's state, such as `active`. It says nothing about holds; those are in
     * [FleetRow.holds].
     */
    val state: String,
    /** The session's id, if the computer knows it. */
    val session: String?,
)

/** The computer's record that it let go of a Fonso's session. */
data class ReleasedHere(
    /** When the computer let go, in Unix milliseconds. The session may have ended at another time. */
    val atMs: Long,
    /** The computer saw the session end. */
    val endConfirmed: Boolean,
    /** Why it let go. */
    val reason: ReleaseReason,
    /** The box id of the computer that holds the Fonso instead, if the record names it. */
    val holderBox: String?,
)

/** A Fonso's board, summed up. */
data class Board(
    /** The status line it wrote. */
    val statusText: String?,
    /** Its own word for its state. Fonsos choose it freely. */
    val statusState: String?,
    /** When the board last changed, in Unix milliseconds. */
    val updatedAtMs: Long?,
    /**
     * Its lanes in the order of the board, at most 20. `null` if the computer sends none, which isn't the same as a
     * board without lanes.
     */
    val lanes: List<LaneSummary>?,
    /** The board has more lanes than these. */
    val truncated: Boolean,
)

/** One lane of a board, with the number of its items in each state. */
data class LaneSummary(
    /** The lane's id. */
    val laneId: String,
    /** Its title. */
    val title: String,
    /** Items not begun. */
    val pending: Long,
    /** Items in work. */
    val active: Long,
    /** Items that wait for something. */
    val blocked: Long,
    /** Finished items. */
    val done: Long,
    /** Those among the blocked that wait for the person. */
    val onUser: Long,
)

/** The work a Fonso has given to others that runs now, counted by its kind. */
data class RunningWork(
    /** Workers that edit. */
    val masons: Long,
    /** Workers that look things up. */
    val sidekicks: Long,
    /** Questions to other models. */
    val consults: Long,
    /** Work in several rounds. */
    val campaigns: Long,
)

/** One hold on a Fonso. */
data class Hold(
    /** Who set it, and what it holds back. */
    val layer: HoldLayer,
    /** When it ends, in Unix milliseconds. `null` if it stays until somebody ends it. */
    val untilMs: Long?,
    /**
     * Who keeps a [HoldLayer.MoveHold] in force. It lasts as long as any of them is left. Empty for the other layers.
     */
    val heldBy: List<HoldClaim>,
)

/** One of those that keep a hold in force. */
data class HoldClaim(
    /** Who it is. */
    val claim: HoldHolder,
    /** When this one ends, in Unix milliseconds. `null` if it has no end. */
    val untilMs: Long?,
)

/** An open move of a Fonso to another harness. */
data class HarnessSwitch(
    /** The move's id. */
    val switchId: String,
    /** How it stands. */
    val state: SwitchState,
    /** The harness it goes to, as the computer calls it. */
    val toHarness: String,
)

/** A Fonso that another one reports to, or that reports to it. */
data class ReportLink(
    /** The Fonso. */
    val agentId: String,
    /** Its name when the row was made. */
    val name: String,
)

/** A workspace. */
data class Workspace(
    /** The workspace's id. */
    val id: String,
    /** Its name, if the computer knows it. */
    val name: String?,
)

/** A newer plan (a Fonso's instructions, tools and model) that waits until its runner takes it. */
data class WaitingPlan(
    /** How many versions the runner is behind. It isn't the number of differences. */
    val pending: Long,
    /** The version that waits. */
    val pendingGeneration: Long?,
    /** When it is taken over, exactly. */
    val applyMode: ApplyMode?,
    /** When it is taken over by itself. */
    val applies: PlanApplies?,
    /** Since when it waits, in Unix milliseconds. */
    val sinceMs: Long?,
    /** Whether the model changes with it. */
    val modelChange: Boolean?,
    /** Whether the model sees nothing of what changes. */
    val internalOnly: Boolean?,
)
