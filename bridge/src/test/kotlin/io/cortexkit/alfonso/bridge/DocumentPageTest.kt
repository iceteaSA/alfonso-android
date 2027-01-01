package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.documents.Line
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Window
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Ink
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test

/** What a screen has of a document after several batches, also a screen that was slow and has seen only the first and the last of them. */
class DocumentPageTest {
    private val page = io.cortexkit.alfonso.bridge.documents.Page("walk.md", ComputerKey("home"), 100, 100, null, State.Loading, newer = false, sourceIsGone = false, web = null)
    private val inks = listOf(Styled(Span(0, 3), Style.Ink(Ink.Keyword)))
    private val examples = Copied.Text("def one", 0)
    private var revision = 0L

    private fun code(text: String) = Block.Code("py", StyledText(text, emptyList()), null)
    private fun said(text: String) = Block.Paragraph(StyledText(text, emptyList()))

    private fun DocumentPage?.then(rows: List<TextRows> = emptyList(), colors: List<TextColors> = emptyList(), text: Long = 1, copied: Copied? = null): DocumentPage {
        val news = DocumentNews(7, this == null, page, null, null, CopyIs.None, DocumentText(text, TextStands.Blocks(9), rows, colors), copied)
        val content = Content.Document(news)
        return documentPageAfter(this, Made(1, Batch(View.Document, ++revision, content), null), content)
    }

    @Test
    fun `colors reach a screen that has missed the batch that brought them`() {
        val first = null.then(listOf(TextRows.Blocks(0, listOf(said("One"), code("def one"))), TextRows.Blocks(2, listOf(code("def two")))))
        val last = first.then(colors = listOf(TextColors.Code(1, emptyList(), inks))).then().then(listOf(TextRows.Blocks(3, listOf(said("Three")))))
        val blocks = last.rows.flatMap { (it as TextRows.Blocks).blocks }
        assertEquals(inks, (blocks[1] as Block.Code).text.styles)
        assertEquals("only the piece with the colors and the one that is new", listOf(last.rows[0], last.rows[2]), last.rowsSince(first))
        assertNotSame(first.rows[0], last.rows[0])
        assertSame("the block beside it", (first.rows[0] as TextRows.Blocks).blocks[0], blocks[0])
        assertSame(first.rows[1], last.rows[1])
    }

    @Test
    fun `code inside of a list gets its colors, and colors for nothing do nothing`() {
        val list = Block.List(null, listOf(ListItem(null, listOf(said("One"))), ListItem(null, listOf(said("Two"), code("def two")))))
        val page = null.then(listOf(TextRows.Blocks(4, listOf(list)))).then(colors = listOf(TextColors.Code(4, listOf(1, 1), inks), TextColors.Code(12, emptyList(), inks), TextColors.Code(4, listOf(0), inks), TextColors.Code(4, listOf(7), inks)))
        val its = (page.rows.single() as TextRows.Blocks).blocks.single() as Block.List
        assertEquals(inks, (its.items[1].blocks[1] as Block.Code).text.styles)
        assertSame(list.items[0], its.items[0])
    }

    @Test
    fun `the colors of lines are kept beside them until the text is another one`() {
        val lines = TextRows.Lines(Window(listOf(Line(1, "def one", 0, Part(0, 7))), false, false))
        val colors = TextColors.Lines(1, listOf(LineColors(inks)))
        val first = null.then(listOf(lines))
        val last = first.then(colors = listOf(colors)).then()
        assertEquals(listOf(colors), last.inks)
        assertEquals(listOf(colors), last.inksSince(first))
        assertEquals(emptyList<TextRows>(), last.rowsSince(first))
        val other = last.then(text = 2)
        assertEquals(emptyList<TextColors.Lines>(), other.inks)
        assertNull(other.inksSince(last))
    }

    @Test
    fun `what was copied comes once, also when its batch was missed`() {
        val copied = null.then(copied = examples)
        val first = null.then()
        val last = first.then(copied = examples).then()
        assertSame(examples, last.copiedSince(first))
        assertNull(last.then().copiedSince(last))
        assertNull("a screen that was made anew", copied.copiedSince(null))
    }
}
