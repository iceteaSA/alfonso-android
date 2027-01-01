package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/** What stands before the words of a row. */
@Immutable
sealed interface Start {
    /** @property isAsWideAsFace for a card in which other rows have a face or a tile, so that all words begin at the same place. */
    data class ASign(val sign: Sign, val tone: Tone = Tone.Ink, val isAsWideAsFace: Boolean = false) : Start
    data class AFace(val face: FaceOf, val size: FaceSize = FaceSize.Row) : Start

    /** @property means the same as the [dot] for TalkBack, when no words in the row say it. */
    data class ATile(val on: OnTile, val dot: Stands? = null, val means: Words? = null) : Start
    data class ADot(val stands: Stands) : Start

    /** What sort of thing it is, quiet and round: a file among others that somebody has made. */
    data class ACircle(val sign: Sign) : Start

    /** The first letter of a person's name, round and as large as a face, in a list in which the others have faces. */
    data class ALetter(val of: Words) : Start

    /** The sign that a computer has named, see [Icon]. */
    data class AnIcon(val name: String?) : Start

    /** One of several boxes. The whole row changes it. */
    data class ACheck(val on: Boolean) : Start

    /** One of several, of which only one can be chosen. @property tone the color of the chosen one. */
    data class AChoice(val on: Boolean, val face: FaceOf? = null, val tone: Tone = Tone.Amber) : Start

    /** A step that is being done now. */
    data object AWheel : Start
}

/** What stands behind the words of a row. At most two of them: `End.Value(words) + End.Arrow`. None of them is pressed by itself. */
@Immutable
sealed interface End {
    /** One end alone. */
    sealed interface One : End {
        operator fun plus(second: One): End = Two(this, second)
    }

    /** It leads to another page. */
    data object Arrow : One

    /** It leads out of the app. */
    data object Out : One

    /** It opens a menu, or unfolds. */
    data object Down : One

    /** What belongs to the row stands below it when [isOpen], and a tap turns that. TalkBack says which of the two it is. */
    data class Unfolds(val isOpen: Boolean) : One

    /** A small quiet sign for how somebody stands. @property says the same for TalkBack. */
    data class ASign(val sign: Sign, val says: Words) : One
    data class Value(val words: Words, val tone: Tone = Tone.Soft) : One
    data class Check(val on: Boolean, val paleTick: Boolean = false) : One
    data class Tick(val on: Boolean) : One
    data class Dot(val stands: Stands) : One

    /** Who is behind the thing, such as the head of a project. **The words of the row have to say it, too,** because nobody hears a picture. */
    data class AFace(val face: FaceOf) : One

    /** What has become of something that was sent to whoever the row is about. The second line of the row says it in words, or else TalkBack gets [says]. */
    data class HowItCame(val came: Came, val says: Words? = null) : One
    @ConsistentCopyVisibility
    data class Two internal constructor(val first: One, val second: One) : End
}

/**
 * A row that leads somewhere or that is only read. It's one touch and one sentence for TalkBack, whatever stands in it. For a row with a
 * button or a switch there's [ActionRow].
 *
 * @param title null for a picture with words at the end but no name.
 * @param second the smaller line below the title.
 * @param note one more line, for how it stands: "Needs a new sign-in".
 * @param over the small words above the title that say what it is, as in "Runs on".
 * @param seal [second] names who has published something, and this is what the seal before it means, see [Publisher].
 * @param isFromTop for a row of many lines: its sign and its value stand beside the first one and not in the middle.
 * @param noteMarks words in the note that look another way, such as the answer in "Allowed once · this phone".
 * @param aside a few small words behind the title in its line, such as when it was.
 * @param mark a quiet sign right behind the title, for how somebody stands.
 * @param corner a small value in the line of the title, at its end. Unlike an [End] it leaves the lines below their whole width.
 * @param cornerTone its color. **The words have to say the same,** as with a [secondDot].
 * @param more further lines below all of these, each in its own color, for a row about which several things have to be said.
 * @param press while it's [Press.UnderWay], a wheel turns at the end of the row in the place of its signs.
 * @param badges small labels after the title. They move as a group when they don't fit beside it and are read in the same row.
 * @param secondLetters [Letters.Code] for a word that only programs use, such as the name of an event.
 * @param secondDot a dot before the [second] line. **Words around the row have to say the same,** because not everybody can see the color.
 * @param meter how much of something is there, from 0 to 1, as a bar below all the words. **They have to say it, too.**
 * @param isCard it's a card of its own that tells several things: each has a little room above it, and the signs stand beside the title.
 */
@Composable
fun Row(
    title: Words?, second: Words? = null, start: Start? = null, end: End? = null, onTap: (() -> Unit)? = null, press: Press = Press.Yes,
    tone: Tone = Tone.Ink, over: Words? = null, note: Words? = null, noteTone: Tone = Tone.Amber, noteMarks: List<Mark> = emptyList(), isFromTop: Boolean = false,
    badges: List<RowBadge> = emptyList(), titleLetters: Letters = Letters.Title, seal: Words? = null, more: List<Marked> = emptyList(), aside: Words? = null, corner: Words? = null,
    mark: End.ASign? = null, secondLetters: Letters = Letters.Small, secondDot: Stands? = null, cornerTone: Tone = Tone.Soft, meter: Float? = null,
    isCard: Boolean = false,
) {
    val touch = when {
        // What has become of something is said by itself as soon as it's known.
        onTap == null -> Modifier.semantics(mergeDescendants = true) { if (end is End.HowItCame && end.came != Came.UnderWay) liveRegion = LiveRegionMode.Polite }.stateOf(start, end)
        else -> Modifier.stateOf(start, end, onTap).pressed(press, 13.dp, roleOf(start, end), inside = 4.dp, onPress = onTap)
    }
    WithStart(start, touch.alpha(if (press.isPale) 0.45f else 1f), isFromTop = isFromTop || isCard) {
        Ended(end, isFromTop || isCard, press == Press.UnderWay, areSignsAtTop = isCard) {
            RowWords(title, second, tone, over, note, noteTone, press.reason, noteMarks, badges, titleLetters, null, seal, more, aside, corner, mark, secondLetters, secondDot, cornerTone, meter, isCard)
        }
    }
}

/**
 * A row that leads somewhere and has a box of its own at its beginning. Those are two things to press, and two for TalkBack: the box changes, and
 * the rest leads. Where nothing leads anywhere, a [Row] with [Start.ACheck] is one larger thing to press.
 *
 * @param onChange null when the box can't be changed. **The words around the row have to say why,** because the box alone only looks pale.
 */
@Composable
fun CheckRow(
    title: Words, isOn: Boolean, onChange: ((Boolean) -> Unit)?, onTap: () -> Unit, second: Words? = null, end: End? = End.Arrow, more: List<Marked> = emptyList(),
) = androidx.compose.foundation.layout.Row(Modifier.heightIn(min = 50.dp).padding(start = 2.dp), verticalAlignment = Alignment.CenterVertically) {
    val box = Modifier.semantics {
        contentDescription = title.said
        toggleableState = ToggleableState(isOn)
    }
    val touch = if (onChange == null) box.semantics { disabled() } else box.pressed(Press.Yes, 13.dp, Role.Checkbox) { onChange(!isOn) }
    Box(touch.size(48.dp).alpha(if (onChange == null) 0.45f else 1f), Alignment.Center) { CheckBox(isOn) }
    Box(
        Modifier.weight(1f).stateOf(null, end, onTap).pressed(Press.Yes, 13.dp, onPress = onTap).heightIn(min = 50.dp).padding(end = 16.dp, top = 12.dp, bottom = 12.dp),
        Alignment.CenterStart,
    ) { Ended(end) { RowWords(title, second, Tone.Ink, null, null, Tone.Amber, null, more = more) } }
}

/** An expanding row with a separate three-state box. Expanding it doesn't change what is ticked. */
@Composable
fun ExpandingCheckRow(
    title: Words, second: Words?, more: List<Marked>, state: ToggleableState, partly: Words, change: (() -> Unit)?,
    open: Boolean, expand: Words, unfolds: () -> Unit,
) = androidx.compose.foundation.layout.Row(Modifier.heightIn(min = 50.dp).padding(end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
    Box(
        Modifier.weight(1f).then(Modifier.semantics { onClick(label = expand.said) { unfolds(); true } })
            .pressed(Press.Yes, 13.dp, onPress = unfolds).heightIn(min = 50.dp).padding(start = 16.dp, top = 12.dp, bottom = 12.dp),
        Alignment.CenterStart,
    ) { Ended(End.Unfolds(open)) { RowWords(title, second, Tone.Ink, null, null, Tone.Amber, null, more = more) } }
    val box = Modifier.semantics {
        contentDescription = title.said
        toggleableState = state
        if (state == ToggleableState.Indeterminate) stateDescription = partly.said
        role = Role.Checkbox
    }
    val touch = if (change == null) box.semantics { disabled() } else box.pressed(Press.Yes, 13.dp, Role.Checkbox, onPress = change)
    Box(touch.size(48.dp).alpha(if (change == null) 0.45f else 1f), Alignment.Center) {
        CheckBox(state == ToggleableState.On, state == ToggleableState.Indeterminate)
    }
}

/** A row about somebody or something with a name, with everything that belongs to the name: a face, a sign, an id. */
@Composable
fun Row(
    of: Named, second: Words? = null, end: End? = null, onTap: (() -> Unit)? = null, press: Press = Press.Yes, note: Words? = null, noteTone: Tone = Tone.Amber,
    badges: List<RowBadge> = emptyList(), titleLetters: Letters = Letters.Title, mark: End.ASign? = null,
) {
    val start = when (of) {
        is Named.Fonso -> Start.AFace(of.face)
        is Named.Computer -> Start.ASign(Sign.Computer)
        is Named.Plugin -> null
    }
    val id = of.below?.let(::exact)
    if (id == null) Row(say(of.name), second, start, end, onTap, press, note = note, noteTone = noteTone, badges = badges, titleLetters = titleLetters, mark = mark)
    else Row(say(of.name), id, start, end, onTap, press, note = note ?: second, noteTone = if (note == null) Tone.Soft else noteTone,
        badges = badges, titleLetters = titleLetters, mark = mark)
}

/** What can be done in an [ActionRow]. */
@Immutable
sealed interface Action {
    /** @property name the button's words. TalkBack says the title of the row with them. */
    data class Button(val name: Words, val press: Press = Press.Yes, val look: ButtonLook = ButtonLook.Plain, val sign: Sign? = null, val onPress: () -> Unit) : Action
    data class Switch(val on: Boolean, val press: Press = Press.Yes, val onChange: (Boolean) -> Unit) : Action
}

/**
 * A row with something to press at its end: a button or a switch. For TalkBack that's two things: what stands there, and what can be done with it.
 *
 * @param third one more line below the second.
 * @param note how it stands, below all of them.
 * @param about what the button is about, for TalkBack. It needs more than the title when several rows with the same title stand on one page.
 */
@Composable
fun ActionRow(
    title: Words, action: Action, second: Words? = null, start: Start? = null, tone: Tone = Tone.Ink, note: Words? = null, noteTone: Tone = Tone.Amber,
    third: Words? = null, about: Words = title,
) {
    val reason = when (action) {
        // The button has its own words below it.
        is Action.Button -> null
        is Action.Switch -> action.press.reason
    }
    WithStart(start, Modifier, isAction = true) {
        WordsAndEnd(
            words = { Box(Modifier.semantics(mergeDescendants = true) {}.padding(vertical = 12.dp)) { RowWords(title, second, tone, null, note, noteTone, reason, titleLetters = if (action is Action.Button) Letters.BesideButton else Letters.Title, third = third) } },
            end = {
                when (action) {
                    // As much room below the reason as between it and the button, so that it doesn't touch the next row.
                    is Action.Button -> Box(if (action.press.reason == null) Modifier else Modifier.padding(bottom = 13.dp)) {
                        SmallButton(action.name, action.onPress, action.press, action.look, action.sign, about = about)
                    }
                    is Action.Switch -> Switch(action.on, title, action.onChange, action.press)
                }
            },
        )
    }
}

/** A fact and its value. The value goes below the name when both don't fit beside each other, and it's never cut off. */
@Composable
fun Line(name: Words, value: Words, onTap: (() -> Unit)? = null, end: End.One? = if (onTap == null) null else End.Arrow, press: Press = Press.Yes, tone: Tone = Tone.Soft) {
    val touch = if (onTap == null) Modifier.semantics(mergeDescendants = true) {} else Modifier.pressed(press, 13.dp, inside = 4.dp, onPress = onTap)
    WithStart(null, touch.alpha(if (press.isPale) 0.45f else 1f)) {
        Ended(if (end == null) End.Value(value, tone) else End.Value(value, tone) + end) {
            Column {
                Text(name, TextLook.lineName, colors.ink)
                press.reason?.let { Text(it, TextLook.toolDetail, colors.soft) }
            }
        }
    }
}

/** A fact whose value counts more than its name: exactly what was allowed, and from where. Where the name is what somebody looks for, there's [Line]. */
@Composable
fun ValueLine(name: Words, value: Words) = WithStart(null, Modifier.semantics(mergeDescendants = true) {}) {
    NameAndValue({ Text(name, TextLook.second, colors.soft) }, isOneWord = value.said.none(Char::isWhitespace)) { Text(value, TextLook.cardTitle, colors.ink, align = TextAlign.End) }
}

/**
 * One thing among the words of a [Card] that can be opened, such as the file of a persona. It keeps the room of a finger, so nothing beside it
 * needs a distance.
 *
 * @param onTap null when it can't be opened. [note] says why.
 */
@Composable
fun LineInCard(words: Words, sign: Sign, onTap: (() -> Unit)?, note: Words? = null) {
    val touch = if (onTap == null) Modifier.semantics(mergeDescendants = true) {} else Modifier.pressed(Press.Yes, 10.dp, onPress = onTap)
    androidx.compose.foundation.layout.Row(touch.heightIn(min = 48.dp).padding(vertical = 6.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        Drawn(sign, 17.dp, colors.soft)
        Column(Modifier.weight(1f)) {
            Text(words, TextLook.cardTitle, colors.ink)
            if (note != null) Text(note, TextLook.toolDetail, colors.soft)
        }
        if (onTap != null) Signed(End.Arrow)
    }
}

@Composable
private fun WithStart(start: Start?, modifier: Modifier, isAction: Boolean = false, isFromTop: Boolean = false, content: @Composable () -> Unit) {
    val above = if (isAction) 0.dp else 12.dp
    androidx.compose.foundation.layout.Row(
        modifier.heightIn(min = 50.dp).padding(horizontal = 16.dp, vertical = above), verticalAlignment = if (isFromTop) Alignment.Top else Alignment.CenterVertically,
    ) {
        if (start != null) {
            Started(start)
            Spacer(Modifier.width(12.dp))
        }
        Box(Modifier.weight(1f)) { content() }
    }
}

@Composable
internal fun Started(start: Start) = when (start) {
    is Start.ASign -> Box(if (start.isAsWideAsFace) Modifier.width(38.dp) else Modifier, Alignment.Center) { Drawn(start.sign, 22.dp, start.tone.color(colors)) }
    is Start.AFace -> Face(start.face, start.size)
    is Start.ATile -> Tile(start.on, start.dot)
    is Start.ADot -> Dot(start.stands)
    is Start.ACircle -> Circled(start.sign)
    is Start.ALetter -> Box(Modifier.size(FaceSize.Row.size).box(colors.chosen, FaceSize.Row.size / 2), Alignment.Center) { Letter(start.of, isLarge = false) }
    is Start.AnIcon -> Icon(start.name)
    is Start.ACheck -> CheckBox(start.on)
    is Start.AChoice -> if (start.face == null) ChoiceRing(start.on, start.tone) else androidx.compose.foundation.layout.Row(
        horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically,
    ) {
        ChoiceRing(start.on, start.tone)
        Face(start.face, FaceSize.Row)
    }
    Start.AWheel -> Wheel(18.dp)
}

@Composable
private fun RowWords(
    title: Words?, second: Words?, tone: Tone, over: Words?, note: Words?, noteTone: Tone, reason: Words?, noteMarks: List<Mark> = emptyList(),
    badges: List<RowBadge> = emptyList(), titleLetters: Letters = Letters.Title, third: Words? = null, seal: Words? = null, more: List<Marked> = emptyList(),
    aside: Words? = null, corner: Words? = null, mark: End.ASign? = null, secondLetters: Letters = Letters.Small, secondDot: Stands? = null, cornerTone: Tone = Tone.Soft,
    meter: Float? = null, isCard: Boolean = false,
) {
    val look = colors
    Column {
        if (over != null) Text(over, TextLook.toolDetail, look.soft)
        if (title != null) {
            val titled = @Composable { Titled(title, titleLetters, tone, aside, mark) }
            when {
                corner != null -> WordsAndEnd(titled, { Text(corner, TextLook.meta, cornerTone.color(look)) })
                badges.isEmpty() -> titled()
                else -> InLine {
                    titled()
                    InLine { for (badge in badges) BadgePill(badge.words, badge.tone, badge.sign, badge.outlined, badge.spoken) }
                }
            }
        }
        if (second != null && seal != null) PublishedBy(Publisher(second, seal))
        else if (second != null && secondDot != null) androidx.compose.foundation.layout.Row(
            horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically,
        ) {
            Dot(secondDot)
            Text(second, secondLetters.look, look.soft)
        } else if (second != null) Text(second, secondLetters.look, look.soft, if (isCard) Modifier.padding(top = 3.dp) else Modifier)
        if (third != null) Text(third, TextLook.toolDetail, look.soft)
        if (note != null) Text(note, noteMarks, TextLook.toolDetail, noteTone.color(look))
        for (line in more) Text(line.words, TextLook.toolDetail, line.tone.color(look), if (isCard) Modifier.padding(top = 5.dp) else Modifier)
        if (reason != null) Text(reason, TextLook.toolDetail, look.soft)
        if (meter != null) Box(Modifier.padding(top = 10.dp, bottom = 2.dp)) { Meter(meter) }
    }
}

@Composable
private fun Titled(title: Words, letters: Letters, tone: Tone, aside: Words?, mark: End.ASign?) {
    if (mark != null) return androidx.compose.foundation.layout.Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.weight(1f, fill = false)) { Titled(title, letters, tone, aside, null) }
        Box(Modifier.semantics { contentDescription = mark.says.said }) { Signed(mark) }
    }
    if (aside == null) return Text(title, letters.look, tone.color(colors))
    // One text, so that both stand on the same line and break together when they have no room.
    val small = LocalLook.current.style(TextLook.meta).toSpanStyle().copy(color = colors.soft)
    val both = title + aside
    BasicText(
        remember(title, aside, small) {
            buildAnnotatedString {
                append(title.shown)
                append("  ")
                withStyle(small) { append(aside.behind(title)) }
            }
        },
        if (both.shown == both.said) Modifier else Modifier.semantics { contentDescription = both.said },
        LocalLook.current.style(letters.look).merge(color = tone.color(colors), textDirection = title.direction),
    )
}

/** The ends that are words go below the title when they don't fit beside it. The signs stay where they are. */
@Composable
private fun Ended(end: End?, isFromTop: Boolean = false, isUnderWay: Boolean = false, areSignsAtTop: Boolean = false, words: @Composable () -> Unit) {
    val parts = when (end) {
        null -> if (isUnderWay) emptyList() else return words()
        is End.One -> listOf(end)
        is End.Two -> listOf(end.first, end.second)
    }
    val said = parts.filter { it is End.Value }
    val signs = parts - said.toSet()
    androidx.compose.foundation.layout.Row(verticalAlignment = if (areSignsAtTop) Alignment.Top else Alignment.CenterVertically) {
        Box(Modifier.weight(1f)) {
            if (said.isEmpty()) words() else WordsAndEnd(words, { said.forEach { Ending(it) } }, isAtTop = isFromTop)
        }
        if (isUnderWay) {
            Spacer(Modifier.width(8.dp))
            Wheel()
        } else for (sign in signs) {
            Spacer(Modifier.width(8.dp))
            Box(if (areSignsAtTop) Modifier.padding(top = 2.dp) else Modifier) { Signed(sign) }
        }
    }
}

@Composable
private fun Ending(end: End.One) {
    if (end is End.Value) Text(end.words, TextLook.value, end.tone.color(colors))
}

@Composable
private fun Signed(end: End.One) = when (end) {
    End.Arrow -> Drawn(Sign.Arrow, 17.dp, colors.faint)
    End.Out -> Drawn(Sign.Out, 17.dp, colors.faint)
    End.Down -> Drawn(Sign.Down, 16.dp, colors.faint)
    is End.Unfolds -> Drawn(if (end.isOpen) Sign.Down else Sign.Arrow, 17.dp, colors.faint)
    is End.ASign -> Drawn(end.sign, 16.dp, colors.faint)
    is End.Check -> CheckBox(end.on, paleTick = end.paleTick)
    is End.Tick -> TickMark(end.on)
    is End.Dot -> Dot(end.stands)
    is End.AFace -> Face(end.face, FaceSize.Choice)
    is End.HowItCame -> CameSign(end.came, 28.dp)
    is End.Value -> Unit
}

private fun all(start: Start?, end: End?) = listOfNotNull(start) + when (end) {
    null -> emptyList()
    is End.One -> listOf(end)
    is End.Two -> listOf(end.first, end.second)
}

private fun roleOf(start: Start?, end: End?): Role = all(start, end).firstNotNullOfOrNull {
    when (it) {
        is Start.ACheck, is End.Check, is End.Tick -> Role.Checkbox
        is Start.AChoice -> Role.RadioButton
        else -> null
    }
} ?: Role.Button

private fun Modifier.stateOf(start: Start?, end: End?, onTap: () -> Unit = {}): Modifier = all(start, end).fold(this) { modifier, part ->
    when (part) {
        is Start.ACheck -> modifier.semantics { toggleableState = ToggleableState(part.on) }
        is End.Check -> modifier.semantics { toggleableState = ToggleableState(part.on) }
        is End.Tick -> modifier.semantics { toggleableState = ToggleableState(part.on) }
        is Start.AChoice -> modifier.semantics { selected = part.on }
        is Start.ATile -> if (part.means == null) modifier else modifier.semantics { stateDescription = part.means.said }
        is End.Unfolds -> modifier.folds(part.isOpen, onTap)
        is End.ASign -> modifier.semantics { stateDescription = part.says.said }
        is End.HowItCame -> if (part.says == null) modifier else modifier.semantics { stateDescription = part.says.said }
        else -> modifier
    }
}
