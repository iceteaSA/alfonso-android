package io.cortexkit.alfonso.home

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.FrameOfFonso
import io.cortexkit.alfonso.ui.RoomInFrame
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.SideSheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.words.R

@Composable
internal fun DeskBoard(
    desk: WindowLayout.Desk, row: HomeRow?, pane: Pane, beside: Beside, goes: (ToHome) -> Unit,
    board: @Composable (RoomInFrame) -> Unit,
) {
    val named = row?.named()
    if (row == null || named == null) {
        FrameOfFonso(null, null, {}, {}, null, 0.dp, hasBar = false, content = board)
        return
    }
    Row(Modifier.fillMaxSize().semantics { isTraversalGroup = true }) {
        Box(Modifier.width(desk.boardWidth).fillMaxHeight().semantics {
            isTraversalGroup = true
            traversalIndex = -1f
        }) {
            FrameOfFonso(null, named.face?.color, {}, {}, null, 0.dp, hasBar = false, content = board)
            Box(Modifier.align(Alignment.CenterEnd).width(1.dp).fillMaxHeight().background(colors.hairline))
        }
        Box(Modifier.weight(1f).fillMaxHeight().semantics { isTraversalGroup = true }) { beside.chat(row.fonso) {} }
    }
    if (pane == Pane.Details) {
        val close = { goes(ToHome.Beside(Pane.Chat)) }
        SideSheet(say(named.name), close) {
            FrameOfFonso(say(named.name), named.face?.color, {}, { RoundButton(Sign.Close, say(R.string.page_close), close) }, null, 0.dp) { room ->
                beside.details(InFrame(row.fonso, room) { LowHead(it ?: row) })
            }
        }
    }
}
