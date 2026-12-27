package io.cortexkit.alfonso.ui

import android.content.res.Resources
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.drawable.AdaptiveIconDrawable
import android.os.Handler
import android.os.Looper
import android.util.LruCache
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.core.graphics.createBitmap
import io.cortexkit.alfonso.design.TextLook
import java.lang.ref.WeakReference
import java.util.concurrent.Executor
import kotlin.math.roundToInt

/**
 * The picture of a Fonso.
 *
 * @property file the name of its finished picture, without a folder. Without one there's a quiet circle.
 * @property color the Fonso's color as 0xffrrggbb, if it's known.
 */
@Immutable
data class FaceOf(val file: String?, val color: Int? = null)

/** The sizes in which a face stands somewhere. The app tells the core how large to draw it for them, so a larger one here needs a larger one there, too. */
enum class FaceSize(internal val size: Dp) {
    /** In a line of small letters. */
    Line(18.dp),

    /** In a row of a [Menu]. */
    Choice(22.dp), Small(32.dp),

    /** On the round button beside a [BarField]. */
    Bar(36.dp), Row(38.dp),

    /** At the top of a [FootPanel]. */
    Panel(46.dp), Large(56.dp), Page(96.dp)
}

/** Where the pictures come from. There is one for the whole app. */
interface Faces {
    /** The picture, or null until it's there. It never waits for the storage. */
    fun picture(file: String): State<ImageBitmap?>

    /** One of the app's own drawings, by its resource. */
    fun drawing(resource: Int): State<ImageBitmap?>

    /** The mark of a provider, by its name in the Model Catalog. */
    fun mark(provider: String): State<MarkOfProvider>

    /** The signs for [Icon], or null until they're there. They are read when a page needs one for the first time, and then stay. */
    fun icons(): State<Icons?>
}

/**
 * The faces that the core has made. The pictures are read away from the main thread, and those that were shown last stay in memory. One that
 * somebody still shows is never read a second time, however many others have come since.
 *
 * @param read reads the file of this name. Null when it isn't there or isn't a whole picture. The core writes them in a form of its own, which
 *   Android's reader doesn't know.
 * @param reads runs the reading, one after the other.
 * @param isGone hears of a file that isn't there or can't be read, once for each time that it's asked for anew.
 */
class PicturesOf(
    private val resources: Resources, private val read: (file: String) -> Bitmap?, private val reads: Executor, private val isGone: (file: String) -> Unit,
) : Faces {
    private class Picture : State<ImageBitmap?> {
        override var value by mutableStateOf<ImageBitmap?>(null)
        var isMissing = false
    }

    private val main = Handler(Looper.getMainLooper())
    private val kept = object : LruCache<String, Picture>(MOST) {
        override fun sizeOf(key: String, value: Picture) = value.value?.let { it.width * it.height * 4 } ?: 1
    }

    /** Every picture that somebody holds. The dock holds those of all Fonsos, and the page above it has to have the same one at once. */
    private val inUse = HashMap<String, WeakReference<Picture>>()

    override fun picture(file: String): State<ImageBitmap?> {
        kept[file]?.let { if (!it.isMissing) return it }
        inUse[file]?.get()?.let { if (!it.isMissing) return it }
        val new = Picture()
        kept.put(file, new)
        inUse.values.removeAll { it.get() == null }
        inUse[file] = WeakReference(new)
        reads.execute {
            val bitmap = read(file)
            // The same picture stands large on the board and small in the dock. Without this a small one loses thin lines.
            bitmap?.setHasMipMap(true)
            bitmap?.prepareToDraw()
            main.post {
                if (bitmap == null) {
                    new.isMissing = true
                    isGone(file)
                } else {
                    // Out before it and in again after it, because it weighs something only now.
                    val isKept = kept[file] === new
                    if (isKept) kept.remove(file)
                    new.value = bitmap.asImageBitmap()
                    if (isKept) kept.put(file, new)
                }
            }
        }
        return new
    }

    /** Not kept: a page with one is seen once. */
    override fun drawing(resource: Int): State<ImageBitmap?> {
        val new = Picture()
        reads.execute {
            val image = drawn(resources, resource)
            main.post { new.value = image }
        }
        return new
    }

    /** Kept for as long as the app lives: a person has a handful of providers, and a mark is a few lines. */
    private val marks = HashMap<String, State<MarkOfProvider>>()

    override fun mark(provider: String): State<MarkOfProvider> = marks.getOrPut(provider) {
        val new = mutableStateOf<MarkOfProvider>(MarkOfProvider.Coming)
        reads.execute {
            val mark = markOfProvider(resources.assets, provider)
            main.post { new.value = mark }
        }
        new
    }

    private val signs by lazy(LazyThreadSafetyMode.NONE) {
        mutableStateOf<Icons?>(null).also { new ->
            reads.execute {
                val icons = Icons.read(resources)
                main.post { new.value = icons }
            }
        }
    }

    override fun icons(): State<Icons?> = signs

    /** The phone has left its account, and nobody's face may stay. */
    fun forget() {
        kept.evictAll()
        inUse.clear()
    }

    private companion object {
        /** Bytes. That's about fifty faces of a list on a sharp display. */
        const val MOST = 6 * 1024 * 1024
    }
}

/**
 * A drawing as pixels, whether it's a picture or made of lines. An icon of the app gets the shape that icons have on this phone, and a thin
 * edge, because a light one couldn't be told from the paper. Not on the main thread.
 */
fun drawn(resources: Resources, resource: Int): ImageBitmap {
    val drawable = resources.getDrawable(resource, null)
    val bitmap = createBitmap(drawable.intrinsicWidth, drawable.intrinsicHeight)
    val canvas = Canvas(bitmap)
    drawable.setBounds(0, 0, bitmap.width, bitmap.height)
    drawable.draw(canvas)
    if (drawable is AdaptiveIconDrawable) {
        val edge = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            style = Paint.Style.STROKE
            strokeWidth = resources.displayMetrics.density * 1.5f
            color = EDGE
        }
        canvas.drawPath(drawable.iconMask, edge)
    }
    return bitmap.asImageBitmap()
}

/** Black, and only a little of it. */
private const val EDGE = 0x24000000

/**
 * A Fonso's face. Its place is there from the beginning, and while a new picture is read, the old one stays.
 *
 * @param whose for a place in which one Fonso follows the other. Then the picture of the one before never stands in for this one.
 */
@Composable
fun Face(of: FaceOf, size: FaceSize = FaceSize.Row, whose: String? = null) = FaceIn(of, Modifier.size(size.size), whose)

/**
 * The same in a place whose size is only known when it's measured.
 *
 * @param meanwhile another size of the same picture for as long as this one isn't there. Both fill the same place, so nothing jumps when it comes.
 */
@Composable
internal fun FaceIn(of: FaceOf, modifier: Modifier, whose: String?, meanwhile: FaceOf? = null) {
    val faces = LocalFaces.current
    val quiet = colors.chosen
    val picture = of.file?.let { file -> remember(faces, file) { faces.picture(file) } }
    val smaller = meanwhile?.file?.takeIf { it != of.file }?.let { file -> remember(faces, file) { faces.picture(file) } }
    val before = remember(whose) { Before() }
    Spacer(
        modifier.drawBehind {
            // Read while drawing: a picture that arrives draws its own place anew and nothing else.
            val image = picture?.value ?: before.image.takeIf { of.file != null } ?: smaller?.value
            before.image = image
            if (image == null) {
                if (of.file == null) drawCircle(of.color?.let { Color(it).copy(alpha = 0.25f) } ?: quiet)
                return@drawBehind
            }
            // As high or as wide as the place, and never torn out of its shape.
            val scale = minOf(this.size.width / image.width, this.size.height / image.height)
            val wide = (image.width * scale).roundToInt()
            val high = (image.height * scale).roundToInt()
            val at = IntOffset(((this.size.width - wide) / 2).roundToInt(), ((this.size.height - high) / 2).roundToInt())
            drawImage(image, dstOffset = at, dstSize = IntSize(wide, high), filterQuality = FilterQuality.Medium)
        },
    )
}

/** Not a state, because nothing has to be drawn when it changes. */
private class Before {
    var image: ImageBitmap? = null
}

/** Where the pictures come from, for something that draws many of them by itself, such as the dock. Everything else takes a [Face]. */
val faces: Faces
    @Composable @ReadOnlyComposable get() = LocalFaces.current

/**
 * Several faces that lie a little over each other, such as those of all who are meant by something. TalkBack says none of them, so the words beside them
 * have to say how many they are.
 *
 * @param more how many aren't here because they have no room.
 */
@Composable
fun FacesTogether(faces: List<FaceOf>, more: Words? = null) {
    val (ring, ground) = colors.card to colors.paper
    Layout(
        {
            for (face in faces) Box(Modifier.drawBehind { drawRing(ring, ground) }.padding(2.dp)) { Face(face, FaceSize.Small) }
            if (more != null) Box(Modifier.drawBehind { drawRing(ring, ground) }.heightIn(min = 36.dp).widthIn(min = 36.dp).padding(horizontal = 6.dp), Alignment.Center) { Text(more, TextLook.meta, colors.soft) }
        },
        Modifier.clearAndSetSemantics {},
    ) { measurables, constraints ->
        val all = measurables.map { it.measure(constraints.copy(minWidth = 0, minHeight = 0)) }
        val over = 8.dp.roundToPx()
        layout(all.sumOf { it.width } - over * (all.size - 1).coerceAtLeast(0), all.maxOfOrNull { it.height } ?: 0) {
            var x = 0
            for (one in all) {
                one.placeRelative(x, 0)
                x += one.width - over
            }
        }
    }
}

private fun DrawScope.drawRing(ring: Color, ground: Color) {
    drawRoundRect(ring, cornerRadius = CornerRadius(size.height / 2))
    val edge = 2.dp.toPx()
    drawRoundRect(ground, Offset(edge, edge), Size(size.width - 2 * edge, size.height - 2 * edge), CornerRadius(size.height / 2 - edge))
}
