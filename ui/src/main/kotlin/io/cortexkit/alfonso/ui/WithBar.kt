package io.cortexkit.alfonso.ui

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.unit.dp

/** How much of a page's lower edge the bar over it takes, with the keyboard or Android's own bar below it. */
@Stable
class Covered internal constructor() {
    /**
     * In pixels. To be read while the page is measured or drawn, and never while it's composed: with the keyboard it's another number in
     * each frame. It's known before the page is measured, so the page and the bar move in the same frame.
     */
    var pixels by mutableIntStateOf(0)
        internal set
}

/**
 * A page with a bar at its foot that floats over it: what the page scrolls runs on below the bar and fades into the paper there.
 *
 * @param bar a [Bar].
 * @param over what stands above the bar and lies over the page, such as an [OverCard]. It's never higher than the room there is.
 * @param isOverBar [over] stands in the place of the bar, such as a [FootPanel].
 * @param onBeside a tap on the page while something stands there. Without it, the page is used as always.
 * @param page takes the whole room. It has to keep its last line above [Covered.pixels].
 */
@Composable
fun WithBar(bar: @Composable () -> Unit, over: (@Composable () -> Unit)? = null, onBeside: (() -> Unit)? = null, isOverBar: Boolean = false, page: @Composable (Covered) -> Unit) {
    val covered = remember { Covered() }
    val overlays = LocalOverlays.current
    val under = WindowInsets.navigationBars.union(WindowInsets.ime)
    Layout(
        {
            Box(Modifier.semantics { isTraversalGroup = true }) {
                page(covered)
                if (onBeside != null) Spacer(Modifier.fillMaxSize().pointerInput(onBeside) { detectTapGestures { onBeside() } })
            }
            Box(
                Modifier.semantics {
                    isTraversalGroup = true
                    traversalIndex = 2f
                },
            ) { bar() }
            Box(
                Modifier.semantics {
                    isTraversalGroup = true
                    traversalIndex = 1f
                }.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)).padding(top = 8.dp),
                Alignment.BottomCenter,
            ) { over?.invoke() }
        },
        Modifier.fillMaxSize(),
    ) { (behind, below, above), constraints ->
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        // With large letters and a long text the field scrolls earlier, so that something of the page can still be seen.
        // On a phone on its side the keyboard leaves so little that the words of the bar need most of it.
        val seen = minOf(100.dp.roundToPx(), (constraints.maxHeight - under.getBottom(this)) / 3).coerceAtLeast(0)
        val low = below.measure(loose.copy(minWidth = constraints.maxWidth, maxHeight = (constraints.maxHeight - seen).coerceAtLeast(0)))
        covered.pixels = low.height
        overlays.foot = low.height
        val whole = behind.measure(constraints)
        // The bar has some room above its field, in which the page fades. That's the distance to what stands there.
        val lap = 2.dp.roundToPx()
        val foot = if (isOverBar) 0 else low.height - lap
        val high = above.measure(loose.copy(minWidth = constraints.maxWidth, maxHeight = (constraints.maxHeight - foot).coerceAtLeast(0)))
        layout(constraints.maxWidth, constraints.maxHeight) {
            whole.place(0, 0)
            // It isn't gone below a panel, because then Android would forget where the cursor was. But nobody can see or touch it.
            if (!isOverBar) low.place(0, constraints.maxHeight - low.height)
            high.place(0, constraints.maxHeight - foot - high.height)
        }
    }
}

/** Measure the field first so a long explanation scrolls instead of pushing the cursor behind the keyboard. */
@Composable
fun FieldWithNote(note: (@Composable () -> Unit)?, field: @Composable () -> Unit) {
    Column {
        if (note != null) Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())) { note() }
        field()
    }
}

/** The page fades behind what stands at its foot. */
private fun Modifier.fadesPage(paper: Color) = fillMaxWidth().drawBehind {
    // A gradient of the paper's own color, and below it the paper itself.
    val end = 40.dp.toPx()
    drawRect(Brush.verticalGradient(listOf(paper.copy(alpha = 0f), paper), 0f, end), size = Size(size.width, end))
    drawRect(paper, Offset(0f, end), Size(size.width, (size.height - end).coerceAtLeast(0f)))
}

/** In the place of a [Bar], where nobody writes: one button that leads on. */
@Composable
fun BarButton(words: Words, onPress: () -> Unit) = Box(
    Modifier.fadesPage(colors.paper).windowInsetsPadding(WindowInsets.navigationBars.only(WindowInsetsSides.Bottom)).windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))
        .wrapContentWidth().widthIn(max = WIDEST).fillMaxWidth().padding(top = 20.dp),
) { MainButton(words, onPress, look = ButtonLook.Plain) }

/**
 * The bar in which a message is written. It stands above the keyboard, and moves with it frame by frame.
 *
 * @param isWriting somebody writes in it. Then it's wider.
 * @param start the round button before the field, a [FaceButton].
 * @param above what belongs to the field and stands above it: which post is answered, why a file couldn't come.
 * @param below what is wrong with the words in it, see [BelowField].
 * @param field a [BarBox].
 */
@Composable
fun Bar(
    isWriting: Boolean, start: (@Composable () -> Unit)? = null, above: (@Composable ColumnScope.() -> Unit)? = null, below: (@Composable () -> Unit)? = null, field: @Composable () -> Unit,
) {
    val paper = colors.paper
    val widest = if (LocalWindowLayout.current is WindowLayout.Desk) 720.dp else WIDEST
    val side = when {
        isWriting -> 10.dp
        // Larger letters need the room.
        LocalDensity.current.fontScale > 1.3f -> 12.dp
        else -> 24.dp
    }
    Column(
        Modifier.fadesPage(paper)
            // Read while measuring, because the keyboard comes in with an animation, and composing the bar for each of its frames is slow.
            .windowInsetsPadding(WindowInsets.navigationBars.union(WindowInsets.ime).only(WindowInsetsSides.Bottom))
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))
            .wrapContentWidth().widthIn(max = widest).fillMaxWidth()
            .padding(top = if (isWriting) 16.dp else 24.dp, bottom = if (isWriting) 6.dp else 4.dp),
    ) {
        above?.invoke(this)
        // A finger finds the round button in 48, and 44 of them are seen.
        Row(Modifier.padding(start = if (start == null) side else side - 2.dp, end = side), verticalAlignment = Alignment.Bottom) {
            if (start != null) {
                start()
                Spacer(Modifier.width(6.dp))
            }
            Box(Modifier.weight(1f).padding(vertical = 2.dp)) { field() }
        }
        below?.invoke()
    }
}
