package io.cortexkit.alfonso.ui

import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.LayoutDirection
import androidx.navigationevent.compose.LocalNavigationEventDispatcherOwner
import androidx.navigationevent.compose.rememberNavigationEventDispatcherOwner
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.launch

/**
 * Pages that lie on top of each other. A new one comes from the right, and "back" takes it away again; from Android 14 on it follows the
 * finger. Only the top one is made, and the one below it while that can be seen. A page remembers what it had as long as it lies in the
 * stack, and one that is opened again begins anew.
 *
 * @param pages the last one is seen. There's always at least one.
 * @param name something unique for each. When the last one becomes another one with the same name, such as another tab, nothing moves.
 */
@Composable
fun <T : Any> PageStack(pages: List<T>, name: (T) -> String, onBack: () -> Unit, content: @Composable (T) -> Unit) {
    val holder = rememberSaveableStateHolder()
    var top by remember { mutableStateOf(pages.last()) }
    var under by remember { mutableStateOf<T?>(null) }

    /** How far the top one is moved to the side, as a part of the width. */
    val aside = remember { Animatable(0f) }
    val remembered = remember { HashSet<String>() }
    var depth by remember { mutableIntStateOf(pages.size) }

    /** Only once a closed page is out of sight: until then it may still be opened again as it is. */
    fun forgetsClosed() {
        val names = pages.mapTo(HashSet(), name)
        remembered.filter { it !in names }.forEach(holder::removeState)
        remembered.clear()
        remembered += names
    }
    LaunchedEffect(pages) {
        remembered += pages.map(name)
        val next = pages.last()
        val isLower = pages.size < depth
        depth = pages.size
        if (name(next) == name(top)) {
            top = next
            under = null
            aside.snapTo(0f)
            forgetsClosed()
            return@LaunchedEffect
        }
        // One that takes the place of the last one comes like a new one.
        val isBack = isLower && pages.none { name(it) == name(top) }
        if (isBack) {
            under = next
            aside.animateTo(1f, tween(TIME))
            top = next
        } else {
            aside.snapTo(1f)
            under = top
            top = next
            aside.animateTo(0f, tween(TIME))
        }
        aside.snapTo(0f)
        under = null
        forgetsClosed()
    }
    val scope = rememberCoroutineScope()
    val below = pages.getOrNull(pages.lastIndex - 1)
    val goesBack by rememberUpdatedState(onBack)
    PredictiveBackHandler(enabled = below != null) { finger ->
        try {
            finger.collect {
                under = below
                aside.snapTo(it.progress * FOLLOWS)
            }
            goesBack()
        } catch (stopped: CancellationException) {
            // This coroutine has ended with the gesture, so the way back to the edge needs another one.
            scope.launch {
                aside.animateTo(0f, tween(TIME))
                under = null
            }
            throw stopped
        }
    }
    val side = if (LocalLayoutDirection.current == LayoutDirection.Rtl) -1 else 1
    Box(Modifier.fillMaxSize()) {
        for (page in listOfNotNull(under, top).distinctBy(name)) key(name(page)) {
            val isTop = name(page) == name(top)
            Box(
                Modifier.fillMaxSize().then(if (isTop) Modifier else Modifier.clearAndSetSemantics {})
                    .graphicsLayer {
                        translationX = if (isTop) aside.value * size.width * side else 0f
                    }.background(colors.paper),
            ) { holder.SaveableStateProvider(name(page)) { content(page) } }
        }
    }
}

/**
 * The pages that a sheet can lie over. While [isCovered], Back is only for what lies over them, and Return does not send a draft below them.
 *
 * Android asks the listener that came last. A page that comes back below an open sheet, as after a question that was opened from the bell,
 * comes later than the sheet, and so Back would turn that page over behind the sheet.
 */
@Composable
fun UnderSheets(isCovered: Boolean, pages: @Composable () -> Unit) {
    val back = rememberNavigationEventDispatcherOwner(enabled = !isCovered)
    CompositionLocalProvider(LocalNavigationEventDispatcherOwner provides back, LocalUnderSheet provides (isCovered || LocalUnderSheet.current), content = pages)
}

internal val LocalUnderSheet = staticCompositionLocalOf { false }

private const val TIME = 250

/** While the finger is still deciding, the page moves only a part of the way. */
private const val FOLLOWS = 0.3f
