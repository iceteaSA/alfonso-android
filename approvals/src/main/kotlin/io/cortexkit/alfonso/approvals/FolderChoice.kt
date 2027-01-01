package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.collectionItemInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approvalwords.FolderPart
import io.cortexkit.alfonso.bridge.approvalwords.FolderWords
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.things.say

internal fun PageScope.folderChoice(group: FolderWords?, enabled: Boolean, taps: Taps) {
    if (group != null) item("folder choice") { FolderChoices(group, enabled, taps::chooseFolder) }
}

@Composable
private fun FolderChoices(group: FolderWords, enabled: Boolean, choose: (String) -> Unit) = Card {
    Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(say(group.title), Letters.Body) }
    Spacer(Modifier.height(6.dp))
    val covers = say(group.covers)
    val spokenCovers = text(covers)
    val (fixed, positions) = remember(group.parts) {
        // The labels that aren't choices are read together, even if they lie between choices on the screen.
        val fixed = group.parts.filter { it.option == null }.joinToString(", ") { cardRaw(it.folder) }
        val positions = group.parts.mapNotNull { it.option }.withIndex().associate { it.value to it.index }
        fixed to positions
    }
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        FlowRow(
            Modifier.fillMaxWidth().selectableGroup().semantics {
                if (fixed.isNotEmpty()) contentDescription = fixed
                collectionInfo = CollectionInfo(1, positions.size)
            },
            horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            for (part in group.parts) FolderChip(part, part.option?.let(positions::get), spokenCovers, enabled, choose)
        }
    }
    Box(Modifier.padding(top = 8.dp).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }) {
        Paragraph(covers, Letters.Second, Tone.Moss)
    }
}

@Composable
private fun FolderChip(part: FolderPart, position: Int?, covers: String, enabled: Boolean, choose: (String) -> Unit) {
    val option = part.option
    val shape = RoundedCornerShape(7.dp)
    // The shared name is isolated for use in a sentence. In its own paragraph, its letters set the direction.
    val name = remember(part.name) { own(part.name.removeSurrounding("\u2068", "\u2069")) }
    val folder = remember(part.folder) { cardRaw(part.folder) }
    val action = if (option == null || position == null) Modifier.clearAndSetSemantics { hideFromAccessibility() }
        else Modifier.selectable(part.isChosen, enabled = enabled, role = Role.RadioButton) { choose(option) }.semantics {
            contentDescription = if (part.isChosen) "$folder, $covers" else folder
            collectionItemInfo = CollectionItemInfo(0, 1, position, 1)
        }
    val edge = if (part.isChosen) Modifier.border(2.dp, colors.moss, shape) else Modifier
    val fill = if (part.isOnPath) colors.moss.copy(alpha = 0.12f) else colors.reply
    Box(
        Modifier.widthIn(min = if (option != null) 48.dp else 0.dp).width(IntrinsicSize.Max).clip(shape).background(fill).then(edge).then(action)
            .heightIn(min = if (option != null) 48.dp else 36.dp).padding(horizontal = 8.dp, vertical = 6.dp),
        Alignment.CenterStart,
    ) {
        // Each name gets its own paragraph direction, independent of the order of the chips.
        Box(Modifier.clearAndSetSemantics {}) { Paragraph(name, Letters.Code, if (part.isOnPath) Tone.Moss else Tone.Soft) }
    }
}
