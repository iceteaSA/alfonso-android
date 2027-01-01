package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.core.graphics.createBitmap
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.BellFacts
import io.cortexkit.alfonso.bridge.BellOrder
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.question.About
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Attachment
import io.cortexkit.alfonso.bridge.question.Can
import io.cortexkit.alfonso.bridge.question.OptionRow
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.Recipient
import io.cortexkit.alfonso.bridge.question.Silence
import io.cortexkit.alfonso.bridge.question.State.Open
import io.cortexkit.alfonso.bridge.question.TextField
import io.cortexkit.alfonso.bridge.question.WaitingNotes
import io.cortexkit.alfonso.bridge.question.Who
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.LittlePictures
import io.cortexkit.alfonso.ui.RoundMicrophone
import io.cortexkit.alfonso.ui.SpeaksInto
import io.cortexkit.alfonso.ui.SpokenField
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.Touches
import io.cortexkit.alfonso.ui.own

// Invented values for the pictures: the ones of the approved drawings, as the core would give them.

/** The moment of every picture, see `ScreenTest`. */
internal const val NOW = 1_798_034_760_000L
internal const val MINUTE = 60_000L
internal const val HOUR = 60 * MINUTE

internal val homePc = ComputerKey("home")
internal val studio = ComputerKey("studio")

internal fun asker(name: String) = Asker(FonsoId(name.lowercase()), name, Face("${name.lowercase()}.png", null))

internal fun ask(id: String, fonso: String?, words: String, ago: Long, stops: Boolean = false, hardToUndo: Boolean = false) = NeedsRow(
    NeedsKey.Question(QuestionId(id)), homePc, 1, fonso?.let(::asker), byWorker = false, Words.Text(words), approvalWords = null, reviewNews = null, stops, hardToUndo, draft = null, kept = false, NOW - ago,
    decidesAt = null, endsAt = null, ended = false, computerName = null, Reach.Answering, readable = true, moving = false,
)

internal fun approval(id: String, fonso: String?, words: Words, endsIn: Long?) = ask(id, fonso, "", 2 * MINUTE)
    .copy(key = NeedsKey.Approval(ApprovalKey(homePc, ApprovalId(id))), words = words, computerName = ComputerName("home-pc", null), endsAt = endsIn?.let { NOW + it })

internal fun facts(rows: List<NeedsRow>, account: Long = 0) = BellFacts(
    rows.count { it.key is NeedsKey.Approval }.toLong(), rows.count { it.key is NeedsKey.Question }.toLong(), account, rows.count { it.key is NeedsKey.Feature }.toLong(), notices = 0,
    BellOrder.OldestFirst, emptyList(), emptyList(), offline = false, nothingWaits = false,
)

internal val waiting = listOf(
    approval("1", "Tally", Words.Text("Allow using the key for the printer’s website?"), 9 * MINUTE),
    ask("a", "Juniper", "What should the first page of the handout show?", 12 * MINUTE, stops = true),
    ask("b", "Juniper", "May the ramp get its own picture?", HOUR),
    ask("c", "Moss", "Which paper should the sign be printed on?", 3 * HOUR, hardToUndo = true),
)

internal fun written(vararg paragraphs: String) = Written(paragraphs.mapIndexed { at, text -> Numbered(at.toLong(), Block.Paragraph(StyledText(text, emptyList()))) }, null)

internal fun about(question: String? = "What should the first page of the handout show?") = About(
    question?.let { written(it) }, written("The page has room for one picture. Most visitors look only at this page."), null, null, stops = false, damage = false, hardToUndo = false,
    urgency = null, askedAt = NOW - 12 * MINUTE, defaultDecision = null, attachments = emptyList<Attachment>(),
)

internal fun field(text: String = "", number: Long = 1, locked: Boolean = false) = TextField(number, text, locked)

internal fun option(label: String, says: String?, isChosen: Boolean = false, isRecommended: Boolean = false, costs: String? = null) = OptionRow(label, says, costs, isRecommended, isChosen, leaves = null)

internal val options = listOf(
    option("The map with the upper path", "Everybody finds the way without turning the page."),
    option("The photo of the lighthouse", "Nicer to look at, and the map moves to page 2."),
)

internal val none = Count(0, 0, 0)

private val nothing = Allowed.No(io.cortexkit.alfonso.bridge.question.NotYet.Nothing)

internal fun page(answering: Answering? = Answering.Plain(options, field())) = Page(
    number = 7, QuestionId("a"), Who(asker("Juniper"), isWorker = false), recipient = null, ComputerName("home-pc", null), about(), kept = null,
    closedActions = null, previous = null, Silence.Waits, document = null,
    reviewNews = null, WaitingNotes(emptyList(), none), proposal = null, answering, answerPhotos = null, thread = emptyList(), back = field(), backPhotos = null, note = field(),
    Can(nothing, nothing, nothing, Allowed.Yes, Allowed.Yes), Open,
    sending = null, moving = false, armed = null, notice = null, ownWords = emptyList(),
)

/** What Birch has asked Ada, and what the person can only read. */
internal fun toAda(answering: Answering? = Answering.Plain(options, field(locked = true)), name: String? = "Ada") = page(answering).run {
    val not = Allowed.No(io.cortexkit.alfonso.bridge.question.NotYet.ForAnotherFonso)
    copy(who = Who(asker("Birch"), isWorker = false), recipient = Recipient(name?.let(::asker), name), silence = null, back = null, note = null, can = Can(not, not, not, not, not))
}

/** A blue photo, whatever it's called. */
internal object BluePhotos : LittlePictures {
    override fun picture(file: String): State<ImageBitmap?> =
        mutableStateOf(createBitmap(40, 30).apply { eraseColor(0xff6f8fb5.toInt()) }.asImageBitmap())
}

/**
 * A button at every field that the page asks for, and nothing behind it.
 *
 * @property waiting for these something was said that isn't text yet.
 */
internal class Microphones<F>(private val waiting: Set<F> = emptySet()) : SpokenFields<F> {
    val asked = LinkedHashSet<F>()

    override fun waits(field: F) = field in waiting

    @Composable
    override fun into(field: F): SpeaksInto {
        asked += field
        return OneMicrophone
    }
}

private object OneMicrophone : SpeaksInto {
    override val stands = false
    override val hasButton = true
    override fun takesLetters(number: Long) = true

    @Composable
    override fun Instead() = Unit

    @Composable
    override fun Button(field: SpokenField, isFree: Boolean) {
        if (isFree) RoundMicrophone(own("Dictate text in this field"), {}, NoTouches)
    }

    @Composable
    override fun Below() = Unit
}

private object NoTouches : Touches {
    override fun down(width: Int, height: Int, at: Long) = Unit
    override fun move(x: Float, y: Float, at: Long) = Unit
    override fun up(x: Float, y: Float, at: Long) = Unit
    override fun takenAway(at: Long) = Unit
}
