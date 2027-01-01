package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.ApprovalKeyCard
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.things.say

@Composable
internal fun ComputerApprovalKey(card: ApprovalKeyCard, asksAgain: () -> Unit) = Card {
    val note = card.words.note
    val title = say(note.title)
    Paragraph(note.spoken?.let { title.saidAs(say(it)) } ?: title, Letters.Title)
    note.line?.let { Paragraph(say(it), Letters.Body, Tone.Soft) }
    val press = when {
        card.isUnderWay -> Press.UnderWay
        card.canPress -> Press.Yes
        else -> Press.Not()
    }
    Box(Modifier.padding(top = 8.dp)) {
        SmallButton(say(card.words.askAgain), asksAgain, press, ButtonLook.Dark)
    }
    card.words.failed?.let { why ->
        Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { Paragraph(say(why), Letters.Body, Tone.Amber) }
    }
}
