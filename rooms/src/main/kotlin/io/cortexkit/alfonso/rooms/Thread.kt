package io.cortexkit.alfonso.rooms

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.windowInsetsBottomHeight
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.ThreadsPage
import io.cortexkit.alfonso.bridge.threads.Message
import io.cortexkit.alfonso.bridge.threads.OnThread
import io.cortexkit.alfonso.bridge.threads.Phase
import io.cortexkit.alfonso.bridge.threads.Side
import io.cortexkit.alfonso.bridge.threads.ThreadPage
import io.cortexkit.alfonso.bridge.threads.Urgency
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.ui.DayLine
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.FaceButton
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MissingRows
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.SidePost
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TalkPage
import io.cortexkit.alfonso.ui.TalkState
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.WithBar
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberTalk
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.ThreadWords
import io.cortexkit.alfonso.written.OnWords
import io.cortexkit.alfonso.written.OpensWhat
import io.cortexkit.alfonso.written.PeopleOf
import io.cortexkit.alfonso.written.WrittenWords
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.distinctUntilChanged

/** Where a conversation leads. */
sealed interface ToThread {
    data object Back : ToThread
    data class Fonso(val fonso: FonsoId) : ToThread

    /** An address on the web, through the question door. Nothing else is a link here: a path is one of the computer on which it was written, and that needn't be the person's. */
    data class Web(val target: Target.Web) : ToThread

    /** A diagram or a long table or piece of code, to see all of it. @property block the number of its block in the words of this message. */
    data class Whole(val message: String, val block: Long, val within: List<Long>) : ToThread
}

/** A row of the page. */
internal sealed interface ThreadRow {
    val key: String

    data class Said(val message: Message, val side: Side, val isFirst: Boolean, val hasTime: Boolean) : ThreadRow {
        override val key get() = "message ${message.id}"
    }

    /** There are more above. @property isComing false when the person has to ask for them, because reading them by itself has failed. */
    data class Earlier(val isComing: Boolean) : ThreadRow {
        override val key get() = "earlier"
    }

    data object Newer : ThreadRow {
        override val key get() = "newer"
    }
}

/**
 * @param timed the messages that have had their time below them on this page. They keep it when newer ones of the same Fonso come in below, or the words
 *   above would sink by a line while somebody reads them.
 */
internal fun rowsOf(page: ThreadPage, timed: MutableSet<String>): List<ThreadRow> = buildList {
    if (page.moreOlder || page.olderFailed) add(ThreadRow.Earlier(isComing = !page.olderFailed))
    for (group in page.groups) {
        timed += group.messages.last().id
        group.messages.forEachIndexed { at, message -> add(ThreadRow.Said(message, group.side, at == 0, hasTime = message.id in timed)) }
    }
    if (page.moreNewer) add(ThreadRow.Newer)
}

/**
 * What two Fonsos have written to each other. Nobody can write here: the person talks to each of them in its own chat.
 *
 * @param page null while the core has said nothing.
 */
@Composable
fun ThreadScreen(page: ThreadsPage?, known: Known, does: (OnThread) -> Unit, goes: (ToThread) -> Unit) {
    val talk = rememberTalk(page?.open)
    val thread = page?.thread
    val timed = remember(page?.open) { HashSet<String>() }
    val rows = remember(thread, timed) { thread?.let { rowsOf(it, timed) }.orEmpty() }
    if (thread != null) Near(talk, rows, thread, does)
    // Only the line around the message that was tapped ends by itself. It isn't there again when somebody scrolls back.
    val anchor = thread?.anchor
    var wasMarked by rememberSaveable(page?.open?.message) { mutableStateOf(false) }
    if (anchor != null && !wasMarked) LaunchedEffect(anchor) {
        delay(MARKED_FOR)
        wasMarked = true
    }
    val faces = remember(page?.otherFace, page?.open, known) { mapOf(Side.Chat to page?.open?.fonso?.let(known.face), Side.Other to page?.otherFace?.shown()) }
    val people = remember(known) { PeopleOf { known.face(FonsoId(it)) } }
    val clock = clock()
    // What stands here can come from the computer of the other Fonso, when that of the open message doesn't have the conversation. The page doesn't say
    // which computer that is, so none is named then.
    val computer = page?.takeUnless { it.fromAlternate }?.let { known.computers(it.open.computer) }
    // There's no field, and the page still has to end above Android's own bar.
    WithBar({ Spacer(Modifier.windowInsetsBottomHeight(WindowInsets.navigationBars)) }) { covered ->
        TalkPage(
            page?.let { say(ThreadWords.title(it)) }, { goes(ToThread.Back) }, say(R.string.page_back), rows, { it.key }, { it::class }, covered, talk,
            second = page?.let { say(R.string.thread_second) }, opensAt = anchor?.let { "message $it" }, showsBelow = 220.dp, isWhole = thread?.moreNewer != true,
            actions = page?.let { { FaceButton(faces[Side.Other]!!, say(ThreadWords.open(it)), { goes(ToThread.Fonso(it.open.other)) }) } },
            under = thread?.takeIf { rows.isNotEmpty() }?.let { its -> ThreadWords.trouble(its, computer)?.let { { Trouble(say(it), its.phase, does) } } },
            empty = {
                val trouble = thread?.let { ThreadWords.trouble(it, computer) }
                if (trouble == null) Empty(say(R.string.thread_empty), Sign.Bubble)
                else Empty(say(trouble), if (thread?.phase == Phase.Refused) Sign.Lock else Sign.Away, button = if (thread?.phase == Phase.Refused) null else ({ Again(does) }))
            },
            hasCome = rows.isNotEmpty() || thread != null && thread.phase != Phase.Loading,
            over = if (talk.isAway && thread?.moreNewer != true) ({ RoundButton(Sign.Down, say(R.string.room_to_newest), talk::toNewest) }) else null,
        ) { at, row ->
            Column {
                when (row) {
                    is ThreadRow.Earlier -> MissingRows(say(if (row.isComing) R.string.thread_earlier_coming else R.string.thread_earlier), row.isComing) { does(OnThread.RetryOlder) }
                    ThreadRow.Newer -> MissingRows(say(R.string.thread_newer_coming), isComing = true) {}
                    is ThreadRow.Said -> {
                        val before = (rows.getOrNull(at - 1) as? ThreadRow.Said)?.message?.sentAt
                        val begins = before == null || !clock.isToday(before, row.message.sentAt)
                        if (begins) timed { now -> clock.dayName(row.message.sentAt, now) }?.let { DayLine(it) }
                        val time = if (row.hasTime) own(clock.time(row.message.sentAt)) else null
                        val name = page?.let { say(ThreadWords.name(it, row.side)) }
                        SidePost(
                            isAtEnd = row.side == Side.Chat, faces[row.side]?.color, row.isFirst || begins,
                            over = row.message.urgency?.let { { Paragraph(say(ThreadWords.urgency(it)), Letters.Meta, if (it == Urgency.High) Tone.Amber else Tone.Soft) } },
                            // Only the side says whose it is, and whoever hears the page gets the name with the time.
                            below = if (time == null || name == null) null else ({ Box(Modifier.semantics(mergeDescendants = true) {}.saidAs(name, null)) { Paragraph(time, Letters.Meta, Tone.Faint) } }),
                            isMarked = !wasMarked && row.message.id == anchor,
                        ) {
                            WrittenWords(row.message.words, opens = OpensWhat.WebOnly, people = people, isNarrow = true) { what ->
                                when (what) {
                                    is OnWords.Opens -> (what.target as? Target.Web)?.let { goes(ToThread.Web(it)) }
                                    is OnWords.Fonso -> goes(ToThread.Fonso(FonsoId(what.id)))
                                    is OnWords.ShowsAll -> goes(ToThread.Whole(row.message.id, what.block, what.within))
                                    is OnWords.Diagram -> goes(ToThread.Whole(row.message.id, what.block, what.within))
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/** So long the message that was tapped has its line, and a moment more in which that fades. */
private const val MARKED_FOR = 2_500L

/** The last reading hasn't worked, and what was read before is still there. */
@Composable
private fun Trouble(words: Words, phase: Phase, does: (OnThread) -> Unit) = Wash(null) {
    Paragraph(words, tone = Tone.Ink)
    if (phase != Phase.Refused) Again(does)
}

@Composable
private fun Again(does: (OnThread) -> Unit) = SmallButton(say(R.string.try_again), { does(OnThread.Retry) })

/** Says when the person comes near to one of the two ends, and when the last message comes into sight or leaves it. What is read then is the core's. */
@Composable
private fun Near(talk: TalkState, rows: List<ThreadRow>, page: ThreadPage, does: (OnThread) -> Unit) {
    val now by rememberUpdatedState(rows to page)
    val hears by rememberUpdatedState(does)
    LaunchedEffect(talk) {
        // Each end once for as long as the same message is the outermost one there.
        val said = HashSet<Pair<OnThread, String?>>()
        snapshotFlow { talk.inSight to now }.collect { (seen, both) ->
            val (rows, page) = both
            if (seen.isEmpty() || page.reading != null) return@collect
            val messages = rows.filterIsInstance<ThreadRow.Said>()
            if (page.moreOlder && !page.olderFailed && seen.first <= NEAR && said.add(OnThread.Older to messages.firstOrNull()?.key)) hears(OnThread.Older)
            if (page.moreNewer && page.phase == Phase.Read && seen.last >= rows.lastIndex - NEAR && said.add(OnThread.Newer to messages.lastOrNull()?.key)) hears(OnThread.Newer)
        }
    }
    LaunchedEffect(talk) {
        snapshotFlow { talk.inSight.let { seen -> !seen.isEmpty() && now.first.indexOfLast { it is ThreadRow.Said } in seen } }.distinctUntilChanged().collect { hears(OnThread.AtEnd(it)) }
    }
}

private const val NEAR = 8
