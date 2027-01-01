package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approvalwords.Heading
import io.cortexkit.alfonso.bridge.approvalwords.NoteWords
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.things.say

@Composable
internal fun SettingsKeyNote(words: NoteWords, opensComputer: () -> Unit) {
    ApprovalKeyNote(words.note)
    words.openComputer?.let { link ->
        Box(Modifier.padding(horizontal = 24.dp)) { TextLink(say(link), opensComputer) }
    }
}

@Composable
internal fun ApprovalKeyNote(note: Heading) = News {
    val title = say(note.title)
    Wash(note.spoken?.let { title.saidAs(say(it)) } ?: title) {
        note.line?.let { Paragraph(say(it), Letters.Second) }
    }
}
