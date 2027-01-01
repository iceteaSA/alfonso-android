// Made by rust/phone-mirror from alfonso-rules/crates/remove-computer/src/keys.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.removecomputer

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** One key or password. `KeyList::press` takes its place in the list. */
data class KeyRow(
    /** Its name, as the person or a service wrote it. The app draws it as plain text. */
    val name: String,
    /** What it is, where this version knows it. */
    val kind: Sentence?,
    /** Whether it is ticked off. */
    val changed: Boolean,
    /** What a screen reader says about the tick. */
    val state: Sentence,
)

/** The names on the card after a removal. */
data class KeyNames(
    /** The first ones. */
    val rows: List<KeyRow>,
    /** How many more there are. */
    val more: Sentence?,
    /** That others may be missing. */
    val incomplete: Sentence,
    /** The button that opens the list. It takes the place of [Card.Keys]'s own button. */
    val open: Sentence,
)

/** The page with the whole list. */
data class KeyPage(
    /** The title. */
    val title: Sentence,
    /** The text above the rows. */
    val text: Sentence,
    /** All of them. */
    val rows: List<KeyRow>,
    /** The line below the rows: others may be missing. */
    val incomplete: Sentence,
    /** The button that deletes the list. It deletes no key. */
    val delete: Sentence,
)

/** The card on the page of sign-ins and keys. */
data class KeysLeft(
    /** How many are left. */
    val title: Sentence,
    /** Which computer had them. */
    val text: Sentence,
)
