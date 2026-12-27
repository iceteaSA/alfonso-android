package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approvalwords.Covers
import io.cortexkit.alfonso.bridge.approvalwords.MediaWords
import io.cortexkit.alfonso.bridge.approvalwords.Sentence
import io.cortexkit.alfonso.bridge.approvalwords.Shown
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.shown

internal fun PageScope.mediaCard(page: Page, words: Shown, media: MediaWords, faces: (String) -> Face?) {
    item("media question") {
        Wash(null) {
            words.question?.title?.let { title ->
                Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(title), Letters.Large) }
            }
            Paragraph(say(media.kind), Letters.Second, Tone.Soft)
            Times(page, words)
        }
    }
    item("media spending") {
        RowsCard {
            for (fact in listOfNotNull(media.model, media.cost, media.project, media.askedBy)) {
                Line(say(fact.label), say(fact.value))
            }
        }
    }
    media.crossedTitle?.let { title -> item("media limits heading") { Box(Modifier.padding(horizontal = 24.dp, vertical = 6.dp)) { Paragraph(say(title), Letters.Title) } } }
    if (media.crossed.isNotEmpty()) item("media limits") {
        RowsCard {
            for (row in media.crossed) {
                val start = when (val covers = row.covers) {
                    is Covers.Fonso -> Start.AFace(covers.id?.let(faces)?.shown() ?: FaceOf(null))
                    is Covers.Project -> Start.ATile(OnTile.ASign(Sign.Folder))
                    is Covers.Workspace -> Start.ATile(OnTile.ASign(Sign.Box))
                    Covers.SignIn -> Start.ATile(OnTile.ASign(Sign.Key))
                    Covers.Everyone -> Start.ATile(OnTile.ASign(Sign.Globe))
                }
                Row(say(row.title), say(row.amounts), start)
            }
        }
    }
}

@Composable
internal fun ApprovalNote(sentence: Sentence) {
    Box(Modifier.padding(horizontal = 24.dp, vertical = 6.dp)) { Paragraph(say(sentence), Letters.Second, Tone.Soft) }
}
