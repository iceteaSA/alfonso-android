// Made by rust/phone-mirror from rust/phone-core/src/removing/said.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.devices.DisplayedActions
import io.cortexkit.alfonso.bridge.devices.RemovalSheet
import io.cortexkit.alfonso.bridge.devices.Sheet
import io.cortexkit.alfonso.bridge.removecomputer.KeyPage
import io.cortexkit.alfonso.bridge.removecomputer.KeysLeft

/**
 * Everything about removing a computer from the account that a page can show. Without the feature it's empty for good.
 *
 * Every number in it is one that the core has given for what is shown just now. A tap gives it back, and one that is
 * old by then does nothing.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RemovalFacts(
    /**
     * The open sheet, over whatever is open. No sheet about removing a computer only from the phone is there at the
     * same time. **Signing out goes before it:** [AppFacts.leaving] can come while this one can't be closed yet.
     */
    val page: RemovalSheet?,
    /**
     * What its card about lost words lists, as on the page before a computer is removed from the phone. Empty without
     * such a card, and also when nobody could read it, which the page says itself.
     */
    val lost: WouldBeLost,
    /**
     * The computers that can be removed from the account now, paired or not. **A computer that isn't among them gets no
     * line at all,** and the page for it says nothing about why.
     */
    val offers: List<RemovalOffer>,
    /** One for each list of keys and passwords that isn't done, for "Sign-ins & keys". */
    val reminders: List<KeysReminder>,
    /** The list that is open. */
    val list: KeysToChange?,
) {
    override fun toString() = "RemovalFacts(..)"
}

/**
 * The line for one computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RemovalOffer(
    /** The computer, as in [PairedRow.key] and [AccountRow.key]. */
    val computer: ComputerKey,
    /** What stands above the button, or beside the link for a computer that isn't paired. */
    val text: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** The button, or the link. */
    val label: io.cortexkit.alfonso.bridge.sentences.Sentence,
    /** For [OnRemoval.Open]. */
    val open: Long,
) {
    override fun toString() = "RemovalOffer(..)"
}

/**
 * A list that isn't done.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class KeysReminder(
    /** What it says. */
    val words: KeysLeft,
    /** Opens the list, with [OnRemoval.List]. */
    val open: Long,
) {
    override fun toString() = "KeysReminder(..)"
}

/**
 * The open list. Its controls are numbers for [OnRemoval.List].
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class KeysToChange(
    /** What it says. */
    val words: KeyPage,
    /**
     * One number for each row of `words`, in the same order: it ticks the row off, or takes the tick back. Empty while
     * the last change is being written, and then nothing in the list can be tapped.
     */
    val rows: List<Long>,
    /** "Delete this list". It deletes no key. Not there while something is being written. */
    val delete: Long?,
    /** The person goes back. Not there when they have done so already, and the last change is still being written. */
    val close: Long?,
) {
    override fun toString() = "KeysToChange(..)"
}

/**
 * What the person does about it. It's done at once, and what comes of it is on the page. [Refused.Changed] for
 * something that isn't shown any more, and [Refused.NotNow] while another sheet about removing or signing out is open.
 * **None of it is given to the next core:** a tap was one on what the last core had shown.
 */
sealed interface OnRemoval {
    /**
     * The page of a computer is open, whether or not it has the line. The account's service is asked once more whether
     * it offers this.
     */
    data object SeesTheLine : OnRemoval

    /** The line of [RemovalOffer.open]. The sheet comes when the phone has looked what would be lost. */
    data class Open(val number: Long) : OnRemoval

    /**
     * The sheet is closed by its button, by going back, or by a tap beside it. It stays while the page can't be closed.
     */
    data class Dismiss(val sheet: Sheet) : OnRemoval

    /** The button that removes. Android asks the person for it once. */
    data class Remove(val displayedActions: DisplayedActions) : OnRemoval

    /** The button that tries again. */
    data class TryAgain(val displayedActions: DisplayedActions) : OnRemoval

    /** The button that closes the sheet after a removal. */
    data class Done(val displayedActions: DisplayedActions) : OnRemoval

    /** The button on the card with the names of the keys. */
    data class OpenTheList(val displayedActions: DisplayedActions) : OnRemoval

    /**
     * "Remove…" beside another connection, with
     * [OtherConnection.handle][io.cortexkit.alfonso.bridge.devices.OtherConnection.handle].
     */
    data class OtherConnection(val displayedActions: DisplayedActions, val number: Long) : OnRemoval

    /** Something about a list of keys: the number that a [KeysReminder] or a [KeysToChange] has for it. */
    data class List(val number: Long) : OnRemoval
}
