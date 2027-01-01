package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.design.TextLook

// The panel that grows out of the round button of a [Bar] and lies over it for as long as it's open.

/**
 * The card itself. It stands above Android's own bar, or above the keyboard, and moves with that.
 *
 * @param says what TalkBack says when it comes.
 */
@Composable
fun FootPanel(says: Words, content: @Composable ColumnScope.() -> Unit) = Column(
    // Read while measuring, as in [Bar].
    Modifier.windowInsetsPadding(WindowInsets.navigationBars.union(WindowInsets.ime).only(WindowInsetsSides.Bottom)).padding(start = 10.dp, end = 10.dp, bottom = 10.dp)
        .widthIn(max = WIDEST).fillMaxWidth().semantics { paneTitle = says.said }.cardBack(LocalLook.current, 28.dp, Shadow.Floating),
    content = content,
)

/** What a [FootPanel] shows first. It scrolls when it's higher than its room, as with large letters. */
@Composable
fun FootPanelPage(content: @Composable ColumnScope.() -> Unit) =
    Column(Modifier.padding(vertical = 10.dp).verticalScroll(rememberScrollState()).padding(start = 14.dp, end = 14.dp, bottom = 4.dp), content = content)

/**
 * The head of the panel: the face of the Fonso whose chat it is, and the AI model that this Fonso uses.
 *
 * @param close what a tap on the face does.
 * @param name null while nobody has said it. Its room stays free, so that nothing moves when it comes.
 * @param how smaller words right behind the name.
 * @param onOpen null when there's nothing to choose.
 * @param notes stand below the name.
 */
@Composable
fun PanelHead(face: FaceOf, close: Words, onClose: () -> Unit, name: Words?, how: Words? = null, onOpen: (() -> Unit)?, notes: @Composable ColumnScope.() -> Unit) = Row(
    Modifier.fillMaxWidth().padding(bottom = 9.dp), Arrangement.spacedBy(9.dp),
) {
    val look = LocalLook.current
    Box(Modifier.semantics { contentDescription = close.said }.size(48.dp).pressed(Press.Yes, 24.dp, onPress = onClose), Alignment.Center) { Face(face, FaceSize.Panel) }
    Column(Modifier.weight(1f)) {
        val both = remember(name, how, look) {
            buildAnnotatedString {
                append(name?.shown.orEmpty())
                if (name != null && how != null) {
                    append("  ")
                    withStyle(SpanStyle(look.colors.soft, 14.sp, FontWeight.Normal)) { append(if (name == null) how.shown else how.behind(name)) }
                }
            }
        }
        Row(
            (if (onOpen == null) Modifier else Modifier.pressed(Press.Yes, 12.dp, onPress = onOpen)).heightIn(min = 48.dp),
            Arrangement.spacedBy(6.dp), Alignment.CenterVertically,
        ) {
            BasicText(both, if (name == null) Modifier.clearAndSetSemantics {} else Modifier.weight(1f, fill = false), look.style(TextLook.cardTitle).merge(color = look.colors.ink, textDirection = (name ?: how)?.direction ?: TextDirection.Unspecified))
            if (onOpen != null) Drawn(Sign.Down, 18.dp, look.colors.ink)
        }
        notes()
    }
}

/** A small line in the panel, such as one below the name in its head. With null only its room is there, so that nothing moves when the words come. */
@Composable
fun PanelNote(words: Words?, tone: Tone = Tone.Soft) =
    if (words == null) Text(own(""), TextLook.toolDetail, colors.soft, Modifier.clearAndSetSemantics {})
    else Text(words, TextLook.toolDetail, tone.color(colors), Modifier.padding(bottom = 1.dp).semantics { liveRegion = LiveRegionMode.Polite })

/** A piece of the panel that leads somewhere, below a thin line. */
@Composable
fun PanelPiece(onTap: () -> Unit, content: @Composable () -> Unit) = Column {
    val look = colors
    Spacer(Modifier.fillMaxWidth().height(0.75.dp).drawBehind { drawRect(look.hairline) })
    Box(Modifier.fillMaxWidth().pressed(Press.Yes, 12.dp, onPress = onTap).heightIn(min = 48.dp).padding(vertical = 6.dp), Alignment.CenterStart) { content() }
}

/** The usual one of these: a sign, what it is, and how it stands. */
@Composable
fun PanelRow(sign: Sign, name: Words, value: Words, onTap: () -> Unit) = PanelPiece(onTap) {
    val look = colors
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        Drawn(sign, 20.dp, look.ink)
        Box(Modifier.weight(1f)) { WordsAndEnd({ Text(name, TextLook.option, look.ink) }, { Text(value, TextLook.second, look.soft) }) }
        Drawn(Sign.Arrow, 18.dp, look.ink)
    }
}

/** How full something is, as a number and a bar in its colors, see [Total] and [SharesBar]. @param note stands below, when something is wrong with it. */
@Composable
fun PanelTotal(number: Words, words: Words, part: Words?, shares: List<Share>, note: Words?, onTap: () -> Unit) = PanelPiece(onTap) {
    Column {
        // Everything in it is one thing to press, so TalkBack says all of it together.
        Total(number, words, part, Modifier)
        SharesBar(shares)
        if (note != null) Text(note, TextLook.toolDetail, colors.brick)
    }
}

/** Words in the place of a [PanelTotal], when nobody knows how full it is. */
@Composable
fun PanelWords(words: Words, onTap: () -> Unit) = PanelPiece(onTap) { Text(words, TextLook.toolDetail, colors.soft) }

/** The top of a list that has taken the place of the panel's first page. */
@Composable
fun PanelTop(title: Words, back: Words, onBack: () -> Unit) = Row(Modifier.padding(start = 2.dp, end = 16.dp, top = 2.dp), verticalAlignment = Alignment.CenterVertically) {
    val look = colors
    Box(Modifier.semantics { contentDescription = back.said }.size(48.dp).pressed(Press.Yes, 22.dp, inside = 4.dp, onPress = onBack), Alignment.Center) { Drawn(Sign.Back, 18.dp, look.ink) }
    Text(title, TextLook.option, look.ink, Modifier.semantics { heading() })
}

/** One of the small words of a [ModelRow] that can be chosen. @property second stands behind it, smaller. @property said what TalkBack says of both. */
@Immutable
class SmallChoice(internal val words: Words, internal val isOn: Boolean, internal val second: Words? = null, internal val said: Words = words, internal val onChoose: () -> Unit)

/**
 * A model in the list of them.
 *
 * @param provider whose mark stands before the name.
 * @param apart the line below the name. It can come later. The name has the room of a finger, and that's enough for both, so the rows below don't jump.
 * @param onChoose a tap on the name. The [choices] have a tap each.
 * @param choices the lines of what else can be chosen with it, each of which begins anew.
 */
@Composable
fun ModelRow(provider: String, name: Words, apart: Words?, isOn: Boolean, onChoose: () -> Unit, choices: List<List<SmallChoice>>) {
    val look = colors
    Column(Modifier.padding(horizontal = 6.dp, vertical = 2.dp).fillMaxWidth().drawBehind { if (isOn) drawRoundRect(look.chosen, cornerRadius = CornerRadius(20.dp.toPx())) }.padding(vertical = 3.dp)) {
        // The buttons below have some free room above them. The name gets as much, so that it stands in the middle between the edge and the buttons.
        val above = if (choices.any { it.isNotEmpty() }) 6.dp else 0.dp
        Box(
            Modifier.fillMaxWidth().semantics { selected = isOn }.pressed(Press.Yes, 18.dp, Role.RadioButton, onPress = onChoose).heightIn(min = 48.dp).padding(start = 12.dp, end = 12.dp, top = above),
            Alignment.CenterStart,
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.height(20.dp), Alignment.Center) { ProviderMark(provider, name) }
                Column(Modifier.weight(1f)) {
                    Text(name, TextLook.option, look.ink)
                    if (apart != null) Text(apart, TextLook.meta, look.soft)
                }
                Box(Modifier.size(20.dp), Alignment.Center) { if (isOn) Drawn(Sign.Tick, 20.dp, look.ink) }
            }
        }
        for (line in choices) if (line.isNotEmpty()) FlowRow(Modifier.fillMaxWidth().padding(horizontal = 12.dp), Arrangement.spacedBy(6.dp)) {
            for (one in line) Small(one)
        }
    }
}

@Composable
private fun Small(one: SmallChoice) {
    val look = colors
    val ink = if (one.isOn) look.onButton else look.ink
    Box(Modifier.semantics { selected = one.isOn }.roomForFinger().pressed(Press.Yes, 14.dp, Role.RadioButton, inside = 9.dp, onPress = one.onChoose), Alignment.Center) {
        Row(
            // With large letters they are higher than a finger needs, and then only this keeps two lines of them apart.
            Modifier.clearAndSetSemantics { contentDescription = one.said.said }.padding(vertical = 3.dp)
                .then(if (one.isOn) Modifier.box(look.button, 14.dp) else Modifier.box(look.card, 14.dp, look.hairline))
                .heightIn(min = 28.dp).padding(horizontal = 11.dp, vertical = 5.dp),
            Arrangement.spacedBy(4.dp), Alignment.CenterVertically,
        ) {
            Text(one.words, TextLook.state, ink)
            if (one.second != null) Text(one.second, TextLook.badge, if (one.isOn) ink else look.soft)
        }
    }
}

/** The mark of a provider in a line of words, or the first letter of [name] when the app has none. */
@Composable
private fun ProviderMark(provider: String, name: Words) {
    val faces = LocalFaces.current
    val mark by remember(faces, provider) { faces.mark(provider) }
    Box(Modifier.size(18.dp), Alignment.Center) {
        when (val it = mark) {
            is MarkOfProvider.Shapes -> Drawn(it, 16.dp, colors.ink)
            MarkOfProvider.None -> BasicText(name.said.trim().take(1).uppercase(), Modifier.clearAndSetSemantics {}, LocalLook.current.style(TextLook.option).merge(color = colors.soft))
            MarkOfProvider.Coming -> Unit
        }
    }
}
