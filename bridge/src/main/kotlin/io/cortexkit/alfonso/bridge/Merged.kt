package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approval.OpenedText
import io.cortexkit.alfonso.bridge.approval.TextIs
import io.cortexkit.alfonso.bridge.bytes.BadBytes
import io.cortexkit.alfonso.bridge.chat.Batch
import io.cortexkit.alfonso.bridge.chat.Change
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.Flow
import io.cortexkit.alfonso.bridge.chat.Hit
import io.cortexkit.alfonso.bridge.chat.Opens
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Step
import io.cortexkit.alfonso.bridge.documents.Chat
import io.cortexkit.alfonso.bridge.notes.NoteKey
import io.cortexkit.alfonso.bridge.notes.Version
import io.cortexkit.alfonso.bridge.rooms.RowKey
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.Text
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.bridge.words.Written
import java.util.TreeMap
import io.cortexkit.alfonso.bridge.documents.Opens as LinkOpens

// These pages come in steps of their own sort: the chat, whose rows also grow by single words, a step of its work and a document, whose
// texts come piece by piece, the hits of a search, the notes on a document, and an approval, whose text comes only once. What a step
// means is said in Rust, by `phone_chat::apply` and at the types. This does the same for the lists that Kotlin has, away from the
// main thread, and a test holds it to Rust. All types are generated, so nothing here has to change when a row gets another member.

/**
 * The chat that is open, see [View.Chat].
 *
 * A screen that has shown one of these goes on with [changesFrom], which has all steps in between, also when it was slow and has missed
 * some pages. So nobody ever compares two lists of a chat.
 *
 * @property number goes back with each input on this page. Another number is another chat, or the same one opened anew.
 * @property batch the newest news. Its facts count as they stand there. Its `changes` and `opens` are only those of the last step, so use
 *   [changesFrom] and [opensFrom] instead.
 * @property rows all rows, from the oldest to the newest.
 * @property pictures how the small pictures of a row look now, by the key of the row: its pictures and videos in their order. A row that
 *   isn't here was never named by [OnChat.Near], and its pictures have empty places, in the form that its files say. **Where nothing is new
 *   it's the same object as before,** so a screen finds the rows to draw without comparing the contents.
 * @property faces how the Fonsos look that are named in the rows. One that isn't here has the quiet circle.
 * @property links what the links in the rows open now. **A link that isn't here is only words,** except for one to the web, which always
 *   opens.
 * @property chat goes into [LinkIn.Chat] when a link is tapped. Null as long as no link is known.
 */
class ChatPage internal constructor(
    made: Made,
    val number: Long,
    val batch: Batch,
    val rows: List<Row>,
    val pictures: Map<String, List<PictureShows>>,
    val faces: Map<FonsoId, Face>,
    val links: Map<Target, LinkOpens>,
    val chat: Chat?,
    internal val steps: List<ChatStep>,
    internal val place: ChatPlace?,
) : Page(made) {
    /**
     * The steps from the page on the screen to this one, to be done one after the other. Null when there's no way: then the screen begins
     * anew with [rows].
     */
    fun changesFrom(shown: ChatPage?): List<Change>? {
        if (!follows(shown)) return null
        if (shown.revision == revision) return emptyList()
        val first = steps.indexOfFirst { it.from == shown.revision }
        return if (first < 0) null else steps.drop(first).flatMap { it.changes }
    }

    /** The place to go to, if one was named after the page on the screen. */
    fun opensFrom(shown: ChatPage?): Opens? = place?.takeIf { !follows(shown) || it.revision > shown.revision }?.opens

    @OptIn(kotlin.contracts.ExperimentalContracts::class)
    private fun follows(shown: ChatPage?): Boolean {
        kotlin.contracts.contract { returns(true) implies (shown != null) }
        return shown != null && shown.core == core && shown.number == number
    }
}

/** The changes that lead on from the page with the revision [from]. */
internal class ChatStep(val from: Long, val changes: List<Change>)

/** The place that the page with this revision has named. */
internal class ChatPlace(val revision: Long, val opens: Opens)

/** So many steps back a slow screen can be. After that it begins anew. */
private const val STEPS = 64

internal fun chatPageAfter(last: ChatPage?, made: Made, content: Content.Chat): ChatPage {
    val batch = content.batch
    val before = last?.takeIf { it.number == content.number && !batch.isNew }
    if (before == null && !batch.isNew) throw BadBytes("steps of a chat that isn't there")
    val steps = before?.let { (it.steps + ChatStep(it.revision, batch.changes)).takeLast(STEPS) }
    val place = batch.opens?.let { ChatPlace(made.batch.revision, it) } ?: before?.place
    val rows = chatRowsAfter(before?.rows.orEmpty(), batch.changes)
    val pictures = before?.pictures.orEmpty()
    // Most steps are words at the end of one row, and then no row can have gone.
    val canBeFewer = pictures.isNotEmpty() && batch.changes.any { it is Change.Remove || it is Change.Put && it.was != null }
    val left = if (canBeFewer) rows.mapTo(HashSet()) { it.key }.let { there -> pictures.filterKeys(there::contains) } else pictures
    // After a whole page the core says anew what the links open, and also how the Fonsos look. Until it does, those look as before.
    val faces = last?.takeIf { it.number == content.number }?.faces.orEmpty()
    return ChatPage(made, content.number, batch, rows, left, faces, before?.links.orEmpty(), before?.chat, steps.orEmpty(), place)
}

/** The same chat with small pictures that look different now. Those of a chat that was open before are nobody's any more. */
internal fun chatWithChatPictures(last: ChatPage, made: Made, content: Content.ChatPictures): ChatPage {
    if (last.number != content.number) return last
    return last.with(made, pictures = last.pictures + content.rows.associate { it.row to it.pictures })
}

/** The same chat, whose Fonsos look like this now. The core names all of them each time. */
internal fun chatWithChatFaces(last: ChatPage, made: Made, content: Content.ChatFaces): ChatPage =
    if (last.number == content.number) last.with(made, faces = content.faces.toMap()) else last

/** The same chat, in which these links open something else now. */
internal fun chatWithChatLinks(last: ChatPage, made: Made, content: Content.ChatLinks): ChatPage {
    if (last.number != content.number) return last
    val news = content.links
    // In a chat that has moved, nothing counts any more that was said before.
    val before = if (last.chat == news.chat) last.links else emptyMap()
    return last.with(made, links = before + news.links, chat = news.chat)
}

/** A step in which no row is new. A slow screen has to find it among the others, or it would think that it had missed something. */
private fun ChatPage.with(
    made: Made,
    pictures: Map<String, List<PictureShows>> = this.pictures,
    faces: Map<FonsoId, Face> = this.faces,
    links: Map<Target, LinkOpens> = this.links,
    chat: Chat? = this.chat,
): ChatPage {
    val steps = (steps + ChatStep(revision, emptyList())).takeLast(STEPS)
    return ChatPage(made, number, batch, rows, pictures, faces, links, chat, steps, place)
}

internal fun chatRowsAfter(before: List<Row>, changes: List<Change>): List<Row> {
    if (changes.isEmpty()) return before
    val now = ArrayList(before)

    // Nearly everything that is new in a chat is at its end.
    fun placeOf(key: String) = now.indexOfLast { it.key == key }.also { if (it < 0) throw BadBytes("a step names a row that isn't there") }
    for (change in changes) {
        when (change) {
            is Change.Put -> {
                change.was?.let { now.removeAt(placeOf(it)) }
                now.add(change.after?.let { placeOf(it) + 1 } ?: 0, change.row)
            }
            is Change.Replace -> now[placeOf(change.row.key)] = change.row
            is Change.Remove -> now.removeAt(placeOf(change.key))
            is Change.Beside -> placeOf(change.row.key).let { now[it] = change.row.withWords(now[it].written(), null) }
            is Change.Words -> placeOf(change.key).let { now[it] = now[it].withWords(writtenAfter(now[it].written(), change.changes), change.flow) }
            is Change.Typed -> placeOf(change.key).let { now[it] = now[it].withTyped(change) }
        }
    }
    return now
}

/** The words of a row that a Fonso writes. */
private fun Row.written(): Written = when (val says = says) {
    is Says.Words -> says.words.words
    is Says.Aside -> says.words
    is Says.Thinking -> says.words
    else -> throw BadBytes("words for a row that has none")
}

/** [flow] is null when it stays as it is. */
private fun Row.withWords(words: Written, flow: Flow?): Row = copy(
    says = when (val says = says) {
        is Says.Words -> Says.Words(says.words.copy(words = words, flow = flow ?: says.words.flow))
        is Says.Aside -> says.copy(words = words, flow = flow ?: says.flow)
        is Says.Thinking -> says.copy(words = words, flow = flow ?: says.flow)
        else -> throw BadBytes("words for a row that has none")
    },
)

private fun Row.withTyped(typed: Change.Typed): Row {
    fun String.more(): String {
        if (length.toLong() != typed.from) throw BadBytes("words that don't belong at the end of the text")
        return this + typed.text
    }
    val more = when (val says = says) {
        is Says.Person -> Says.Person(says.person.copy(text = says.person.text.more()))
        is Says.Own -> Says.Own(says.own.copy(text = says.own.text.more()))
        is Says.Note -> Says.Note(says.note.copy(text = says.note.text.more()))
        else -> throw BadBytes("a text for a row that has none")
    }
    return copy(says = more)
}

/**
 * The notes on a document that is open, see [View.Notes].
 *
 * @property news the newest news. What stands beside the notes counts as it stands there: which document it is, the small facts and the
 *   bar. Its `order`, `rows` and `versions` are only what was new in the last step, so use [notes] and [versions] instead.
 * @property notes all notes in their order. The number of a note on the screen is its place here, counted from one. **A note in which
 *   nothing is new is the same object as before,** so a screen finds what to draw without comparing their contents.
 * @property versions the earlier versions for the strip.
 */
class NotesPage internal constructor(made: Made, val news: NotesNews, val notes: List<NoteRow>, val versions: List<Version>) : Page(made) {
    /** Goes back with each input on this page. */
    val number: Long get() = news.number
}

internal fun notesPageAfter(last: NotesPage?, made: Made, content: Content.Notes): NotesPage {
    val news = content.news
    val before = last?.takeIf { it.number == news.number && !news.isWhole }
    if (before == null && !news.isWhole) throw BadBytes("news of notes that aren't there")
    return NotesPage(made, news, notesAfter(before?.notes.orEmpty(), news), news.versions ?: before?.versions.orEmpty())
}

private fun notesAfter(before: List<NoteRow>, news: NotesNews): List<NoteRow> {
    if (news.order == null && news.rows.isEmpty()) return before
    val rows = HashMap<NoteKey, NoteRow>()
    (before + news.rows).associateByTo(rows) { it.row.key }
    val order = news.order ?: before.map { it.row.key }
    return order.map { rows[it] ?: throw BadBytes("the order names a note that isn't there") }
}

/**
 * The document that is open, see [View.Document].
 *
 * @property news the newest news. All of it counts as it stands there, but for the rows of its text, their colors and what was `copied`:
 *   those are only the new ones, so use [rows], [inks] and [copiedSince] instead.
 * @property rows all rows of the text that have come, in the order in which they were asked for. Each piece says which lines or blocks it
 *   has. When the text is another one, for example a newer version, they begin anew. **The colors of code in a block are in it as soon as
 *   they are known. A piece, and in it each block, in which nothing is new is the same object as before.**
 * @property inks the colors of lines, in the order in which they came. A line of a text has no place for them, so they stand beside it.
 */
class DocumentPage internal constructor(
    made: Made, val news: DocumentNews, val rows: List<TextRows>, val inks: List<TextColors.Lines> = emptyList(), internal val copy: DocumentCopy? = null,
) : Page(made) {
    /** Goes back with each input on this page. */
    val number: Long get() = news.number

    /**
     * The rows that have come since the page on the screen, and those whose blocks have got colors since. Null when the screen has to begin
     * anew with [rows].
     */
    fun rowsSince(shown: DocumentPage?): List<TextRows>? =
        if (!goesOnFrom(shown)) null else rows.filterIndexed { at, one -> shown!!.rows.getOrNull(at) !== one }

    /** The colors of lines that have come since the page on the screen. Null when the screen has to begin anew with [inks]. */
    fun inksSince(shown: DocumentPage?): List<TextColors.Lines>? = if (!goesOnFrom(shown)) null else inks.drop(shown!!.inks.size)

    /** What the person copies, if it has come since the page on the screen. A screen that Android has made anew never copies again. */
    fun copiedSince(shown: DocumentPage?): Copied? =
        copy?.takeIf { shown != null && shown.core == core && shown.number == number && it.revision > shown.revision }?.copied

    private fun goesOnFrom(shown: DocumentPage?) =
        shown != null && shown.core == core && shown.number == number && shown.news.text?.number == news.text?.number
}

/** What the page with this revision has brought for the clipboard. */
internal class DocumentCopy(val revision: Long, val copied: Copied)

internal fun documentPageAfter(last: DocumentPage?, made: Made, content: Content.Document): DocumentPage {
    val news = content.news
    val before = last?.takeIf { it.number == news.number && !news.isWhole }
    if (before == null && !news.isWhole) throw BadBytes("news of a document that isn't there")
    val copy = news.copied?.let { DocumentCopy(made.batch.revision, it) } ?: before?.copy
    val text = news.text ?: return DocumentPage(made, news, emptyList(), copy = copy)
    val there = before?.takeIf { it.news.text?.number == text.number }
    val rows = there?.rows.orEmpty().let { if (text.rows.isEmpty()) it else it + text.rows }
    val lines = text.colors.filterIsInstance<TextColors.Lines>()
    val inks = there?.inks.orEmpty().let { if (lines.isEmpty()) it else it + lines }
    return DocumentPage(made, news, colored(rows, text.colors.filterIsInstance<TextColors.Code>()), inks, copy)
}

/** Puts the colors into the blocks that they are of. For a block that isn't there they are no loss: it's drawn without. */
private fun colored(rows: List<TextRows>, colors: List<TextColors.Code>): List<TextRows> {
    if (colors.isEmpty()) return rows
    val now = ArrayList(rows)
    for (one in colors) {
        val at = now.indexOfLast { it is TextRows.Blocks && one.block in it.first until it.first + it.blocks.size }
        val piece = now.getOrNull(at) as? TextRows.Blocks ?: continue
        val place = (one.block - piece.first).toInt()
        val block = piece.blocks[place].withStyles(one.within, one.inks)
        if (block !== piece.blocks[place]) now[at] = piece.copy(blocks = ArrayList(piece.blocks).also { it[place] = block })
    }
    return now
}

/**
 * One step of the work in the open chat, see [View.Step].
 *
 * It becomes null in [Pages.step] when its core has ended, because no other core can open it again. Then the chat below is shown.
 *
 * @property news the newest news. All of it counts as it stands there, but for its `lines` and what was `copied`: use [linesOf] and
 *   [copiedSince] instead.
 */
class StepPage internal constructor(made: Made, val news: StepNews, private val lines: Map<Long, List<StepLine>>, internal val copy: StepCopy?) :
    Page(made) {
    /** Goes back with each input on this page. */
    val number: Long get() = news.number

    /**
     * The lines of a text that have come so far, by their numbers from the first to the last. There can be gaps, where nobody has asked for
     * them. **A line in which nothing is new is the same object as before.** A text of one short line has none, see [Text.whole].
     */
    fun linesOf(text: Text): List<StepLine> = lines[text.number].orEmpty()

    /** What the person copies, if it has come since the page on the screen. A screen that Android has made anew never copies again. */
    fun copiedSince(shown: StepPage?): Copied? =
        copy?.takeIf { shown != null && shown.core == core && shown.number == number && it.revision > shown.revision }?.copied

    internal val allLines get() = lines
}

/** What the page with this revision has brought for the clipboard. */
internal class StepCopy(val revision: Long, val copied: Copied)

internal fun stepPageAfter(last: StepPage?, made: Made, content: Content.Step): StepPage {
    val news = content.news
    val before = last?.takeIf { it.number == news.number && !news.isWhole }
    if (before == null && !news.isWhole) throw BadBytes("news of a step that isn't there")
    val new = news.lines.groupBy({ it.text }) { it.lines.lines }
    val lines = HashMap<Long, List<StepLine>>()
    for (text in news.step.texts()) {
        val there = before?.allLines?.get(text.number).orEmpty()
        val all = new[text.number].orEmpty().fold(there, ::linesAfter)
        // The output of a command that runs for long loses its oldest lines.
        val first = all.indexOfFirst { it.number >= text.first }
        if (first >= 0) lines[text.number] = if (first == 0) all else all.drop(first)
    }
    return StepPage(made, news, lines, news.copied?.let { StepCopy(made.batch.revision, it) } ?: before?.copy)
}

/** The texts that the page has now. Nobody asks for the lines of another one any more. */
private fun Step.texts(): List<Text> {
    val asked = when (val first = first) {
        First.Nothing, is First.Read -> emptyList()
        is First.Command -> listOfNotNull(first.command, first.about)
        is First.Change -> listOf(first.change.lines)
        is First.Fields -> first.list.map { it.value }
        is First.Arguments -> listOf(first.text)
    }
    return asked + listOfNotNull(output?.text)
}

private fun linesAfter(before: List<StepLine>, new: List<StepLine>): List<StepLine> {
    if (before.isEmpty() || new.isEmpty()) return before + new
    // Lines that are printed just now, and those below the last ones.
    if (new.first().number > before.last().number) return before + new
    val all = TreeMap<Long, StepLine>()
    for (line in before) all[line.number] = line
    for (line in new) all[line.number] = line
    return all.values.toList()
}

/**
 * The search in the open chat, see [View.Search].
 *
 * It becomes null in [Pages.search] when its core has ended, because no other core can open it again. Then the chat below is shown.
 *
 * @property news the newest news. Its `hits` are only those of the last step, so use [hits] instead.
 * @property hits all hits so far, in their order.
 */
class SearchPage internal constructor(made: Made, val news: SearchNews, val hits: List<Hit>, private val began: Long) : Page(made) {
    /** Goes back with each input on this page. */
    val number: Long get() = news.number

    /** The hits that have come below those of the page on the screen. Null when the screen has to begin anew with [hits]. */
    fun hitsSince(shown: SearchPage?): List<Hit>? =
        if (shown == null || shown.core != core || shown.number != number || shown.began != began) null else hits.drop(shown.hits.size)

    internal fun after(made: Made, news: SearchNews) = SearchPage(made, news, if (news.hits.isEmpty()) hits else hits + news.hits, began)
}

internal fun searchPageAfter(last: SearchPage?, made: Made, content: Content.Search): SearchPage {
    val news = content.news
    if (news.isWhole) return SearchPage(made, news, news.hits, made.batch.revision)
    return last?.takeIf { it.number == news.number }?.after(made, news) ?: throw BadBytes("hits below those of a search that isn't there")
}

/**
 * One room, see [View.Room].
 *
 * @property rows the rows, the oldest first. The person's posts that aren't in the room yet are below all others.
 * @property facts what stands beside them.
 * @property links what the links in the posts open now, by the key of the row. Only the posts that [OnRoom.Near] has named are in it, and **a
 *   link that isn't here is only words,** except for one to the web, which always opens. **Where nothing is new it's the same object as
 *   before.**
 */
class RoomPage internal constructor(made: Made, val rows: Rows<RoomPageRow>, val facts: RoomPageFacts, val links: Map<RowKey, PostLinks>) : Page(made)

internal fun roomPageAfter(last: RoomPage?, made: Made, content: Content.Room): RoomPage {
    val change = content.news.rows
    // After a whole page the core says anew what the links open.
    val links = if (change is ListChange.Fresh) emptyMap() else last?.links.orEmpty()
    return RoomPage(Made(made.core, made.batch, last, change), rowsAfter(last?.rows, change), content.news.facts, links)
}

/** The same room, in which the links of these posts open something else now. It counts as a step without a new row. */
internal fun roomWithRoomLinks(last: RoomPage, made: Made, content: Content.RoomLinks): RoomPage {
    if (last.view != made.batch.view) return last
    val nothing = ListChange.Changes<RoomPageRow>(emptyList())
    return RoomPage(Made(made.core, made.batch, last, nothing), rowsAfter(last.rows, nothing), last.facts, last.links + content.links.posts.associateBy { it.row })
}

/**
 * The approval that is open, see [View.Approval].
 *
 * It becomes null in [Pages.approval] as soon as another page is shown, because its [text] may stay nowhere. A screen that slides away then
 * draws nothing of it any more.
 *
 * @property number goes back with each input on this page.
 * @property opened the computer and the card with which the page was opened. **Draw a page only if this is your own:** the one of the card before
 *   can still stand here, and there's a yes on it. `page.id` can name a newer card, because a change of settings goes over to it.
 * @property page the page itself.
 * @property face the face of the Fonso that asks, or for whose worker it is.
 * @property text the text that has to be read before a yes, as long as [page] names it. **It's in memory only:** never write it into a file, a
 *   log, a state that Android saves, or the clipboard.
 */
class ApprovalPage internal constructor(
    made: Made,
    val number: Long,
    val opened: ApprovalKey,
    val page: io.cortexkit.alfonso.bridge.approval.Page,
    val words: io.cortexkit.alfonso.bridge.approvalwords.Shown,
    val face: Face,
    val text: OpenedText?,
    val computerRefusesPhone: Boolean,
    val vaultHold: io.cortexkit.alfonso.bridge.approvalwords.VaultHoldWords?,
) : Page(made)

internal fun approvalPageAfter(last: ApprovalPage?, made: Made, content: Content.Approval): ApprovalPage {
    val named = (content.page.text?.`is` as? TextIs.Here)?.text
    val text = listOfNotNull(content.text, last?.text).firstOrNull { it.number == named }
    // The core gives it again with a whole page, which is asked for then.
    if (named != null && text == null) throw BadBytes("the page names a text that hasn't come")
    return ApprovalPage(made, content.number, content.opened, content.page, content.words, content.face, text, content.computerRefusesPhone, content.vaultHold)
}
