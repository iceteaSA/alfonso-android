package io.cortexkit.alfonso.chat

import android.os.Looper
import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.Change
import io.cortexkit.alfonso.bridge.chat.Edge
import io.cortexkit.alfonso.bridge.chat.Flow
import io.cortexkit.alfonso.bridge.chat.Opens
import io.cortexkit.alfonso.bridge.chat.Place
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Shows
import io.cortexkit.alfonso.bridge.chat.Stands
import io.cortexkit.alfonso.bridge.chat.Why
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.diagram.Diagrams
import io.cortexkit.alfonso.ui.TalkGround
import io.cortexkit.alfonso.ui.aboveAndBelow
import io.cortexkit.alfonso.ui.beside
import io.cortexkit.alfonso.ui.widest
import io.cortexkit.alfonso.ui.TALK_SIDE
import io.cortexkit.alfonso.written.InList
import io.cortexkit.alfonso.written.InText
import io.cortexkit.alfonso.written.Laid
import io.cortexkit.alfonso.written.Letters
import io.cortexkit.alfonso.written.Room
import io.cortexkit.alfonso.written.WordsLook
import io.cortexkit.alfonso.written.part
import java.time.ZoneId
import kotlin.math.roundToInt

/**
 * One item of the chat's list: a row of the core, or a part of one. It never changes, and one in which nothing is new stays the same object, so the list
 * draws only the others.
 *
 * @property key the same for the same part for as long as the chat is open, also when the core gives the row another key.
 * @property row the core's row. Its words can be older than those that are drawn: they come from [ChatList.texts].
 * @property height in pixels, or -1 when only drawing it tells.
 * @property hasTime the time of the row stands beside this piece when a finger pulls the chat aside.
 */
@Immutable
internal class Piece(val key: String, val row: Row, val what: What, val height: Int, val hasTime: Boolean = false)

/** The place of a piece on its ground: whether it's the first one there, and the last one. */
@Immutable
internal data class OnGround(val ground: TalkGround, val isFirst: Boolean, val isLast: Boolean, val width: Int, val above: Int)

/** What a [Piece] draws. */
@Immutable
internal sealed interface What {
    /**
     * Some of the words of a message.
     *
     * @property gap the room above them that parts them from the block before, in pixels.
     * @property begins these are the first words of the row, and [ends] the last ones. TalkBack says with the first ones who has said it, and when.
     */
    data class Text(val part: InText, val on: OnGround, val gap: Int, val begins: Boolean, val ends: Boolean) : What

    /** Words that the message answers, on the same ground. */
    data class Quote(val text: String, val on: OnGround) : What

    /** What the message is about, above it. */
    data class About(val text: String) : What

    /** The files of a message, its pictures first. @property looks how the pictures look now. */
    data class Files(val looks: List<PictureShows>?, val isFirst: Boolean) : What

    /** How the message stands, below it. */
    data object Standing : What

    /** That the model doesn't have these words. */
    data object Stopped : What

    /** All of the row, as [Piece.row] has it. */
    data class Whole(val isFirst: Boolean, val isLast: Boolean) : What

    /** The chat goes on above. */
    data object Earlier : What

    data object NotBackedUp : What

    /** A day begins with this row. [at] is the row's own moment: the line says "Today", "Yesterday" or the date, and that changes by itself. */
    data class Day(val at: Long) : What
}

/** It's a line between two rows, and not a part of the row whose name it has. */
internal val What.isBetween get() = this == What.Earlier || this is What.Day || this == What.NotBackedUp

internal val Shows.why get() = when (this) {
    is Shows.Closed -> why
    is Shows.Trouble -> why
    else -> null
}

/** How the page is just now, as far as it changes how words are measured. @property zone where the person is, for the days. */
internal data class Setting(val width: Int, val density: Float, val fontScale: Float, val letters: Letters, val zone: ZoneId) {
    fun px(dp: Float) = (dp * density).roundToInt()
}

/**
 * The chat as the list shows it.
 *
 * @property pieces from the oldest to the newest. They are a stretch of [page]'s rows without a gap: those around the place where somebody reads come first.
 * @property texts the measured words of the rows, by the key that [InText] has.
 * @property opens where to go with this one.
 */
@Immutable
internal class ChatList(
    val page: ChatShown, val setting: Setting, val pieces: List<Piece>, val texts: Map<String, InList>, val opens: Opens?, val isWholeAbove: Boolean, val isWholeBelow: Boolean,
) {
    /** The first piece of a row, by the core's key for it. */
    fun of(row: String): Piece? = pieces.firstOrNull { it.row.key == row && !it.what.isBetween }

    /** The row whose words these are, by the key that [texts] has for them. */
    fun rowOfText(key: String): Row? = pieces.firstOrNull { (it.what as? What.Text)?.part?.key == key }?.row

    /** The keys of the lines between the rows. They come and go with the rows around them, so no place in the chat can be named by one. */
    val between: Set<String> by lazy(LazyThreadSafetyMode.NONE) { pieces.filter { it.what.isBetween }.mapTo(HashSet()) { it.key } }
}

/** What stands around a row and changes how it looks. @property day its moment, when a day begins with it. */
private data class Beside(val isFirst: Boolean, val isLast: Boolean, val endsStopped: Boolean, val day: Long?)

private class MadeRow(val drawingKey: String, val row: Row, val beside: Beside, val pictures: List<PictureShows>?, val pieces: List<Piece>, val text: InList?) {
    val height = pieces.sumOf { if (it.height < 0) GUESS else it.height }

    companion object {
        /** For counting how much of a screen is there, in pixels. A row that isn't words has one line at least. */
        const val GUESS = 60
    }
}

/**
 * Makes the pieces of a chat, one page of the core after the other, on one thread that isn't the main one. The list never looks into a page, and nothing
 * else compares two of them.
 *
 * **Only what is a new object is measured.** Rows are made from the place where somebody reads outward, so the first screen of a long chat is there after a
 * moment, and the others follow with [goesOn].
 *
 * @param diagrams those of the app.
 */
internal class Pieces(private val setting: Setting, private val diagrams: () -> Diagrams?) {
    private var shown: ChatShown? = null

    /** Rows made for this chat, by language and stable name, including those outside the current stretch. */
    private val made = HashMap<String, HashMap<String, MadeRow>>()

    /** What a row is called in the list. That's the first key that the core has given it. */
    private val names = HashMap<String, String>()
    private val used = HashSet<String>()

    /** See [daysOf]. */
    private var days = emptyMap<Int, Long>()

    /** The places in the page of the rows that the list has. */
    private var first = 0
    private var last = -1

    /** The list with everything that this page has new. */
    fun take(page: ChatShown): ChatList {
        val before = shown
        val changes = page.changesFrom(before)
        val opens = page.opensFrom(before)
        val wasAtEnd = last == (before?.rows?.lastIndex ?: -1)
        val edges = if (changes == null) null else edges(before, page, changes, wasAtEnd)
        if (changes == null) {
            made.clear()
            names.clear()
            used.clear()
        } else for (change in changes) if (change is Change.Put) change.was?.let { was -> names.remove(was)?.let { names[change.row.key] = it } }
        if (changes == null || changes.any { it !is Change.Words && it !is Change.Typed }) days = daysOf(page.rows, setting.zone)
        shown = page
        val goal = (opens?.at as? Place.Row)?.key?.let { key -> page.rows.indexOfFirst { it.key == key } }?.takeIf { it >= 0 } ?: page.rows.lastIndex.takeIf { opens != null }
        if (edges == null || goal != null && goal !in edges) begins(page, goal ?: page.rows.lastIndex) else {
            first = edges.first
            last = edges.last
        }
        return list(page, opens)
    }

    /** Some more rows above and below. Null when all of them are there. */
    fun goesOn(): ChatList? {
        val page = shown ?: return null
        val rows = page.rows
        if (first <= 0 && last >= rows.lastIndex) return null
        var room = AT_ONCE
        while (room > 0 && (first > 0 || last < rows.lastIndex)) {
            if (last < rows.lastIndex) room -= make(page, ++last).lettersInIt()
            if (first > 0) room -= make(page, --first).lettersInIt()
        }
        return list(page, null)
    }

    private fun MadeRow.lettersInIt() = 200 + (text?.laid?.words?.blocks?.sumOf { it.block.letters() } ?: 0)

    /** Where the stretch of rows that the list has lies in the new page. Null when nothing of it is left. */
    private fun edges(before: ChatShown?, page: ChatShown, changes: List<Change>, wasAtEnd: Boolean): IntRange? {
        if (before == null || last < first) return null
        if (changes.none { it is Change.Put || it is Change.Remove }) return first..last
        val were = HashSet<String>()
        for (at in first..last) were += before.rows[at].key
        for (change in changes) if (change is Change.Put && change.was in were) were += change.row.key
        val from = page.rows.indexOfFirst { it.key in were }
        if (from < 0) return null
        // Whoever stands at the end sees what comes there at once.
        return from..if (wasAtEnd) page.rows.lastIndex else page.rows.indexOfLast { it.key in were }
    }

    /** Begins at one row and goes outward until a screen and a half is full. */
    private fun begins(page: ChatShown, at: Int) {
        first = at.coerceAtLeast(0)
        last = at
        if (at < 0) return
        val enough = setting.width * 4
        var above = make(page, at).height
        var below = 0
        while (first > 0 && above < enough) above += make(page, --first).height
        while (last < page.rows.lastIndex && below < enough) below += make(page, ++last).height
    }

    private fun list(page: ChatShown, opens: Opens?): ChatList {
        val pieces = ArrayList<Piece>()
        val texts = HashMap<String, InList>()
        for (at in first..last) {
            val row = make(page, at)
            pieces += row.pieces
            row.text?.let { texts[row.drawingKey] = it }
        }
        // Its key names the row below it. With one key for all, the list would hold this line in its place when older rows come in, and move the words that
        // somebody reads.
        if (pieces.isNotEmpty() && (first > 0 || page.facts.above == Edge.More)) pieces.add(0, Piece("above ${pieces[0].key}", pieces[0].row, What.Earlier, -1))
        if (pieces.isNotEmpty() && last == page.rows.lastIndex && page.facts.shows.why == Why.NotBackedUp) {
            val final = pieces.last()
            pieces += Piece("backup ${final.key}", final.row, What.NotBackedUp, -1)
        }
        return ChatList(page, setting, pieces, texts, opens, first <= 0, last >= page.rows.lastIndex)
    }

    private fun make(page: ChatShown, at: Int): MadeRow {
        val rows = page.rows
        val row = rows[at]
        val beside = Beside(
            // The line of a day parts a box of work into two.
            isFirst = row.above != Above.SameBlock || at == 0 || at in days, isLast = rows.getOrNull(at + 1)?.above != Above.SameBlock || at + 1 in days,
            endsStopped = row.isStopped && rows.getOrNull(at + 1)?.isStopped != true, day = days[at],
        )
        val pictures = page.pictures[row.key]
        val name = nameOf(row.key)
        val inLanguage = made.getOrPut(row.language) { HashMap() }
        val before = inLanguage[name]
        if (before != null && before.row === row && before.beside == beside && before.pictures === pictures) return before
        Counts.now?.rows?.incrementAndGet()
        return of(name, row, beside, pictures, before).also { inLanguage[name] = it }
    }

    private fun nameOf(key: String): String = names.getOrPut(key) {
        // Two rows never have the same name, also when a key comes back that another row had before.
        var name = key
        while (!used.add(name)) name += "'"
        name
    }

    // ---- One row ----

    private fun of(name: String, row: Row, beside: Beside, pictures: List<PictureShows>?, before: MadeRow?): MadeRow {
        // The text cache has one string key, but the list keeps its language-independent piece keys for scrolling.
        val drawingKey = "${row.language}:$name"
        val pieces = ArrayList<Piece>()
        fun add(part: String, what: What, height: Int = -1, hasTime: Boolean = false) {
            pieces += Piece(if (part.isEmpty()) name else "$name#$part", row, what, height, hasTime)
        }
        beside.day?.let { add("day", What.Day(it)) }
        val asMessage = messageOf(row.says)
        var text: InList? = null
        when {
            asMessage != null -> {
                text = asMessage.words?.let { measured(it(before), asMessage.ground, lookOf(row), asMessage.flow, before) }?.takeIf { it.laid.pieces.isNotEmpty() }
                val quote = asMessage.quote?.takeIf { it.isNotBlank() }
                val hasGround = text != null || quote != null
                asMessage.about?.let { add("about", What.About(it)) }
                if (asMessage.hasFiles) add("files", What.Files(pictures, isFirst = asMessage.about == null), hasTime = !hasGround)
                val above = setting.px(if (asMessage.hasFiles) 6f else if (asMessage.ground == TalkGround.Own) 14f else 12f)
                if (hasGround) inPieces(name, drawingKey, row, text?.laid, quote, asMessage.ground, above, beside, pieces)
                if (saysHowItStands(row.says)) add("stands", What.Standing)
            }
            row.says is Says.Aside || row.says is Says.Thinking -> {
                val (words, flow) = when (val says = row.says) {
                    is Says.Aside -> says.words to says.flow
                    is Says.Thinking -> says.words to says.flow
                    else -> error("only these two")
                }
                // What it thinks belongs to its work, and what it writes to nobody stands on the page.
                val ground = if (row.says is Says.Thinking) TalkGround.Work else TalkGround.Paper
                text = measured(words, ground, lookOf(row), flow, before)
                inPieces(name, drawingKey, row, text.laid, null, ground, aboveOf(row, beside), beside, pieces)
            }
            row.says is Says.Pictures -> add("", What.Files(pictures, isFirst = true))
            else -> add("", What.Whole(beside.isFirst, beside.isLast))
        }
        if (beside.endsStopped) add("stopped", What.Stopped)
        return MadeRow(drawingKey, row, beside, pictures, pieces.sameAs(before?.pieces.orEmpty()), text)
    }

    private fun aboveOf(row: Row, beside: Beside) = setting.px(
        when (row.above) {
            Above.Apart -> 12f
            Above.UnderLine -> 4f
            Above.SameBlock -> if (beside.day == null) 0f else 12f
        },
    )

    private fun inPieces(name: String, drawingKey: String, row: Row, laid: Laid?, quote: String?, ground: TalkGround, above: Int, beside: Beside, into: ArrayList<Piece>) {
        val isWork = ground == TalkGround.Work
        val ends = setting.px(ground.aboveAndBelow.value)
        val inRow = if (isWork) setting.px(IN_WORK) else 0
        val room = roomOf(ground)
        // A quote isn't measured here, so its bubble is as wide as one can be.
        val width = if (ground != TalkGround.Own && ground != TalkGround.Reply) 0 else (if (quote == null && laid != null) laid.snug else room) + 2 * setting.px(ground.beside.value)
        val opensGround = !isWork || beside.isFirst
        val closesGround = !isWork || beside.isLast
        val all = laid?.pieces.orEmpty()
        if (quote != null) into += Piece("$name#quote", row, What.Quote(quote, OnGround(ground, opensGround, closesGround && all.isEmpty(), width, above)), -1, hasTime = all.isEmpty())
        all.forEachIndexed { at, one ->
            val begins = at == 0
            val isLast = at == all.lastIndex
            val on = OnGround(ground, isFirst = begins && quote == null && opensGround, isLast = isLast && closesGround, width, above)
            into += Piece(
                "$name#${one.key}", row, What.Text(laid!!.part(drawingKey, one), on, one.above, begins, isLast),
                one.height + one.above + (if (on.isFirst) above + ends else 0) + (if (on.isLast) ends else 0) + (if (begins) inRow else 0) + if (isLast) inRow else 0,
                hasTime = isLast,
            )
        }
    }

    /** Pieces in which nothing is new are the same objects as before. Their row can be another one, as long as it only has more words elsewhere. */
    private fun List<Piece>.sameAs(before: List<Piece>): List<Piece> {
        if (before.isEmpty()) return this
        val old = before.associateBy { it.key }
        return map { new -> old[new.key]?.takeIf { it.what == new.what && it.height == new.height && it.row.saysTheSameBeside(new.row) } ?: new }
    }

    private fun lookOf(row: Row): WordsLook = when {
        row.isStopped -> WordsLook.Stopped
        row.says is Says.Aside || row.says is Says.Thinking -> WordsLook.Soft
        else -> WordsLook.Body
    }

    /** What a message of the person and one of the Fonso have in common. */
    private class Message(
        val words: ((MadeRow?) -> Written)?, val ground: TalkGround, val flow: Flow?, val quote: String?, val about: String?, val hasFiles: Boolean,
    )

    private fun messageOf(says: Says): Message? = when (says) {
        is Says.Person -> says.person.let { Message(typedOrNot(it.text), TalkGround.Own, null, it.quote, it.about, it.files.isNotEmpty()) }
        is Says.Own -> says.own.let { Message(typedOrNot(it.text), TalkGround.Own, null, it.quote, null, it.files.isNotEmpty()) }
        is Says.Words -> says.words.let { its -> Message({ its.words }, if (its.bubble) TalkGround.Reply else TalkGround.Paper, its.flow, its.quote, its.about, hasFiles = false) }
        else -> null
    }

    private fun typedOrNot(text: String): ((MadeRow?) -> Written)? = if (text.isBlank()) null else ({ before -> typed(text, before) })

    /** What the person has typed: words as they are, in one block, also with empty lines. */
    private fun typed(text: String, before: MadeRow?): Written {
        val old = before?.text?.laid?.words
        if ((old?.blocks?.singleOrNull()?.block as? Block.Paragraph)?.text?.text == text) return old
        return Written(listOf(Numbered(0, Block.Paragraph(StyledText(text, emptyList())))), null)
    }

    /** How wide words on this ground can be. */
    private fun roomOf(ground: TalkGround): Int {
        val whole = setting.width - 2 * setting.px(TALK_SIDE.value)
        // In a box of work a sign stands before the words.
        return (whole * ground.widest(setting.fontScale)).toInt() - 2 * setting.px(ground.beside.value) - if (ground == TalkGround.Work) setting.px(BESIDE_SIGN) else 0
    }

    private fun measured(words: Written, ground: TalkGround, look: WordsLook, flow: Flow?, before: MadeRow?): InList {
        val room = Room(roomOf(ground), look, if (ground == TalkGround.Paper) setting.px(TALK_SIDE.value) else 0)
        val isStored = flow?.grows != true
        val old = before?.text?.laid?.takeIf { it.room == room }
        Counts.now?.let { counts ->
            if (Looper.getMainLooper().isCurrentThread) counts.onMain.incrementAndGet()
            val known = old?.words?.blocks.orEmpty().map { it.block }
            counts.blocks.addAndGet(words.blocks.count { new -> known.none { it === new.block } })
        }
        val laid = old?.after(words, isStored) ?: Laid.of(words, room, setting.letters, isStored, diagrams())
        val fresh = flow?.fresh
        // The same object as before when only something beside the words is new, so that they don't come in a second time.
        return before?.text?.takeIf { it.laid === laid && it.fresh == fresh } ?: InList(laid, fresh)
    }

    private companion object {
        /** So many letters are measured before the list gets them and a new page is looked for. */
        const val AT_ONCE = 12_000
    }
}

/** In a box of work: the room above and below each row, and what the sign before its words takes. In dp. */
internal const val IN_WORK = 7f
internal const val BESIDE_SIGN = 24f

/** Whether there's something to say below it. A message that waits for longer or has stopped has a mark beside it, and that one says why. */
internal fun saysHowItStands(says: Says): Boolean = when (says) {
    is Says.Own -> says.own.takingBack != null || says.own.showsWaitStrip || says.own.showsState && (
        says.own.showsWaitSummary || says.own.accountWait != null || says.own.standing.stands == MessageLook.OnItsWay ||
            says.own.standing.stands == MessageLook.Taken && says.own.standing.says != null
        )
    is Says.Person -> says.person.isTakenBack || says.person.stays != null || says.person.showsStands && says.person.stands == Stands.Waiting
    else -> false
}

/** Everything but the words is the same. */
private fun Row.saysTheSameBeside(other: Row): Boolean {
    if (this === other) return true
    if (key != other.key || isStopped != other.isStopped || under != other.under) return false
    val one = says
    val two = other.says
    if (one is Says.Words && two is Says.Words) return one.words.copy(words = two.words.words, flow = two.words.flow) == two.words
    if (one is Says.Aside && two is Says.Aside) return true
    if (one is Says.Thinking && two is Says.Thinking) return one.dropped == two.dropped
    return one == two
}

private fun Block.letters(): Int = when (this) {
    is Block.Paragraph -> text.text.length
    is Block.Heading -> text.text.length
    is Block.Code -> text.text.length
    is Block.List -> items.sumOf { item -> item.blocks.sumOf { it.letters() } }
    is Block.Quote -> blocks.sumOf { it.letters() }
    is Block.Callout -> blocks.sumOf { it.letters() }
    is Block.Table -> rows.sumOf { row -> row.cells.sumOf { it.text.length } }
    else -> 100
}
