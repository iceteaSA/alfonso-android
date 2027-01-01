package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.intl.LocaleList
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextGeometricTransform
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Density
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.Texts
import java.text.Bidi

/**
 * A finished text for a part. **Only [say], [own] and [exact] make one,** so a text that somebody has written into Kotlin doesn't compile.
 *
 * @property shown what stands on the screen. In an [exact] text it has signs between which a line may break, and nobody sees them.
 * @property said the same for TalkBack and for copying, without those signs.
 * @property isOwn somebody else's words and nothing of the app, so they go in the direction of their own first letter.
 * @property isAddress nothing but an email address, see [address].
 */
@Immutable
@ConsistentCopyVisibility
data class Words internal constructor(
    internal val shown: String, internal val said: String, internal val marks: List<ExactMark> = emptyList(), internal val isOwn: Boolean = false,
    internal val languages: List<LanguageMark> = emptyList(), internal val isAddress: Boolean = false,
)

internal data class ExactMark(val start: Int, val end: Int, val isCode: Boolean)
internal data class LanguageMark(val start: Int, val end: Int, val tag: String)

/** Names the voice for a text whose language is known, without changing its words. */
fun Words.spokenIn(tag: String): Words = copy(languages = listOf(LanguageMark(0, shown.length, tag)))

internal fun Words.annotated() = buildAnnotatedString {
    append(shown)
    languages.forEach { addStyle(SpanStyle(localeList = LocaleList(it.tag)), it.start, it.end) }
}

/** A sentence of `words/` as a text. */
@Composable
fun say(sentence: Sentence): Words {
    val texts = LocalLook.current.texts
    return remember(sentence, texts) { texts.say(sentence) }
}

/** The app's own sentence, or somebody else's words as they are. */
@Composable
fun say(line: Line): Words {
    val texts = LocalLook.current.texts
    return remember(line, texts) { texts.say(line) }
}

/** A fixed text of `words/`, such as a heading or a button: `say(R.string.cancel)`. */
@Composable
fun say(resource: Int): Words = say(Sentence(resource, null, emptyList()))

/** What a person or a Fonso has written, as it is: the title of a document, a value that was typed. Never a text of the app. */
fun own(text: String): Words = Words(text, text, isOwn = true)

/**
 * What a computer has written without spaces: a path, an address, an id, a command. A line may break behind `/`, `@`, `.`, `-` and `_`, but not
 * behind the `/` with which a path begins, and nothing of it is ever cut off.
 */
fun exact(text: String): Words {
    val shown = text.replace(BREAKS) { it.value + BREAK_HERE }.withWholePaths()
    val mixed = text.any { it.code > 127 } && Bidi.requiresBidi(text.toCharArray(), 0, text.length)
    return Words(if (mixed) shown.inWrittenOrder() else shown, text)
}

/**
 * An email address that stands alone. It can be much longer than a line: it takes two at most, and then something is left out in its middle, because its
 * end says whose it is. TalkBack says all of it.
 */
fun address(words: Words): Words = Words(words.shown.replace(BREAKS) { it.value + BREAK_HERE }, words.said, isAddress = true)

/** A slash between two Hebrew names otherwise joins them into one right-to-left run.
 * Anchor the separators, not the letters: a direction override would reverse each name.
 * Only the drawing gets the marks. Copying and TalkBack use the original value. */
private fun String.inWrittenOrder(): String = buildString {
    append(LEFT_TO_RIGHT)
    for (c in this@inWrittenOrder) {
        if (c in "/\\@.:=-_" && last() != LEFT_TO_RIGHT) append(LEFT_TO_RIGHT)
        append(c)
    }
}

private const val LEFT_TO_RIGHT = '\u200E'

/** File paths with escapes and lookalikes marked, even where an invisible break lets a path wrap. */
fun exact(lines: List<Revealed>): Words {
    val parts = lines.flatMapIndexed { at, line ->
        if (at == 0) line.parts else listOf(Revealed.Part("\n", false)) + line.parts
    }
    val plain = exact(parts.joinToString("") { it.text })
    if (parts.none { it.isCode || it.isLookalike }) return plain
    val marks = buildList {
        var end = 0
        for (part in parts) {
            if (part.text.isEmpty()) continue
            val start = plain.shown.indexOf(part.text.first(), end)
            end = start + 1
            for (char in part.text.drop(1)) end = plain.shown.indexOf(char, end) + 1
            if (part.isCode || part.isLookalike) add(ExactMark(start, end, part.isCode))
        }
    }
    return plain.copy(marks = marks)
}

/** A code to compare, such as "012 345". TalkBack says each digit by itself and makes a pause between the groups, so it can be followed on the other screen. */
fun digits(code: String): Words = Words(code, code.trim().split(' ').joinToString(", ") { group -> group.toList().joinToString(" ") })

/** The text itself, for what TalkBack says about something that a page draws by itself. What can be seen goes into a part. */
fun text(words: Words): String = words.said

/** The same on the screen, and [said] for TalkBack: for a number that says nothing by itself, or a button that needs what is above it. */
fun Words.saidAs(said: Words) = Words(shown, said.said, isOwn = isOwn)

/** The same on the screen, and [more] behind it for TalkBack: what only a sign beside the words shows. */
internal fun Words.saidWith(more: Words) = copy(said = "$said, ${more.said}")

/** Two sentences, one behind the other. */
operator fun Words.plus(next: Words) = joined(listOf(this, next), " ")

/** Several short things in one line that have nothing to do with each other's grammar: "Juniper · Send mail". */
fun dotted(words: List<Words>): Words = joined(words, " · ")

/** Whole sentences, one behind the other in one paragraph. */
fun together(sentences: List<Words>): Words = joined(sentences, " ")

/** Two of them, each on a line of its own. For the small line of a [Row], where two things have to be said. */
fun Words.below(next: Words) = joined(listOf(this, next), "\n")

/** Beside words of the app, a name from the right is kept apart, as it is inside of a sentence. */
private fun joined(all: List<Words>, between: String): Words {
    val areOwn = all.all { it.isOwn }
    val parts = if (areOwn) all else all.map {
        when {
            it.isOwn && Bidi.requiresBidi(it.shown.toCharArray(), 0, it.shown.length) -> Words(isolated(it.shown), isolated(it.said))
            // Behind a path that ends with a Hebrew name a number would otherwise go into the path.
            it.shown.startsWith(LEFT_TO_RIGHT) -> it.copy(shown = it.shown + LEFT_TO_RIGHT)
            else -> it
        }
    }
    var start = 0
    val languages = parts.flatMap { part ->
        part.languages.map { it.copy(start = it.start + start, end = it.end + start) }.also { start += part.shown.length + between.length }
    }
    return Words(parts.joinToString(between) { it.shown }, parts.joinToString(between) { it.said }, isOwn = areOwn, languages = languages)
}

private val BREAKS = Regex("[/@.\\-_](?=.)")

/** The first sign of a path. A `/` alone at the end of a line looks like a mistake, and Android would break there by itself. */
private val PATH_BEGINS = Regex("(?<![^\\s“])/\u200B?(?=[^\\s/])")

private fun String.withWholePaths() = if ('/' in this) replace(PATH_BEGINS, "/$NO_BREAK_HERE") else this

/**
 * After the hyphen of a long German word, such as "Zugangsdaten-Tresor". Android ends no line at a hyphen by itself, so where such a word doesn't
 * fit it would break it anywhere. In a name such as "home-pc" no big letter comes behind the hyphen, and that stays whole.
 */
private val LONG_WORD = Regex("(?<=\\p{L}{3}-)(?=\\p{Lu}\\p{L}{3})")

private fun String.withPartsOfLongWords() = if ('-' in this) replace(LONG_WORD, BREAK_HERE) else this

/** A space without width. */
private const val BREAK_HERE = "\u200B"

/** The opposite of [BREAK_HERE]: also without width, but the two signs beside it stay in one line. */
private const val NO_BREAK_HERE = "\u2060"

internal fun Texts.say(sentence: Sentence): Words {
    val text = write(sentence)
    // A sentence that is nothing but a name from the right. Alone it's no longer kept apart from anything.
    val isName = text.startsWith(ISOLATE) && text.indexOf(ISOLATE_ENDS) == text.lastIndex
    val said = if (isName) text.substring(1, text.lastIndex) else text
    val shown = said.withWholePaths()
    return Words(if (isName || languageLocale.language != "de") shown else shown.withPartsOfLongWords(), said, isOwn = isName)
}

internal fun Texts.say(line: Line): Words = when (line) {
    is Line.Own -> Words(line.text.withWholePaths(), line.text, isOwn = true)
    is Line.Ours -> say(line.sentence)
}

/** Every text of the parts. */
@Composable
internal fun Text(
    words: Words,
    look: TextLook,
    color: Color,
    modifier: Modifier = Modifier,
    align: TextAlign = TextAlign.Unspecified,
    lines: Int = Int.MAX_VALUE,
    minLines: Int = 1,
    breaks: LineBreak = LineBreak.Unspecified,
) {
    val style = LocalLook.current.style(look).merge(lineBreak = breaks)
    if (words.isAddress) return InTwoLines(words, style.merge(color = color, textAlign = align), modifier)
    if (words.marks.isNotEmpty() || words.languages.isNotEmpty()) {
        val warns = colors.amber
        val marked = remember(words, warns) { buildAnnotatedString {
            append(words.annotated())
            for (mark in words.marks) addStyle(partStyle(mark.isCode, warns), mark.start, mark.end)
        } }
        BasicText(marked, modifier.says(words), style.merge(color = color, textAlign = align, textDirection = words.direction), maxLines = lines, minLines = minLines,
            overflow = if (lines == Int.MAX_VALUE) TextOverflow.Clip else TextOverflow.Ellipsis)
        return
    }
    BasicText(
        words.shown,
        modifier.says(words),
        style.merge(color = color, textAlign = align, textDirection = words.direction),
        maxLines = lines,
        minLines = minLines,
        overflow = if (lines == Int.MAX_VALUE) TextOverflow.Clip else TextOverflow.Ellipsis,
    )
}

/**
 * Nearly every address fits, and then it's measured once like any other text. Only after one that doesn't was measured, letters are left out until the
 * rest fits. So a list pays nothing for it.
 */
@Composable
private fun InTwoLines(words: Words, style: TextStyle, modifier: Modifier) {
    var room by remember(words, style) { mutableStateOf(RoomForLetters(0, Int.MAX_VALUE)) }
    val shown = remember(words, room.letters) { if (room.letters >= words.said.length) words.shown else withoutMiddle(words.said, room.letters).replace(BREAKS) { it.value + BREAK_HERE } }
    BasicText(
        shown, modifier.semantics { contentDescription = words.said }, style, maxLines = 2, overflow = TextOverflow.Ellipsis,
        onTextLayout = {
            val width = it.layoutInput.constraints.maxWidth
            if (room.letters != Int.MAX_VALUE && width != room.width) room = RoomForLetters(width, Int.MAX_VALUE)
            else if (it.hasVisualOverflow) {
                val seen = shown.take(it.getLineEnd(it.lineCount - 1, visibleEnd = true)).count { letter -> letter != BREAK_HERE.single() }
                room = RoomForLetters(width, minOf(seen, room.letters - 2).coerceAtLeast(2))
            }
        },
    )
}

/** So many letters of an address fit into two lines of this width. */
@Immutable
private data class RoomForLetters(val width: Int, val letters: Int)

/** So many letters of it, as many from its beginning as from its end. */
internal fun withoutMiddle(text: String, letters: Int): String = text.take((letters + 1) / 2) + "…" + text.takeLast(letters / 2)

/** Without it TalkBack would stumble over the signs for the line breaks. */
internal fun Modifier.says(words: Words) =
    if (words.shown == words.said) this else semantics { contentDescription = words.said }

/**
 * Some words in a paragraph that look another way: the name of a button that the person has to look for, or a command.
 *
 * @property words they stand somewhere in the paragraph, letter for letter. When they don't, nothing is marked.
 */
@Immutable
data class Mark(val words: Words, val look: MarkLook = MarkLook.Strong) {
    internal val isCode get() = look == MarkLook.Code
}

enum class MarkLook {
    Strong,

    /** In letters of one width, and never broken into two lines. */
    Code,

    /** In the color of the ink, where the others are softer: somebody's own words behind the app's. */
    Ink,

    /** Strong, and in the color of something that wasn't allowed or has failed. The words have to say the same. */
    Wrong,
}

/**
 * One paragraph of somebody's words in which each sign that nobody can see is written as a code, such as `\u202e`. A command or a mail can
 * look harmless and be another one because of such a sign, so the codes stand out. The core finds them: `shown()` in `ui/things` makes this of
 * its types.
 *
 * Its text says nothing about what it holds, because a mail that somebody allows belongs into no record.
 */
@Immutable
data class Revealed(internal val parts: List<Part>) {
    /** @property isCode it stands for a sign that can't be seen. */
    data class Part(val text: String, val isCode: Boolean, val isLookalike: Boolean = false) {
        override fun toString() = "Part(..)"
    }

    override fun toString() = "Revealed(..)"
}

/** A text without anything that can't be seen, one paragraph for each of its lines. */
fun revealed(text: String): List<Revealed> = text.split('\n').map { Revealed(if (it.isEmpty()) emptyList() else listOf(Revealed.Part(it, isCode = false))) }

/** The words of a [Revealed], with the codes in the color of a warning. An empty paragraph is an empty line, and TalkBack goes past it. */
@Composable
fun Paragraph(of: Revealed, letters: Letters = Letters.Code, tone: Tone = Tone.Ink, spokenIn: String? = null) {
    val style = LocalLook.current.style(letters.look)
    val warns = colors.amber
    val text = remember(of, warns, spokenIn) {
        val text = of.text(warns)
        if (spokenIn == null) text else buildAnnotatedString {
            append(text)
            addStyle(SpanStyle(localeList = LocaleList(spokenIn)), 0, length)
        }
    }
    BasicText(text, if (text.isEmpty()) Modifier.clearAndSetSemantics {} else Modifier.across(isFromRight(text)), style.merge(color = tone.color(colors)).byFirstLetter())
}

internal fun Revealed.text(warns: Color): AnnotatedString = buildAnnotatedString {
    for (part in parts) {
        // Compose gives a tab the width of half a letter, and lines that are set in would look as if they weren't.
        val visible = part.text.replace(TAB, "    ")
        if (part.isCode || part.isLookalike) withStyle(partStyle(part.isCode, warns)) { append(visible) }
        else append(visible)
    }
}

private fun partStyle(isCode: Boolean, warns: Color) = if (isCode) SpanStyle(color = warns, fontWeight = strong)
    else SpanStyle(textDecoration = TextDecoration.Underline)

private const val TAB = "\t"

@Composable
internal fun Text(words: Words, marks: List<Mark>, look: TextLook, color: Color, modifier: Modifier = Modifier, align: TextAlign = TextAlign.Unspecified) {
    if (marks.isEmpty()) return Text(words, look, color, modifier, align)
    val all = colors
    val style = LocalLook.current.style(look).merge(color = color, textAlign = align, textDirection = words.direction)
    if (marks.none { it.isCode }) {
        val marked = remember(words, marks, all) { marked(words, marks, all.ink, all.brick) }
        return BasicText(marked, modifier, style)
    }
    BoxWithConstraints(modifier) {
        // Android can split even a nonbreaking command inside an option. On narrow screens
        // fit just the command to the available line, keeping the chosen letter height.
        val width = constraints.maxWidth
        val measurer = rememberTextMeasurer()
        val marked = remember(words, marks, all, style, width, measurer) {
            marked(words, marks, all.ink, all.brick) { command ->
                val needed = measurer.measure(command, style.copy(fontFamily = FontFamily.Monospace), softWrap = false).size.width
                if (needed <= width) null else TextGeometricTransform(scaleX = ((width - 1f) / needed).coerceAtLeast(.85f))
            }
        }
        BasicText(marked, Modifier.semantics { contentDescription = words.said }, style)
    }
}

private fun marked(
    words: Words, marks: List<Mark>, ink: Color, brick: Color, fit: (String) -> TextGeometricTransform? = { null },
): AnnotatedString = buildAnnotatedString {
    // A command stands in one line. Broken into two it looks like two of them.
    var text = words.shown
    for (mark in marks) if (mark.isCode) text = text.replace(mark.words.shown, whole(mark.words.shown))
    append(text)
    if (text == words.shown) words.languages.forEach { addStyle(SpanStyle(localeList = LocaleList(it.tag)), it.start, it.end) }
    for (mark in marks) {
        val its = if (mark.isCode) whole(mark.words.shown) else mark.words.shown
        val from = text.indexOf(its)
        if (from < 0) continue
        val look = when (mark.look) {
            MarkLook.Strong -> SpanStyle(color = ink, fontWeight = strong)
            MarkLook.Code -> SpanStyle(color = ink, fontFamily = FontFamily.Monospace, textGeometricTransform = fit(its))
            MarkLook.Ink -> SpanStyle(color = ink)
            MarkLook.Wrong -> SpanStyle(color = brick, fontWeight = strong)
        }
        addStyle(look, from, from + its.length)
    }
}

private fun whole(command: String) = command.replace(' ', '\u00A0').replace("-", "-$HOLDS")

/** A sign without width at which no line breaks. */
private const val HOLDS = "\u2060"

/** For the bars, whose words grow less than the others, so that there's room for the page. */
@Composable
@ReadOnlyComposable
internal fun barDensity(): Density {
    val density = LocalDensity.current
    return if (density.fontScale <= LARGEST_IN_BAR) density else Density(density.density, LARGEST_IN_BAR)
}

private const val LARGEST_IN_BAR = 1.3f
