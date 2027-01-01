// Made by rust/phone-mirror from rust/phone-all/src/computers.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.computers.At

/** What the person does on these pages. */
sealed interface OnAllComputers {
    /** This page is in front of them now. */
    data class Comes(val at: At) : OnAllComputers

    /** It isn't any more, because another one lies over it or because they have left it. */
    data class Leaves(val at: At) : OnAllComputers

    /** They have pulled the page down. */
    data object Refresh : OnAllComputers

    /** They have tapped the row of a part that can be updated. */
    data class Unfold(
        /** The part's [id][NewPart.part]. */
        val part: String,
        /** Whether they want it open. */
        val isOpen: Boolean,
    ) : OnAllComputers
}
