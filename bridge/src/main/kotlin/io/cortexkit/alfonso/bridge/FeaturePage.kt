package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.Open

/**
 * The page of a feature, always whole. **What hasn't changed since the last page is the same object,** as far as it's one of the longer
 * lists or a part with such a list, so a screen can compare those with `===`.
 *
 * @property opening the number of the command that has opened it. It stays the same as long as the page is open, also when another core has
 *   opened it once more. A page with another one was opened by somebody else.
 * @property number goes back with each input, see [OnFeature.Input]. With a new core it's another one, so nothing that was tapped on an old
 *   page reaches a new one.
 * @property page the page. Null when it has ended without a last word.
 * @property isOver the page has ended by itself, and [page] is its last word. It takes no input any more and still has to be closed.
 */
class FeaturePage<out P : Any> internal constructor(made: Made, val opening: Long, val page: P?) : Page(made) {
    private val content = made.batch.content as Content.Feature
    val number: Long get() = content.number
    val isOver: Boolean get() = content.isOver
}

/**
 * A place to which the core leads, see [Core.leads]. Two of them are never equal, so that the same place can come twice.
 */
sealed interface Lead {
    /** The person has tapped something on the page of a feature, and it leads there. */
    class To internal constructor(val place: GoTo) : Lead

    /** This page wants to be opened now, over whatever is there, as if the person had opened it: with [OnFeature.Open]. */
    class Opens internal constructor(val page: Open) : Lead
}

/**
 * The pages of the features that are open, at most one of each. The core that opens them ends sometimes, and the next one has to open
 * them once more.
 *
 * It has no lock of its own. [Core] holds its lock during every call.
 */
internal class OpenFeatures {
    /** @property number what the core calls it now. */
    class One(val opening: Long, open: Open, var number: Long) {
        /** With what the next core opens it. */
        var open = open
            private set

        /** The page is this one now. */
        fun shows(page: io.cortexkit.alfonso.bridge.features.Page?) {
            if (page != null) open = open.asShown(page)
        }

        /** The input that says that the page is covered, for as long as it is. */
        var covered: Input? = null
            private set

        fun hears(input: Input) {
            open = open.after(input)
            input.coversItsPage?.let { isCovered -> covered = input.takeIf { isCovered } }
        }

        var isOver = false
    }

    private val all = ArrayList<One>()

    /** The one that lies uppermost, by its opening. */
    private var onTop: Long? = null
    var formsAreRestored = false
        private set

    /** The pages that were closed and of which the core hasn't said yet that it knows, by the command. */
    private val closing = HashMap<Long, Long>()

    fun withNumber(number: Long): One? = all.find { it.number == number }

    /** What the core has to get for this command, with the numbers that it knows. [gone] gets each page that isn't open any more. */
    fun forCore(id: Long, what: OnFeature, gone: (Open) -> Unit): OnFeature = when (what) {
        is OnFeature.Open -> {
            all.filter { it.open.javaClass == what.page.javaClass }.forEach { close(it, gone) }
            all += One(id, what.page, id)
            what
        }
        is OnFeature.Close -> {
            val its = all.find { it.opening == what.page }
            if (its != null) {
                close(its, gone)
                closing[id] = its.number
            }
            OnFeature.Close(its?.number ?: what.page)
        }
        is OnFeature.OnTop -> {
            onTop = what.page
            OnFeature.OnTop(numberOnTop())
        }
        is OnFeature.Input -> what.also { withNumber(it.page)?.hears(it.input) }
        is OnFeature.Waits -> what
        OnFeature.Restored -> what.also { formsAreRestored = true }
    }

    private fun close(one: One, gone: (Open) -> Unit) {
        all -= one
        if (onTop == one.opening) onTop = null
        gone(one.open)
    }

    private fun numberOnTop() = all.find { it.opening == onTop }?.number

    /** The core has replied to this command. The number of the page that it knows as closed now, if that was one. */
    fun closedBy(id: Long): Long? = closing.remove(id)

    /** What a new core has to be told. Each page gets a new number, so that nothing meant for the old one can reach it. */
    fun forTheNextCore(newId: () -> Long): List<Pair<Long, OnFeature>> {
        closing.clear()
        val opens = all.filterNot { it.isOver }.flatMap { one ->
            one.number = newId()
            val covered = one.covered?.let { newId() to OnFeature.Input(one.number, it) }
            listOfNotNull(one.number to OnFeature.Open(one.open), covered)
        }
        val top = numberOnTop()?.let { newId() to OnFeature.OnTop(it) }
        return opens + listOfNotNull(top)
    }

    /** The phone has left its account. */
    fun forget() {
        all.clear()
        closing.clear()
        onTop = null
    }
}
