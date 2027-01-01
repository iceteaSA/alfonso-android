package io.cortexkit.alfonso

import android.content.res.Resources
import android.graphics.Canvas
import android.os.ParcelFileDescriptor
import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.core.graphics.createBitmap
import androidx.core.graphics.drawable.toDrawable
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.DocumentNews
import io.cortexkit.alfonso.bridge.DocumentText
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.Part
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.TextRows
import io.cortexkit.alfonso.bridge.TextStands
import io.cortexkit.alfonso.bridge.documents.Format
import io.cortexkit.alfonso.bridge.documents.Kind
import io.cortexkit.alfonso.bridge.documents.Line
import io.cortexkit.alfonso.bridge.documents.Page
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.documents.Window
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.documents.AroundPaper
import io.cortexkit.alfonso.documents.DocumentScreen
import io.cortexkit.alfonso.documents.OnPaper
import io.cortexkit.alfonso.documents.Paper
import io.cortexkit.alfonso.documents.PaperFiles
import io.cortexkit.alfonso.documents.ToPaper

// Documents with made-up content, because no other page leads to one yet. The rows come as they are asked for, so a long file can be tried out.

private const val LONG = "A file of 90,000 lines"
private const val WORDS = "A long document"
private const val PICTURE = "A picture"
internal val sampleDocuments = listOf(LONG, WORDS, PICTURE)

private const val LINES = 90_000L
private const val BLOCKS = 3_000L

private fun page(name: String, kind: Kind, size: Long) = Page(name, ComputerKey("sample"), size, size, null, State.Ready(Stored.Folder("sample"), kind, null, false), newer = false, sourceIsGone = false, web = null)

private fun paper(name: String, kind: Kind, size: Long, stands: TextStands?, rows: List<TextRows>) =
    Paper(name, DocumentNews(1, true, page(name, kind, size), null, null, CopyIs.None, stands?.let { DocumentText(1, it, emptyList(), emptyList()) }, null), rows, emptyList())

private fun lines(from: Long) = TextRows.Lines(Window((from..minOf(LINES, from + 199)).map { Line(it, "value_$it = high_water(day=$it, station=\"old-harbour\")", 0, Part(0, 0)) }, from > 1, from + 200 <= LINES))

private fun blocks(from: Long) = TextRows.Blocks(
    from, (from..<minOf(BLOCKS, from + 200)).map {
        if (it % 6 == 0L) Block.Heading(2, StyledText("Part ${it / 6 + 1}", emptyList()))
        else Block.Paragraph(StyledText("The lower quay path runs flat beside the water past the boat sheds. The upper path climbs gently into the cliff garden. ".repeat((it % 4 + 1).toInt()).trim(), emptyList()))
    },
)

@Composable
internal fun SampleDocument(which: String, onClose: () -> Unit) {
    BackHandler(onBack = onClose)
    val files = remember { SampleFiles() }
    var rows by remember { mutableStateOf(listOf(if (which == WORDS) blocks(0) else lines(1))) }
    val paper = when (which) {
        LONG -> paper("tides.py", Kind.Text, 5_000_000, TextStands.Lines(LINES, Part(1, LINES + 1), null, false), rows)
        WORDS -> paper("harbour-walk.md", Kind.Markdown, 1_200_000, TextStands.Blocks(BLOCKS), rows)
        else -> paper("harbour.jpg", Kind.Picture(Format.Jpeg, 800, 600), 212_000, null, emptyList())
    }
    DocumentScreen(
        paper, null, AroundPaper(ComputerName("home-pc", null), "Juniper"), files,
        {
            val from = ((it as? OnPaper.Document)?.what as? OnDocument.Rows)?.from as? RowsFrom.At
            if (from != null) rows = rows + if (which == WORDS) blocks(from.row) else lines(from.row)
        },
        { if (it == ToPaper.Close) onClose() },
    )
}

private class SampleFiles : PaperFiles {
    override fun open(file: Stored): ParcelFileDescriptor? = null
    override fun picture(file: Stored, most: Int): PaperFiles.Drawn {
        val picture = createBitmap(800, 600)
        Canvas(picture).apply {
            drawColor(0xffcfe3ec.toInt())
            clipRect(0, 300, 800, 600)
            drawColor(0xff3b7ea6.toInt())
        }
        return PaperFiles.Drawn.Here(picture.toDrawable(Resources.getSystem()))
    }

    override fun video(): PaperFiles.Bytes? = null
    override fun isGone(file: Stored) = Unit
}
