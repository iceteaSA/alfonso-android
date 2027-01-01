package io.cortexkit.alfonso.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * On or off, at once. While the change is under way it shows the old state and a wheel beside it.
 *
 * @param name what it switches. TalkBack says it, because the words beside it are another thing for it.
 */
@Composable
internal fun Switch(on: Boolean, name: Words, onChange: (Boolean) -> Unit, press: Press = Press.Yes, tone: Tone = Tone.Moss) {
    val look = colors
    val place by animateFloatAsState(if (on) 1f else 0f, tween(150), label = "switch")
    Row(verticalAlignment = Alignment.CenterVertically) {
        if (press == Press.UnderWay) {
            Wheel()
            Spacer(Modifier.size(8.dp))
        }
        Box(
            Modifier.semantics {
                contentDescription = name.said
                toggleableState = ToggleableState(on)
            }.roomForFinger().pressed(press, 14.dp, Role.Switch) { onChange(!on) }.alpha(if (press.isPale) 0.35f else 1f),
            Alignment.Center,
        ) {
            Spacer(
                Modifier.size(46.dp, 27.dp).drawBehind {
                    drawRoundRect(if (on) tone.color(look) else look.chosen, cornerRadius = CornerRadius(size.height / 2))
                    val radius = 10.5.dp.toPx()
                    val edge = size.height / 2
                    val along = edge + (size.width - 2 * edge) * if (layoutDirection == LayoutDirection.Rtl) 1 - place else place
                    drawCircle(Color.White, radius, Offset(along, edge))
                },
            )
        }
    }
}

/** A box with a tick, for several things of a list. The row around it is what's pressed. */
@Composable
internal fun CheckBox(on: Boolean, isPartlyOn: Boolean = false, paleTick: Boolean = false) {
    val look = colors
    Spacer(
        Modifier.size(20.dp).drawBehind {
            val corner = CornerRadius(5.5.dp.toPx())
            val alpha = if (paleTick) 0.45f else 1f
            if (on || isPartlyOn) drawRoundRect(look.amber.copy(alpha = look.amber.alpha * alpha), cornerRadius = corner) else ring(look.faint, corner)
            if (on) tick(look.onBadge.copy(alpha = look.onBadge.alpha * alpha))
            if (isPartlyOn) drawLine(look.onBadge, Offset(size.width * 0.28f, size.height / 2), Offset(size.width * 0.72f, size.height / 2), 2.dp.toPx(), StrokeCap.Round)
        },
    )
}

/** A round one, for one of several things. */
@Composable
internal fun ChoiceRing(on: Boolean, tone: Tone = Tone.Amber) {
    val look = colors
    Spacer(
        Modifier.size(20.dp).drawBehind {
            if (on) drawCircle(tone.color(look), size.width / 2 - 2.5.dp.toPx(), style = Stroke(5.dp.toPx())) else ring(look.faint, CornerRadius(size.width / 2))
        },
    )
}

/** For things that go out together, as in sharing. In [Tone.Moss] for something that is done. */
@Composable
internal fun TickMark(on: Boolean, tone: Tone = Tone.Ink) {
    val look = colors
    Spacer(
        Modifier.size(22.dp).drawBehind {
            if (on) drawCircle(tone.color(look)) else ring(look.faint, CornerRadius(size.width / 2))
            if (on) tick(if (tone == Tone.Ink) look.paper else look.onBadge)
        },
    )
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.ring(color: Color, corner: CornerRadius) {
    val width = 1.5.dp.toPx()
    drawRoundRect(color, Offset(width / 2, width / 2), Size(size.width - width, size.height - width), corner, Stroke(width))
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.tick(color: Color) {
    val path = androidx.compose.ui.graphics.Path().apply {
        moveTo(size.width * 0.28f, size.height * 0.52f)
        lineTo(size.width * 0.44f, size.height * 0.68f)
        lineTo(size.width * 0.73f, size.height * 0.34f)
    }
    drawPath(path, color, style = Stroke(1.8.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
}

/**
 * An answer to a question, or a choice in a sheet: a card of its own, with an amber line when it's chosen.
 *
 * @param onChoose null when somebody else chooses and it's only read here. It looks the same, but it's no button, for TalkBack neither.
 * @param third one more line below the second, such as what it costs.
 * @param badge a word about it: "Recommended".
 * @param next what another tap on it would do, once it's chosen: "Tap again to send this answer".
 * @param longestNext the longest words that [next] can turn into while it stands there. They keep their room, so that nothing below moves then.
 */
@Composable
fun Option(
    title: Words, on: Boolean, onChoose: (() -> Unit)?, second: Words? = null, press: Press = Press.Yes, third: Words? = null, badge: Words? = null, next: Words? = null,
    longestNext: Words? = null,
) {
    val look = colors
    val box = Modifier.padding(start = 16.dp, end = 16.dp, bottom = 9.dp).fillMaxWidth()
    val line = Modifier.box(look.card, 12.dp, if (on) look.amber else look.hairline, if (on) 1.5.dp else 0.75.dp)
    Column(
        (if (onChoose == null) box.semantics(mergeDescendants = true) {}.then(line) else box.semantics { selected = on }.then(line).pressed(press, 12.dp, Role.RadioButton, onPress = onChoose))
            .heightIn(min = 48.dp).alpha(if (press.isPale) 0.45f else 1f).padding(horizontal = 14.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.Center,
    ) {
        Text(title, TextLook.option, look.ink)
        if (second != null) Text(second, TextLook.second, look.soft, Modifier.padding(top = 1.dp))
        if (third != null) Text(third, TextLook.second, look.soft, Modifier.padding(top = 4.dp))
        if (badge != null) Box(Modifier.padding(top = 7.dp)) { Badge(badge) }
        if (next != null) Box(Modifier.padding(top = 7.dp)) { InRoomOf(longestNext) { Text(next, TextLook.meta, look.amber) } }
        Reason(press)
    }
}

/** Measures these words, too, and draws only the [content]. It's at least as high as they would be. */
@Composable
private fun InRoomOf(longest: Words?, content: @Composable () -> Unit) {
    if (longest == null) return content()
    Layout({
        content()
        Text(longest, TextLook.meta, colors.amber, Modifier.clearAndSetSemantics {})
    }) { (shown, room), constraints ->
        val its = shown.measure(constraints)
        val least = room.measure(constraints)
        layout(its.width, maxOf(its.height, least.height)) { its.place(0, 0) }
    }
}

/**
 * A box to tick below the words that it's about, with a line above it, in a [Wash] or a [Card]: "Allow more access for GitHub activity". For a
 * box in a list of them there's a [Row] with [Start.ACheck].
 */
@Composable
fun TickLine(words: Words, on: Boolean, onChange: (Boolean) -> Unit, press: Press = Press.Yes) {
    val line = colors.hairline
    Row(
        Modifier.padding(top = 5.dp).fillMaxWidth().drawBehind { drawLine(line, Offset.Zero, Offset(size.width, 0f), 0.75.dp.toPx()) }
            .semantics { toggleableState = ToggleableState(on) }.pressed(press, 8.dp, Role.Checkbox) { onChange(!on) }.heightIn(min = 48.dp).padding(top = 8.dp, bottom = 4.dp),
        Arrangement.spacedBy(11.dp), Alignment.CenterVertically,
    ) {
        CheckBox(on)
        Text(words, TextLook.lineName, colors.ink, Modifier.weight(1f))
    }
}

/**
 * Some of several short words.
 *
 * @param on the places of those that are chosen.
 * @param isOneOf only one of them can be chosen, and TalkBack says so.
 * @param press the same for all of them: what they belong to is on its way and can't be changed.
 * @param isFilter they stand in one line that scrolls. Otherwise they go on in the next line, so that nobody misses one.
 * @param isInCard the card around them has its own room at the sides.
 * @param figures a pale number behind each of the words, or null for one that has none. TalkBack doesn't say it, so the words have to with [saidAs].
 * @param showsChosen a line of filters moves to the chosen one by itself. For one that something else than a tap here can choose.
 */
@Composable
fun Chips(
    items: List<Words>, on: Set<Int>, onPress: (Int) -> Unit, isOneOf: Boolean = true, isFilter: Boolean = false, isInCard: Boolean = false, press: Press = Press.Yes,
    figures: List<Words?> = emptyList(), showsChosen: Boolean = false,
) {
    val chips = @Composable {
        items.forEachIndexed { at, words ->
            val chip = @Composable { Chip(words, at in on, isOneOf, press, figures.getOrNull(at)) { onPress(at) } }
            if (showsChosen) InSight(at in on, chip) else chip()
        }
    }
    if (isFilter) {
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp), Arrangement.spacedBy(7.dp)) { chips() }
    } else {
        FlowRow(Modifier.fillMaxWidth().padding(horizontal = if (isInCard) 0.dp else 16.dp), Arrangement.spacedBy(7.dp)) { chips() }
    }
}

@Composable
private fun InSight(isWanted: Boolean, content: @Composable () -> Unit) {
    val place = remember { BringIntoViewRequester() }
    if (isWanted) LaunchedEffect(place) { place.bringIntoView() }
    Box(Modifier.bringIntoViewRequester(place)) { content() }
}

@Composable
private fun Chip(words: Words, on: Boolean, isOneOf: Boolean, press: Press, figure: Words?, onPress: () -> Unit) {
    val look = colors
    val state = if (isOneOf) Modifier.semantics { selected = on } else Modifier.semantics { toggleableState = ToggleableState(on) }
    Box(Modifier.roomForFinger().alpha(if (press == Press.Yes) 1f else 0.42f)) {
        Box(
            state.box(if (on) look.chosen else look.card, 17.dp, if (on) look.ink else look.hairline, if (on) 1.5.dp else 0.75.dp)
                .pressed(press, 17.dp, if (isOneOf) Role.RadioButton else Role.Checkbox, onPress = onPress)
                .heightIn(min = 34.dp).widthIn(min = 48.dp).padding(horizontal = 13.dp, vertical = 7.dp),
            Alignment.Center,
        ) { WithFigure(words, figure, TextLook.state, look.ink) }
    }
}

@Composable
private fun WithFigure(words: Words, figure: Words?, letters: TextLook, color: Color) {
    if (figure == null) return Text(words, letters, color, align = TextAlign.Center)
    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(words, letters, color, Modifier.weight(1f, fill = false), TextAlign.Center)
        Text(figure, TextLook.meta, colors.soft, Modifier.clearAndSetSemantics {})
    }
}

/** @property picture a drawing of the app, also an icon as the home screen shows it. */
@Immutable
data class PictureChoice(val name: Words, val picture: Int)

/**
 * One of several pictures with their names below them, in a [Card]. As many stand beside each other as have room.
 *
 * @param on the place of the chosen one. It has a green ring.
 */
@Composable
fun PictureChoices(items: List<PictureChoice>, on: Int, onChoose: (Int) -> Unit) = Layout(
    { items.forEachIndexed { at, item -> Pictured(item, at == on) { onChoose(at) } } },
    Modifier.fillMaxWidth(),
) { measurables, constraints ->
    val whole = constraints.maxWidth
    val widest = measurables.maxOfOrNull { it.maxIntrinsicWidth(constraints.maxHeight) } ?: 0
    val columns = if (widest == 0) 1 else (whole / widest).coerceAtLeast(1)
    val wide = whole / columns
    val rows = measurables.map { it.measure(constraints.copy(minWidth = wide, maxWidth = wide, minHeight = 0)) }.chunked(columns)
    layout(whole, rows.sumOf { row -> row.maxOf { it.height } }) {
        var y = 0
        for (row in rows) {
            row.forEachIndexed { at, one -> one.placeRelative(at * wide, y) }
            y += row.maxOf { it.height }
        }
    }
}

@Composable
private fun Pictured(item: PictureChoice, on: Boolean, onChoose: () -> Unit) {
    val look = colors
    val faces = LocalFaces.current
    val picture = remember(faces, item.picture) { faces.drawing(item.picture) }
    Column(
        Modifier.semantics { selected = on }.pressed(Press.Yes, 12.dp, Role.RadioButton, onPress = onChoose).padding(horizontal = 4.dp, vertical = 6.dp),
        Arrangement.spacedBy(3.dp), Alignment.CenterHorizontally,
    ) {
        Spacer(
            Modifier.size(62.dp).drawBehind {
                val ring = 2.5.dp.toPx()
                if (on) {
                    drawRoundRect(look.moss, Offset(ring / 2, ring / 2), Size(size.width - ring, size.height - ring), CornerRadius(17.dp.toPx()), Stroke(ring))
                }
                val image = picture.value ?: return@drawBehind
                val edge = 5.dp.roundToPx()
                val side = size.width.toInt() - 2 * edge
                drawImage(image, dstOffset = IntOffset(edge, edge), dstSize = IntSize(side, side), filterQuality = FilterQuality.Medium)
            },
        )
        Text(item.name, if (on) TextLook.label else TextLook.toolDetail, if (on) look.ink else look.soft, align = TextAlign.Center)
    }
}

/**
 * A choice above a list that opens a [Menu]: "Answered by You".
 *
 * @param what what is chosen, in softer words before it. None when the choice says it by itself.
 * @param at where the menu opens.
 * @param sign before the words: what kind of choice it is.
 * @param isHigh as high as a [SearchField], to stand beside one.
 */
@Composable
fun Picker(choice: Words, onPress: () -> Unit, at: MenuPlace, what: Words? = null, sign: Sign? = null, isHigh: Boolean = false) {
    val look = LocalLook.current
    val corner = if (isHigh) 22.dp else 17.dp
    Box(Modifier.roomForFinger().isPlace(at)) {
        Row(
            Modifier.box(look.colors.card, corner, look.colors.hairline).pressed(Press.Yes, corner, Role.DropdownList, onPress = onPress)
                .heightIn(min = corner * 2).padding(start = 13.dp, end = 10.dp, top = 6.dp, bottom = 6.dp),
            Arrangement.spacedBy(5.dp), Alignment.CenterVertically,
        ) {
            if (sign != null) Drawn(sign, 16.dp, look.colors.soft)
            FlowRow(Modifier.weight(1f, fill = false), Arrangement.spacedBy(5.dp)) {
                if (what != null) Text(what, TextLook.second, look.colors.soft)
                Text(choice, TextLook.smallButton, look.colors.ink, Modifier.align(Alignment.CenterVertically))
            }
            Drawn(Sign.Down, 14.dp, look.colors.soft)
        }
    }
}

/** Several [Picker]s beside each other above a list. */
@Composable
fun Pickers(content: @Composable () -> Unit) =
    FlowRow(Modifier.fillMaxWidth().padding(horizontal = 16.dp), Arrangement.spacedBy(8.dp)) { content() }

/**
 * The parts of one page. Up to three share the width; more of them, or words that are too large for that, scroll.
 *
 * @param tint behind the chosen one, as with a Fonso's own color. Its transparency is in it already.
 * @param figures a pale number behind each of the words, or null for one that has none. TalkBack doesn't say it, so the words have to with [saidAs].
 */
@Composable
fun Tabs(items: List<Words>, on: Int, onPress: (Int) -> Unit, tint: Color = colors.chosen, figures: List<Words?> = emptyList(), headingAt: Int? = null) {
    val isLow = items.size > 3
    Segments(
        items, on, onPress, Modifier.padding(horizontal = 16.dp), colors.card, tint, colors.hairline, if (isLow) 36.dp else 44.dp, Role.Tab,
        isEqual = !isLow, figures = figures, headingAt = headingAt,
    )
}

/**
 * "Off, Search, Pinned", in a card. All of them are always seen: where they have no room beside each other, each gets a line of its own.
 *
 * @param on the chosen one. -1 when none is.
 * @param can those that can be chosen, when it isn't all of them. The others are pale, and the words beside it have to say why.
 */
@Composable
fun Steps3(items: List<Words>, on: Int, onPress: (Int) -> Unit, press: Press = Press.Yes, can: Set<Int>? = null) {
    Segments(items, on, onPress, Modifier, colors.chosen, colors.card, Color.Unspecified, 34.dp, Role.RadioButton, isEqual = true, press, can, breaks = true)
    Reason(press)
}

/** @param breaks words that don't fit beside each other stand below each other. Otherwise the line scrolls. */
@Composable
private fun Segments(
    items: List<Words>, on: Int, onPress: (Int) -> Unit, modifier: Modifier, ground: Color, chosen: Color, line: Color, height: Dp, role: Role,
    isEqual: Boolean, press: Press = Press.Yes, can: Set<Int>? = null, breaks: Boolean = false, figures: List<Words?> = emptyList(), headingAt: Int? = null,
) {
    val look = colors
    val scroll = rememberScrollState()
    val places = remember(items.size) { mutableStateListOf<IntRange>().apply { repeat(items.size) { add(0..0) } } }
    KeepsInSight(scroll, places.getOrNull(on))
    Box(
        modifier.fillMaxWidth().roomForFinger().alpha(if (press.isPale) 0.45f else 1f),
    ) {
        Layout(
            {
                items.forEachIndexed { at, words ->
                    val isOn = at == on
                    val canBe = can == null || at in can
                    val touch = Modifier.semantics {
                        selected = isOn
                        if (!canBe) disabled()
                        if (at == headingAt) heading()
                    }
                    Box(
                        (if (canBe) touch.pressed(press, height / 2 - 4.dp, role) { onPress(at) } else touch.semantics(mergeDescendants = true) { this.role = role }).padding(4.dp)
                            .box(if (isOn) chosen else Color.Transparent, height / 2 - 4.dp)
                            .heightIn(min = height - 8.dp).padding(horizontal = if (breaks) 7.dp else 13.dp, vertical = 4.dp),
                        Alignment.Center,
                    ) { WithFigure(words, figures.getOrNull(at), TextLook.smallButton, if (isOn) look.ink else if (canBe) look.soft else look.faint) }
                }
            },
            Modifier.fillMaxWidth().box(ground, height / 2, line).horizontalScroll(scroll),
        ) { measurables, constraints ->
            // A pixel more, because the width of the words is rounded down.
            val natural = measurables.map { it.maxIntrinsicWidth(constraints.maxHeight) + 1 }
            val whole = constraints.minWidth
            if (breaks && natural.sum() > whole) {
                // Below each other each one needs the whole height that a finger does.
                val lines = measurables.map { it.measure(constraints.copy(minWidth = whole, maxWidth = whole, minHeight = 48.dp.roundToPx())) }
                return@Layout layout(whole, lines.sumOf { it.height }) {
                    var y = 0
                    for (line in lines) {
                        line.placeRelative(0, y)
                        y += line.height
                    }
                }
            }
            val share = if (measurables.isEmpty()) 0 else whole / measurables.size
            val widths = if (isEqual && natural.all { it <= share }) natural.map { share } else {
                // What is left is given to all of them, so that they fill the line when they can.
                val rest = (whole - natural.sum()).coerceAtLeast(0) / maxOf(1, natural.size)
                natural.map { it + rest }
            }
            val least = height.roundToPx()
            val placed = measurables.mapIndexed { at, one -> one.measure(constraints.copy(minWidth = widths[at], maxWidth = widths[at], minHeight = least)) }
            layout(maxOf(whole, placed.sumOf { it.width }), placed.maxOfOrNull { it.height } ?: least) {
                var x = 0
                placed.forEachIndexed { at, one ->
                    places[at] = x..x + one.width
                    one.placeRelative(x, 0)
                    x += one.width
                }
            }
        }
    }
}

/** Scrolls so far that the chosen one is seen. */
@Composable
private fun KeepsInSight(scroll: ScrollState, place: IntRange?) {
    LaunchedEffect(place, scroll.viewportSize) {
        val wanted = place ?: return@LaunchedEffect
        val seen = scroll.value..scroll.value + scroll.viewportSize
        if (wanted.first < seen.first) scroll.scrollTo(wanted.first)
        else if (wanted.last > seen.last) scroll.scrollTo(wanted.last - scroll.viewportSize)
    }
}
