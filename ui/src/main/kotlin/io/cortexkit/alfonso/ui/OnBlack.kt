package io.cortexkit.alfonso.ui

import android.app.Activity
import android.os.Build
import android.view.View
import android.view.Window
import android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
import android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import java.util.WeakHashMap
import kotlinx.coroutines.delay

// The parts of a page on black: a photo, large. They look the same in the light and the dark look, because around a photo nothing should
// shine but the photo.

private val BLACK = Color(0xff0f0f0e)
private val BAR = Color(0xff2b2b28)
private val ROUND = Color(0x26ffffff)
private val ON = Color(0x2effffff)
private val SPLIT = Color(0x33ffffff)
private val INK = Color(0xff1a1a18)

/** How much of a [BlackPage] its bars leave free. In pixels of the page. */
@Stable
class BlackRoom internal constructor() {
    /** Between the bars. It stays the same when the keyboard comes. */
    var between by mutableStateOf(IntRect.Zero)
        internal set

    /** Where the lower bar begins now, which is higher with the keyboard below it. */
    var foot by mutableIntStateOf(0)
        internal set
}

/**
 * A page on black, as large as the screen, in both looks.
 *
 * @param start the round button at the upper left, and [end] what stands at the right of it.
 * @param foot what can be done, in the middle of the lower edge and above the keyboard.
 * @param above stands over the foot and takes no room from the content.
 * @param content fills the whole page, below the buttons, and gets told where nothing covers it.
 */
@Composable
fun BlackPage(
    start: @Composable () -> Unit, end: @Composable RowScope.() -> Unit, foot: @Composable () -> Unit, above: @Composable ColumnScope.() -> Unit = {},
    content: @Composable (BlackRoom) -> Unit,
) {
    val taken = LocalTakenAbove.current
    LightSigns(isAtTop = taken.height == 0)
    val room = remember { BlackRoom() }
    val bars = WindowInsets.systemBars.union(WindowInsets.displayCutout)
    val keyboard = WindowInsets.ime
    Layout(
        {
            Box { content(room) }
            Row(
                Modifier.semantics {
                    isTraversalGroup = true
                    traversalIndex = -1f
                }.padding(start = 15.dp, end = 16.dp, top = 17.dp),
                Arrangement.spacedBy(7.dp), Alignment.CenterVertically,
            ) {
                start()
                Spacer(Modifier.weight(1f))
                end()
            }
            Box(
                Modifier.semantics {
                    isTraversalGroup = true
                    traversalIndex = 2f
                },
                Alignment.Center,
            ) { foot() }
            Column(
                Modifier.semantics {
                    isTraversalGroup = true
                    traversalIndex = 1f
                },
                Arrangement.spacedBy(10.dp), Alignment.CenterHorizontally, above,
            )
        },
        Modifier.fillMaxSize().background(BLACK),
    ) { (behind, top, low, over), constraints ->
        val left = bars.getLeft(this, layoutDirection)
        val right = bars.getRight(this, layoutDirection)
        val inside = constraints.copy(minWidth = 0, minHeight = 0, maxWidth = maxOf(0, constraints.maxWidth - left - right))
        val upper = top.measure(inside.copy(minWidth = inside.maxWidth))
        val lower = low.measure(inside)
        // A line above all pages keeps clear of the status bar already.
        val upperFrom = maxOf(0, bars.getTop(this) - taken.height)
        val lowest = constraints.maxHeight - bars.getBottom(this) - lower.height
        val lowerFrom = minOf(lowest, constraints.maxHeight - keyboard.getBottom(this) - lower.height)
        val gap = 10.dp.roundToPx()
        val panel = over.measure(inside.copy(maxHeight = maxOf(0, lowerFrom - upperFrom - upper.height - gap)))
        room.between = IntRect(left, minOf(upperFrom + upper.height + gap, lowest), constraints.maxWidth - right, maxOf(0, lowest - gap))
        room.foot = lowerFrom
        val whole = behind.measure(constraints)
        layout(constraints.maxWidth, constraints.maxHeight) {
            whole.place(0, 0)
            upper.place(left, upperFrom)
            lower.place(left + (inside.maxWidth - lower.width) / 2, lowerFrom)
            panel.place(left + (inside.maxWidth - panel.width) / 2, lowerFrom - gap - panel.height)
        }
    }
}

/**
 * A round button on black.
 *
 * @param isLarge as at the foot of the page. Then its name stands below it.
 * @param isAble false when there's nothing that it could do right now, as with "Undo" before the first line. That needs no reason below it.
 */
@Composable
fun BlackButton(sign: Sign, name: Words, onPress: () -> Unit, isLarge: Boolean = false, isAble: Boolean = true) {
    val size = if (isLarge) 56.dp else 46.dp
    Column(
        Modifier.widthIn(min = maxOf(size, 48.dp)).then(if (isLarge) Modifier else Modifier.semantics { contentDescription = name.said })
            .touched(Role.Button, isAble, size / 2, onPress),
        Arrangement.spacedBy(8.dp, Alignment.CenterVertically), Alignment.CenterHorizontally,
    ) {
        Box(Modifier.heightIn(min = 48.dp).alpha(if (isAble) 1f else 0.35f), Alignment.Center) {
            Box(Modifier.size(size).box(ROUND, size / 2), Alignment.Center) { Drawn(sign, 21.dp, Color.White) }
        }
        if (isLarge) Text(name, TextLook.label, Color.White, align = TextAlign.Center)
    }
}

/** The one thing that a page on black is for, in white. While it's under way the wheel stands beside its words. */
@Composable
fun WhiteButton(words: Words, onPress: () -> Unit, press: Press = Press.Yes) =
    Box(Modifier.roomForFinger()) { ButtonBody(words, onPress, press, ButtonColors(Color.White, INK, Color.Unspecified, INK.copy(alpha = 0.2f), INK), null, null, 46.dp, 23.dp, 20.dp, TextLook.halfButton, Modifier) }

/** The bar with the tools, and the small panels over it. */
@Composable
fun BlackBar(content: @Composable RowScope.() -> Unit) = Row(
    // What is pressed between two of its buttons doesn't reach the page below it.
    Modifier.pointerInput(Unit) { detectTapGestures {} }.box(BAR, 29.dp).padding(horizontal = 6.dp, vertical = 5.dp),
    verticalAlignment = Alignment.CenterVertically, content = content,
)

/** A thin line between two parts of a [BlackBar]. */
@Composable
fun BlackSplit() = Spacer(Modifier.padding(start = 5.dp).size(1.dp, 26.dp).background(SPLIT))

/**
 * One of several things in a [BlackBar], of which one is chosen: a tool with its sign, or a dot.
 *
 * @param name what TalkBack says.
 * @param dot the color and the size of a dot, in place of a sign.
 * @param state what TalkBack says besides, where this one opens the choice instead of being a part of it.
 */
@Composable
fun BlackChoice(name: Words, isOn: Boolean, onPress: () -> Unit, sign: Sign? = null, dot: Color = Color.White, size: Dp = 28.dp, hasRing: Boolean = false, state: Words? = null) = Box(
    Modifier.size(48.dp).semantics {
        contentDescription = name.said
        if (state == null) selected = isOn else stateDescription = state.said
    }.touched(if (state == null) Role.RadioButton else Role.Button, true, 22.dp, onPress),
    Alignment.Center,
) {
    if (isOn) Spacer(Modifier.size(44.dp).box(ON, 22.dp))
    if (sign != null) Drawn(sign, 21.dp, Color.White)
    else Spacer(
        Modifier.size(size).drawBehind {
            val ring = 2.dp.toPx()
            drawCircle(dot)
            // The dot of a dark color can't be seen on the bar without it.
            if (hasRing) drawCircle(Color.White, (this.size.minDimension - ring) / 2, style = Stroke(ring))
        },
    )
}

/** The same with words. */
@Composable
fun BlackWords(words: Words, isOn: Boolean, onPress: () -> Unit) = Box(
    Modifier.heightIn(min = 48.dp).semantics { selected = isOn }.touched(Role.RadioButton, true, 22.dp, onPress).padding(vertical = 2.dp)
        .then(if (isOn) Modifier.box(ON, 22.dp) else Modifier).heightIn(min = 44.dp).padding(horizontal = 18.dp),
    Alignment.Center,
) { Text(words, TextLook.halfButton, Color.White) }

/** The wheel in the middle of a page on black, once it has taken a moment: most photos are there before that. */
@Composable
fun BlackWaiting() {
    var isLate by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        delay(300)
        isLate = true
    }
    if (isLate) Box(Modifier.fillMaxSize(), Alignment.Center) { Wheel(24.dp, SPLIT, Color.White) }
}

/** Something that went wrong, on black. It stays until the page takes it away. */
@Composable
fun BlackNote(words: Words) = Box(
    Modifier.padding(horizontal = 16.dp).widthIn(max = 480.dp).box(BAR, 18.dp).semantics { liveRegion = LiveRegionMode.Polite }.padding(horizontal = 18.dp, vertical = 14.dp),
    Alignment.Center,
) { Text(words, TextLook.sheetWords, Color.White, align = TextAlign.Center) }

@Composable
private fun Modifier.touched(role: Role, isAble: Boolean, corner: Dp, onPress: () -> Unit) =
    clickable(null, remember(corner) { PressedIndication(Color.White, corner) }, isAble, role = role, onClick = onPress)

/**
 * White clock and signs in Android's bars for as long as a page on black is there.
 *
 * @param isAtTop nothing stands above the page. Otherwise the clock stands on that and not on the black.
 */
@Composable
private fun LightSigns(isAtTop: Boolean) {
    val activity = LocalActivity.current ?: return
    DisposableEffect(activity, isAtTop) {
        Bars.come(activity, isAtTop)
        onDispose { Bars.go(activity) }
    }
}

private object Bars {
    private class Before(val signs: Int, var count: Int)

    /** Two such pages can be there at once while one comes after the other. */
    private val before = WeakHashMap<Window, Before>()

    fun come(activity: Activity, isAtTop: Boolean) {
        val window = activity.window
        before[window]?.let {
            it.count++
            return
        }
        val were = signs(window)
        before[window] = Before(were, 1)
        set(window, if (isAtTop) 0 else were and OF_STATUS_BAR)
    }

    fun go(activity: Activity) {
        val its = before[activity.window] ?: return
        if (--its.count > 0) return
        before.remove(activity.window)
        set(activity.window, its.signs)
    }

    /** The bit for the bar at the top, in the newer and in the older form. */
    @Suppress("DEPRECATION")
    private val OF_STATUS_BAR = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) APPEARANCE_LIGHT_STATUS_BARS else View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR

    /** The bits that ask for dark signs. */
    private fun signs(window: Window): Int =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) (window.insetsController?.systemBarsAppearance ?: 0) and (APPEARANCE_LIGHT_STATUS_BARS or APPEARANCE_LIGHT_NAVIGATION_BARS) else old(window) and OLD_DARK

    private fun set(window: Window, signs: Int) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) window.insetsController?.setSystemBarsAppearance(signs, APPEARANCE_LIGHT_STATUS_BARS or APPEARANCE_LIGHT_NAVIGATION_BARS)
        else setOld(window, old(window) and OLD_DARK.inv() or signs)
    }

    // Android 10 knows only these flags.
    @Suppress("DEPRECATION")
    private const val OLD_DARK = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR

    @Suppress("DEPRECATION")
    private fun old(window: Window) = window.decorView.systemUiVisibility

    @Suppress("DEPRECATION")
    private fun setOld(window: Window, flags: Int) {
        window.decorView.systemUiVisibility = flags
    }
}
