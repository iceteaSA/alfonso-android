package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.features.NoticesPage
import io.cortexkit.alfonso.bridge.notices.Page
import io.cortexkit.alfonso.bridge.notices.Row
import kotlinx.coroutines.delay

/**
 * The bell as it may be shown now. Rows come, go and change places by themselves while somebody reaches for one of them, and a tap would then
 * open what stands there since a moment and not what they saw.
 */
internal class Steady {
    var bell: Bell? = null
        private set

    /** From this row on, everything stands somewhere else than half a second ago. */
    private var movedFrom = NOTHING

    /** The same for the notices on their own tab, and for the unread ones below everything else. */
    private var noticesFrom = NOTHING
    private var unreadFrom = NOTHING
    var changes = 0
        private set

    /** While a finger is on the list, a row shows what is new in it, and all rows stay where they are. */
    fun shows(new: Bell?, isTouched: Boolean) {
        val old = bell
        if (old === new) return
        if (old != null && new != null && isTouched) {
            val now = new.rows.associateBy { it.key }
            bell = old.copy(rows = old.rows.map { now[it.key] ?: it }, notices = old.notices?.let { held(it, new.notices) })
            return
        }
        bell = new
        if (old == null || new == null) return
        val from = moves(old, new).let { if (it < new.rows.size) it else NOTHING }
        // The cards of the account stand above the notices, too.
        val notices = if (from == ABOVE) ABOVE else noticesMove(old.notices?.its, new.notices?.its)
        val unread = if (from == NOTHING && old.rows.size == new.rows.size) firstOther(old.notices?.its?.firstUnread.orEmpty(), new.notices?.its?.firstUnread.orEmpty()) else ABOVE
        if (from == NOTHING && notices == NOTHING && unread == NOTHING) return
        movedFrom = minOf(movedFrom, from)
        noticesFrom = minOf(noticesFrom, notices)
        unreadFrom = minOf(unreadFrom, unread)
        changes++
    }

    fun takesTap(at: Int) = at < movedFrom
    fun takesNotice(at: Int) = at < noticesFrom
    fun takesUnread(at: Int) = at < unreadFrom

    fun rests() {
        movedFrom = NOTHING
        noticesFrom = NOTHING
        unreadFrom = NOTHING
    }

    companion object {
        private const val NOTHING = Int.MAX_VALUE

        /** What stands above the rows has changed, so everything has moved. */
        private const val ABOVE = -1

        /** The rows that are held in their places, each with what is new in it. */
        private fun held(old: NoticesPage, new: NoticesPage?): NoticesPage {
            val now = new?.its?.rows.orEmpty().associateBy { it.key }
            fun List<Row>.asNow() = map { now[it.key] ?: it }
            return old.copy(its = old.its.copy(rows = old.its.rows.asNow(), firstUnread = old.its.firstUnread.asNow()))
        }

        /** The first notice that isn't where it was. When one has opened or closed, or stands there with other words, nothing is where it was. */
        fun noticesMove(old: Page?, new: Page?): Int = when {
            old == new -> NOTHING
            old == null || new == null || old.open != new.open || old.told != new.told || old.unreadFrom != new.unreadFrom || old.muted != new.muted -> ABOVE
            else -> firstOther(old.rows, new.rows)
        }

        private fun firstOther(old: List<Row>, new: List<Row>): Int {
            for ((at, row) in new.withIndex()) {
                val before = old.getOrNull(at)
                if (before?.key != row.key) return at
                if (before != row) return at + 1
            }
            return NOTHING
        }

        /** The first row that isn't where it was. One that has other words now can be higher than before, so the next one has moved. */
        fun moves(old: Bell, new: Bell): Int {
            val isAboveSame = old.facts.silent.size == new.facts.silent.size && old.facts.unreadable.size == new.facts.unreadable.size &&
                old.facts.offline == new.facts.offline && old.account?.rows == new.account?.rows && old.account?.check == new.account?.check && old.deletion == new.deletion &&
                old.rows.filter { it.key is NeedsKey.Feature } == new.rows.filter { it.key is NeedsKey.Feature }
            if (!isAboveSame) return ABOVE
            for ((at, row) in new.rows.withIndex()) {
                val before = old.rows.getOrNull(at)
                if (before?.key != row.key) return at
                if (before != row) return at + 1
            }
            return new.rows.size
        }
    }
}

/** For so long a row that has moved takes no tap: as long as it takes to see that it's another one. */
private const val HALF_A_SECOND = 500L

@Composable
internal fun steadied(bell: Bell?, isTouched: Boolean): Steady {
    val steady = remember { Steady() }
    steady.shows(bell, isTouched)
    LaunchedEffect(steady.changes) {
        delay(HALF_A_SECOND)
        steady.rests()
    }
    return steady
}
