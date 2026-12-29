package io.cortexkit.alfonso.writing

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Canvas
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Paint
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.commands.Card
import io.cortexkit.alfonso.bridge.commands.CommandKey
import io.cortexkit.alfonso.bridge.commands.Fact
import io.cortexkit.alfonso.bridge.commands.FactKind
import io.cortexkit.alfonso.bridge.commands.Field
import io.cortexkit.alfonso.bridge.commands.HowPressed
import io.cortexkit.alfonso.bridge.commands.ListRow
import io.cortexkit.alfonso.bridge.commands.Preview
import io.cortexkit.alfonso.bridge.commands.PreviewId
import io.cortexkit.alfonso.bridge.commands.PreviewState
import io.cortexkit.alfonso.bridge.commands.Row
import io.cortexkit.alfonso.bridge.commands.RunButton
import io.cortexkit.alfonso.bridge.commands.Shown
import io.cortexkit.alfonso.bridge.commands.Tone
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.rooms.Answered
import io.cortexkit.alfonso.bridge.rooms.Author
import io.cortexkit.alfonso.bridge.rooms.Who
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Levels
import io.cortexkit.alfonso.ui.ListKey
import io.cortexkit.alfonso.ui.LittlePictures
import io.cortexkit.alfonso.ui.NamesIn
import io.cortexkit.alfonso.ui.OnBarField
import io.cortexkit.alfonso.ui.Touches
import io.cortexkit.alfonso.ui.WithBar

// Everything invented that the tests show and give.

internal val home = ComputerName("home-pc", null)
internal val face = FaceOf("juniper.png", 0xff6a9a5b.toInt())
internal val toJuniper = To.AFonso("Juniper", face, home)
internal val toRoom = To.ARoom("harbour-walk", home, canPost = true)

internal fun file(id: String, name: String = "$id.jpg", mime: String = "image/jpeg", size: Long = 240_000) =
    File(FileId(id), "stored-$id", name, mime, size, "0".repeat(64), if (mime.startsWith("image")) 1_600 else null)

internal val people = listOf(
    Mentioned("Juniper", face, home), Mentioned("June", FaceOf("june.png", 0xffb0793a.toInt()), ComputerName("studio", null)), Mentioned("Moss", FaceOf("moss.png", 0xff5b7f9a.toInt()), null),
)

/** Those of a room, with everybody behind them. */
internal val inRoom = people.map { it.copy(computer = null) } + Mentioned("all", null, null, isEverybody = true)
internal val answered = Answered.Here(Author(Who.Member(null), "Moss"), "The ramp is 1.20 m wide, so two wheelchairs don’t pass each other.")

/** A small landscape in place of each photo. */
internal object SamplePhotos : LittlePictures {
    override fun picture(file: String): State<ImageBitmap?> {
        val image = ImageBitmap(120, 90)
        Canvas(image).run {
            drawRect(Rect(0f, 0f, 120f, 90f), Paint().apply { color = Color(0xff9fc3d8) })
            drawRect(Rect(0f, 52f, 120f, 90f), Paint().apply { color = Color(0xff6f8a50) })
        }
        return mutableStateOf(image)
    }
}

internal object NoTouches : Touches {
    override fun down(width: Int, height: Int, at: Long) = Unit
    override fun move(x: Float, y: Float, at: Long) = Unit
    override fun up(x: Float, y: Float, at: Long) = Unit
    override fun takenAway(at: Long) = Unit
}

internal open class InTheField : OnBarField {
    override fun writes(isWriting: Boolean) = Unit
    override fun returns() = false
    override fun list(key: ListKey) = false
}

internal fun levels() = Levels().apply { for (at in 0..80) add((0.18f + 0.7f * ((at * 37) % 11) / 11f) * (0.4f + 0.6f * ((at * 13) % 7) / 7f)) }

/** The bar below a page of grey pieces. */
@Composable
internal fun Stand(
    page: BarPage, text: TextFieldState = TextFieldState(), over: OverPage? = null, touches: Touches = NoTouches, field: OnBarField = InTheField(),
    names: NamesIn = NamesOf { people }, levels: Levels = levels(), onOver: (OnOver) -> Unit = {}, panel: (@Composable () -> Unit)? = null, seesCovered: (Covered) -> Unit = {},
    troubleActions: io.cortexkit.alfonso.ui.things.TroubleActions? = null, does: (OnBar) -> Unit = {},
) = WithBar(
    bar = { MessageBar(page, text, levels, touches, names, field, SamplePhotos, does, troubleActions = troubleActions) },
    over = panel ?: over?.let { { OverMessageBar(it, page.to, onOver) } },
    isOverBar = panel != null,
) { covered ->
    seesCovered(covered)
    Box(
        Modifier.fillMaxSize().drawBehind {
            val high = 44.dp.toPx()
            var y = size.height - covered.pixels - high
            while (y > 80.dp.toPx()) {
                drawRoundRect(Color(0x22808080), Offset(16.dp.toPx(), y), Size(size.width - 32.dp.toPx(), high), CornerRadius(16.dp.toPx()))
                y -= high + 10.dp.toPx()
            }
        },
    )
}

// ---- Commands ----

private const val CONTEXT = "magic-context"
internal val summarize = CommandKey(CONTEXT, "summarize")
internal val stopAll = CommandKey("prefrontal", "stop_everything")
internal fun fact(label: String, text: String?, tone: Tone = Tone.Neutral) = Fact(label, text, tone, if (text == null) null else FactKind.State)
internal val facts = listOf(
    fact("To summarize", "1,199 messages"), fact("Whole history", "about 1.2M tokens"), fact("Stay as they are", "20 messages"), fact("Summarizer", "Ready", Tone.Success),
)
internal val listed = listOf(
    ListRow(summarize, "Summarize history", "Turns older messages into summaries, so that new ones have room."),
    ListRow(CommandKey(CONTEXT, "apply"), "Apply queued changes", "Takes out what Juniper has marked as no longer needed."),
    ListRow(CommandKey(CONTEXT, "status"), "Context status", "How full the context is, and what fills it."),
    ListRow(CommandKey("aft", "status"), "Code tools status", "What the search and the code map know, and how many errors there are."),
)

/** Only the core gives such a number out, and the compiler sees to that. So a test has to go around it. */
private val sampleId = PreviewId::class.java.getDeclaredMethod("box-impl", Long::class.java).invoke(null, 7L) as PreviewId
internal val shown = Shown(
    sampleId, 0, isPossible = true, reason = null,
    effect = "Older messages become summaries over one or more model runs. They leave the prompt at the next rebuild.", facts, figure = null, table = null,
)
internal val card = Card(
    summarize, "Summarize history", listOf(Row("keep", "Keep the newest N messages", Field.Number("20"), isNotTaken = false)), canBeChanged = true,
    Preview(PreviewState.IsThere, shown), RunButton(HowPressed(isHeld = false, isChecked = false), isOn = true), doing = null, notice = null, joinsSummary = false, canBeDropped = true,
)
