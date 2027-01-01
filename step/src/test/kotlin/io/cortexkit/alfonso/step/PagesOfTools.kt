package io.cortexkit.alfonso.step

import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.graphics.Canvas
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Paint
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.StepNews
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.NamedFonso
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.StepPage
import io.cortexkit.alfonso.bridge.display.Copies
import io.cortexkit.alfonso.bridge.display.Fact
import io.cortexkit.alfonso.bridge.display.Lines
import io.cortexkit.alfonso.bridge.display.MatchGroup
import io.cortexkit.alfonso.bridge.display.Matches
import io.cortexkit.alfonso.bridge.display.NumberedLine
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.display.PageCard
import io.cortexkit.alfonso.bridge.display.Part
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Source
import io.cortexkit.alfonso.bridge.display.SourceKind
import io.cortexkit.alfonso.bridge.display.StateKind
import io.cortexkit.alfonso.bridge.display.StateRow
import io.cortexkit.alfonso.bridge.display.Tone
import io.cortexkit.alfonso.bridge.display.Width
import io.cortexkit.alfonso.bridge.documents.Opening
import io.cortexkit.alfonso.bridge.documents.Picture
import io.cortexkit.alfonso.bridge.documents.PictureKey
import io.cortexkit.alfonso.bridge.documents.Shape
import io.cortexkit.alfonso.bridge.documents.Shows as InPlace
import io.cortexkit.alfonso.bridge.documents.Small
import io.cortexkit.alfonso.bridge.documents.Source as From
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.documents.Within
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Written
import java.io.File

/**
 * The page of each tool, as the core makes it from the sample calls that all of our apps share. The core's test writes them into a text for a person to read, and
 * here that text is read back into the parts that it was written from.
 */
internal object PagesOfTools {
    /** @property isShown false for a call that keeps the app's own page. Its parts show what would come of the tool's. */
    class Sample(val name: String, val title: String, val isShown: Boolean, val parts: List<Part>)

    val all: List<Sample> by lazy {
        File(System.getProperty("alfonso.pages")!!).readText().split("\n===== ").drop(1).map(::sample).filter { it.parts.isNotEmpty() }
    }

    fun step(name: String) = step(all.first { it.name == name })

    fun step(sample: Sample, state: CallState = if (sample.parts.any { it.runs }) CallState.Runs else CallState.Over, unanswered: Boolean = false): ShownStep =
        step(sample.title, sample.parts, state, unanswered)

    fun step(title: String, parts: List<Part>, state: CallState = CallState.Over, unanswered: Boolean = false): ShownStep {
        val names = parts.mapNotNull { (it.shows as? Shows.Picture)?.name }
        val row = Samples.row(title, took = if (state == CallState.Runs) "" else "1.2 s", state = state, sign = Sign.Wrench).copy(unanswered = unanswered)
        val made = Samples.step(row, First.Nothing, page = StepPage.Card(PageCard(parts)))
            .copy(pictures = names.map { Picture(PictureKey.Checksum(it), 1280L to 800L, 212_000, false) }, fonsos = KNOWN.map { (id, name) -> NamedFonso(id, name) })
        val faces = listOf(FonsoId(FINCH) to Face("juniper.png", null), FonsoId(WREN) to Face("tally.png", null))
        return ShownStep("1 1", StepNews(1, true, made, names.map(::small), faces, emptyList(), null, CopyIs.None)) { emptyList() }
    }

    fun part(shows: Shows) = Part(null, Width.Whole, shows)

    private const val FINCH = "agent_f1f1f1f1f1f1f1f1"
    private const val WREN = "agent_a1a1a1a1a1a1a1a1"
    private val KNOWN = mapOf(FINCH to "FINCH", WREN to "WREN")

    fun small(name: String): PictureShows {
        val source = From.Artifact(io.cortexkit.alfonso.bridge.ComputerKey("studio"), name)
        return PictureShows(Small(Shape.Of(1280, 800), InPlace.Picture(Stored.Folder(name)), null), Opening(source, null, "image/png", null, Within.Elsewhere, null))
    }

    /** A made-up screen with a chart, for each picture. */
    val pictures = object : StepPictures {
        // Only when somebody draws it, because a test without Android's own code can't make one.
        private val drawn by lazy { mutableStateOf<ImageBitmap?>(ImageBitmap(160, 100).also { bitmap ->
            val canvas = Canvas(bitmap)
            fun box(left: Int, top: Int, right: Int, bottom: Int, color: Long) = canvas.drawRect(left.toFloat(), top.toFloat(), right.toFloat(), bottom.toFloat(), Paint().apply { this.color = Color(color) })
            box(0, 0, 160, 100, 0xFFDBE9EE)
            box(0, 0, 160, 14, 0xFF3F6F9F)
            listOf(30, 52, 44, 66, 38, 58).forEachIndexed { at, high -> box(16 + at * 22, 90 - high, 30 + at * 22, 90, 0xFF8FB4C2) }
        }) }

        override fun picture(stored: Stored): State<ImageBitmap?> = drawn
    }

    private val Part.runs get() = (shows as? Shows.State)?.state?.kind == StateKind.Runs

    private fun sample(text: String): Sample {
        val lines = text.trimEnd('\n').lines()
        val about = lines.drop(1).takeWhile { it.startsWith("(") }
        val head = about.firstNotNullOfOrNull { it.takeIf { "Our head: " in it }?.substringAfter("Our head: ")?.removeSuffix(")")?.substringBefore(" | ") }
        val blocks = ArrayList<ArrayList<String>>()
        // What belongs to a part is set in below it.
        for (line in lines.drop(1 + about.size)) if (line.startsWith("  ") || line.isEmpty()) blocks.last() += line else blocks += arrayListOf(line)
        val parts = blocks.filter { it.first() != "Nothing" && it.first() != "Comes" }.map { part(shows(it.first(), it.drop(1))) }
        return Sample(lines.first(), head ?: lines.first(), about.none { "OUR OWN" in it }, parts)
    }

    private fun shows(head: String, body: List<String>): Shows {
        fun its() = body.joinToString("\n") { it.drop(4) }
        fun source(kind: SourceKind): Shows {
            // Below a text of finished words stands what they say, each paragraph on a line. What was an item of a list can be seen in the text itself.
            val drawn = body.lastOrNull()?.trim()?.takeIf { it.startsWith("Drawn: ") }?.removePrefix("Drawn: ")?.replace("\\\"", "\"")?.replace("\\'", "'")?.split("\\n")
            val words = if (drawn == null) body else body.dropLast(1)
            val blocks = ArrayList<Block>()
            for (line in drawn.orEmpty()) {
                val paragraph = Block.Paragraph(StyledText(line, emptyList()))
                val sign = words.firstNotNullOfOrNull { Regex("(\\d+)\\. (.*)|- (.*)").matchEntire(it.trim())?.takeIf { found -> line.isNotEmpty() && line in found.groupValues.drop(2) } }
                val last = blocks.lastOrNull()
                if (sign == null) blocks += paragraph
                else if (last is Block.List) blocks[blocks.lastIndex] = last.copy(items = last.items + ListItem(null, listOf(paragraph)))
                else blocks += Block.List(sign.groupValues[1].toLongOrNull(), listOf(ListItem(null, listOf(paragraph))))
            }
            return Shows.Source(Source(words.joinToString("\n") { it.drop(4) }, if (drawn == null) null else Written(blocks.mapIndexed { nth, it -> Numbered(nth + 1L, it) }, null), kind, head.endsWith(", folded"), 0))
        }
        return when (head.substringBefore(',').substringBefore(' ')) {
            "CAPTION" -> {
                val copies = head.substringAfter("   [Copy", "").removeSuffix("]")
                val words = head.removePrefix("CAPTION ").substringBefore("   [Copy").split(" · ")
                Shows.Caption(words.first(), words.drop(1), if ("   [Copy" !in head) null else if (copies.isEmpty()) Copies.Below else Copies.Text(copies.removePrefix(": ")))
            }
            "HINT" -> Shows.Hint(its())
            "AS" -> source(SourceKind.Code(null))
            "CODE" -> source(SourceKind.Code(head.substringAfter('(').substringBefore(')')))
            "MARKDOWN" -> source(SourceKind.Markdown)
            "PLAIN" -> source(SourceKind.Plain)
            "FACTS" -> Shows.Facts(body.map { line ->
                val (label, text) = line.trim().split(": ", limit = 2)
                Fact(label, text.substringBefore("   `"), text.substringAfter("   `", "").removeSuffix("`"))
            })
            "STATE" -> Shows.State(io.cortexkit.alfonso.bridge.display.State(StateKind.valueOf(head.split(", ")[1]), its(), "a delivery" in head))
            "CALLOUT" -> Shows.Callout(Tone.valueOf(head.substringAfter(", ")), body.first().trim(), body.drop(1).joinToString("\n") { it.trim() })
            "LINES" -> Shows.Lines(Lines(head.removePrefix("LINES of ").removeSuffix(", with gaps"), body.map(::numbered), head.endsWith("with gaps"), null, 0))
            "MATCHES" -> {
                val groups = ArrayList<MatchGroup>()
                for (line in body) if (line.startsWith("    ")) groups += groups.removeAt(groups.lastIndex).let { it.copy(lines = it.lines + numbered(line)) }
                else line.trim().let { groups += MatchGroup(it.substringBefore(" · "), it.substringAfter(" · ", "").substringBefore("   → "), opens(it), null, emptyList()) }
                Shows.Matches(Matches(groups, null, null, 0))
            }
            "ROWS" -> {
                val rows = ArrayList<StateRow>()
                for (line in body) if (line.startsWith("        ")) rows += rows.removeAt(rows.lastIndex).let { it.copy(detail = (it.detail + "\n" + line.drop(8)).trim()) }
                else {
                    val state = Regex("   \\[(\\w+): (.*?)]").find(line)?.destructured?.let { (kind, words) -> io.cortexkit.alfonso.bridge.display.State(StateKind.valueOf(kind), words, false) }
                    rows += StateRow(line.drop(4).substringBefore("   "), "", state, opens(line), false)
                }
                Shows.Rows(rows, 0)
            }
            "PARTIES" -> {
                val (from, to) = body.first().trim().split(" → ")
                val isRoom = to.startsWith("#")
                Shows.Parties(from, if (isRoom) emptyList() else to.split(", "), if (isRoom) to else "", body.drop(1).joinToString("\n") { it.trim() })
            }
            "PICTURE" -> Shows.Picture(head.substringAfter(' '))
            "BUTTON" -> Shows.Opens(opens(head)!!, head.removePrefix("BUTTON ").substringBefore("   → "))
            else -> error("Nobody here knows the part $head")
        }
    }

    private fun numbered(line: String): NumberedLine {
        val number = line.drop(4).take(4).trim().toLongOrNull()
        val rest = line.drop(9)
        val text = rest.substringBefore("   «")
        var at = 0
        val marks = Regex("   «(.*?)»").findAll(rest).map { mark ->
            val from = text.indexOf(mark.groupValues[1], at)
            at = from + mark.groupValues[1].length
            from.toLong() to at.toLong()
        }
        return NumberedLine(number, text, marks.toList(), null)
    }

    private fun opens(line: String): Opens? {
        val (what, id) = Regex("→ (\\w+)\\(\"(.*?)\"\\)").find(line)?.destructured ?: return null
        return when (what) {
            "Question" -> Opens.Question(id)
            "Work" -> Opens.Work(id)
            "Fonso" -> Opens.Fonso(id)
            else -> error("Nobody here knows $what")
        }
    }
}
