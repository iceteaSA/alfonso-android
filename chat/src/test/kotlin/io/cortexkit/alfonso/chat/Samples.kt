package io.cortexkit.alfonso.chat

import android.graphics.BitmapFactory
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row as InRow
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.Change
import io.cortexkit.alfonso.bridge.chat.Edge
import io.cortexkit.alfonso.bridge.chat.Facts
import io.cortexkit.alfonso.bridge.chat.File
import io.cortexkit.alfonso.bridge.chat.Flow
import io.cortexkit.alfonso.bridge.chat.Fresh
import io.cortexkit.alfonso.bridge.chat.Level
import io.cortexkit.alfonso.bridge.chat.Looking
import io.cortexkit.alfonso.bridge.chat.OnRefused
import io.cortexkit.alfonso.bridge.chat.Opens
import io.cortexkit.alfonso.bridge.chat.Own
import io.cortexkit.alfonso.bridge.chat.Person
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Shows
import io.cortexkit.alfonso.bridge.chat.Stands
import io.cortexkit.alfonso.bridge.chat.Stays
import io.cortexkit.alfonso.bridge.chat.Words
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.outbox.Command
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.causes.MessageStanding
import io.cortexkit.alfonso.bridge.chat.ProgramCard
import io.cortexkit.alfonso.bridge.outboxwords.Says as OutboxSays
import io.cortexkit.alfonso.bridge.outboxwords.Help
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece as WordPiece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence
import io.cortexkit.alfonso.bridge.outbox.TakingBack
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.Bar
import io.cortexkit.alfonso.ui.BarBox
import io.cortexkit.alfonso.ui.BarField
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.ui.FaceButton
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.ListKey
import io.cortexkit.alfonso.ui.NamesIn
import io.cortexkit.alfonso.ui.OnBarField
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.SendButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.StopButton
import io.cortexkit.alfonso.ui.FieldWithNote
import io.cortexkit.alfonso.ui.WithBar
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.WritingWords
import kotlin.coroutines.EmptyCoroutineContext
import io.cortexkit.alfonso.bridge.documents.Opens as LinkOpens

// The harbour walk of the approved pictures. All names and texts are invented.

internal val studio = ComputerKey("k_studio")
internal val studioName = ComputerName("studio", null)
internal val juniper = FonsoId("juniper")

internal val around = AroundChat(
    juniper, "Juniper", FaceOf("juniper.png", 0x4f9c8a or (0xff shl 24)), studioName, waiting = 3,
)
internal val offered = OfferedInChat(calls = true, quotes = true, takesBackWaiting = true)

internal val facts = Facts(
    whose = io.cortexkit.alfonso.bridge.chat.Whose.Fonso, stillAsleep = false,
    trouble = null,
    admission = null,
    shows = Shows.Chat, notAnswering = false, takingIn = false, hostUnknown = false, above = Edge.Whole, below = Edge.Whole, works = false, thinks = false, stops = null, isCurrent = true,
    looking = Looking.No, fonsos = emptyList(), level = Level.Conversation, approvals = emptyList(),
)

/** A page as a test writes it down. What leads from one to the next is found by comparing the two, which only a test may do. */
internal class Shown(
    override val rows: List<Row>, override val facts: Facts = io.cortexkit.alfonso.chat.facts, override val number: Long = 1, private val opens: Opens? = null, private val was: Map<String, String> = emptyMap(),
    override val pictures: Map<String, List<PictureShows>> = emptyMap(), override val faces: Map<FonsoId, Face> = emptyMap(), override val links: Map<Target, LinkOpens> = emptyMap(),
) : ChatShown {
    override fun changesFrom(shown: ChatShown?): List<Change>? {
        if (shown == null || shown.number != number) return null
        val before = shown.rows.mapTo(HashSet()) { it.key }
        val now = rows.mapTo(HashSet()) { it.key }
        val renamed = was.values.toSet()
        return before.filter { it !in now && it !in renamed }.map(Change::Remove) +
            rows.withIndex().filter { it.value.key !in before }.map { (at, row) -> Change.Put(row, rows.getOrNull(at - 1)?.key, was[row.key]) }
    }

    override fun opensFrom(shown: ChatShown?): Opens? = opens?.takeIf { shown !== this }
}

private val BOLD = Regex("\\*\\*(.+?)\\*\\*")

/** Words with `**` around the strong ones. */
internal fun styled(text: String): StyledText {
    val styles = ArrayList<Styled>()
    val words = StringBuilder()
    var from = 0
    for (found in BOLD.findAll(text)) {
        words.append(text, from, found.range.first)
        val at = words.length.toLong()
        words.append(found.groupValues[1])
        styles += Styled(Span(at, words.length.toLong()), Style.Strong)
        from = found.range.last + 1
    }
    words.append(text, from, text.length)
    return StyledText(words.toString(), styles)
}

internal fun paragraph(text: String) = Block.Paragraph(styled(text))
internal fun written(vararg blocks: Block) = Written(blocks.mapIndexed { at, block -> Numbered(at + 1L, block) }, null)
internal fun written(vararg paragraphs: String) = written(*paragraphs.map(::paragraph).toTypedArray())
internal fun bullets(vararg items: String) = Block.List(null, items.map { ListItem(null, listOf(paragraph(it))) })

internal val still = Flow(grows = false, fresh = null)

internal fun row(key: String, says: Says, above: Above = Above.Apart, under: String? = null, isStopped: Boolean = false) = Row(key, language = "en", at = null, above, under, isStopped, says)
internal infix fun Row.at(moment: Long) = copy(at = moment)

internal fun me(
    key: String, text: String, time: String = "14:01", quote: String? = null, about: String? = null, files: List<File> = emptyList(), stands: Stands = Stands.Sent, says: String? = null, why: String? = null,
    showsStands: Boolean = false, offersDelete: Boolean = false, isTakenBack: Boolean = false, stays: Stays? = null, offers: List<OnRefused> = emptyList(),
) = row(key, Says.Person(Person(text, quote, about, files, stands, says, why, showsStands, MessageId(key).takeIf { offers.isNotEmpty() }, offers, offersDelete, isTakenBack, stays, time)))

internal fun sentence(text: String, language: Language = Language.English) = SharedSentence(language, listOf(WordPiece.Words(text)))

internal fun standing(look: MessageLook, title: String? = null, text: String? = null, code: String? = null, help: Help? = null, details: String? = null, language: Language = Language.English) =
    MessageStanding(look, title?.let { OutboxSays(sentence(it, language), text?.let { sentence(it, language) }, help, details) }, emptyList(), code)

internal val sending = standing(MessageLook.OnItsWay, "Sending…")
internal val taken = standing(MessageLook.Taken)
internal val waitsForVault = standing(MessageLook.Waiting, "Waiting for the Credential Vault", "The Credential Vault on studio is locked or still starting. Your message goes out when the vault is ready.")
internal val retry = listOf(Command.TryNow, Command.Edit, Command.Delete)
internal val resend = listOf(Command.SendAgain, Command.Edit, Command.Delete)

private fun label(command: Command) = sentence(when (command) {
    Command.TryNow -> "Try now"
    Command.SendAgain -> "Send again"
    Command.Edit -> "Edit"
    Command.Delete -> "Delete"
    else -> error("not a button in this chat")
})

internal fun mine(
    key: String, text: String, standing: MessageStanding, offers: List<Command> = emptyList(), showsState: Boolean = true, takingBack: TakingBack? = null, files: List<File> = emptyList(), quote: String? = null,
    offersModels: Boolean = false, programCard: ProgramCard? = null, accountWait: String? = null, showsWaitStrip: Boolean = false, editFirst: Boolean = false, warnTwoCopies: Boolean = false,
) = row(key, Says.Own(Own(
    id = MessageId(key), text = text, quote = quote, files = files, standing = if (offers.isEmpty()) standing else standing.copy(buttons = offers.map { it to label(it) }),
    helpOn = studio, programCard = programCard, takingBack = takingBack, showsState = showsState, accountWait = accountWait, showsWaitStrip = showsWaitStrip, showsWaitSummary = false,
    takeBackFirst = standing.stands == MessageLook.Taken, finishEdit = false, editFirst = editFirst, warnTwoCopies = warnTwoCopies, offersModels = offersModels, time = "14:05",
)))

internal fun said(key: String, words: Written, bubble: Boolean = true, time: String = "14:02", flow: Flow = still, quote: String? = null, about: String? = null, isStopped: Boolean = false, above: Above = Above.Apart) =
    row(key, Says.Words(Words(words, bubble, quote, about, time, flow)), above, isStopped = isStopped)

internal fun said(key: String, text: String, bubble: Boolean = true, flow: Flow = still) = said(key, written(text), bubble, flow = flow)
internal fun now(doing: String? = null) = row("now", Says.Now(doing))
internal fun growing(from: Int, since: Long = 0) = Flow(grows = true, fresh = Fresh(from.toLong(), since))

internal val which = me("m1", "Which path should we recommend? Some visitors have a pram.")
internal val upperPath = written(
    paragraph("The **upper path**. It’s level apart from one short ramp, and it stays dry at every tide."),
    bullets("**Length:** 1.9 km, about 35 minutes with a pram", "**Ramp:** 8 m at the lookout, with a rail"),
    paragraph("I’d mention the lower loop as an option for clear weather."),
)
internal val put = me("m3", "Good. Put it on the first page.")
internal val done = said("m4", "Done. The first page shows the upper path, the ramp and the walking time.")
internal val conversation = listOf(which, said("m2", upperPath), put, done)

private object NoField : OnBarField {
    override fun writes(isWriting: Boolean) = Unit
    override fun returns() = false
    override fun list(key: ListKey) = false
}

/** A bar as the app puts it around a chat. The real one is in writing/, which the chat doesn't know. */
@Composable
internal fun InBar(typed: String = "", works: Boolean = false, note: (@Composable () -> Unit)? = null, page: @Composable (Covered) -> Unit) {
    val field: @Composable () -> Unit = {
        Bar(isWriting = typed.isNotEmpty(), start = { FaceButton(around.face, own("More for Juniper"), {}) }) {
            BarBox {
                InRow(verticalAlignment = Alignment.Bottom) {
                    Box(Modifier.weight(1f)) { BarField(remember { TextFieldState(typed) }, own("Message Juniper"), NoField, NamesIn { emptyList() }, WritingWords::quote, own("Remove the quote")) }
                    if (typed.isNotEmpty()) SendButton(own("Send message"), {}) else if (works) StopButton(own("Stop"), {})
                }
            }
        }
    }
    WithBar(bar = { FieldWithNote(note, field) }, page = page)
}

/** The chat in its bar. Its words are measured where they stand, so that no test has to wait. */
@Composable
internal fun Chat(
    page: ChatShown?, around: AroundChat = io.cortexkit.alfonso.chat.around, offered: OfferedInChat = io.cortexkit.alfonso.chat.offered, remark: Sentence? = null, typed: String = "",
    does: (OnChatPage) -> Unit = {}, goes: (ToChat) -> Unit = {}, onNewest: (Boolean) -> Unit = {},
    note: (@Composable () -> Unit)? = null, programs: ChatPrograms? = null, troubleActions: io.cortexkit.alfonso.ui.things.TroubleActions? = null,
    outboxActions: io.cortexkit.alfonso.ui.things.OutboxActions? = null,
) = CompositionLocalProvider(LocalMeasuring provides EmptyCoroutineContext) {
    InBar(typed, page?.facts?.works == true, note) { covered ->
        ChatScreen(page, around, offered, remark, covered, SamplePictures, does, goes, onNewest = onNewest, programs = programs, troubleActions = troubleActions, outboxActions = outboxActions) { RoundButton(Sign.Menu, own("Menu"), {}) }
    }
}

/** Nothing has come from a computer, so a place says how it looks before that. The one that has come is the creature of the samples. */
internal object SamplePictures : ChatPicturesFrom {
    private val image = checkNotNull(ScreenTest::class.java.getResourceAsStream("/creature.png")).use { it.readBytes() }.let { BitmapFactory.decodeByteArray(it, 0, it.size).asImageBitmap() }
    override fun picture(stored: Stored) = mutableStateOf<ImageBitmap?>(image)
    override fun own(id: FileId) = mutableStateOf<ImageBitmap?>(image)
}
