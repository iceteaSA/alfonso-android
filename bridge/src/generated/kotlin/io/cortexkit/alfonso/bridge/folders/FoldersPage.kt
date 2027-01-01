// Made by rust/phone-mirror from alfonso-rules/crates/phone-folders/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.folders

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.PathStep

/** The page "Projects and workspaces" of one computer. */
data class Page(
    /** The computer. */
    val computer: ComputerKey,
    /** The folders of its workspaces, in the order of the computer. A workspace without a folder has no row. */
    val workspaces: List<Row>,
    /** The folders of its projects. One with several folders has a row for each. */
    val projects: List<Row>,
    /**
     * The computer has said that there are none. Without a list this is `false`, too: an empty page isn't an answer.
     */
    val nothing: Boolean,
    /** The list is being read. */
    val isReading: Boolean,
    /** Why the page can't be trusted to be the newest, if so. Rows that are there are from the last list. */
    val trouble: Trouble?,
    /** So many entries of the list can't be shown at all. */
    val unreadable: Long,
    /**
     * What the person has approved and what has no row any more that could say how it stands: the folder was changed or
     * removed.
     */
    val tapped: List<Tapped>,
    /**
     * The person has tapped a row that had just become another one, so there is no sheet. "The folder changed. Check it
     * again."
     */
    val wasChanged: Boolean,
    /** The question before an approval. */
    val sheet: Sheet?,
)

/** Why there is no new list. */
enum class Trouble {
    /** There's no session with the computer. The list is read by itself as soon as there is one. */
    Away,

    /** The computer is too old for this page. */
    NotOffered,

    /** It hasn't answered in time. */
    NoAnswer,

    /** It has refused to say it. */
    Refused,

    /** Its answer isn't a list of folders. */
    Unreadable,
}

/** Whose folder it is. */
enum class Kind {
    /** The folder of a workspace. */
    Workspace,

    /** A folder of a project. */
    Project,
}

/**
 * What a row is known by: the folder together with the number of its registration. So a folder that was replaced, moved
 * or registered anew has another key, and a tap that was meant for the old one finds nothing.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class RowKey internal constructor(val text: String) {
    override fun toString() = "RowKey(..)"
}

/** One folder. */
data class Row(
    /** For `Event::Press`. */
    val key: RowKey,
    /** The name of its workspace or project. Empty if it has none, and then the path stands alone. */
    val name: List<Part>,
    /** The whole path. */
    val path: List<PathStep>,
    /** How it stands. */
    val state: State,
    /** What became of the last tap on it. */
    val why: Why?,
)

/** How a folder stands. */
sealed interface State {
    /** "Approved". The computer's own list says so, and nothing else ever leads here. */
    data object Approved : State

    /** "Approve…" */
    data object ToApprove : State

    /** The person has approved it, and the computer hasn't answered: it asks for the person on this phone. */
    data object Waiting : State

    /** The computer has answered, and its list is being read for how the folder stands. */
    data object Reading : State

    /** It isn't approved, and nothing can be tapped now. */
    data class NotNow(val notNow: io.cortexkit.alfonso.bridge.folders.NotNow) : State

    /**
     * "Can't verify this folder." The computer doesn't know the folder for certain any more, its path can't be told
     * from another one by reading it, or its entry isn't clear.
     */
    data object CannotVerify : State
}

/** Why an approval can't be given now. */
enum class NotNow {
    /** There's no session with the computer. */
    Away,

    /** The computer is too old for it. */
    NotOffered,

    /** Nobody knows what became of the last approval, and the list couldn't be read since. */
    NotRead,
}

/** What became of an approval that isn't in the list. */
enum class Why {
    /** "The folder changed. Check it again." */
    Changed,

    /** The person has declined the check on this phone, or its time ran out. */
    Declined,

    /** The computer couldn't ask for the check, for example because another one is open. */
    NoCheck,

    /** The computer has refused it for another reason. */
    Refused,

    /** Surely nothing has reached the computer. */
    NotSent,

    /** Nobody knows whether it has arrived. The list doesn't say that the folder is approved. */
    NotConfirmed,
}

/** A folder that was approved on this page and that the list doesn't have any more as it was. */
data class Tapped(
    /** Whose folder it was. */
    val kind: Kind,
    /** As in [Row.name]. */
    val name: List<Part>,
    /** The path, as it was on the sheet. */
    val path: List<PathStep>,
    /** How far it is. */
    val state: TappedState,
)

/** How far an approval is whose folder isn't in the list. */
sealed interface TappedState {
    /** The computer hasn't answered. */
    data object Waiting : TappedState

    /** The computer has answered, or nobody knows, and the list hasn't been read since. */
    data object Reading : TappedState

    /** It has ended. */
    data class Ended(val why: Why) : TappedState
}

/** Which sheet a yes is for. A sheet whose words change becomes another one. */
@JvmInline
value class SheetId internal constructor(val number: Long)

/** The question before an approval. The screen puts the name of the computer beside it. */
data class Sheet(
    /** For `Event::Approve`. */
    val id: SheetId,
    /** Whose folder it is. */
    val kind: Kind,
    /** As in [Row.name]. */
    val name: List<Part>,
    /** The whole path. */
    val path: List<PathStep>,
    /** Whether it can be approved. */
    val state: SheetState,
)

/** Whether the folder on the sheet can be approved. */
enum class SheetState {
    /** The list is being read once more, because only what was read after the tap can be approved. "Checking…" */
    Reading,

    /** It can. */
    Ready,

    /** That reading has brought nothing. It can be approved as soon as a later one has the folder. */
    NotRead,

    /** There's no session with the computer. It can be approved again as soon as there is one. */
    Away,

    /** The computer doesn't offer it any more. */
    NotOffered,

    /** "The folder changed. Check it again." This sheet can only be closed. */
    Changed,

    /** "Can't verify this folder." This sheet can only be closed. */
    CannotVerify,
}
