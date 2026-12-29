package io.cortexkit.alfonso.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.design.TextLook
import kotlin.math.roundToInt

// A thread of work: a card with a title that folds and unfolds, and its steps on a line like beads.

/** How a step stands. Never by its color alone: whoever hears the page gets the words. */
enum class Bead {
    Done, Active,

    /** It waits for the person. */
    Yours,
    Late,

    /** It waits for somebody else. */
    Waits,

    /** Not begun. */
    Open,

    /** This app can't say. */
    Unknown,

    /** Not a step, but something that the Fonso has said. */
    Said,

    /** Not a step, but a whole thread. */
    Thread,
}

/**
 * The steps of a folded thread.
 *
 * @property before how many finished ones aren't drawn, and [behind] how many of the others.
 */
@Immutable
data class Beads(val before: Long, val beads: List<Bead>, val behind: Long)

/**
 * A card that can be unfolded. The height follows in 200 ms after a tap, and only then: when its content is another one, or it's about something
 * else, it's as high as it has to be at once.
 *
 * @param of what the card is about.
 */
@Composable
fun FoldingCard(of: String, isOpen: Boolean, content: @Composable ColumnScope.() -> Unit) {
    val part = remember { Animatable(1f) }
    val now = remember { Folding() }
    if (now.of != of || now.isOpen == null) now.stands(of, isOpen)
    else if (now.isOpen != isOpen) now.turns(isOpen)
    LaunchedEffect(of, isOpen) {
        if (!now.begins) return@LaunchedEffect part.snapTo(1f)
        part.snapTo(0f)
        now.begins = false
        part.animateTo(1f, tween(200))
    }
    Layout(
        { Column(Modifier.fillMaxWidth(), content = content) },
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().cardBack(LocalLook.current).drawWithContent {
            if (part.value < 1f) clipRect { this@drawWithContent.drawContent() } else drawContent()
        },
    ) { (inside), constraints ->
        val whole = inside.measure(constraints.copy(minHeight = 0))
        // It's read before it's needed, too: Android measures the card again only for what the last measuring has read.
        val moved = part.value
        val way = if (now.begins) 0f else moved
        val height = if (way >= 1f) whole.height else (now.from + (whole.height - now.from) * way).roundToInt()
        now.height = height
        layout(whole.width, height) { whole.place(0, 0) }
    }
}

/** What is on its way in a [FoldingCard]. None of it is a state: each change comes with a new composition anyway. */
private class Folding {
    var of: String? = null
    var isOpen: Boolean? = null
    var height = 0
    var from = 0
    var begins = false

    fun stands(of: String, isOpen: Boolean) {
        this.of = of
        this.isOpen = isOpen
        begins = false
    }

    fun turns(isOpen: Boolean) {
        this.isOpen = isOpen
        from = height
        begins = true
    }
}

/** On what a [CardPiece] stands. */
enum class Ground {
    /** An ordinary card. */
    Card,

    /** The darker ground of code that somebody has written, as in a [CodeBox]. */
    Code,

    /** A white area without a line and a shadow, for something that isn't the app's own. */
    Plain,
}

/**
 * One of several pieces that look like one card together. For a card that can be longer than the screen: each piece is an item of the page, and
 * only the ones that are seen are made.
 *
 * @param isInside it stands inside of another card or beside other things, so it has no room of its own at the sides and below.
 */
@Composable
fun CardPiece(isFirst: Boolean, isLast: Boolean, ground: Ground = Ground.Card, isInside: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    val piece = when {
        isFirst && isLast -> Piece.Whole
        isFirst -> Piece.First
        isLast -> Piece.Last
        else -> Piece.Middle
    }
    val back = when (ground) {
        Ground.Card -> Modifier.cardBack(LocalLook.current, piece = piece)
        Ground.Code -> Modifier.box(colors.reply, 8.dp, piece)
        Ground.Plain -> Modifier.box(colors.card, 12.dp, piece)
    }
    val room = if (isInside) Modifier else Modifier.padding(start = 16.dp, end = 16.dp, bottom = if (isLast) 12.dp else 0.dp)
    Column(room.fillMaxWidth().then(back), content = content)
}

/**
 * The upper part of a thread's card, and all of it while it's folded. A tap anywhere on it turns it.
 *
 * @param age how long ago it has changed, or when it goes on. It comes later than the title, so its place is empty for a moment.
 * @param beads the steps, for a folded one.
 * @param marks what stands behind the beads: that something waits for the person, or is late.
 * @param status what the Fonso says about it. Two lines of it while the card is folded.
 * @param onLink a tap on a link in the [status], by its place among its links. Everywhere else a tap turns the card.
 * @param says the state in words, "3 open", for whoever hears the page.
 */
@Composable
fun ThreadHead(
    title: Words, isOpen: Boolean, onTurn: () -> Unit, says: Words?, age: (@Composable () -> Unit)? = null, beads: Beads? = null, marks: List<Marked> = emptyList(),
    status: Told? = null, onLink: (Int) -> Unit = {},
) {
    val look = colors
    val state = if (says == null) Modifier else Modifier.semantics { stateDescription = says.said }
    Column(
        state.then(if (status == null) Modifier else Modifier.offers(status to onLink)).folds(isOpen, onTurn).pressed(Press.Yes, 18.dp, onPress = onTurn).fillMaxWidth()
            .heightIn(min = 48.dp).padding(start = 16.dp, end = 16.dp, top = 14.dp, bottom = if (isOpen) 0.dp else 14.dp),
    ) {
        WordsAndEnd(
            words = { Text(title, TextLook.cardTitle, look.ink) },
            end = {
                Row(Modifier.heightIn(min = 21.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
                    age?.invoke()
                    Drawn(if (isOpen) Sign.Up else Sign.Down, 16.dp, look.faint)
                }
            },
            gap = 10, isAtTop = true,
        )
        if (beads != null) {
            FlowRow(Modifier.padding(top = 5.dp, bottom = 4.dp), Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) {
                if (beads.before > 0) Text(own("+${beads.before}"), TextLook.meta, look.faint)
                BeadRow(beads.beads)
                if (beads.behind > 0) Text(own("+${beads.behind}"), TextLook.meta, look.faint)
                for (mark in marks) Text(mark.words, TextLook.meta, mark.tone.color(look))
            }
        }
        if (status != null) {
            Text(status, onLink, LocalLook.current.style(TextLook.second).merge(color = look.soft), lines = if (isOpen) Int.MAX_VALUE else 2)
        }
    }
}

/** Some words in a color of their own. */
@Immutable
data class Marked(val words: Words, val tone: Tone)

@Composable
private fun BeadRow(beads: List<Bead>) {
    if (beads.isEmpty()) return
    val look = colors
    Spacer(
        Modifier.width((beads.size * 15 - 5).dp).height(16.dp).drawBehind {
            val step = 15.dp.toPx()
            val middle = 5.dp.toPx()
            val isTurned = layoutDirection == LayoutDirection.Rtl
            for (at in beads.indices) {
                val x = middle + at * step
                bead(beads[at], Offset(if (isTurned) size.width - x else x, size.height / 2), look)
            }
        },
    )
}

private fun DrawScope.bead(bead: Bead, at: Offset, look: Colors) {
    val radius = 5.dp.toPx()
    fun ring(color: Color, width: Float, dash: PathEffect? = null) = drawCircle(color, radius - width / 2, at, style = Stroke(width, pathEffect = dash))
    when (bead) {
        Bead.Done -> drawCircle(look.moss, radius, at)
        Bead.Active -> ring(look.moss, 3.dp.toPx())
        Bead.Yours -> drawCircle(look.amber, radius, at)
        Bead.Late -> {
            drawCircle(look.brick, radius, at, alpha = 0.12f)
            ring(look.brick, 1.6.dp.toPx())
        }
        Bead.Waits -> drawCircle(look.faint, radius, at, alpha = 0.55f)
        Bead.Open -> ring(look.faint, 1.5.dp.toPx())
        Bead.Said -> drawCircle(look.faint, radius, at)
        Bead.Thread -> {
            val line = 1.5.dp.toPx()
            val side = 2 * radius - line
            drawRoundRect(look.faint, at - Offset(side / 2, side / 2), Size(side, side), CornerRadius(2.5.dp.toPx()), Stroke(line))
        }
        Bead.Unknown -> ring(look.faint, 1.2.dp.toPx(), PathEffect.dashPathEffect(floatArrayOf(2.5.dp.toPx(), 2.dp.toPx())))
    }
}

/**
 * One step of an open thread, with its bead on the line that leads to the next one.
 *
 * @param isFinished it stands back behind the others.
 * @param isLast the line ends here, and the card has its lower edge below it.
 * @param onTap where the step leads. The whole step is pressed, because what says so in it is too small for a finger.
 * @param onLink a tap on a link in the [words], by its place among their links.
 * @param next a small text below everything else.
 * @param showsNext whether a tap has unfolded [next], for a step that has one behind it. Null when nothing is folded in this step.
 * @param below the smaller lines: [StepNote] and [AnswerPill].
 */
@Composable
fun Step(
    bead: Bead, beadSays: Words, words: Told, isLast: Boolean, isFinished: Boolean = false, onTap: (() -> Unit)? = null, onLink: (Int) -> Unit = {},
    next: Told? = null, onNextLink: (Int) -> Unit = {}, showsNext: Boolean? = null, below: @Composable ColumnScope.() -> Unit = {},
) = OnThread(
    bead, beadSays, isLast, onTap,
    (if (next == null) Modifier.offers(words to onLink) else Modifier.offers(words to onLink, next to onNextLink))
        .then(if (showsNext == null || onTap == null) Modifier else Modifier.folds(showsNext, onTap)),
) {
    val style = LocalLook.current.style(TextLook.second)
    Text(words, onLink, style.merge(color = if (isFinished) colors.soft else colors.ink))
    below()
    if (next != null) Text(next, onNextLink, LocalLook.current.style(TextLook.meta).merge(color = colors.soft), Modifier.padding(top = 4.dp))
}

/** The line behind which the finished steps are folded. A tap turns it. */
@Composable
fun FinishedSteps(words: Words, isOpen: Boolean, isLast: Boolean, onTurn: () -> Unit) =
    OnThread(Bead.Done, null, isLast, onTurn, Modifier.folds(isOpen, onTurn)) { Text(words, TextLook.second, colors.soft) }

@Composable
private fun OnThread(bead: Bead, says: Words?, isLast: Boolean, onTap: (() -> Unit)?, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val look = colors
    val state = if (says == null) modifier else modifier.semantics(mergeDescendants = true) { stateDescription = says.said }
    val touch = if (onTap == null) state else state.pressed(Press.Yes, 10.dp, onPress = onTap)
    Box(
        Modifier.fillMaxWidth().drawBehind {
            val x = 21.dp.toPx().let { if (layoutDirection == LayoutDirection.Rtl) size.width - it else it }
            // The first line of the words is 20 high, 11 below the step before. Its middle stays the bead's with larger letters, too.
            val y = 11.dp.toPx() + 10.sp.toPx()
            val away = 9.dp.toPx()
            if (!isLast) drawLine(look.hairline, Offset(x, y + away), Offset(x, size.height + y - away), 1.dp.toPx())
            bead(bead, Offset(x, y), look)
        }.padding(start = 10.dp, end = 10.dp, top = 10.dp, bottom = if (isLast) 14.dp else 0.dp),
    ) {
        // Compose gives a low thing the room of 48 for a finger by itself. With 28 of its own it stays clear of the title above it and of the step below.
        val high = if (onTap == null) Modifier else Modifier.heightIn(min = 28.dp)
        Column(Modifier.fillMaxWidth().then(touch).then(high).padding(start = 28.dp, end = 6.dp, top = 1.dp), content = content)
    }
}

/**
 * Something that has happened, on the page itself and on a line that leads to what was before it.
 *
 * @param isVoice they are a Fonso's own words.
 * @param isQuiet others of its sort have come since.
 * @param isGone what it's about isn't there any more. The words below have to say so, too.
 * @param second what has happened to it, and when.
 */
@Composable
fun Happening(bead: Bead, words: Words, second: Words?, isLast: Boolean, isVoice: Boolean = false, isQuiet: Boolean = false, isGone: Boolean = false) =
    Box(Modifier.semantics(mergeDescendants = true) {}.padding(horizontal = 6.dp)) {
        OnThread(bead, null, isLast, null) {
            val look = colors
            val style = LocalLook.current.style(if (isVoice) TextLook.questionInList else TextLook.second)
            BasicText(
                words.shown, Modifier.across(words),
                style = style.merge(textDirection = words.direction, color = if (isGone) look.faint else if (isQuiet) look.soft else look.ink, textDecoration = if (isGone) TextDecoration.LineThrough else null),
            )
            if (second != null) Text(second, TextLook.meta, look.soft, Modifier.padding(top = 2.dp, bottom = 5.dp))
        }
    }

/** One small line below a step: for whom it waits, or when it's due. */
@Composable
fun StepNote(words: Words, sign: Sign? = null, face: FaceOf? = null, tone: Tone = Tone.Soft) = Row(
    Modifier.padding(top = 4.dp), Arrangement.spacedBy(5.dp), Alignment.CenterVertically,
) {
    if (face != null) Face(face, FaceSize.Line) else if (sign != null) Drawn(sign, 13.dp, tone.color(colors))
    Text(words, TextLook.meta, tone.color(colors), Modifier.weight(1f, fill = false))
}

/**
 * "Your answer · 12m": the step waits for the person. The step around it is what's pressed.
 *
 * @param isParked the person has put it off, so it no longer calls for them.
 * @param isBehind it's not what the step itself waits for, but what stands at the end of the chain.
 */
@Composable
fun AnswerPill(words: Words, isParked: Boolean = false, isBehind: Boolean = false) = Row(
    Modifier.padding(top = 5.dp), Arrangement.spacedBy(5.dp), Alignment.CenterVertically,
) {
    val look = colors
    if (isBehind) Drawn(Sign.Behind, 13.dp, look.soft)
    Box(Modifier.box(if (isParked) look.chosen else look.wash, 14.dp, if (isParked) Color.Unspecified else look.washLine).padding(horizontal = 9.dp, vertical = 3.dp)) {
        Text(words, TextLook.state, if (isParked) look.soft else look.amber)
    }
}

/** What a folded card of threads for later shows of one of them: its title, and when it goes on. */
@Composable
fun ThreadBrief(title: Words, next: Words?) = Box(Modifier.padding(start = 16.dp, end = 16.dp, top = 8.dp)) {
    WordsAndEnd({ Text(title, TextLook.second, colors.soft) }, { if (next != null) Text(next, TextLook.meta, colors.faint) })
}

/** Some small words inside of a thread's card. */
@Composable
fun ThreadNote(words: Words, isLast: Boolean, sign: Sign? = null) =
    Box(Modifier.padding(start = 38.dp, end = 16.dp, top = 6.dp, bottom = if (isLast) 14.dp else 0.dp)) { StepNote(words, sign, tone = Tone.Faint) }
