package io.cortexkit.alfonso.step

import io.cortexkit.alfonso.bridge.display.Copies
import io.cortexkit.alfonso.bridge.display.Lines
import io.cortexkit.alfonso.bridge.display.NumberedLine
import io.cortexkit.alfonso.bridge.display.PageCard
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Source
import io.cortexkit.alfonso.bridge.display.SourceKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What is made of a maker's parts before anything is drawn. */
class ChunksTest {
    private fun cards(code: Code?) = code!!.chunks.filterIsInstance<Chunk.ACard>().map { it.lines }

    @Test
    fun `lines that don't follow each other stand on cards of their own`() {
        val lines = listOf(4L, 5L, 9L, 20L, 21L).map { NumberedLine(it, "line $it", emptyList(), null) }
        assertEquals(listOf(1L..2L, 3L..3L, 4L..5L), cards(codeOf(Shows.Lines(Lines("walk.py", lines, true, null, 0)))))
        assertEquals("without numbers nobody knows", listOf(1L..5L), cards(codeOf(Shows.Lines(Lines("", lines.map { it.copy(number = null) }, true, null, 0)))))
    }

    @Test
    fun `code is lines, and words aren't`() {
        assertEquals(listOf(1L..2L), cards(codeOf(Shows.Source(Source("a\nb\n", written = null, SourceKind.Code(null), false, 0)))))
        assertNull(codeOf(Shows.Source(Source("a\nb", written = null, SourceKind.Markdown, false, 0))))
    }

    @Test
    fun `a long text begins with its first lines, and never with half a sign`() {
        assertNull(beginning("short\ntext"))
        assertEquals((1..8).joinToString("\n") + "…", beginning((1..30).joinToString("\n")))
        assertEquals("a".repeat(599) + "…", beginning("a".repeat(599) + "\uD83C\uDF0A" + "b".repeat(50)))
    }

    @Test
    fun `a long text in pieces has all of its words, and none of them is long`() {
        val text = (1..400).joinToString("\n") { if (it % 7 == 0) "" else "Line $it of the tide table" } + "\n" + "Rain at the quay. ".repeat(500) + "\n" + "a".repeat(2_999) + "\uD83C\uDF0A" + "\nthe end"
        val pieces = inPieces(text)
        fun words(text: String) = text.filterNot(Char::isWhitespace)
        assertEquals(words(text), words(pieces.joinToString("")))
        assertEquals("only long lines are cut", text.lines().take(400), pieces.flatMap { it.lines() }.take(400))
        assertTrue(pieces.all { it.length <= 1_500 && !it.last().isHighSurrogate() })
        assertEquals(listOf("short\n\ntext"), inPieces("short\n\ntext"))
    }

    @Test
    fun `a text that folds because of a long sentence breaks its lines, and one with many lines doesn't`() {
        fun root(text: String) = Plan.of(PageCard(listOf(PagesOfTools.part(Shows.Source(Source(text, written = null, SourceKind.Code(null), true, 0)))))).roots.single()
        assertTrue(root("The gauge is wet. ".repeat(60)) is Root.OfWords)
        assertEquals(FOLDED, (root("a line\n".repeat(60)) as Root.OfLines).folded)
        assertNull("nothing to unfold", (root("a line\n".repeat(6)) as Root.OfLines).folded)
    }

    @Test
    fun `Copy takes all of the next part, also when it's folded`() {
        val long = "a line\n".repeat(60)
        fun copied(copies: Copies?, vararg next: Shows) = Tree((listOf(Shows.Caption("Output", emptyList(), copies)) + next).map(PagesOfTools::part)).copiedBy(0)
        val text = Shows.Source(Source(long, written = null, SourceKind.Code(null), true, 0))
        assertEquals(CopyFrom.Text(long), copied(Copies.Below, text, Shows.Source(Source("other", written = null, SourceKind.Plain, false, 0))))
        assertEquals(CopyFrom.Text("rain"), copied(Copies.Text("rain"), text))
        assertNull(copied(null, text))
        assertNull("nothing to take", copied(Copies.Below, Shows.Source(Source("", written = null, SourceKind.Plain, false, 9))))
        assertNull(copied(Copies.Below))
    }

    @Test
    fun `earlier lines stay with a note behind them while somebody reads them`() {
        val rows = Rows(all = 500L..900L, kept = 90L..120L)
        assertEquals(31 + 1 + 401, rows.count)
        assertEquals(listOf(90L, 120L, null, 500L, 900L), listOf(0, 30, 31, 32, 432).map(rows::lineAt))
        for (line in listOf(90L, 120L, 500L, 900L)) assertEquals(line, rows.lineAt(rows.placeOf(line)))
        assertEquals(Rows(5_500L..5_900L, 5_090L..5_120L), rows.movedBy(5_000))
    }
}
