package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.platform.LocalResources
import io.cortexkit.alfonso.bridge.ApprovalCard
import io.cortexkit.alfonso.bridge.CardWording
import io.cortexkit.alfonso.bridge.approval.At
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.revealed
import io.cortexkit.alfonso.ui.spokenIn
import io.cortexkit.alfonso.ui.things.approvalText
import io.cortexkit.alfonso.ui.things.filed
import io.cortexkit.alfonso.words.R

internal val LocalApprovalCard = compositionLocalOf<ApprovalCard?> { null }

/** Use the Rust translation for what appears on screen, not for what gets sent back when a choice is tapped. */
@Composable
internal fun CardText.cardWords(asWritten: (String) -> Words = ::own): Words = approvalText(LocalApprovalCard.current, asWritten)

internal fun PageScope.cardSection(key: String, title: CardText) = item("card section $key", "section") {
    Section(title.cardWords())
}

internal fun PageScope.cardText(key: String, text: CardText, card: ApprovalCard?, letters: Letters = Letters.Second) {
    val origin = text.at
    val read = (origin as? At.Card)?.let { path -> card?.lines?.firstOrNull { it.path == path.path }?.wording }
    if (read is CardWording.Ours && card != null) {
        textCard(key, read.paragraphs.size) { at ->
            filed(listOf(read.paragraphs[at].lines), null)?.let { Paragraph(it.spokenIn(card.language), letters) }
        }
    } else {
        val lines = revealed(text.text)
        textCard(key, lines.size) { at ->
            val english = origin != At.AsWritten && read != CardWording.AsWritten && LocalResources.current.getString(R.string.app_language) != "en"
            Paragraph(lines[at], letters, spokenIn = "en".takeIf { english })
        }
    }
}
