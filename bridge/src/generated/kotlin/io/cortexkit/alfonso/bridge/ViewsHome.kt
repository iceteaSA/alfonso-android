// Made by rust/phone-mirror from rust/phone-views/src/home.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.programs.Program

/**
 * One Fonso, with everything that the page shows of it while the dock moves.
 *
 * It holds nothing else, so that a row changes only when something on the page does. Texts are shared: copying a row is
 * cheap.
 */
data class HomeRow(
    /** The Fonso. */
    val fonso: FonsoId,
    /** Its name. `null` when no computer has one that this version of the app can read. */
    val name: String?,
    /** The short word beside its name. */
    val tag: String?,
    /** Its labels. */
    val labels: List<String>,
    /** What to call the project it works in. Never a whole path. */
    val project: String?,
    /** Its picture, in the size of the chosen Fonso in the dock, and its color. */
    val face: Face,
    /** How it looks. */
    val mood: Mood,
    /** How many questions and approvals wait at it, and how many of them it stands still for. */
    val badge: Badge,
    /** Whether it's asleep or not to be disturbed. */
    val quiet: Quiet?,
    /** Where it stands. */
    val standing: Standing,
    /** What it wrote about itself. */
    val speech: Speech,
    /** The lanes of its board. */
    val lanes: Lanes,
    /**
     * The computer it's on. `null` while only one is paired, because there is nothing to tell apart, and when the Fonso
     * isn't on a paired computer.
     */
    val computer: ComputerName?,
    /**
     * The key of the computer it's on, also while only one is paired: every command about the Fonso names it. `null`
     * when the Fonso isn't on a paired computer.
     */
    val on: ComputerKey?,
    /** Whether that computer answers. `null` when the Fonso isn't on a paired computer. */
    val reach: Reach?,
    /**
     * What its computer couldn't read for the moment. The row has the last values of these parts, if there were any.
     */
    val unreadableParts: List<RowPart>,
    /** The person has written to it, and the words haven't left the phone for sure. */
    val unsent: Unsent?,
) : Keyed {
    override val key: FonsoId get() = fonso
}

/** How the person's messages to a Fonso stand that its computer doesn't have. */
enum class Unsent {
    /** At least one waits or is on its way. It goes by itself. */
    Waits,

    /** At least one has stopped, and the person has to decide about it. */
    Stopped,
}

/** How a Fonso looks. */
enum class Mood {
    /**
     * It's in a turn right now. Only while its computer answers: that it was busy an hour ago, or before an update
     * began, is no news.
     */
    Working,

    /** Something waits for the person. */
    Waiting,

    /** Its last turn ended more than a day ago. */
    Sleepy,

    /** Nothing on its board is in work, and at least one thing waits for somebody else than the person. */
    Blocked,

    /** None of these. */
    Neutral,
}

/** The two ways of saying that a Fonso's turn is paused. */
data class PauseWords(
    /** The short line for a list. */
    val line: String,
    /** The sentence for the Fonso's page and the spoken label. */
    val sentence: String,
)

/** Where a Fonso stands. Of all that apply, it's the one that comes first here. */
sealed interface Standing {
    /** Its computer doesn't accept this phone any more. */
    data class Refused(
        /** When that has answered last. */
        val lastAnswer: Long?,
    ) : Standing

    /** Its computer and this app can't talk to each other until one of the two is updated. */
    data class TooOld(
        /** Which one needs the update. */
        val older: Older,
        /** When the computer has answered last. */
        val lastAnswer: Long?,
    ) : Standing

    /** Its computer doesn't answer. */
    data class NotAnswering(
        /** When it has answered last. The page shows how long ago that is from 90 seconds on. */
        val lastAnswer: Long?,
    ) : Standing

    /** The phone is just connecting to its computer. */
    data class Connecting(
        /** When that has answered last. */
        val lastAnswer: Long?,
    ) : Standing

    /** Its computer, or a service of it, is being updated and will be back within two minutes. */
    data object Updating : Standing

    /** It rests in an archive. Such a Fonso isn't in the dock, so no row of the home page has this. */
    data object Archived : Standing

    /** It's moving to another harness. */
    data class SwitchingTo(
        /** Which program that is. */
        val program: Program,
    ) : Standing

    /** Its move to another harness can't go on by itself. */
    data class SwitchStuck(
        /** Which program that is. */
        val program: Program,
    ) : Standing

    /** It's moving to another computer. */
    data class MovingTo(
        /** That computer, if its name is known. */
        val computer: ComputerName?,
        /** Everything is ready, and only that computer has to take it over. */
        val waiting: Boolean,
    ) : Standing

    /** It's on a computer that doesn't answer to this phone. */
    data class Elsewhere(
        /** The name that computer gave itself. */
        val name: String?,
        /** Whether it's certain that this phone isn't paired with it. */
        val notPaired: Boolean,
    ) : Standing

    /** Nobody can say where it is. */
    data object Unknown : Standing

    /** Its computer hasn't said since the start of the app what runs there. */
    data object NotReadYet : Standing

    /** Its computer has said it, and this version of the app can't read it. */
    data object Unreadable : Standing

    /** It has gone to another computer, and the phone doesn't know yet to which. */
    data class MovedAway(
        /** When its computer let go of it. */
        val at: Long,
    ) : Standing

    /** It doesn't run. */
    data class NotRunning(
        /** When it ended, if its computer saw that. */
        val endedAt: Long?,
    ) : Standing

    /** The chat cannot take messages after a restore or a change of computer. */
    data class Admission(
        /** Whether the computer is still trying to get the chat ready. */
        val temporary: Boolean,
    ) : Standing

    /** It should run and takes no turns. */
    data class Held(
        /** What it waits for. */
        val why: HeldBack,
        /** The computer's own sentence about it. It stands in the place of the Fonso's words. */
        val says: String?,
        /** The approval for which it waits, as long as that is open. A tap on the sentence opens it. */
        val card: ApprovalKey?,
    ) : Standing

    /** Its turn stands still until something outside changes. */
    data class Paused(
        /** The words for the line and the page. */
        val words: PauseWords,
    ) : Standing

    /** It works. */
    data object Working : Standing

    /** It can't go on, by its own word. Only when its computer can't tell whether it's in a turn. */
    data object Blocked : Standing

    /** Its last turn ended with an error that hasn't been seen in the chat. */
    data class Failed(
        /** When the computer saw the failure. */
        val at: Long,
    ) : Standing

    /** It isn't in a turn. */
    data class Idle(
        /** Since when, if its computer can tell. */
        val since: Long?,
    ) : Standing
}

/** What stands beside the rows of the home page. */
data class HomeFacts(
    /**
     * The Fonso in the middle of the dock. `null` while it has no row, because its computer's names weren't read yet.
     */
    val chosen: FonsoId?,
    /** Whether any names were read yet. While they weren't, an empty page doesn't mean that there is no Fonso. */
    val namesRead: Boolean,
    /** Whether this phone is paired with any computer. */
    val paired: Boolean,
    /** The phone itself has no network. Then it isn't the computers' fault that they don't answer. */
    val offline: Boolean,
    /** Whether the dock shows only some of the Fonsos. */
    val filter: DockFilter,
    /** Something in a room names the person, and they haven't read it. The menu has a dot at "Rooms" then. */
    val roomsNameYou: Boolean,
)
