package io.cortexkit.alfonso.rooms

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OwnAgreement
import io.cortexkit.alfonso.bridge.PostLinks
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.RoomEntry
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.RoomLine
import io.cortexkit.alfonso.bridge.RoomListFacts
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.RoomPageRow
import io.cortexkit.alfonso.bridge.RoomPart
import io.cortexkit.alfonso.bridge.RoomsFacts
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.documents.Chat
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.RoomPost
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.causes.MessageStanding
import io.cortexkit.alfonso.bridge.outbox.Command
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.outboxwords.Says
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.rooms.Agreement
import io.cortexkit.alfonso.bridge.rooms.Answered
import io.cortexkit.alfonso.bridge.rooms.Answers
import io.cortexkit.alfonso.bridge.rooms.Author
import io.cortexkit.alfonso.bridge.rooms.Channel
import io.cortexkit.alfonso.bridge.rooms.Count
import io.cortexkit.alfonso.bridge.rooms.Fault
import io.cortexkit.alfonso.bridge.rooms.Happened
import io.cortexkit.alfonso.bridge.rooms.ListedRoom
import io.cortexkit.alfonso.bridge.rooms.Names
import io.cortexkit.alfonso.bridge.rooms.PostRow
import io.cortexkit.alfonso.bridge.rooms.Quote
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.RoomState
import io.cortexkit.alfonso.bridge.rooms.Row as RoomRow
import io.cortexkit.alfonso.bridge.rooms.RowKey
import io.cortexkit.alfonso.bridge.rooms.Shown
import io.cortexkit.alfonso.bridge.rooms.Who
import io.cortexkit.alfonso.bridge.rooms.Words as PostText
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Named
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.AboveField
import io.cortexkit.alfonso.ui.Bar
import io.cortexkit.alfonso.ui.BarBox
import io.cortexkit.alfonso.ui.BarField
import io.cortexkit.alfonso.ui.BarWords
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.ListKey
import io.cortexkit.alfonso.ui.NamesIn
import io.cortexkit.alfonso.ui.OnBarField
import io.cortexkit.alfonso.ui.SendButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.WithBar
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.WritingWords

// The harbour walk of the approved pictures. All names and texts are invented.

internal val studio = ComputerKey("k_studio")
internal val studioName = ComputerName("studio", null)
internal val harbour = RoomId("rm_harbour_walk")

private val looks = mapOf("Moss" to 0x6d6f98, "Juniper" to 0x4f8573, "Tally" to 0x8a6bb0, "Harbour" to 0xb98a2e)
internal fun fonso(name: String) = Author(Who.Member(FonsoId(name.lowercase())), name)
internal val you = Author(Who.You, "Mila")

internal val known = Known(
    { if (it == studio) studioName else null },
    { id -> looks.entries.find { it.key.lowercase() == id.text }?.let { FaceOf("${id.text}.png", it.value or (0xff shl 24)) } },
)
internal val all = Offered(answers = true)

/** 23 December 2026, at this time. The pictures are taken at 14:06. */
internal fun at(hour: Int, minute: Int, daysBefore: Int = 0) = 1_798_034_760_000L + ((hour - 14) * 60 + minute - 6 - daysBefore * 24 * 60) * 60_000L

internal fun written(vararg paragraphs: String) = Written(paragraphs.mapIndexed { at, text -> Numbered(at + 1L, Block.Paragraph(styled(text))) }, null)

/** "@mila" is the person. */
private fun styled(text: String): StyledText {
    val from = text.indexOf("@mila")
    return StyledText(text, if (from < 0) emptyList() else listOf(Styled(Span(from.toLong(), from + 5L), Style.Mention(Named.You))))
}

internal val sizes = Target.File("/home/moss/harbour/sizes.md", null)
internal val pier = Target.File("/home/tally/pier/planks.csv", null)
private val tides = Target.Web("https://tides.example/harbour", null)

/** Two sentences and a link that stands by itself. */
internal fun naming(target: Target, name: String, text: String) = Written(
    listOf(
        Numbered(1, Block.Paragraph(styled(text))), Numbered(2, Block.Paragraph(StyledText(name, listOf(Styled(Span(0, name.length.toLong()), Style.Link(target, bare = false)))))),
    ),
    null,
)

/** Posts that name a file that is there, one of which nobody knows yet, one at a computer that isn't paired, and an address on the web. */
internal val naming: List<RoomPageRow> = listOf(
    post(1, fonso("Moss"), "The sizes are in", at(13, 20), written = naming(sizes, "sizes.md", "All sizes for the printer are in this file.")),
    post(2, fonso("Juniper"), "The old ones", at(13, 25), written = naming(Target.File("/home/juniper/old.md", null), "old.md", "The old ones were here.")),
    post(3, fonso("Tally"), "Planks", at(13, 40), written = naming(pier, "planks.csv", "I have counted the planks of the pier."), agreed = listOf(Agreement(fonso("Moss"), null, null))),
    post(4, fonso("Moss"), "Tides", at(13, 58), written = naming(tides, "Tide tables", "Low water is at 15:40.")),
)
internal val sizesOpen = Opens.Document(Source.File(studio, sizes.path), null, 2_100, "sizes.md")
internal val inMossChat = LinkIn.Chat(Chat(studio, "opencode", "s1"))
internal val namingLinks = listOf(
    PostLinks(RowKey.Event(1), inMossChat, listOf(sizes to sizesOpen), emptyList()), PostLinks(RowKey.Event(3), LinkIn.Elsewhere, emptyList(), listOf(pier)),
).associateBy { it.row }

/** A piece of code of which only the beginning is there. */
internal val longCode = Written(listOf(Numbered(1, Block.Paragraph(styled("The log of the gate."))), Numbered(2, Block.Code("log", styled("12:01 the gate opens\n12:02 the gate closes"), 1_240))), null)

internal fun post(
    seq: Long, author: Author, text: String, at: Long, begins: Boolean = true, ends: Boolean = true, answers: Answers? = null, quotes: List<Quote> = emptyList(),
    agreed: List<Agreement> = emptyList(), agreement: OwnAgreement = OwnAgreement.None, key: RowKey = RowKey.Event(seq), written: Written = written(text),
    isUrgent: Boolean = false, isCut: Boolean = false, unreadableQuotes: Long = 0,
) = RoomPageRow.There(
    RoomRow(
        key, at, seq,
        Shown.Post(
            PostRow(
                seq, "ev_$seq", null, author, begins, ends, PostText(text), written, isCut, "@mila" in text, isUrgent, answers, quotes, unreadableQuotes, agreed,
                agreement == OwnAgreement.Stands,
            ),
        ),
    ),
    agreement,
)

internal fun there(key: RowKey, at: Long?, what: Shown, seq: Long? = (key as? RowKey.Event)?.seq) = RoomPageRow.There(RoomRow(key, at, seq, what), OwnAgreement.None)
internal fun happened(seq: Long, at: Long, what: Happened) = there(RowKey.Event(seq), at, Shown.Happened(what))
internal fun names(vararg names: String, others: Long = 0) = Names(names.map(::fonso), others)

private fun line(text: String) = Sentence(Language.English, listOf(Piece.Words(text)))
internal fun standing(look: MessageLook, title: String, text: String? = null, vararg buttons: Command) =
    MessageStanding(look, Says(line(title), text?.let(::line), null, null), buttons.map { command ->
        command to line(when (command) {
            Command.Edit -> "Edit"
            Command.Delete -> "Delete"
            Command.TryNow -> "Try now"
            Command.SendAgain -> "Send again"
            else -> error("not a post button")
        })
    }, null)

internal val sending = standing(MessageLook.OnItsWay, "Sending…")
internal fun away(vararg buttons: Command) = standing(MessageLook.Waiting, "Can’t reach studio", "This phone can’t connect to studio right now. It keeps trying, and the message sends when it gets through.", *buttons)

internal fun waits(id: String, text: String, standing: MessageStanding, at: Long = at(14, 5)) = RoomPageRow.Waits(
    RowKey.Sent(id), RoomPost(MessageId(id), harbour, text, at, standing, studio), written(text), answers = null,
)

internal val firstPost = "The printer needs the sizes by four. Is the wide sign decided?"
internal val map = "The map says 1.9 km. @mila, do we round that to 2 km on the sign?"

internal val harbourRows: List<RoomPageRow> = listOf(
    post(1, fonso("Moss"), firstPost, at(13, 20), ends = false),
    post(
        2, fonso("Moss"), "Then I order it now.", at(13, 24), begins = false,
        quotes = listOf(Quote.Answer(QuestionId("ask_sign"), "Which sign?", "The wider one is fine.", emptyList(), at(13, 23), Channel.Phone)),
    ),
    happened(3, at(13, 40), Happened.Came(names("Tally"))),
    there(RowKey.New, at(13, 58), Shown.New),
    post(
        4, fonso("Juniper"), map, at(13, 58), answers = Answers(1, Answered.Here(fonso("Moss"), firstPost)),
        agreed = listOf(Agreement(fonso("Moss"), null, null), Agreement(fonso("Tally"), null, null)),
    ),
)

internal val harbourFacts = RoomPageFacts(
    title = "Harbour walk", kind = RoomKind.Channel, state = RoomState.Active, fault = null, hub = null, person = "Mila", canPost = true, isEmpty = false, isBehind = false,
    computer = studio, computerName = studioName, reach = Reach.Answering, trouble = null, goal = null, answers = null, names = emptyList(), offersAll = false,
)

/** Posts of two Fonsos, a minute apart, up to 13:59 on the 23rd. */
internal fun many(count: Int, first: Long = 1): List<RoomPageRow> = List(count) {
    val seq = first + it
    post(seq, fonso(if (seq / 3 % 2 == 0L) "Moss" else "Juniper"), "Post $seq of the harbour walk.", at(13, 59) - (100_000 - seq) * 60_000, begins = seq % 3 == 0L, ends = seq % 3 == 2L)
}

internal fun listed(
    id: String, title: String?, names: Long? = null, unread: Count? = null, fault: Fault? = null, kind: RoomKind = RoomKind.Channel, state: RoomState = RoomState.Active, silentSince: Long? = null,
    members: Long? = null,
) = ListedRoom(RoomId(id), studio, silentSince, title, kind, state, at(13, 58), members, names?.let(Count::Exactly), unread, fault, true)

internal fun line(room: ListedRoom, part: RoomPart = RoomPart.Channels, computer: ComputerName? = null) = RoomLine(part, RoomEntry.Room(room), computer)

internal val lines = listOf(
    line(listed("rm_harbour_walk", "Harbour walk", names = 1, unread = Count.Exactly(4))),
    line(listed("rm_signs", "Signs and printing", unread = Count.Exactly(12))),
    line(listed("rm_tides", "Tide tables")),
    line(listed("rm_news", "Announcements", unread = Count.Over99)),
    line(listed("rm_photos", "Photo archive", fault = Fault.Gapped)),
    line(listed("rm_winter", "Which path for the winter?", unread = Count.Exactly(2), kind = RoomKind.Meeting, members = 3), RoomPart.Meetings),
) + List(8) { line(listed("rm_over_$it", "Harbour walk, part ${it + 1}", state = if (it % 2 == 0) RoomState.Archived else RoomState.Cancelled, kind = if (it % 2 == 0) RoomKind.Channel else RoomKind.Meeting), RoomPart.Ended) }

internal fun list(rooms: List<RoomLine> = lines, isRead: Boolean = true, isWhole: Boolean = true, posts: List<RoomPost> = emptyList(), unreadable: List<MessageId> = emptyList(), mayCome: Boolean = true) =
    RoomsShown(rooms, RoomListFacts(isRead, isWhole, mayCome), RoomsFacts(posts, unreadable))

/** A tap on the first letters of a line, because a link is only as wide as its words. */
@OptIn(ExperimentalTestApi::class)
internal fun AndroidComposeUiTest<ComponentActivity>.tapsWords(words: String) = onNodeWithText(words).performTouchInput { click(Offset(8.dp.toPx(), centerY)) }

private object NoField : OnBarField {
    override fun writes(isWriting: Boolean) = Unit
    override fun returns() = false
    override fun list(key: ListKey) = false
}

/** A bar as the app puts it around a room. The real one is in writing/, which no page of the rooms knows. */
@Composable
internal fun InBar(typed: String = "", answers: Pair<String, String>? = null, canPost: Boolean = true, page: @Composable (Covered) -> Unit) = WithBar(
    bar = {
        Bar(isWriting = typed.isNotEmpty(), above = answers?.let { (name, words) -> { AboveField(own(words), own("Cancel"), {}, own(name), own("Reply to $name"), Sign.Reply) } }) {
            BarBox {
                if (!canPost) BarWords(say(R.string.room_cant_post)) else Row(verticalAlignment = Alignment.Bottom) {
                    Box(Modifier.weight(1f)) { BarField(remember { TextFieldState(typed) }, own("Message Harbour walk"), NoField, NamesIn { emptyList() }, WritingWords::quote, own("Remove quote")) }
                    if (typed.isNotEmpty()) SendButton(own("Send message"), {})
                }
            }
        }
    },
    page = page,
)
