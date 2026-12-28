package io.cortexkit.alfonso.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.dismiss
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/** Details keep the two desk panes in place behind them. */
@Composable
fun SideSheet(title: Words, close: () -> Unit, content: @Composable () -> Unit) {
    LeavesFieldBelow()
    BackHandler(onBack = close)
    LiesOver(Over.Kind.Side, close) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.CenterEnd) {
            Box(Modifier.width(400.dp).fillMaxHeight().background(colors.paper).pointerInput(Unit) { detectTapGestures {} }.semantics {
                isTraversalGroup = true
                paneTitle = title.said
                dismiss { close(); true }
            }) { content() }
        }
    }
}
