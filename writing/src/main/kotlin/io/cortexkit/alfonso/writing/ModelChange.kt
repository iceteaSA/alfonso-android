package io.cortexkit.alfonso.writing

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.panel.ChangeLineKind
import io.cortexkit.alfonso.bridge.panel.ChangeRow
import io.cortexkit.alfonso.bridge.panel.ChangeSheet
import io.cortexkit.alfonso.bridge.panel.OnPanel
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.PanelNote
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.things.say

@Composable
internal fun PendingModelChange(row: ChangeRow, does: (OnPanel) -> Unit) {
    val words = say(row.text)
    val keep = text(say(row.keep))
    Box(
        Modifier.fillMaxWidth().heightIn(min = 48.dp)
            .clickable(role = Role.Button) { does(OnPanel.OpensChange(row.seen)) }
            .semantics {
                contentDescription = text(words)
                customActions = listOf(CustomAccessibilityAction(keep) { does(OnPanel.KeepsModel(row.seen)); true })
            },
        contentAlignment = Alignment.CenterStart,
    ) {
        Box(Modifier.clearAndSetSemantics {}) { PanelNote(words, if (row.problem) Tone.Amber else Tone.Soft) }
    }
}

@Composable
internal fun ModelChangeSheet(sheet: ChangeSheet, does: (OnPanel) -> Unit) {
    Sheet(onClose = { does(OnPanel.ClosesChange) }, title = say(sheet.title)) {
        if (sheet.lines.isNotEmpty()) Column(
            Modifier.padding(start = 22.dp, end = 22.dp, bottom = 11.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            for (line in sheet.lines) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.size(12.dp).padding(top = 3.dp), Alignment.Center) {
                    when (line.kind) {
                        ChangeLineKind.Reading -> Wheel(9.dp)
                        ChangeLineKind.Holds, ChangeLineKind.Problem -> Box(Modifier.size(6.dp).background(colors.amber, CircleShape))
                        ChangeLineKind.Cost -> Box(Modifier.size(4.dp).background(colors.soft, CircleShape))
                    }
                }
                Paragraph(say(line.says), Letters.Second, Tone.Ink)
            }
        }
        // The entire choice scrolls together so its costs and buttons remain reachable at any text size.
        for (button in sheet.buttons) MainButton(
            say(button.title), { does(OnPanel.PressesChange(sheet.seen, button.id)) },
            look = if (button.filled) ButtonLook.Dark else ButtonLook.Plain,
            below = button.below.map { say(it) },
        )
    }
}
