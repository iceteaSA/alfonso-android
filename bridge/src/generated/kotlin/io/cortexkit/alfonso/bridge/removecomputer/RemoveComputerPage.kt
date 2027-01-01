// Made by rust/phone-mirror from alfonso-rules/crates/remove-computer/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.removecomputer

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The page, which stands in a sheet. The app draws the cards in their order, then the lines, then the buttons. */
data class Page(
    /** The title. */
    val title: Sentence,
    /** The text below it. */
    val text: Sentence?,
    /** The cards. */
    val cards: List<Card>,
    /** What the person has to read before they press, each as a line that stands out. */
    val lines: List<Sentence>,
    /** The button that does something. */
    val button: Button?,
    /** The button that closes the page. It doesn't work while `Removal::is_busy`. */
    val close: Sentence,
)

/** One card. */
sealed interface Card {
    /** A title with a list. */
    data class List(
        /** The title, in bold. */
        val title: Sentence,
        /** The points. */
        val points: kotlin.collections.List<Sentence>,
    ) : Card

    /** The messages and answers that get lost. The app lists them itself. */
    data class Lost(val sentence: Sentence) : Card

    /**
     * Other entries of computers that are still in the account. Leave the card out when `Removal::others_left` names
     * none.
     */
    data class Others(
        /** The title, in bold. */
        val title: Sentence,
        /** The text. */
        val text: Sentence,
        /** The button beside each of them. It opens this page for that entry. */
        val remove: Sentence,
    ) : Card

    /** The keys and passwords that the computer had. */
    data class Keys(
        /** The title, in bold. */
        val title: Sentence,
        /** The text. */
        val text: Sentence,
        /** The names, where they are known. Their button opens the list. */
        val names: KeyNames?,
        /** The button that opens the page of sign-ins and keys, for a card without names. */
        val open: Sentence,
    ) : Card
}

/** What the button does. */
enum class Press {
    /** Remove it. The person proves who they are for it. */
    Remove,

    /** The same again. */
    TryAgain,
}

/** The button that does something, with `Removal::press`. */
data class Button(
    /** What it does. */
    val press: Press,
    /** What it says. */
    val label: Sentence,
    /** Whether it works now. When it doesn't, it shows that something is under way. */
    val works: Boolean,
)
