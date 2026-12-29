// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/glance.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.ApprovalCard
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The words of one row in a list. */
data class GlanceWords(
    /** The card's question in the person's language, if it can be read from the whole card. */
    val card: ApprovalCard?,
    /** What stands above the line: who asks, or which computer. */
    val above: Sentence,
    /** What the card is about. */
    val line: Headline,
    /** Where it counts, for a list with the cards of several computers. */
    val place: Sentence,
    /** The computer that asks, when a yes counts on all of them. */
    val askedOn: Sentence?,
)

/** The main line of a row. */
sealed interface Headline {
    /** The requester's own question, unchanged. Draw it in the look of somebody else's words, as on the page. */
    data class Card(val title: CardText) : Headline

    /** The app's sentence. */
    data class App(val sentence: Sentence) : Headline
}
