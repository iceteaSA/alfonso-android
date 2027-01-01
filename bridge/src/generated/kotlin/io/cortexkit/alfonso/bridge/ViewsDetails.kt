// Made by rust/phone-mirror from rust/phone-views/src/details.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.details.Card
import io.cortexkit.alfonso.bridge.details.ClosedAsk
import io.cortexkit.alfonso.bridge.details.Event
import io.cortexkit.alfonso.bridge.details.First
import io.cortexkit.alfonso.bridge.details.KindChoice
import io.cortexkit.alfonso.bridge.details.Tab
import io.cortexkit.alfonso.bridge.details.WorkKey
import io.cortexkit.alfonso.bridge.details.WorkRow

/** What is new on the page of a Fonso's history. Three lists are finished, and the screen shows one of them. */
data class DetailsNews(
    /**
     * The work that the Fonso has given to others: what runs, what waits to start, what is paused, then everything
     * else.
     */
    val work: ListChange<WorkLine>,
    /** The open questions, and what else waits for the person at this Fonso, in the order of the bell. */
    val open: ListChange<NeedsRow>,
    /** The closed questions, the one that was closed last first. */
    val closed: ListChange<ClosedLine>,
    /** What has happened on the board, the last first. */
    val timeline: ListChange<EventLine>,
    /** What stands beside them. */
    val facts: DetailsFacts,
)

/** One piece of work in the list. */
data class WorkLine(
    /** Under which heading it stands. */
    val part: WorkPart,
    /** The work. */
    val row: WorkRow,
) : Keyed {
    override val key: WorkKey get() = row.key
}

/** The headings above the work, from top to bottom. */
enum class WorkPart {
    /** It's open, and nobody has paused it. */
    Running,

    /** It is waiting to start. */
    Waiting,

    /** Somebody has paused it. */
    Paused,

    /** Everything else, by [day][WorkRow.day]. */
    Other,
}

/** One closed question in the list. */
data class ClosedLine(val ask: ClosedAsk) : Keyed {
    override val key: QuestionId get() = ask.id
}

/** One event in the list. */
data class EventLine(val event: Event) : Keyed {
    override val key: String get() = event.id
}

/** What stands beside the lists. */
data class DetailsFacts(
    /**
     * The row of the home page, for the head of this one. `null` when no computer names this Fonso, or no names were
     * read yet.
     */
    val row: HomeRow?,
    /** Beside the work. */
    val work: WorkFacts,
    /** Beside the closed questions. */
    val closed: ListFacts,
    /** Beside the events. */
    val timeline: ListFacts,
    /** Whether this Fonso's computer offers the Shells list. `null` until its current session says. */
    val shellsOffered: Boolean?,
    /**
     * The time of day at which everything here was surely so. `null` when it's so now, up to a minute, and when nothing
     * was read yet.
     */
    val asOf: Long?,
    /** The computer that has the Fonso, while it doesn't answer. */
    val silent: ComputerName?,
    /** Why nothing newer comes. */
    val trouble: BoardTrouble?,
    /** The work whose card is open. `null` when none is, and when that one isn't here any more. */
    val card: Card?,
)

/** What stands beside the list of the work. The fields are those of `phone_details::WorkPage`. */
data class WorkFacts(
    val list: ListFacts,
    val kinds: List<KindChoice>,
    val chosen: io.cortexkit.alfonso.bridge.details.WorkKind?,
    val active: Long?,
    val runningCount: Long?,
    val pausedCount: Long?,
    val waitingCount: Long?,
)

/** How a list stands. */
data class ListFacts(
    /** How its newest page stands. Before that was read, an empty list doesn't say that there is nothing. */
    val first: First,
    /** Whether there is more below. */
    val older: io.cortexkit.alfonso.bridge.details.Older,
    /** How many rows the computer sent that this version of the app can't read. */
    val unreadable: Long,
)

/** What the person does on the page of a history. */
sealed interface OnDetails {
    /** They pull the page down. Only the caller can have it read anew, so nothing is done about it here. */
    data object ReadAnew : OnDetails

    /** "Show older …": the next page of this list. */
    data class Older(val tab: Tab) : OnDetails

    /** Show only this kind of work, or all with `null`. */
    data class Choose(val kind: io.cortexkit.alfonso.bridge.details.WorkKind?) : OnDetails

    /** Open the card of this work, or close it with `null`. */
    data class Card(val work: WorkKey?) : OnDetails

    /**
     * Open the card of the work with this id. It's for whoever comes from the page of a call, which knows nothing more
     * of the work. The card opens as soon as the work is there, unless the person opens another one before.
     */
    data class Work(val id: String) : OnDetails
}
