package io.cortexkit.alfonso.chat

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.ScrollAxisRange
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.Call
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.Note
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.Stretch
import io.cortexkit.alfonso.bridge.chat.Tone
import io.cortexkit.alfonso.bridge.display.Below
import io.cortexkit.alfonso.bridge.display.Form
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.written.plainWords
import java.time.ZoneOffset
import kotlin.math.abs
import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Before
import org.junit.Test

/**
 * Anything can happen in a chat in any order, while the person reads, drags, or only rests a finger on it. After each step:
 *
 * - What they read stands where it stood, unless they have moved it themselves. Whoever was at the end is at the end.
 * - A stretch of work that they press stays below the finger, also at the end. Only when nothing more lies below it, there's no room for that.
 * - Each day has one line, above its first row.
 * - Every row of the core is there once, in its order, and none of those in sight is empty.
 */
@OptIn(ExperimentalTestApi::class)
class RandomHandTest : ScreenTest() {
    @Before
    fun beginsAnew() = LastChat.forget()

    /** A chat as the core could have it. Each row begins with a word that no other one has, so that no two have the same words. */
    private class Made(val random: Random) {
        private var number = 5_000
        private var older = 5_000
        private var typed = 0
        var rows: List<Row> = List(12) { newer() }
        var was: Map<String, String> = emptyMap()

        /** The texts that the person sees now. */
        var inSight: Set<String> = emptySet()

        private fun words(least: Int, most: Int) = List(random.nextInt(least, most)) { WORDS[random.nextInt(WORDS.size)] }.joinToString(" ")

        /** One every two hours, so that lines of days come and go among them. */
        private fun momentOf(number: Int) = NOON + number * 7_200_000L
        private fun of(number: Int): Row = says(number) at momentOf(number)

        private fun says(number: Int): Row = when (random.nextInt(6)) {
            0, 1 -> me("r$number", "R$number ${words(1, 30)}")
            2 -> said("r$number", written(paragraph("R$number ${words(3, 60)}"), bullets(words(2, 12), words(2, 12)), paragraph(words(3, 40))))
            3 -> said("r$number", "R$number ${words(3, 90)}", bubble = false)
            4 -> row("r$number", Says.Note(Note(null, "R$number ${words(2, 8)}", Tone.Quiet, null, null, "")))
            else -> row("r$number", Says.Stretch(Stretch(listOf("R$number ${words(2, 5)}"), 0, "12s", null, null, open = false)))
        }

        private fun newer() = of(number++)

        private fun calls(line: Row) = List(random.nextInt(1, 5)) {
            val title = "${line.key.uppercase()}C$it"
            row(
                "${line.key}.$it", Says.Call(Call(Sign.Terminal, title, "$title ${words(1, 3)}", code = false, cutMiddle = false, CallState.Over, failed = false, unanswered = false, dropped = false, null, "1 s", 0, Form(Below.Nothing), null, title)),
                if (it == 0) Above.UnderLine else Above.SameBlock, under = line.key,
            ) at checkNotNull(line.at) + it * 5 * 3_600_000L
        }

        private fun turned(line: Row, open: Boolean) = line.copy(says = Says.Stretch((line.says as Says.Stretch).stretch.copy(open = open)))

        /** @return what happened, for the message of a failure, and the key of the row that the person has touched. */
        fun happens(): Pair<String, String?> {
            was = emptyMap()
            val live = rows.indexOfLast { it.key == "live" }
            when (random.nextInt(10)) {
                0, 1, 2 -> {
                    if (live < 0) rows = rows + said("live", "Rlive ${words(1, 4)}", bubble = false, flow = growing(0)) + now()
                    else {
                        val before = ((rows[live].says as Says.Words).words.words.blocks[0].block as io.cortexkit.alfonso.bridge.words.Block.Paragraph).text.text
                        rows = rows.toMutableList().also { it[live] = said("live", "$before ${words(1, 25)}", bubble = false, flow = growing(before.length)) }
                    }
                    return "words come in" to null
                }
                3 -> {
                    if (live >= 0) {
                        val done = "r${number++}"
                        val row = rows[live]
                        // Its first word stays, so that it's found under its new name.
                        rows = rows.filter { it.key != "now" }.map { if (it.key == "live") row.copy(key = done) else it }
                        was = mapOf(done to "live")
                    }
                    return "the answer is over" to null
                }
                4 -> {
                    val at = rows.indexOfFirst { it.key == "live" }.let { if (it < 0) rows.size else it }
                    rows = rows.take(at) + List(random.nextInt(1, 4)) { newer() } + rows.drop(at)
                    return "new messages" to null
                }
                5 -> {
                    rows = List(random.nextInt(3, 25)) { of(--older) }.reversed() + rows
                    return "older messages" to null
                }
                6 -> {
                    if (rows.size > 8) {
                        val gone = rows[random.nextInt(rows.size)].key
                        if (gone != "live" && gone != "now") rows = rows.filter { it.key != gone && it.under != gone }
                    }
                    return "a row goes" to null
                }
                7 -> {
                    // Not touched: another page of the core has opened it, or a level has.
                    val open = random.nextBoolean()
                    // One that stands so already is the same row as before, with the same calls, as in the core.
                    val kept = rows.filter { (it.says as? Says.Stretch)?.stretch?.open == open }.mapTo(HashSet()) { it.key }
                    rows = rows.filter { it.under == null || it.under in kept }.flatMap { row ->
                        if (row.says !is Says.Stretch || row.key in kept) listOf(row) else turned(row, open).let { if (open) listOf(it) + calls(it) else listOf(it) }
                    }
                    return "another level" to null
                }
                8 -> {
                    val at = rows.indices.filter { rows[it].says is Says.Words && rows[it].key != "live" }.randomOrNull(random)
                    if (at != null) {
                        typed++
                        rows = rows.toMutableList().also { it[at] = said(it[at].key, "${rows[at].key.uppercase()} ${words(3, 60)}", bubble = random.nextBoolean()).copy(at = it[at].at) }
                    }
                    return "a message was changed" to null
                }
                else -> {
                    // One in sight if there is any, because only that one can be pressed.
                    val lines = rows.filter { it.says is Says.Stretch }
                    val line = lines.filter { row -> (row.says as Says.Stretch).stretch.done.joinToString() in inSight }.ifEmpty { lines }.randomOrNull(random) ?: return "nothing" to null
                    return "a stretch is touched" to line.key
                }
            }
        }

        fun touched(key: String) {
            rows = rows.filter { it.under != key }.flatMap { row ->
                if (row.key != key) listOf(row) else turned(row, !(row.says as Says.Stretch).stretch.open).let { if ((it.says as Says.Stretch).stretch.open) listOf(it) + calls(it) else listOf(it) }
            }
        }
    }

    /** Each text in sight, by its longest line, and how far its upper edge is from the top. No two rows have the same words. */
    private fun AndroidComposeUiTest<ComponentActivity>.inSight(least: Float = 0f): Map<String, Float> {
        val found = LinkedHashMap<String, Float>()
        fun looks(node: SemanticsNode) {
            // The list makes the next piece ready before it's needed. That one isn't on the screen, and it still says a place.
            if (!node.layoutInfo.isPlaced) return
            val line = node.config.getOrNull(SemanticsProperties.Text)?.firstOrNull()?.text?.lines()?.maxByOrNull { it.length }?.trim()
            if (line != null && line.length > 5 && node.boundsInRoot.bottom > TOP + least && node.positionInRoot.y < BOTTOM) found.putIfAbsent(line, node.positionInRoot.y)
            node.children.forEach(::looks)
        }
        looks(onRoot(useUnmergedTree = true).fetchSemanticsNode())
        return found
    }

    /** For the message of a failure. */
    private fun short(seen: Map<String, Float>) = seen.entries.sortedBy { it.value }.joinToString { (words, at) -> "${at.toInt()} ${words.take(18)}" }

    private fun wordsOf(row: Row): String = when (val says = row.says) {
        is Says.Person -> says.person.text
        is Says.Words -> plainWords(says.words.words)
        is Says.Note -> says.note.text
        is Says.Stretch -> says.stretch.done.joinToString()
        is Says.Call -> says.call.title
        else -> ""
    }

    private fun AndroidComposeUiTest<ComponentActivity>.range(): ScrollAxisRange? {
        fun of(node: SemanticsNode): ScrollAxisRange? = node.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange) ?: node.children.firstNotNullOfOrNull(::of)
        return of(onRoot(useUnmergedTree = true).fetchSemanticsNode())
    }

    /** It's counted from the newest row. */
    private fun AndroidComposeUiTest<ComponentActivity>.isAtEnd() = (range()?.value?.invoke() ?: 0f) <= NEAR

    /** Not a pixel of the page lies below what is seen. */
    private fun AndroidComposeUiTest<ComponentActivity>.isAtVeryEnd() = (range()?.value?.invoke() ?: 0f) == 0f

    /** The oldest row is in sight as a whole. */
    private fun AndroidComposeUiTest<ComponentActivity>.isAtTop() = range()?.let { it.value() >= it.maxValue() } ?: true

    private var compared = 0
    private var touches = 0

    private fun walk(seed: Int, steps: Int) {
        val random = Random(seed)
        val made = Made(random)
        var page by mutableStateOf(Shown(made.rows))
        var onScreen = emptyList<String>()
        val story = ArrayList<String>()
        LastChat.forget()
        screen({
            Chat(page, does = { does ->
                when (val what = (does as? OnChatPage.Chat)?.what) {
                    is OnChat.Near -> onScreen = what.onScreen
                    is OnChat.Folds -> {
                        made.touched(what.line)
                        page = Shown(made.rows)
                    }
                    else -> Unit
                }
            })
        }) {
            repeat(steps) {
                if (random.nextInt(3) == 0) {
                    val by = random.nextInt(-900, 900).toFloat()
                    story += "drags by $by"
                    onRoot().performTouchInput {
                        down(Offset(5f, centerY))
                        repeat(8) { moveBy(Offset(0f, by / 8)) }
                        advanceEventTime(300)
                        up()
                    }
                    waitForIdle()
                }
                val rests = random.nextInt(4) == 0
                if (rests) onRoot().performTouchInput { down(Offset(5f, centerY)) }
                waitForIdle()
                val wasAtEnd = isAtEnd()
                val before = inSight()
                val clear = inSight(CLEAR)
                val rowsBefore = made.rows.associateBy { it.key }
                made.inSight = before.keys
                val (what, line) = made.happens()
                story += if (rests) "$what, below a finger" else what
                val pressed = line?.let { wordsOf(rowsBefore.getValue(it)) }
                val pressedAt = pressed?.let(before::get)
                // What lies half below one of the bars would only press the bar.
                val isPressed = pressedAt != null && !rests && pressedAt > TOP + FREE && pressedAt < BOTTOM - FREE
                if (isPressed) onNodeWithText(checkNotNull(pressed)).performTouchInput { click() } else page = Shown(made.rows, was = made.was)
                waitForIdle()
                fun says() = "seed $seed: ${story.takeLast(6)}"
                val after = inSight()
                if (isPressed) {
                    touches++
                    val now = after[pressed]
                    if (!isAtEnd() && (now == null || abs(now - checkNotNull(pressedAt)) > 1.5f)) fail("${says()} the pressed “$pressed” was at $pressedAt and is at $now")
                } else if (wasAtEnd) assertTrue("${says()} it has left the end", isAtEnd())
                else {
                    // The uppermost row in sight that is still as it was stays where it is, and what has changed moves only what is below it.
                    val still = rowsBefore.values.filter { row -> made.rows.any { it === row } }.flatMap { wordsOf(it).lines() }
                    val text = before.keys.filter { found -> still.any { it.endsWith(found) && it.length < found.length + A_SIGN } }.minByOrNull(before::getValue)
                        // Of one that is all but behind the bar nobody can say whether it was the uppermost.
                        ?.takeIf { it in clear }
                    val now = text?.let(after::get)
                    if (text != null) compared++
                    // When what was above it has gone and nothing older is there, the rows below move up. And when so much has gone below it that the page
                    // ends sooner, the rows above come down with its end: the page stands exactly there then, and anywhere else it's a fault.
                    val hasRoom = now == null || if (now > before.getValue(text)) !isAtVeryEnd() else !isAtTop()
                    if (text != null && hasRoom && (now == null || abs(now - before.getValue(text)) > 1.5f)) {
                        fail("${says()} “$text” was at ${before[text]} and is at $now, at the end ${isAtEnd()}, at the top ${isAtTop()}, before ${short(before)}, now ${short(after)}")
                    }
                }
                if (rests) {
                    onRoot().performTouchInput { up() }
                    waitForIdle()
                }
                val list = checkNotNull(LastChat.shown())
                assertEquals("${says()} a piece is there twice", list.pieces.size, list.pieces.distinctBy { it.key }.size)
                val whole = list.pieces.map { it.row.key }.fold(ArrayList<String>()) { all, key -> all.apply { if (lastOrNull() != key) add(key) } }
                assertEquals("${says()} the rows", made.rows.map { it.key }, whole)
                assertEquals("${says()} the days", daysOf(made.rows, ZoneOffset.UTC).keys.map { made.rows[it].key }.toSet(), list.pieces.filter { it.what is What.Day }.map { it.row.key }.toSet())
                for (key in onScreen) list.pieces.filter { it.row.key == key }.forEach { piece ->
                    val part = (piece.what as? What.Text)?.part ?: return@forEach
                    assertTrue("${says()} $key is empty", list.texts.getValue(part.key).laid.blocks.all { it.drawn != null })
                }
            }
        }
    }

    @Test
    fun `whatever happens, the page stays where it is`() {
        val wrong = (1..12).mapNotNull { seed ->
            LastChat.forget()
            runCatching { walk(seed, 60) }.exceptionOrNull()?.let { if (it is AssertionError) it.message else throw it }
        }
        if (wrong.isNotEmpty()) fail(wrong.joinToString("\n\n"))
        assertTrue("only $compared steps could be compared", compared > 200)
        assertTrue("only $touches stretches were pressed", touches > 10)
    }

    private companion object {
        /** So that the first rows are of these days, whose names the lines say. */
        const val NOON = 1_798_034_760_000L - 5_000 * 7_200_000L

        /** A line of a list has its sign and its distance before the words, and on the screen those are drawn. */
        const val A_SIGN = 5

        /** So much of a text has to be below the bar, in pixels. That's more than one line. */
        const val CLEAR = 90f

        /** The bar at the top covers this much, in pixels. */
        const val TOP = 330f

        /** So many pixels away from the end still count as the end: the 8 dp of `TalkState.near`. */
        const val NEAR = 24f

        /** So far from the bars something has to be so that a finger doesn't press them. */
        const val FREE = 150f

        /** Below this lies the message bar. */
        const val BOTTOM = 2_100f
        val WORDS = "path tide ramp lookout harbour map bench upper lower steps rail sign printer walk minutes first page dry level wide pram morning the of and with to at near".split(" ")
    }
}
