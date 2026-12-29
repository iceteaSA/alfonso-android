package io.cortexkit.alfonso.ui.checks

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsOwner
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.TextLayoutResult
import io.cortexkit.alfonso.ui.Beginning
import io.cortexkit.alfonso.ui.Floats
import io.cortexkit.alfonso.ui.StandsClose
import java.util.Locale
import kotlin.math.roundToInt

/**
 * What TalkBack finds on a screen, one line for each thing that it stops at, with its place and size in dp. Below it every text that is drawn
 * in it, with its exact place, so that a text that has moved by a hair is seen here and not in the picture.
 *
 * [wrong] has what nobody could use: a button without a name, a text that takes no room or is cut off, a place to touch that is too small,
 * two of them that lie over each other, and a text that is written over another one.
 */
internal class Says(owner: SemanticsOwner) {
    private val lines = ArrayList<String>()
    /** @property layer what lies over something else on purpose has another one. */
    private class Placed(val name: String, val area: Rect, val layer: Any?)

    private val touched = ArrayList<Placed>()

    /** The texts as they are drawn, each with its place. */
    private val written = ArrayList<Placed>()
    val wrong = ArrayList<String>()

    /**
     * One text as it's drawn, for [Misfits].
     *
     * @property at where it hangs in the page. The same text has the same place in every language, as long as the page has the same parts.
     * @property cut why somebody can't read all of it, or null.
     * @property fits how many of its letters can be read.
     * @property broken a word that goes on in the next line without a hyphen, because it's longer than a whole line, or null.
     * @property misplaced a mark at the beginning of a line that belongs to the end of the one before, or the other way round, or null.
     * @property isInButton whether it's what a button says.
     */
    class Drawn(val at: List<Int>, val text: String, val lines: Int, val cut: String?, val fits: Int, val broken: String?, val misplaced: String?, val isInButton: Boolean, val place: String, val beyond: String?)

    val drawn = ArrayList<Drawn>()
    val text get() = lines.joinToString("\n", postfix = "\n")

    /** Each element alone, without what TalkBack puts together. */
    private val single = HashMap<Int, SemanticsNode>()

    init {
        fun keep(node: SemanticsNode) {
            single[node.id] = node
            node.children.forEach(::keep)
        }
        keep(owner.unmergedRootSemanticsNode)
        look(owner.rootSemanticsNode)
        // A hair of rounding is no overlap.
        compare(touched, 1.5f) { one, other, both -> "“$one” and “$other” lie over each other: $both" }
        // The line of a text is higher than its letters.
        compare(written, 4f * Display.PIXELS) { one, other, both -> "“$one” is written over “$other”: $both" }
    }

    private fun compare(all: List<Placed>, freedom: Float, says: (String, String, String) -> String) {
        for ((at, one) in all.withIndex()) for (other in all.drop(at + 1)) {
            if (one.layer != other.layer) continue
            val both = one.area.intersect(other.area)
            if (both.width > freedom && both.height > freedom) wrong += says(one.name, other.name, place(both))
        }
    }

    private fun floats(node: SemanticsNode) = generateSequence(node) { it.parent }.any { it.config.getOrNull(Floats) == true }

    /** The list in which it is, or null for a bar or a foot, below which the list goes on. A sheet lies over the page. */
    private fun layer(node: SemanticsNode) = generateSequence(node) { it.parent }
        .firstOrNull { it.config.contains(SemanticsProperties.VerticalScrollAxisRange) || it.config.contains(SemanticsProperties.PaneTitle) || it.config.getOrNull(Floats) == true }?.id

    private fun look(node: SemanticsNode) {
        // A list makes the next piece ready before it's needed. It has no place yet, and TalkBack doesn't find it.
        if (!node.layoutInfo.isPlaced) return
        val own = node.config
        val isStop = own.isMergingSemanticsOfDescendants || own.contains(SemanticsProperties.Text) || own.contains(SemanticsProperties.ContentDescription) ||
            own.contains(SemanticsProperties.EditableText) || own.contains(SemanticsActions.OnClick) || own.contains(SemanticsProperties.PaneTitle)
        val stands = isStop && !node.boundsInRoot.isEmpty
        if (stands) say(node)
        else if (own.contains(SemanticsProperties.Text) && isWanted(node)) wrong += "“${wordsOf(node)}” takes no room"
        // In the order in which TalkBack goes on: some groups say that they come before or after the others.
        node.children.sortedBy { it.config.getOrNull(SemanticsProperties.TraversalIndex) ?: 0f }.forEach(::look)
    }

    /** Something that is scrolled out of sight has no room either, and that's as it should be. */
    private fun isWanted(node: SemanticsNode) = (node.size.width == 0 || node.size.height == 0) && wordsOf(node).isNotBlank()

    private fun say(node: SemanticsNode) {
        val its = node.config
        val words = wordsOf(node)
        val isPressed = its.contains(SemanticsActions.OnClick)
        val isField = its.contains(SemanticsProperties.EditableText)
        val role = when {
            isField -> "field"
            its.getOrNull(SemanticsProperties.Role) != null -> nameOf(its[SemanticsProperties.Role])
            isPressed -> "button"
            its.contains(SemanticsProperties.Heading) -> "heading"
            its.contains(SemanticsProperties.PaneTitle) -> "sheet"
            else -> "text"
        }
        val states = listOfNotNull(
            its.getOrNull(SemanticsProperties.ToggleableState)?.let { if (it == ToggleableState.On) "on" else "off" },
            its.getOrNull(SemanticsProperties.Selected)?.let { if (it) "chosen" else "not chosen" },
            its.getOrNull(SemanticsProperties.StateDescription),
            "folded".takeIf { its.contains(SemanticsActions.Expand) } ?: "unfolded".takeIf { its.contains(SemanticsActions.Collapse) },
            "can't be pressed".takeIf { its.contains(SemanticsProperties.Disabled) },
            "under way".takeIf { its.getOrNull(SemanticsProperties.ProgressBarRangeInfo) == ProgressBarRangeInfo.Indeterminate },
            its.getOrNull(SemanticsProperties.Error)?.let { "wrong: $it" },
            "is said when it changes".takeIf { its.getOrNull(SemanticsProperties.LiveRegion) == LiveRegionMode.Polite },
        )
        val name = its.getOrNull(SemanticsProperties.PaneTitle) ?: words
        lines += "$role “$name”${states.joinToString("") { ", $it" }}  ${place(node.boundsInRoot)}"
        if (!its.contains(SemanticsProperties.PaneTitle)) texts(node)
        if (isPressed && !its.contains(SemanticsProperties.Disabled) && !isField) {
            if (name.isBlank()) wrong += "A $role at ${place(node.boundsInRoot)} has no name"
            val area = node.touchBoundsInRoot
            // One that is half scrolled out of sight is as large as it should be once it's there.
            val isWhole = node.boundsInRoot.height >= node.size.height - 1 && node.boundsInRoot.width >= node.size.width - 1
            if (isWhole && (area.width < LEAST || area.height < LEAST)) wrong += "“$name” is smaller than 48: ${place(area)}"
            // Compose enlarges the touch area of a thing that is half hidden by the foot of its page to 48 again, and that reaches into the button
            // in the foot. A finger on the button still presses the button: Compose prefers what the finger is really on to what only has an
            // enlarged area there. So of a half-hidden thing only the part that is seen can lie over another one.
            // The same is true between two rows that stand close.
            val isLarge = isWhole && its.getOrNull(StandsClose) != true
            touched += Placed(name, if (isLarge) area else node.boundsInRoot, floats(node))
        }
    }

    /** The texts in it as they are drawn. */
    private fun texts(node: SemanticsNode) {
        // A text may be cut off where a tap shows the rest of it.
        val unfolds = node.config.contains(SemanticsActions.Expand)
        fun each(one: SemanticsNode) {
            val results = ArrayList<TextLayoutResult>()
            val read = one.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
            if (read == null || !read(results)) return
            for (result in results) {
                val written = result.layoutInput.text.text.withoutBreaks().replace("\n", " / ")
                val at = one.positionInRoot
                if (one.boundsInRoot.isEmpty) continue
                // A field is one text with its name and its frame, so it covers what stands in them.
                if (!one.config.contains(SemanticsProperties.EditableText)) this.written += Placed(written.take(40), one.boundsInRoot, layer(one))
                lines += "    ${part(at.x)},${part(at.y)} ${part(result.size.width.toFloat())}x${part(result.size.height.toFloat())}" +
                    (if (result.lineCount > 1) " in ${result.lineCount} lines" else "") + " $written"
                // The width of a line is a number with decimals and that of its place isn't, so "didOverflowWidth" is true for nearly all.
                // And each of the two ways to ask is wrong in one case: the first counts a space at the end of a broken line, the second is too
                // large for words in the middle of a line that is itself cut off by the edge of the screen.
                fun width(line: Int) = minOf(result.multiParagraph.getLineWidth(line), result.getLineRight(line) - result.getLineLeft(line))
                val why = when {
                    (0 until result.lineCount).any(result::isLineEllipsized) -> "it ends with “…”"
                    result.didOverflowHeight -> "a line has no room"
                    else -> (0 until result.lineCount).firstOrNull { width(it) > result.size.width + 1.5f }?.let { "${part(width(it))} in ${part(result.size.width.toFloat())}" }
                }
                keep(one, result, written, why)
                if (why != null && !unfolds && !one.config.contains(SemanticsProperties.EditableText) && one.config.getOrNull(Beginning) != true) wrong += "“$written” is cut off: $why"
            }
        }
        fun down(one: SemanticsNode) {
            each(one)
            // A button in it is a stop of its own and has its texts there.
            for (child in one.children) if (!child.config.isMergingSemanticsOfDescendants) down(child)
        }
        single[node.id]?.let(::down)
    }

    /** @param why it's cut off by the size of its own place, or null. */
    private fun keep(one: SemanticsNode, result: TextLayoutResult, written: String, why: String?) {
        val visible = one.boundsInRoot
        val top = one.positionInRoot
        val above = generateSequence(one) { it.parent }.toList()
        val page = above.last()
        // What is scrolled out of sight is still there. What anything else hides is gone.
        val scrolls = above.firstOrNull { it.config.contains(SemanticsProperties.VerticalScrollAxisRange) }
        val scrollsAside = above.any { it.config.contains(SemanticsProperties.HorizontalScrollAxisRange) }
        val window = (scrolls ?: page).boundsInRoot
        val last = result.lineCount - 1
        val shown = minOf(top.y + one.size.height, window.bottom) - maxOf(top.y, window.top)
        val isAmong = generateSequence(one) { it.parent }.any { it.config.contains(SemanticsActions.Expand) }
        val cut = when {
            one.config.contains(SemanticsProperties.EditableText) -> null
            why != null -> why
            // A single line can end with "…" and say nothing of it.
            result.lineCount == 1 && result.multiParagraph.maxIntrinsicWidth > result.size.width + 1.5f -> "it ends with “…”"
            visible.height < shown - 3 -> "something hides ${part(shown - visible.height)} of its height"
            else -> null
        }
        val right = top.x + result.size.width
        val text = result.layoutInput.text.text
        // Chinese may break between any two characters, so only the letters of an alphabet count.
        fun isLetter(at: Int) = at in text.indices && text[at].isLetter() && !Character.isIdeographic(text[at].code)
        val breaks = (0 until last).map(result::getLineEnd).firstOrNull { isLetter(it - 1) && isLetter(it) }
        val broken = breaks?.let { at -> text.substring(0, at).takeLastWhile(Char::isLetter) + "|" + text.substring(at).takeWhile(Char::isLetter) }
        val misplaced = (0 until last).map(result::getLineEnd).firstNotNullOfOrNull { at ->
            text.getOrNull(at)?.takeIf { it in ENDS }?.let { "a line begins with $it" } ?: text.getOrNull(at - 1)?.takeIf { it in BEGINS }?.let { "a line ends with $it" }
        }
        drawn += Drawn(
            at = above.zipWithNext { child, parent -> parent.children.indexOfFirst { it.id == child.id } },
            text = written,
            lines = result.lineCount,
            cut = cut?.let { if (isAmong) "$it, and a tap shows the rest" else if (one.config.getOrNull(Beginning) == true) "$it, as it's meant to: only the beginning" else it },
            // Without the sign at the end, which takes the room of a letter.
            fits = if (cut == null) written.length else minOf(result.getLineEnd(last, visibleEnd = true), result.getOffsetForPosition(Offset(result.size.width.toFloat(), result.size.height - 1f)) - 1),
            broken = broken,
            misplaced = misplaced,
            isInButton = above.any { it.config.getOrNull(SemanticsProperties.Role).let { role -> role == Role.Button || role == Role.Tab } },
            place = place(visible),
            beyond = if (!scrollsAside && (right > page.size.width + 2 || top.x < -2)) "it goes from ${part(top.x)} to ${part(right)}, and the page is ${part(page.size.width.toFloat())} wide" else null,
        )
    }

    private fun wordsOf(node: SemanticsNode): String {
        val its = node.config
        val typed = its.getOrNull(SemanticsProperties.EditableText)?.text
        val name = its.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
        // TalkBack takes the description of a thing in place of its text.
        val texts = if (name.isNotEmpty() && !its.isMergingSemanticsOfDescendants) emptyList() else its.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text }
        val all = name + texts.filter { text -> name.none { it.withoutBreaks() == text.withoutBreaks() } } + listOfNotNull(typed)
        return all.joinToString(", ").withoutBreaks().replace("\n", " / ")
    }

    private fun place(it: Rect) = "${part(it.left)},${part(it.top)} ${part(it.width)}x${part(it.height)}"

    private fun part(pixels: Float): String {
        val tenths = (pixels / Display.PIXELS * 10).roundToInt()
        return if (tenths % 10 == 0) "${tenths / 10}" else "%.1f".format(Locale.ROOT, tenths / 10f)
    }

    private fun nameOf(role: Role) = when (role) {
        Role.Button -> "button"
        Role.Checkbox -> "box"
        Role.RadioButton -> "one of several"
        Role.Switch -> "switch"
        Role.Tab -> "tab"
        Role.Image -> "picture"
        else -> role.toString()
    }

    private companion object {
        /** 48 dp in pixels, less a hair of rounding. */
        const val LEAST = 48f * Display.PIXELS - 1.5f

        /** What no line begins with, and what none ends with. */
        const val ENDS = "，。、；：？！）」』》〉】”’»,.;:?!)]…%"
        const val BEGINS = "（「『《〈【“‘«([„"
    }
}

/** The signs that only say where a line may break and where not. Nobody sees or hears them. */
private fun String.withoutBreaks() = replace(BREAKS, "")

private val BREAKS = Regex("[\u200B\u2060]")
