package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalResources
import io.cortexkit.alfonso.bridge.ApprovalCard
import io.cortexkit.alfonso.bridge.CardWording
import io.cortexkit.alfonso.bridge.approval.At
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approvalwords.GlanceWords
import io.cortexkit.alfonso.bridge.approvalwords.Headline
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.spokenIn
import io.cortexkit.alfonso.words.R

/** Use the same card question in each place that previews an approval. */
@Composable
fun GlanceWords.approvalHeadline(): Words = when (val headline = line) {
    is Headline.Card -> headline.title.approvalText(card)
    is Headline.App -> say(headline.sentence)
}

/** Use the display reading, not the original text that the page uses to identify the request. */
@Composable
fun CardText.approvalText(card: ApprovalCard?, asWritten: (String) -> Words = ::own): Words {
    val origin = at
    if (origin is At.AsWritten) return asWritten(text)
    if (origin is At.Card && card != null) {
        when (val wording = card.lines.firstOrNull { it.path == origin.path }?.wording) {
            is CardWording.Ours -> filed(wording.paragraphs.map { it.lines }, null)?.let { return it.spokenIn(card.language) }
            CardWording.AsWritten -> return asWritten(text)
            null -> Unit
        }
    }
    val original = asWritten(text)
    return if (LocalResources.current.getString(R.string.app_language) == "en") original else original.spokenIn("en")
}
