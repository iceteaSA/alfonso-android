// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/transfer.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** A recovery transfer's details, in reading order: giver, receiver, what the key opens, and what cannot be undone. */
data class RecoveryTransferWords(
    /** What kind of approval this is. */
    val title: Sentence,
    /** The two signed roles followed by the two consequences, with their labels. */
    val rows: List<Heading>,
)
