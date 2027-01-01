package io.cortexkit.alfonso.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imeAnimationTarget
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * The slim line above everything while the app shows its demo, for the place `above` of [AlfonsoLook]. It lies below Android's status bar, whose
 * signs stand on the paper as on every page.
 *
 * It takes its height from every page. So its words grow less than others, and it has no more room around them than a finger needs. A phone on its side has
 * only a few lines left above the keyboard, and the field that somebody writes in needs all of them. There the line is gone until the keyboard is.
 *
 * @param isLeaving the demo is being ended, which can take a second or two.
 */
@Composable
fun DemoLine(words: Words, leave: Words, isLeaving: Boolean, onLeave: () -> Unit) {
    if (!isInTheWay()) CompositionLocalProvider(LocalDensity provides barDensity()) { Line(words, leave, isLeaving, onLeave) }
}

/** Where the keyboard is going to stand counts, and not each of its steps on the way there. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun isInTheWay(): Boolean {
    val keyboard = WindowInsets.imeAnimationTarget
    val density = LocalDensity.current
    val window = LocalWindowInfo.current
    val isIt by remember(keyboard, density, window) {
        derivedStateOf {
            val taken = keyboard.getBottom(density)
            taken > 0 && window.containerSize.height - taken < with(density) { ENOUGH.toPx() }
        }
    }
    return isIt
}

@Composable
private fun Line(words: Words, leave: Words, isLeaving: Boolean, onLeave: () -> Unit) {
    val look = colors
    Box(
        // The colored part reaches both edges, and what stands in it keeps clear of a camera at the side.
        Modifier.semantics { isTraversalGroup = true }.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top)).fillMaxWidth().background(look.wash)
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal)).padding(start = 18.dp, end = 6.dp),
    ) {
        WordsAndEnd({ Box(Modifier.heightIn(min = SLIM).padding(vertical = 4.dp), Alignment.CenterStart) { Text(words, TextLook.toolDetail, look.soft) } }, {
            Box(Modifier.pressed(if (isLeaving) Press.UnderWay else Press.Yes, 8.dp, onPress = onLeave).heightIn(min = SLIM).padding(horizontal = 12.dp), Alignment.Center) {
                Text(leave, TextLook.label, if (isLeaving) look.soft else look.ink)
            }
        })
    }
}

/** Compose gives a tap just below it to the button as well, as long as nothing else is there. */
private val SLIM = 40.dp

/** With so much of the window above the keyboard there's room for the line, the bar of a page, a field and some of what it's about. */
private val ENOUGH = 200.dp
