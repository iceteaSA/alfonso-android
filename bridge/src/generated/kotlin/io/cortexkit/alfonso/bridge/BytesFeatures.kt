// Made by rust/phone-mirror from rust/phone-bytes/src/features.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.features.Open

/**
 * What a screen says about the page of a feature.
 *
 * **Several pages can be open at once, at most one of each feature,** and opening one closes none of the core's.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnFeature {
    /**
     * Open the page of this feature. If one is open, it's closed. **The [id][Command.id] of this command is the number
     * of the page** from then on: every batch of the page has it, and the screen names it in everything below. So the
     * screen knows it at once.
     *
     * Given to the next core with [Command.again], it opens nothing.
     */
    data class Open(val page: io.cortexkit.alfonso.bridge.features.Open) : OnFeature {
        override fun toString() = "Open(..)"
    }

    /**
     * The person has tapped this row of the bell: the key of a [NeedsKey.Feature]. The feature's page follows as a
     * [Given.Opens], or [Refused.Gone] when nothing waits there any more.
     *
     * Given to the next core with [Command.again], it opens nothing.
     */
    data class Waits(val waits: WaitsKey) : OnFeature {
        override fun toString() = "Waits(..)"
    }

    /**
     * The person has done something on this page. **It gets no reply. The page is the answer.** Nothing happens if the
     * page isn't open any more.
     */
    data class Input(val page: Long, val input: io.cortexkit.alfonso.bridge.features.Input) : OnFeature {
        override fun toString() = "Input(..)"
    }

    /** The page was left. One that isn't open any more stays closed. */
    data class Close(val page: Long) : OnFeature {
        override fun toString() = "Close(..)"
    }

    /**
     * This page of a feature lies uppermost now, or, with `null`, a page of the core. To be said after each change,
     * also after a page was opened. What the person looks at goes before everything else of the features.
     */
    data class OnTop(val page: Long?) : OnFeature {
        override fun toString() = "OnTop(..)"
    }

    /**
     * Android has reopened all the forms it brought back. A later activity in the same core doesn't start a new
     * restoration.
     */
    data object Restored : OnFeature
}

/** What is in a box of the core. It goes beside what the core gives. */
internal sealed interface OfFeature {
    /** For [Content.Feature]. */
    data class Page(
        /**
         * The revision of the page that this one is compared with. A piece that is the same as there is left out.
         * `null` when nothing is left out.
         */
        val follows: Long?,
        /** The page. Both are large and of different size, so each stands by itself. */
        val page: io.cortexkit.alfonso.bridge.features.Page,
    ) : OfFeature

    /** For [Given.Opens]. */
    data class Opens(val open: Open) : OfFeature
}
