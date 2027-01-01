package io.cortexkit.alfonso.ui

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.ParagraphStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextIndent
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.design.TextLook

/**
 * A card with anything in it. For rows there is [RowsCard].
 *
 * @param edge the color of its line, for something that has failed and waits for the person. The words in it have to say the same.
 */
@Composable
fun Card(edge: Tone? = null, content: @Composable ColumnScope.() -> Unit) = Column(
    Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth()
        .cardBack(LocalLook.current, line = edge?.color(colors) ?: colors.hairline).padding(horizontal = 16.dp, vertical = 14.dp),
    content = content,
)

/**
 * A card with a line above its content that says what it's about, and at the end of that line something that can be done with all of it.
 *
 * @param isVoice the line says how things stand, in larger letters. Otherwise it's a small heading, as in [Section].
 * @param action takes the choices in the card back, for example.
 * @param quiet what stands in its place while there's nothing to do.
 */
@Composable
fun HeadedCard(title: Words, isVoice: Boolean = false, action: SectionAction? = null, quiet: Words? = null, content: @Composable ColumnScope.() -> Unit) = Column(
    Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth().cardBack(LocalLook.current).padding(start = 16.dp, end = 16.dp, bottom = 8.dp),
) {
    WordsAndEnd(
        words = {
            Box(Modifier.heightIn(min = 48.dp).semantics { heading() }, Alignment.CenterStart) {
                if (isVoice) Text(title, TextLook.questionInList, colors.ink)
                else Text(title.inCapitals(), TextLook.section, colors.soft)
            }
        },
        end = {
            if (action != null) TextLink(action.words, action.onPress, action.press)
            else if (quiet != null) Box(Modifier.heightIn(min = 48.dp), Alignment.Center) { Text(quiet, TextLook.meta, colors.faint) }
        },
    )
    content()
}

/** A card of rows, with a line between them. For up to eight; a longer or an open number is [PageScope.rowsCard], which only makes the rows that are seen. */
@Composable
fun RowsCard(content: @Composable () -> Unit) {
    val line = colors.hairline
    var ends by remember { mutableStateOf(emptyList<Int>()) }
    val lines = Modifier.drawBehind {
        val inside = 16.dp.toPx()
        for (at in ends) drawLine(line, Offset(inside, at.toFloat()), Offset(size.width - inside, at.toFloat()), 0.75.dp.toPx())
    }
    Layout(content, Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).cardBack(LocalLook.current).then(lines)) { measurables, constraints ->
        val rows = measurables.map { it.measure(constraints.copy(minWidth = constraints.maxWidth, minHeight = 0)) }
        val new = ArrayList<Int>(rows.size)
        var height = 0
        for (row in rows) {
            if (height > 0 && row.height > 0) new += height
            height += row.height
        }
        if (new != ends) ends = new
        layout(constraints.maxWidth, height) {
            var y = 0
            for (row in rows) {
                row.placeRelative(0, y)
                y += row.height
            }
        }
    }
}

/** How the words of a [Paragraph] are set. */
enum class Letters(internal val look: TextLook) {
    /** The title of a card. */
    Title(TextLook.cardTitle),

    /** The name of somebody whose page it is, large above everything else. */
    Name(TextLook.fullTitle),

    /** A row's name inside a card that has its own title. */
    RowName(TextLook.smallButton),

    /** The title of a row with a button of its own, which leaves less room for it. */
    BesideButton(TextLook.besideButton),

    /** The name of something that stands below another one in the same card, quieter than that one's title. */
    BelowTitle(TextLook.sheetWords),

    /** The large title of something that a page is about. */
    Large(TextLook.sheetTitle),

    /** The title of a page with one thing to do, when it has a bar as well. Without a bar there's [FullPage]. */
    Full(TextLook.fullTitle),

    /** Words that are read at length. */
    Body(TextLook.body),

    /** The words below a title in a card. */
    Second(TextLook.second),

    Small(TextLook.toolDetail),

    /** What somebody has said, in a row that is about these words. */
    Quote(TextLook.sheetWords),

    /** What a Fonso says and asks. */
    Voice(TextLook.questionInList),

    /** Times and small facts. */
    Meta(TextLook.meta),

    Code(TextLook.code),

    /** A code to compare with another device, digit by digit. */
    Digits(TextLook.typedCode),
}

/**
 * Words in a card, in a sheet, or on the page itself. It has no room of its own around it.
 *
 * @param color a Fonso's own color as 0xffrrggbb, in place of the [tone]. It's changed as far as the words need it to be read.
 */
@Composable
fun Paragraph(
    words: Words, letters: Letters = Letters.Second, tone: Tone = if (letters == Letters.Second || letters == Letters.Small) Tone.Soft else Tone.Ink,
    marks: List<Mark> = emptyList(), isCentered: Boolean = false, color: Int? = null,
) = Text(
    words, marks, letters.look, color?.let { colors.forWords(Color(it)) } ?: tone.color(colors), if (isCentered) Modifier.fillMaxWidth() else Modifier.across(words), if (isCentered) TextAlign.Center else TextAlign.Unspecified,
)

/** The content of a [Card] beside the mark of the service that it's about. Without a mark it takes the whole card. */
@Composable
fun BesideMark(logo: Logo?, content: @Composable ColumnScope.() -> Unit) {
    if (logo == null) return Column(content = content)
    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Box(Modifier.padding(top = 1.dp)) { Drawn(logo, 20.dp, colors.ink) }
        Column(Modifier.weight(1f), content = content)
    }
}

/**
 * Things in a [Card] that belong to what stands above them in it, each with a button of its own: below one heading, and with a line between them.
 *
 * @param thing what stands at this place.
 */
@Composable
fun BelowInCard(heading: Words?, count: Int, thing: @Composable ColumnScope.(Int) -> Unit) {
    val line = colors.hairline
    if (heading != null) Text(heading, TextLook.label, colors.soft, Modifier.padding(top = 10.dp).semantics { heading() })
    for (at in 0 until count) {
        val above = if (at == 0) Modifier else Modifier.lineAbove(line, inside = 0.dp)
        Column(above.fillMaxWidth().padding(vertical = 4.dp)) { thing(at) }
    }
}

/**
 * One of the [Points] of a list.
 *
 * @property lines what it says. Each stands on a line of its own.
 * @property more a softer line below them, such as where it is so.
 */
@Immutable
data class Point(val lines: List<Words>, val more: Words?)

/** A list in a sheet, with a dot before each of them and a few words above all. TalkBack says each point as one thing. */
@Composable
fun Points(heading: Words, points: List<Point>) {
    val look = colors
    Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp), Arrangement.spacedBy(6.dp)) {
        Text(heading, TextLook.sheetWords, look.soft, Modifier.semantics { heading() })
        for (point in points) OnePoint(point, TextLook.sheetWords)
    }
}

/** The same on a [Card], below its title. For several short lists that belong to different headings. */
@Composable
fun PointsCard(title: Words, points: List<Words>) = Card {
    Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
        Text(title, TextLook.cardTitle, colors.ink, Modifier.semantics { heading() })
        for (point in points) OnePoint(Point(listOf(point), null), TextLook.second)
    }
}

@Composable
private fun OnePoint(point: Point, letters: TextLook) = Row(Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}, Arrangement.spacedBy(9.dp)) {
    // The dot grows with the words, and so it stays in the middle of their first line.
    Text(own("•"), letters, colors.faint, Modifier.clearAndSetSemantics {})
    Column(Modifier.weight(1f)) {
        for (line in point.lines) Text(line, letters, colors.ink)
        if (point.more != null) Text(point.more, TextLook.toolDetail, colors.soft)
    }
}

/**
 * One of several things in a sheet, each belonging to a choice below them. It takes the room of the highest one, so that no choice moves under the finger
 * when another one is made. TalkBack says it when it becomes another one.
 *
 * @param content the thing with this number. It's composed for each of them, and only the [shown] one is seen and said.
 */
@Composable
fun OneInRoomOfAll(count: Int, shown: Int, content: @Composable (Int) -> Unit) = Layout(
    { for (at in 0 until count) Box(if (at == shown) Modifier else Modifier.clearAndSetSemantics {}) { content(at) } },
    Modifier.semantics { liveRegion = LiveRegionMode.Polite },
) { measurables, constraints ->
    val all = measurables.map { it.measure(constraints.copy(minHeight = 0)) }
    layout(constraints.maxWidth, all.maxOfOrNull { it.height } ?: 0) { all.getOrNull(shown)?.placeRelative(0, 0) }
}

/** One line of a list, cut at its end. TalkBack says all of it. */
@Composable
fun OneLine(words: Words) = Text(words, TextLook.second, colors.soft, Modifier.semantics { beginning = true }, lines = 1)

/**
 * The lines in a [Wash] that can be very many. They scroll by themselves above a certain height, so that what stands around them stays in sight. Where
 * they go on, they fade.
 */
@Composable
fun ManyLines(content: @Composable ColumnScope.() -> Unit) {
    val scroll = rememberScrollState()
    val ground = colors.wash.compositeOver(colors.paper)
    val fades = Modifier.drawWithContent {
        drawContent()
        val height = 20.dp.toPx()
        val none = ground.copy(alpha = 0f)
        if (scroll.value > 0) drawRect(Brush.verticalGradient(listOf(ground, none), 0f, height), size = Size(size.width, height))
        if (scroll.canScrollForward) drawRect(Brush.verticalGradient(listOf(none, ground), size.height - height, size.height), Offset(0f, size.height - height), Size(size.width, height))
    }
    Column(Modifier.heightIn(max = 240.dp).then(fades).verticalScroll(scroll), Arrangement.spacedBy(5.dp), content = content)
}

/** One small fact on a card, with its sign: a folder, a system, where something counts. */
@Composable
fun Fact(sign: Sign, words: Words, tone: Tone = Tone.Soft) = Row(Modifier.semantics(mergeDescendants = true) {}.padding(vertical = 4.dp), Arrangement.spacedBy(10.dp)) {
    Drawn(sign, 17.dp, if (tone == Tone.Ink) colors.soft else tone.color(colors), Modifier.padding(top = 1.5.dp))
    Text(words, TextLook.second, tone.color(colors), Modifier.weight(1f))
}

/** The same about a Fonso, with its face in place of a sign. */
@Composable
fun Fact(face: FaceOf, words: Words, tone: Tone = Tone.Soft) =
    Row(Modifier.semantics(mergeDescendants = true) {}.padding(vertical = 4.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        Face(face, FaceSize.Choice)
        Text(words, TextLook.second, tone.color(colors), Modifier.weight(1f))
    }

/** The last piece of a [Card] that is about one thing, such as a permission: why that doesn't work. A line parts it from the rest of the card. */
@Composable
fun Problem(words: Words, marks: List<Mark> = emptyList()) {
    val look = colors
    Row(
        Modifier.padding(top = 12.dp).fillMaxWidth().lineAbove(look.hairline, inside = 0.dp).semantics(mergeDescendants = true) {}.padding(top = 12.dp),
        Arrangement.spacedBy(10.dp),
    ) {
        Drawn(Sign.Warning, 17.dp, look.amber, Modifier.padding(top = 1.5.dp))
        Text(words, marks, TextLook.second, look.ink, Modifier.weight(1f))
    }
}

/** Something that a person should read before they go on. */
@Composable
fun Wash(title: Words?, sign: Sign? = null, content: @Composable ColumnScope.() -> Unit) {
    val look = colors
    Row(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().box(look.wash, 16.dp, look.washLine).padding(horizontal = 14.dp, vertical = 12.dp)) {
        if (sign != null) {
            Drawn(sign, 18.dp, look.amber, Modifier.padding(top = 1.dp))
            Spacer(Modifier.size(10.dp))
        }
        Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
            if (title != null) Text(title, TextLook.label, look.amber, Modifier.semantics { heading() })
            content()
        }
    }
}

/**
 * Things of a list in a [Wash], such as the first names of a longer one. A line stands above each, in the color of the wash's own edge.
 *
 * @param thing what stands at this place. TalkBack says it as one thing.
 */
@Composable
fun LinedInWash(count: Int, thing: @Composable ColumnScope.(Int) -> Unit) {
    val line = colors.washLine
    Column(Modifier.padding(top = 4.dp)) {
        for (at in 0 until count) {
            Column(Modifier.lineAbove(line, inside = 0.dp).fillMaxWidth().semantics(mergeDescendants = true) {}.padding(vertical = 8.dp)) { thing(at) }
        }
    }
}

/** A [Wash] that leads to what is still to be done. The whole of it is one touch and one sentence. */
@Composable
fun WashRow(title: Words, text: Words, onTap: () -> Unit) {
    val look = colors
    Row(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().box(look.wash, 16.dp, look.washLine).pressed(Press.Yes, 16.dp, onPress = onTap)
            .heightIn(min = 48.dp).padding(horizontal = 14.dp, vertical = 12.dp),
        Arrangement.spacedBy(8.dp), Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f), Arrangement.spacedBy(3.dp)) {
            Text(title, TextLook.label, look.amber)
            Text(text, TextLook.second, look.ink)
        }
        Drawn(Sign.Arrow, 17.dp, look.faint)
    }
}

/**
 * What came of a tap that has failed. It never moves the button that was tapped: on a page it stands below its buttons, and in a foot it's
 * the first thing, because a foot grows upwards.
 *
 * It's always called, also while nothing has failed. When something does, TalkBack says it, and the page scrolls to it if it's out of sight.
 * What was there already when the page was opened doesn't scroll it.
 *
 * @param more what it means for what the person can do now.
 */
@Composable
fun Failure(words: Words?, more: Words? = null) {
    val sight = remember { BringIntoViewRequester() }
    var last by remember { mutableStateOf(words) }
    // The place that it takes is known only after it was measured, and so in the next frame.
    LaunchedEffect(words) {
        if (words != null && words != last) {
            withFrameNanos {}
            sight.bringIntoView()
        }
        last = words
    }
    Box(Modifier.bringIntoViewRequester(sight).semantics { liveRegion = LiveRegionMode.Polite }) {
        if (words != null) Wash(null) {
            Paragraph(words, tone = Tone.Ink)
            if (more != null) Paragraph(more, tone = Tone.Ink)
        }
    }
}

/** What stands on a [Tile]. */
@Immutable
sealed interface OnTile {
    data class ASign(val sign: Sign) : OnTile
    data class ALogo(val logo: Logo) : OnTile

    /** The first letter of a name, for something whose own sign nobody here knows. */
    data class ALetter(val of: Words) : OnTile
    data class AFace(val face: FaceOf) : OnTile

    /** A mailbox of Google. Its sign has its own colors, so it stands on the color of a card, as Google wants it. */
    data object Gmail : OnTile

    /** A mailbox of the program Mail on a Mac: a white letter on blue, in both looks. */
    data object AppleMail : OnTile

    /**
     * The mark of a provider of models or of another service, or the first letter of [name] when the app has none.
     *
     * @property provider its name in the Model Catalog. Null when nobody knows it.
     */
    data class AProvider(val provider: String?, val name: Words) : OnTile
}

/** The square of a service, a program or a computer, with a dot for how it stands. The words beside it have to say the same as the dot. */
@Composable
fun Tile(on: OnTile, dot: Stands? = null) = Tile(on, dot, isLarge = false)

@Composable
private fun Tile(on: OnTile, dot: Stands?, isLarge: Boolean) {
    val look = colors
    val sign = if (isLarge) 32.dp else 20.dp
    val ground = when (on) {
        OnTile.Gmail -> look.card
        OnTile.AppleMail -> APPLE_MAIL
        else -> look.chosen
    }
    Box {
        Box(Modifier.size(if (isLarge) 64.dp else 38.dp).box(ground, if (isLarge) 18.dp else 12.dp, if (on == OnTile.Gmail) look.hairline else Color.Unspecified), Alignment.Center) {
            when (on) {
                OnTile.Gmail -> Drawn(Logo.Gmail, if (isLarge) 42.dp else 25.dp, look.ink)
                OnTile.AppleMail -> Drawn(Sign.Mail, if (isLarge) 38.dp else 23.dp, Color.White)
                is OnTile.ASign -> Drawn(on.sign, sign, look.ink)
                is OnTile.ALogo -> Drawn(on.logo, sign, look.ink)
                is OnTile.ALetter -> Letter(on.of, isLarge)
                is OnTile.AFace -> Face(on.face, if (isLarge) FaceSize.Large else FaceSize.Small)
                is OnTile.AProvider -> {
                    val faces = LocalFaces.current
                    val mark = on.provider?.let { remember(faces, it) { faces.mark(it) }.value } ?: MarkOfProvider.None
                    if (mark is MarkOfProvider.Shapes) Drawn(mark, sign, look.ink) else if (mark == MarkOfProvider.None) Letter(on.name, isLarge)
                }
            }
        }
        if (dot != null) Dot(dot, if (isLarge) 16 else 11, Modifier.align(Alignment.BottomEnd).offset(3.dp, 3.dp), ring = if (isLarge) look.paper else look.card)
    }
}

private val APPLE_MAIL = Color(0xff4679ee)

@Composable
internal fun Letter(of: Words, isLarge: Boolean) = BasicText(
    of.said.trim().take(1).uppercase(), Modifier.clearAndSetSemantics {},
    LocalLook.current.style(if (isLarge) TextLook.fullTitle else TextLook.pageTitle).merge(color = colors.soft),
)

/**
 * The head of a page about one thing that has no face: a sign-in, a package, a computer. The page's bar has no title then.
 *
 * @param words the small line below the name: whose it is, and where.
 * @param dot how it stands.
 * @param means the same as the [dot] for TalkBack, when no words on the page say it.
 */
@Composable
fun Crown(on: OnTile, title: Words, words: Words? = null, dot: Stands? = null, means: Words? = null) {
    val look = colors
    Column(
        Modifier.fillMaxWidth().padding(start = 22.dp, end = 22.dp, top = 4.dp, bottom = 18.dp).semantics(mergeDescendants = true) {
            heading()
            if (means != null) stateDescription = means.said
        },
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Tile(on, dot, isLarge = true)
        Text(title, TextLook.fullTitle, look.ink, Modifier.padding(top = 12.dp), TextAlign.Center)
        if (words != null) Text(words, TextLook.sheetWords, look.soft, Modifier.padding(top = 2.dp), TextAlign.Center)
    }
}

/** How somebody or something stands, as a color. */
enum class Stands {
    /** At work, connected, all is well. */
    Well,

    /** Not there, or not at work. */
    Off,

    /** There, and not at work just now. */
    Idle,

    /** It waits for the person. */
    Waits,

    /** Something is wrong with it. */
    Wrong,
}

/**
 * A dot at the corner of a sign that can be pressed: something new is behind it.
 *
 * @property means what TalkBack says for it, because nobody hears a color.
 */
@Immutable
data class Dotted(val means: Words, val stands: Stands = Stands.Waits)

/** How something stands. Never alone: the words beside it say the same, because not everybody can tell the colors apart. */
@Composable
fun Dot(stands: Stands) = Dot(stands, 8, Modifier, Color.Unspecified)

@Composable
internal fun Dot(stands: Stands, size: Int, modifier: Modifier, ring: Color) {
    val look = colors
    Spacer(
        modifier.size(size.dp).drawBehind {
            val edge = if (ring == Color.Unspecified) 0f else 2.dp.toPx()
            if (edge > 0) drawCircle(ring, this.size.width / 2 + edge / 2)
            val radius = this.size.width / 2 - edge / 2
            when (stands) {
                Stands.Well -> drawCircle(look.moss, radius)
                Stands.Off -> drawCircle(look.faint, radius - 0.75.dp.toPx(), style = Stroke(1.5.dp.toPx()))
                Stands.Idle -> drawCircle(look.faint, radius)
                Stands.Waits -> drawCircle(look.amber, radius)
                Stands.Wrong -> drawCircle(look.brick, radius)
            }
        },
    )
}

/** A word about something, in a small box: "API key", "Broad access". */
@Composable
fun Badge(words: Words, tone: Tone = Tone.Soft) {
    BadgePill(words, tone)
}

/** A badge after the name in a [Row]. [spoken] replaces an abbreviation such as a number with its full meaning. */
@Immutable
data class RowBadge(val words: Words, val tone: Tone = Tone.Soft, val sign: Sign? = null, val outlined: Boolean = false, val spoken: Words? = null)

@Composable
internal fun BadgePill(words: Words, tone: Tone, sign: Sign? = null, outlined: Boolean = false, spoken: Words? = null) {
    val look = colors
    val color = tone.color(look)
    val isPlain = tone == Tone.Soft || tone == Tone.Ink || tone == Tone.Faint
    val fill = when {
        outlined -> Color.Transparent
        isPlain -> look.chosen
        else -> color.copy(alpha = 0.11f)
    }
    val back = Modifier.box(fill, 10.dp, line = if (outlined) color else Color.Unspecified).padding(horizontal = 9.dp, vertical = 3.dp)
    if (sign == null) {
        Box(back) { BadgeWords(words, color, spoken) }
    } else Row(back, horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
        Drawn(sign, 13.dp, color)
        BadgeWords(words, color, spoken)
    }
}

@Composable
private fun BadgeWords(words: Words, color: Color, spoken: Words?) {
    // Merge the replacement as text, not as a description that TalkBack would put before the row's title.
    val says = if (spoken == null) Modifier else Modifier.clearAndSetSemantics {
        this[SemanticsProperties.Text] = listOf(AnnotatedString(spoken.said))
    }
    Text(words, TextLook.badgeWords, color, says)
}

/** A number at the corner of a sign. More than 99 is "99+". */
@Composable
fun Number(count: Long, tone: Tone = Tone.Amber) {
    val look = colors
    val ground = if (tone == Tone.Brick) look.brick else look.amber
    androidx.compose.runtime.CompositionLocalProvider(androidx.compose.ui.platform.LocalDensity provides barDensity()) {
        Box(
            Modifier.widthIn(min = 16.dp).heightIn(min = 16.dp).drawBehind {
                val ring = 1.5.dp.toPx()
                val corner = CornerRadius(size.height / 2 + ring)
                drawRoundRect(look.card, Offset(-ring, -ring), Size(size.width + 2 * ring, size.height + 2 * ring), corner)
                drawRoundRect(ground, cornerRadius = CornerRadius(size.height / 2))
            }.padding(horizontal = 4.dp),
            Alignment.Center,
        ) { Text(own(if (count > 99) "99+" else count.toString()), TextLook.badge, look.onBadge, Modifier, TextAlign.Center) }
    }
}

/** How much of something is used, from 0 to 1. The words beside it say how much. */
@Composable
fun Meter(part: Float, tone: Tone = Tone.Moss) {
    val look = colors
    Spacer(
        Modifier.fillMaxWidth().height(4.dp).drawBehind {
            val corner = CornerRadius(2.dp.toPx())
            drawRoundRect(look.chosen, cornerRadius = corner)
            val width = size.width * part.coerceIn(0f, 1f)
            val from = if (layoutDirection == androidx.compose.ui.unit.LayoutDirection.Rtl) size.width - width else 0f
            if (width > 0) drawRoundRect(tone.color(look), Offset(from, 0f), Size(width, size.height), corner)
        },
    )
}

/**
 * A command or several lines of code. It scrolls to the side, because a command that is broken into two lines looks like two of them.
 *
 * @param isWhole all of it is seen at once. **For a command that somebody allows,** because the end of it could stand out of sight. Its long lines are
 *   broken, and where one goes on it's set in, so that it can't be taken for another command.
 * @param copy the button's words, when a person needs the text somewhere else. "Copy" is `R.string.copy`.
 */
@Composable
fun CodeBox(text: String, copy: Words? = null, isWhole: Boolean = false, onCopy: () -> Unit = {}) {
    val look = colors
    Column(Modifier.fillMaxWidth()) {
        Box(Modifier.fillMaxWidth().box(look.reply, 8.dp)) {
            if (isWhole) Whole(text) else Text(own(text), TextLook.code, look.ink, Modifier.horizontalScroll(rememberScrollState()).padding(10.dp))
        }
        if (copy != null) SmallButton(copy, onCopy, sign = Sign.Copy)
    }
}

/** A command to take away, not to run in the app. TalkBack can read and copy it in one stop. */
@Composable
fun CopyCodeBox(title: Words, code: String, copy: Words, onCopy: () -> Unit) {
    Column(Modifier.clearAndSetSemantics {
        contentDescription = "${title.said}\n$code"
        role = Role.Button
        onClick(label = copy.said) { onCopy(); true }
    }, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Paragraph(title, Letters.Small)
        Row(
            Modifier.fillMaxWidth().box(colors.reply, 10.dp).pressed(Press.Yes, 10.dp, onPress = onCopy)
                .heightIn(min = 48.dp).padding(horizontal = 10.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.weight(1f)) { Whole(code) }
            SignOf(Sign.Copy, 16.dp, Tone.Soft)
        }
    }
}

/** A command shown in full, including escaped characters and underlined lookalikes. */
@Composable
fun CodeBox(lines: List<Revealed>) {
    val look = colors
    val set = remember(lines, look.amber) {
        buildAnnotatedString {
            for (line in lines) withStyle(ParagraphStyle(textIndent = TextIndent(restLine = 18.sp))) {
                val marked = line.text(look.amber)
                if (marked.isEmpty()) append(' ') else append(marked)
            }
        }
    }
    val said = remember(lines) { lines.joinToString("\n") { line -> line.parts.joinToString("") { it.text } } }
    Box(Modifier.fillMaxWidth().box(look.reply, 8.dp)) {
        BasicText(set, Modifier.semantics { contentDescription = said }.padding(10.dp), LocalLook.current.style(TextLook.code).merge(color = look.ink).byFirstLetter())
    }
}

@Composable
private fun Whole(text: String) {
    val set = remember(text) {
        buildAnnotatedString {
            // An empty line needs a sign to be one.
            for (line in text.split('\n')) withStyle(ParagraphStyle(textIndent = TextIndent(restLine = 18.sp))) { append(line.replace("\t", "    ").ifEmpty { " " }) }
        }
    }
    BasicText(set, Modifier.semantics { contentDescription = text }.padding(10.dp), LocalLook.current.style(TextLook.code).merge(color = colors.ink).byFirstLetter())
}

/** Why a page has nothing on it, and what brings something. */
@Composable
fun Empty(title: Words, sign: Sign? = null, words: Words? = null, button: (@Composable () -> Unit)? = null) {
    val look = colors
    Column(Modifier.fillMaxWidth().padding(vertical = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        if (sign != null) Box(Modifier.size(76.dp).box(look.chosen, 38.dp), Alignment.Center) { Drawn(sign, 28.dp, look.soft) }
        Text(title, TextLook.emptyTitle, look.ink, Modifier.padding(top = 16.dp).padding(horizontal = 24.dp).semantics { heading() }, TextAlign.Center)
        if (words != null) Text(words, TextLook.sheetWords, look.soft, Modifier.padding(top = 8.dp).padding(horizontal = 32.dp), TextAlign.Center)
        if (button != null) Box(Modifier.padding(top = 18.dp)) { button() }
    }
}
