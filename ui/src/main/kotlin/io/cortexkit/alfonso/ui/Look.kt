package io.cortexkit.alfonso.ui

import android.content.Context
import android.content.res.Configuration.UI_MODE_NIGHT_MASK
import android.content.res.Configuration.UI_MODE_NIGHT_YES
import android.content.res.Resources
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.selection.LocalTextSelectionColors
import androidx.compose.foundation.text.selection.TextSelectionColors
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.design.Face
import io.cortexkit.alfonso.design.R
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.isFromRight
import io.cortexkit.alfonso.words.textsOf
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.FutureTask
import kotlinx.coroutines.flow.first

/**
 * What every screen stands in: the colors, the sentences, the clock and the faces, and the place where a sheet or a menu opens over the
 * page. There is one, around everything that the activity shows. A test puts one around a single page.
 *
 * @param moments the time, for everything that says how long ago something was.
 * @param faces the pictures of the Fonsos.
 * @param above what stands above every page, and above every sheet as well: the way back to a call, see [BarOfCall]. It keeps clear of Android's
 *   status bar by itself. As long as it draws nothing, the page has the whole screen.
 */
@Composable
fun AlfonsoLook(moments: Moments, faces: Faces, above: @Composable () -> Unit = {}, content: @Composable () -> Unit) {
    InLook(moments, faces, remember { Overlays() }, isOnPaper = true, above, content)
}

/**
 * The same for a window that lies over another app. It has no paper, so that app stays visible around the sheet that stands here.
 *
 * @param isOpen with false the sheet goes the way it came.
 * @param onGone nothing stands here any more, so the window can go without anybody seeing it.
 */
@Composable
fun AlfonsoOver(moments: Moments, faces: Faces, isOpen: Boolean, onGone: () -> Unit, content: @Composable () -> Unit) {
    val overlays = remember { Overlays() }
    val gone by rememberUpdatedState(onGone)
    if (!isOpen) LaunchedEffect(overlays) {
        snapshotFlow { overlays.open.isEmpty() }.first { it }
        gone()
    }
    InLook(moments, faces, overlays, isOnPaper = false) { if (isOpen) content() }
}

@Composable
private fun InLook(moments: Moments, faces: Faces, overlays: Overlays, isOnPaper: Boolean, above: @Composable () -> Unit = {}, content: @Composable () -> Unit) {
    val context = LocalContext.current
    // Android gives the same resources other colors and words when the person changes the look or the language.
    val configuration = LocalConfiguration.current
    val look = remember(context, configuration) { Look(context) }
    moments.Runs()
    val real = LocalClipboard.current
    val areWaysOpen = WaysOut.areOpen
    val clipboard = remember(real, areWaysOpen) { WaysOut.clipboard(real) }
    CompositionLocalProvider(
        LocalLook provides look,
        LocalMoments provides moments,
        LocalFaces provides faces,
        LocalOverlays provides overlays,
        LocalIndication provides look.pressed,
        LocalTextSelectionColors provides look.selection,
        // Nobody else may ask for the direction of the phone, which can speak another language than the app.
        LocalLayoutDirection provides look.direction,
        LocalClipboard provides clipboard,
    ) {
        val taken = remember { TakenAbove() }
        Column(Modifier.fillMaxSize().then(if (isOnPaper) Modifier.background(look.colors.paper) else Modifier)) {
            Box(Modifier.onSizeChanged { taken.height = it.height }) { above() }
            CompositionLocalProvider(LocalTakenAbove provides taken) {
                Box(Modifier.weight(1f).fillMaxWidth().consumeWindowInsets(taken).then(with(WaysOut) { Modifier.keepsWordsInside() })) {
                    overlays.Page(content)
                    overlays.Over()
                }
            }
        }
    }
}

/** What stands above the page has kept clear of Android's status bar already, so the page doesn't do it a second time. */
@Stable
internal class TakenAbove : WindowInsets {
    var height by mutableIntStateOf(0)

    override fun getTop(density: Density) = height
    override fun getLeft(density: Density, layoutDirection: LayoutDirection) = 0
    override fun getRight(density: Density, layoutDirection: LayoutDirection) = 0
    override fun getBottom(density: Density) = 0
}

/** The colors, by what they are for. `design/` says it for each. */
@Immutable
class Colors internal constructor(resources: Resources) {
    val paper = resources.color(R.color.paper)
    val ink = resources.color(R.color.ink)
    val soft = resources.color(R.color.soft)
    val faint = resources.color(R.color.faint)
    val card = resources.color(R.color.card)
    val dock = resources.color(R.color.dock)
    val reply = resources.color(R.color.reply)
    val chosen = resources.color(R.color.chosen)
    val hairline = resources.color(R.color.hairline)
    val amber = resources.color(R.color.amber)
    val wash = resources.color(R.color.wash)
    val washLine = resources.color(R.color.wash_line)
    val brick = resources.color(R.color.brick)
    val moss = resources.color(R.color.moss)
    val link = resources.color(R.color.link)
    val button = resources.color(R.color.button)
    val onButton = resources.color(R.color.on_button)
    val onBadge = resources.color(R.color.on_badge)

    private fun Resources.color(id: Int) = Color(getColor(id, null))
}

/** Colors, texts and typefaces for one configuration of the phone. */
@Immutable
internal class Look(context: Context) {
    val colors = Colors(context.resources)
    val texts = textsOf(context.resources)
    val pressed = PressedIndication(colors.ink)
    val selection = TextSelectionColors(handleColor = colors.amber, backgroundColor = colors.amber.copy(alpha = 0.3f))
    /** The direction of the app's own language, for every page. */
    val direction = if (isFromRight(context.resources)) LayoutDirection.Rtl else LayoutDirection.Ltr
    val isDark = context.resources.configuration.uiMode and UI_MODE_NIGHT_MASK == UI_MODE_NIGHT_YES
    private val app = context.applicationContext
    private val resources = context.resources
    private val styles = ConcurrentHashMap<TextLook, TextStyle>()

    fun style(look: TextLook): TextStyle = styles.getOrPut(look) {
        TextStyle(
            fontFamily = when (look.face) {
                Face.PHONE -> FontFamily.Default
                Face.CODE -> FontFamily.Monospace
                // It holds its weight already.
                Face.VOICE, Face.LABEL -> FontFamily(Typefaces.of(app, look.face, look.weight))
            },
            fontWeight = if (look.face.resource == null) FontWeight(look.face.weightFor(look.weight)) else null,
            fontSize = look.sizeSp(resources).sp,
            lineHeight = look.lineSp(resources)?.sp ?: TextUnit.Unspecified,
            letterSpacing = if (look.spacing == 0f) TextUnit.Unspecified else look.spacing.em,
            // The pictures have half of the room above the letters and half below them, also in the first and the last line.
            lineHeightStyle = LineHeightStyle(LineHeightStyle.Alignment.Center, LineHeightStyle.Trim.None),
        )
    }
}

/**
 * The app's own typefaces, each read from its file once in the life of the process. [load] belongs into the start of the app: then the
 * files are read on another thread, and the first page finds them ready.
 */
object Typefaces {
    private val ready = ConcurrentHashMap<Pair<Face, Int>, FutureTask<android.graphics.Typeface>>()

    /** Reads all of them. Not on the main thread. */
    fun load(context: Context) {
        for (weight in listOf(400, 500, 600)) of(context, Face.VOICE, weight)
        for (weight in listOf(500, 600, 700)) of(context, Face.LABEL, weight)
    }

    /** For what is drawn without a part, such as the numbers in the dock. Whoever comes while another thread is reading waits for it instead of reading as well. */
    fun of(context: Context, face: Face, weight: Int): android.graphics.Typeface {
        val mine = FutureTask { face.typeface(context, weight) }
        val task = ready.putIfAbsent(face to weight, mine) ?: mine.also { it.run() }
        return task.get()
    }
}

/** For the few words that stand out among others in the phone's typeface. */
internal val strong get() = FontWeight(Face.PHONE.weightFor(600))

/** What stands above the page, for the few that ask Android for the height of its bars themselves instead of keeping clear of what is left of them. */
internal val LocalTakenAbove = staticCompositionLocalOf { TakenAbove() }

internal val LocalLook = staticCompositionLocalOf<Look> { error("A part stands outside of AlfonsoLook") }
internal val LocalFaces = staticCompositionLocalOf<Faces> { error("A part stands outside of AlfonsoLook") }
internal val LocalMoments = staticCompositionLocalOf<Moments> { error("A part stands outside of AlfonsoLook") }

/** The colors for the few things that a page draws itself, such as a picture of its own. */
val colors: Colors
    @Composable @ReadOnlyComposable get() = LocalLook.current.colors
