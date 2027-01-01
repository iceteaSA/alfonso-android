// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/standing.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The note on a card of changed settings. */
data class NoteWords(
    /** What stands above the buttons. */
    val note: Heading,
    /** The link to the computer's page, below the note, where this device can ask again. */
    val openComputer: Sentence?,
)

/** The card on the computer's page after a no there. */
data class AskAgainWords(
    /** That the computer takes no approvals from this device, and what "Ask again" does. */
    val note: Heading,
    /** The button. */
    val askAgain: Sentence,
    /** What became of the last tap, if it didn't end well. It stands with the button. */
    val failed: Sentence?,
)

/**
 * What stands in the place of a computer's sign-ins, keys and passwords while it keeps this device away from its vault,
 * because nobody has allowed the device there yet. `callosum.own_proof_read` says so with `vault_held`.
 */
data class VaultHoldWords(
    /** What to do, and what doesn't work until then. */
    val text: Sentence,
    /**
     * The command that does the same, for that computer. It isn't a word of the app, so it's the same in every
     * language.
     */
    val command: String,
)
