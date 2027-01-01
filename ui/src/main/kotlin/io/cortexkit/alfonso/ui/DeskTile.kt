package io.cortexkit.alfonso.ui

import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** A summary card on the desk. A longer status belongs on the board, not in the grid. */
@Composable
fun DeskTile(name: Words, face: FaceOf, state: Words?, dot: Stands?, summary: Words?, waiting: Words?, wrapState: Boolean, opens: () -> Unit) {
    val look = LocalLook.current
    val interaction = remember { MutableInteractionSource() }
    val isHovered by interaction.collectIsHoveredAsState()
    val fontScale = LocalDensity.current.fontScale
    val putsBadgeBelow = fontScale > 1.3f
    val wrapsState = wrapState || fontScale >= 1.8f
    Column(
        Modifier.fillMaxWidth().heightIn(min = 136.dp).cardBack(look, line = if (isHovered) colors.soft else colors.hairline)
            .hoverable(interaction).pressed(Press.Yes, 18.dp, onPress = opens).padding(horizontal = 16.dp, vertical = 14.dp),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(11.dp), verticalAlignment = Alignment.CenterVertically) {
            Face(face)
            Column(Modifier.weight(1f)) {
                Text(name, TextLook.cardTitle, colors.ink)
                if (state != null) Row(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = Alignment.CenterVertically) {
                    dot?.let { Dot(it) }
                    Text(state, TextLook.state, colors.soft, Modifier.semantics { beginning = !wrapsState }, lines = if (wrapsState) Int.MAX_VALUE else 1)
                }
            }
            if (waiting != null && !putsBadgeBelow) BadgePill(waiting, Tone.Amber, spoken = waiting)
        }
        if (waiting != null && putsBadgeBelow) BadgePill(waiting, Tone.Amber, spoken = waiting)
        if (summary != null) Text(summary, TextLook.questionInList, colors.ink, Modifier.padding(top = 8.dp).semantics { beginning = true }, lines = 3)
    }
}
