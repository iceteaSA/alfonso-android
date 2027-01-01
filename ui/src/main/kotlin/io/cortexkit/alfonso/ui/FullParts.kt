package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import kotlin.math.roundToInt

// The parts of pages with one thing to do.

/** The app does something, and the person can only wait. TalkBack says it by itself when the words change. */
@Composable
fun Waiting(words: Words, second: Words? = null) {
    Column(
        Modifier.fillMaxWidth().padding(top = 116.dp, start = 22.dp, end = 22.dp).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Wheel(24.dp)
        Text(words, TextLook.waiting, colors.ink, Modifier.padding(top = 16.dp), TextAlign.Center)
        if (second != null) Text(second, TextLook.toolDetail, colors.soft, Modifier.padding(top = 8.dp), TextAlign.Center)
    }
}

/** A drawing of the app at the head of a page. TalkBack doesn't hear of it, because it says nothing that the words don't. */
@Composable
fun Drawing(resource: Int, size: Dp = 150.dp) {
    val faces = LocalFaces.current
    val picture = remember(faces, resource) { faces.drawing(resource) }
    Box(Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 22.dp), Alignment.Center) {
        Spacer(
            Modifier.size(size).drawBehind {
                val image = picture.value ?: return@drawBehind
                val scale = minOf(this.size.width / image.width, this.size.height / image.height)
                val wide = (image.width * scale).roundToInt()
                val high = (image.height * scale).roundToInt()
                val at = IntOffset(((this.size.width - wide) / 2).roundToInt(), ((this.size.height - high) / 2).roundToInt())
                drawImage(image, dstOffset = at, dstSize = IntSize(wide, high), filterQuality = FilterQuality.Medium)
            },
        )
    }
}

/**
 * Words that a person carries to another device, one below the other with their numbers. TalkBack stops at each.
 *
 * @param isInTwo there are many, so they stand in two columns. The second one goes on where the first one ends.
 */
@Composable
fun NumberedWords(words: List<Words>, isInTwo: Boolean = false) = Card {
    // Half of a card is too narrow for a long word in large letters.
    if (!isInTwo || LocalDensity.current.fontScale > 1.3f) return@Card Numbered(words, 0)
    val half = (words.size + 1) / 2
    Row {
        for (from in listOf(0, half)) {
            // TalkBack reads one half after the other, and not across.
            Column(Modifier.weight(1f).semantics { isTraversalGroup = true }) { Numbered(words.subList(from, minOf(from + half, words.size)), from) }
        }
    }
}

@Composable
private fun Numbered(words: List<Words>, from: Int) = words.forEachIndexed { at, one ->
    Row(Modifier.semantics(mergeDescendants = true) {}, Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
        Text(own("${from + at + 1}."), TextLook.state, colors.soft, Modifier.widthIn(min = 20.dp), TextAlign.End)
        Text(one, TextLook.fourWords, colors.ink)
    }
}

/**
 * The picture of the camera, with the frame in which a code belongs.
 *
 * @param besides how much of the window's height the page needs for everything else.
 * @param camera what Android draws there. It can come later than the page.
 */
@Composable
fun Viewfinder(besides: Dp = 320.dp, camera: @Composable () -> Unit) {
    // Lower on a small phone, so that the button below it is in sight.
    val window = LocalWindowInfo.current.containerSize.height
    val high = with(LocalDensity.current) { (window.toDp() - besides).coerceIn(250.dp, 400.dp) }
    Box(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 14.dp).fillMaxWidth().height(high).clip(RoundedCornerShape(18.dp))
            .drawWithContent {
                drawRect(GROUND)
                drawContent()
                val side = 210.dp.toPx()
                val width = 3.dp.toPx()
                drawRoundRect(Color.White, Offset((size.width - side) / 2, (size.height - side) / 2), Size(side, side), CornerRadius(22.dp.toPx()), Stroke(width))
            },
        propagateMinConstraints = true,
    ) { camera() }
}

/** Behind the picture of a camera until it comes, in the light look as well as in the dark one. */
internal val GROUND = Color(0xff2b2a28)

/**
 * What stands in place of a whole page when something has failed for good. For a list with nothing in it there's [Empty], which is
 * nobody's failure and looks friendlier.
 *
 * @param button what can be done now.
 */
@Composable
fun Failed(title: Words, words: Words?, button: @Composable () -> Unit) = Column(Modifier.fillMaxWidth().padding(top = 132.dp)) {
    val sides = Modifier.fillMaxWidth().padding(horizontal = 22.dp)
    Text(title, TextLook.failedTitle, colors.ink, sides.semantics { heading() }, TextAlign.Center)
    if (words != null) Text(words, TextLook.toolDetail, colors.soft, sides.padding(top = 8.dp), TextAlign.Center)
    Spacer(Modifier.size(26.dp))
    button()
}
