package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.State
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import kotlin.math.roundToInt

// Something that somebody has published and that can be installed. Its title is only what its publisher calls it, so whoever has published it
// always stands right below.

/**
 * The picture of a package, or the sign of its kind.
 *
 * @property picture null when it has none. While it's still being read there's the sign.
 */
@Immutable
data class PackageSign(val sign: Sign, val picture: State<ImageBitmap?>? = null)

/**
 * Who has published something, with what stands behind it: "CortexKit · Version 1.0.0".
 *
 * @property seal what the seal before the words means, for somebody who listens: "Verified first-party version". Null when the registry hasn't
 *   certified it. **The name alone never brings the seal.**
 */
@Immutable
data class Publisher(val words: Words, val seal: Words? = null)

/** The line of a [Publisher] by itself. */
@Composable
fun PublisherLine(of: Publisher) = PublishedBy(of, Modifier.semantics(mergeDescendants = true) {})

@Composable
internal fun PublishedBy(of: Publisher, modifier: Modifier = Modifier) = Row(modifier, Arrangement.spacedBy(5.dp)) {
    if (of.seal != null) Seal(of.seal, 15.dp)
    Text(of.words, TextLook.toolDetail, colors.soft)
}

/** A full seal with a tick in the color of the ground. */
@Composable
private fun Seal(means: Words, size: Dp) {
    val fill = colors.soft
    val tick = colors.card
    Spacer(
        Modifier.padding(top = 1.5.dp).semantics { contentDescription = means.said }.size(size).drawWithCache {
            val part = this.size.width / 24
            onDrawBehind {
                scale(part, part, Offset.Zero) {
                    drawPath(SEAL, fill)
                    drawPath(TICK, tick, style = Stroke(2.2f, cap = StrokeCap.Round, join = StrokeJoin.Round))
                }
            }
        },
    )
}

private val SEAL by lazy(LazyThreadSafetyMode.PUBLICATION) {
    PathParser().parsePathString(
        "M12 3.5l2.3 1.7 2.8-.2.9 2.7 2.3 1.7-.9 2.6.9 2.7-2.3 1.6-.9 2.7-2.8-.1-2.3 1.7-2.3-1.7-2.8.1-.9-2.7-2.3-1.6.9-2.7-.9-2.6 2.3-1.7.9-2.7 2.8.2z",
    ).toPath()
}
private val TICK by lazy(LazyThreadSafetyMode.PUBLICATION) { PathParser().parsePathString("M8.8 12l2.2 2.2 4.2-4.3").toPath() }

@Composable
private fun OnPackage(of: PackageSign, size: Dp, modifier: Modifier = Modifier) {
    val picture = of.picture ?: return Drawn(of.sign, size, colors.ink, modifier)
    // Read while composing and not while drawing: until it's there the sign stands in its place, and that's another part.
    val image = picture.value ?: return Drawn(of.sign, size, colors.ink, modifier)
    Spacer(modifier.size(size).drawBehind { whole(image) })
}

/** As large as fits, and never pulled out of its form. */
private fun DrawScope.whole(image: ImageBitmap) {
    val part = minOf(size.width / image.width, size.height / image.height)
    val wide = (image.width * part).roundToInt()
    val high = (image.height * part).roundToInt()
    val at = IntOffset(((size.width - wide) / 2).roundToInt(), ((size.height - high) / 2).roundToInt())
    drawImage(image, dstOffset = at, dstSize = IntSize(wide, high), filterQuality = FilterQuality.Medium)
}

/**
 * A package in a list of them. The whole row is one touch and one sentence.
 *
 * @param by null when nobody knows who has published it.
 * @param summary what its publisher says about it.
 * @param stands its kind and where it's used: "Flow · Used by 4 Fonsos".
 * @param news something about it that the person can do: "Update available".
 */
@Composable
fun PackageRow(of: PackageSign, title: Words, onTap: () -> Unit, by: Publisher? = null, summary: Words? = null, stands: Words? = null, news: Words? = null) {
    val look = colors
    Row(
        Modifier.pressed(Press.Yes, 13.dp, inside = 4.dp, onPress = onTap).padding(horizontal = 16.dp, vertical = 13.dp), verticalAlignment = Alignment.CenterVertically,
    ) {
        OnPackage(of, 20.dp, Modifier.align(Alignment.Top).padding(top = 1.dp))
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(title, TextLook.cardTitle, look.ink)
            if (by != null) PublishedBy(by)
            if (summary != null) Text(summary, TextLook.second, look.ink, Modifier.padding(top = 3.dp))
            if (stands != null) Text(stands, TextLook.toolDetail, look.soft, Modifier.padding(top = 4.dp))
            if (news != null) Text(news, TextLook.label, look.link, Modifier.padding(top = 4.dp))
        }
        Spacer(Modifier.width(8.dp))
        Drawn(Sign.Arrow, 17.dp, look.faint)
    }
}

/**
 * What a page or a sheet about one package begins with.
 *
 * @param kind what it is: "Flow". Without it the sign stands before the title, as in a sheet, whose own title says already what it is.
 * @param id its exact name. Two packages can have the same title.
 * @param summary its publisher's own words, one paragraph below the other.
 */
@Composable
fun PackageHead(of: PackageSign, title: Words, by: Publisher?, id: Words?, kind: Words? = null, summary: List<Revealed> = emptyList()) {
    val sides = Modifier.fillMaxWidth().padding(start = 22.dp, end = 22.dp, bottom = 12.dp)
    if (kind == null) return Box(sides) { PackageWords(of, title, by, id, summary) }
    val look = colors
    Column(sides) {
        Row(Modifier.semantics(mergeDescendants = true) {}, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            OnPackage(of, 20.dp)
            Text(kind, TextLook.option, look.ink)
        }
        if (by != null) Box(Modifier.padding(top = 2.dp)) { PublisherLine(by) }
        Text(title, TextLook.sheetTitle, look.ink, Modifier.padding(top = 9.dp).semantics { heading() })
        for (words in summary) Box(Modifier.padding(top = 4.dp)) { Paragraph(words, Letters.Body) }
        if (id != null) Text(id, TextLook.code, look.soft, Modifier.padding(top = 5.dp))
    }
}

/**
 * A package at the head of a card, or below the title of a sheet.
 *
 * @param mark what happens to it: "Will install".
 */
@Composable
fun PackageWords(of: PackageSign, title: Words, by: Publisher?, id: Words? = null, summary: List<Revealed> = emptyList(), mark: CardMark? = null) {
    val look = colors
    Row(Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}) {
        OnPackage(of, 20.dp, Modifier.padding(top = 1.dp))
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) {
                Text(title, TextLook.cardTitle, look.ink)
                if (mark != null) Badge(mark.words, mark.tone)
            }
            if (by != null) PublishedBy(by)
            if (id != null) Text(id, TextLook.code, look.soft)
            for (words in summary) Box(Modifier.padding(top = 3.dp)) { Paragraph(words, Letters.Small, Tone.Soft) }
        }
    }
}

/** What is new in one version, each change a point of its own. Without a [version] they're all about the one in the heading. */
@Immutable
data class NewIn(val version: Words?, val changes: List<Revealed>)

/**
 * A publisher's own list of what is new. It's drawn as plain text, with its author beside the heading, so that nobody takes it for something that a
 * computer has found out.
 *
 * @param of the package, when more than one stands on the page.
 * @param note small words below the list: "Earlier changes may be missing."
 */
@Composable
fun NewsCard(title: Words, by: Words, versions: List<NewIn>, of: Words? = null, note: Words? = null) = Card {
    val look = colors
    if (of != null) Text(of, TextLook.second, look.soft, Modifier.padding(bottom = 3.dp))
    WordsAndEnd(
        words = { Text(title, TextLook.cardTitle, look.ink, Modifier.semantics { heading() }) },
        end = { Text(by, TextLook.toolDetail, look.soft) },
    )
    val line = look.hairline
    // As high as the first line of the words, whatever their size is, so that the dot stands in its middle.
    val high = with(LocalDensity.current) { LocalLook.current.style(TextLook.second).lineHeight.toDp() }
    Column(
        Modifier.padding(top = 8.dp).fillMaxWidth().drawBehind {
            val wide = 2.dp.toPx()
            drawRect(line, Offset(if (layoutDirection == LayoutDirection.Rtl) size.width - wide else 0f, 0f), Size(wide, size.height))
        }.padding(start = 12.dp),
        Arrangement.spacedBy(8.dp),
    ) {
        for (one in versions) Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
            if (one.version != null) Text(one.version, TextLook.label, look.soft)
            for (change in one.changes) Row(horizontalArrangement = Arrangement.spacedBy(9.dp)) {
                Box(Modifier.size(4.dp, high), Alignment.Center) { Spacer(Modifier.size(4.dp).drawBehind { drawCircle(look.soft) }) }
                Box(Modifier.weight(1f)) { Paragraph(change, Letters.Second) }
            }
        }
    }
    if (note != null) Text(note, TextLook.toolDetail, look.soft, Modifier.padding(top = 9.dp))
}

/** A Fonso in [FonsoChips]. */
@Immutable
data class ChipOf(val key: String, val of: Named.Fonso)

/**
 * Many Fonsos in little room: a face and a name for each, beside each other and in as many lines as they need.
 *
 * @param more a last chip that shows the rest: "Show all 44".
 * @param onPress leads to one of them. Null when they are only read.
 */
@Composable
fun FonsoChips(fonsos: List<ChipOf>, onPress: ((String) -> Unit)?, more: Words? = null, onMore: () -> Unit = {}) {
    FlowRow(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 12.dp), Arrangement.spacedBy(7.dp), if (onPress == null) Arrangement.spacedBy(7.dp) else Arrangement.Top, Alignment.CenterVertically) {
        for (one in fonsos) FonsoChip(one, onPress)
        if (more != null) {
            val chip = Modifier.box(colors.chosen, 17.dp).pressed(Press.Yes, 17.dp, onPress = onMore)
            // The others need no room for a finger when they are only read, and then this one has to make its own.
            Box(Modifier.roomForFinger()) { Box(chip.heightIn(min = 34.dp).padding(horizontal = 13.dp, vertical = 6.dp), Alignment.Center) { Text(more, TextLook.state, colors.ink) } }
        }
    }
}

@Composable
private fun FonsoChip(one: ChipOf, onPress: ((String) -> Unit)?) {
    val look = colors
    val shape = Modifier.box(look.card, 17.dp, look.hairline)
    val touch = if (onPress == null) shape.semantics(mergeDescendants = true) {} else shape.pressed(Press.Yes, 17.dp) { onPress(one.key) }
    Box(if (onPress == null) Modifier else Modifier.roomForFinger()) {
        Row(touch.heightIn(min = 34.dp).padding(start = 6.dp, end = 13.dp, top = 4.dp, bottom = 4.dp), Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
            Face(one.of.face, FaceSize.Choice)
            Column {
                Text(say(one.of.name), TextLook.state, look.ink)
                one.of.apart?.let { Text(exact(it), TextLook.code, look.soft) }
            }
        }
    }
}

/**
 * One line of what something may do: "Can read", and beside it what that is, over as many lines as it needs. For a [RowsCard], which draws the
 * lines between them. When the letters are large the values stand below the name.
 *
 * @param values each on a line of its own.
 * @param sign the names of all rows of a card begin at the same place, whether they have one or not.
 */
@Composable
fun MayRow(name: Words, values: List<Words>, sign: Sign? = null) = Row(
    Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.padding(horizontal = 16.dp, vertical = 11.dp),
) {
    val size = LocalDensity.current.fontScale
    Box(Modifier.padding(top = 1.dp, end = 12.dp).width(20.dp)) { if (sign != null) Drawn(sign, 18.dp, colors.soft) }
    val said = @Composable { for (value in values) Text(value, TextLook.second, colors.ink) }
    if (size > LARGEST_BESIDE) Column(Modifier.weight(1f)) {
        Text(name, TextLook.second, colors.soft)
        said()
    } else {
        Text(name, TextLook.second, colors.soft, Modifier.width((84 * maxOf(1f, size)).dp))
        Spacer(Modifier.width(8.dp))
        Column(Modifier.weight(1f)) { said() }
    }
}

/** With larger letters than this the name and its value have no room beside each other. */
private const val LARGEST_BESIDE = 1.3f
