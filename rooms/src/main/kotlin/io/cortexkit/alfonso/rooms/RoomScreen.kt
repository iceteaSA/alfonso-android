package io.cortexkit.alfonso.rooms

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Goal
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.RoomPageRow
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.members.Act
import io.cortexkit.alfonso.bridge.members.Did
import io.cortexkit.alfonso.bridge.members.Look
import io.cortexkit.alfonso.bridge.members.Repair
import io.cortexkit.alfonso.bridge.rooms.RowKey
import io.cortexkit.alfonso.bridge.rooms.Shown
import io.cortexkit.alfonso.bridge.rooms.Way
import io.cortexkit.alfonso.ui.AboveField
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MissingRows
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.TalkPage
import io.cortexkit.alfonso.ui.TalkState
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.rememberIsCovered
import io.cortexkit.alfonso.ui.rememberTalk
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.MemberWords
import io.cortexkit.alfonso.words.PostWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.RoomWords
import io.cortexkit.alfonso.words.Sentence
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.first

/**
 * One room with its posts. It stands inside of a `WithBar`, whose bar has the field.
 *
 * @param page null while the core has said nothing about this room.
 * @param remark what became of something that the person wanted here, when it wasn't done.
 * @param covered how much of the page the bar takes.
 * @param members what can be done with the room, for its repair and for the way to its members. Null while the core has said nothing about it.
 * @param changes what the person wants of that.
 * @param looksFor the number of the post that an alert has named, until the page is there. It may not have come yet.
 */
@Composable
fun RoomScreen(
    room: RoomId, page: RoomShown?, known: Known, offered: Offered, remark: Sentence?, covered: Covered, members: MembersPage?, does: (OnRoomPage) -> Unit,
    changes: (Did) -> Unit, goes: (ToRoom) -> Unit, looksFor: Long? = null,
) {
    val talk = rememberTalk(room.text)
    val rows = page?.rows.orEmpty()
    val clock = clock()
    val words = remember(known, clock) { PostWords(known.computers, { null }, known.isOffline, clock) }
    val facts = page?.facts
    val why = timed { now -> facts?.let { RoomWords.above(it, now, rows.isNotEmpty()) } }
    val moved = rememberMoved(talk, facts?.goal, does)
    if (page != null) {
        ComesNear(talk, page, does)
        TellsNear(talk, page, does)
        GoesTo(talk, page.facts, moved)
        FollowsOwn(talk, page, moved)
        TellsSeen(talk, page, does)
    }
    val awaited = facts?.let { awaited(it, rows, looksFor) }
    val foot = footOf(talk, rows, isAwaited = awaited != null)
    // One more row than the core has, for the wheel at the foot. The others keep their places.
    val shown = remember(rows, foot) { if (foot == null) rows else rows + foot }
    val about = members?.ofRoom
    var asksToRepair by remember(room) { mutableStateOf(false) }
    // Only the core knows what was read. This keeps it from hearing the same again whenever the page comes to rest.
    val read = remember(room) { longArrayOf(-1) }
    TalkPage(
        facts?.let { say(RoomWords.title(it.title)) }, { goes(ToRoom.Back) }, say(R.string.page_back), shown, ::keyOf, { sortOf(it) }, covered, talk, opensAt(rows),
        actions = if (about != null && page != null) ({ RoundButton(Sign.People, say(R.string.room_members), { changes(Did.Look(Look.Members)) }) }) else null,
        under = {
            Column {
                Under(remark, facts, why?.takeIf { rows.isNotEmpty() && facts?.fault == null }, isWrong = facts?.trouble != null, looks = awaited == null) { does(OnRoomPage.HasReadRemark) }
                Repairs(facts, about?.repair, members?.let { its -> about?.let(its::computerOf) }) { asksToRepair = true }
            }
        },
        empty = {
            if (facts?.isEmpty == true) RoomWords.noRows(facts).let { Empty(say(it.title), Sign.Room, it.text?.let { words -> say(words) }) }
            else if (why != null && facts?.fault == null) Empty(why, Sign.Away)
        },
        // Until a reading has said that there's nothing, it's still being read, unless something stands in its way.
        hasCome = shown.isNotEmpty() || facts?.isEmpty == true || why != null,
        over = if (talk.isAway) ({ RoundButton(Sign.Down, say(R.string.room_to_newest), { moved.says(); talk.toNewest() }) }) else null,
        onRest = { seen ->
            val newest = seen.maxOfOrNull { (it as? RoomPageRow.There)?.row?.seq ?: -1 } ?: -1
            if (newest > read[0]) {
                read[0] = newest
                does(OnRoomPage.HasRead(newest))
            }
        },
    ) { at, row ->
        if (row !is RoomPageRow) {
            // The words stand there for whoever can't see that the wheel turns.
            if (row == Foot.Wheel) MissingRows(say(R.string.room_looking), isComing = true) {} else Spacer(Modifier.height(FOOT))
            return@TalkPage
        }
        val before = rows.getOrNull(at - 1)
        OneRow(
            row, begins = beginsDay(rows, at) { one, other -> clock.isToday(one, other) }, isBelowOwn = before.isOwn(),
            canPost = facts?.canPost == true, offered.answers, page?.links?.get(row.key), known, words, does, goes,
        )
    }
    if (asksToRepair && about?.repair?.act == Act.Offered) AsksFirst(
        MemberWords.repair(members?.computerOf(about)), Sentence(R.string.member_repair, null, emptyList()), ButtonLook.Dark, { asksToRepair = false },
    ) { changes(Did.Repair) }
}

/** That the room has come apart from its copies on other computers, with the way out of it, and how that goes. */
@Composable
private fun Repairs(facts: RoomPageFacts?, repair: Repair?, computer: ComputerName?, onRepair: () -> Unit) {
    val ended = repair?.ended?.let { say(MemberWords.repaired(it, computer)) }
    when {
        repair?.isRebuilding == true -> Wash(null, Sign.Warning) { Paragraph(say(MemberWords.repairing(computer)), Letters.RowName) }
        facts?.fault != null -> Wash(null, Sign.Warning) {
            Paragraph(say(R.string.room_stopped_syncing), Letters.RowName)
            if (ended != null) Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { Paragraph(ended, Letters.Small) }
            if (repair != null && repair.act != Act.No) SmallButton(say(R.string.member_repair), onRepair, if (repair.act == Act.UnderWay) Press.UnderWay else Press.Yes, ButtonLook.Dark)
        }
        ended != null -> Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { Note(ended) }
    }
}

/** Says which posts are in sight, so that no alert comes for one of them. */
@Composable
private fun TellsSeen(talk: TalkState, page: RoomShown, does: (OnRoomPage) -> Unit) {
    val now by rememberUpdatedState(page)
    val hears by rememberUpdatedState(does)
    val isCovered = rememberIsCovered()
    LaunchedEffect(talk) {
        snapshotFlow {
            val seen = if (isCovered()) IntRange.EMPTY else talk.inSight
            val posts = seen.mapNotNull { (now.rows.getOrNull(it) as? RoomPageRow.There)?.row?.seq }
            if (posts.isEmpty()) null else posts.min()..posts.max()
        }.distinctUntilChanged().collect { hears(OnRoomPage.Sees(it)) }
    }
    DisposableEffect(talk) { onDispose { hears(OnRoomPage.Sees(null)) } }
}

/** Where a room opens: at its newest post, as on the iPhone, with "New" where it is. To open it at "New" instead, this gives the key of that row. */
@Suppress("UNUSED_PARAMETER")
private fun opensAt(rows: List<RoomPageRow>): String? = null

/**
 * One line below the bar that doesn't scroll. It says the first of these that is so: something that the person wanted wasn't done; the post that they
 * tapped is still being fetched; no new posts come, and why; the room hasn't begun or is over.
 *
 * @param looks false when the foot of the room says already that a post is still to come.
 */
@Composable
private fun Under(remark: Sentence?, facts: RoomPageFacts?, why: Words?, isWrong: Boolean, looks: Boolean, onRead: () -> Unit) {
    val looking = facts?.goal?.way?.takeIf { looks && it == Way.Coming }?.let(RoomWords::way)
    val line = why ?: facts?.let(RoomWords::stands)?.let { say(it) }
    when {
        remark != null -> AboveField(say(remark), say(R.string.command_dismiss), onRead, tone = Tone.Brick)
        looking != null -> Note(say(looking))
        line != null -> Box(Modifier.padding(horizontal = 24.dp).padding(bottom = 8.dp)) { Paragraph(line, Letters.Small, if (isWrong) Tone.Brick else Tone.Soft) }
    }
}

/** Asks the core for missing posts when the person comes near to them. The core decides whether it reads them, and when it tries again. */
@Composable
private fun ComesNear(talk: TalkState, page: RoomShown, does: (OnRoomPage) -> Unit) {
    val now by rememberUpdatedState(page)
    val hears by rememberUpdatedState(does)
    LaunchedEffect(talk) {
        // Each gap once for as long as the post below it is the same. The person can still tap it.
        val said = HashSet<Pair<Long, RowKey?>>()
        snapshotFlow { talk.inSight to now }.collect { (seen, page) ->
            if (seen.isEmpty()) return@collect
            for (at in maxOf(0, seen.first - NEAR)..minOf(page.rows.lastIndex, seen.last + NEAR)) {
                val row = page.rows[at] as? RoomPageRow.There ?: continue
                val gap = row.row.key as? RowKey.Gap ?: continue
                val isComing = (row.row.what as? Shown.Gap)?.isComing == true
                if (!isComing && said.add(gap.after to page.rows.getOrNull(at + 1)?.key)) hears(OnRoomPage.Older(gap.after))
            }
        }
    }
}

/** So many rows before the missing ones they are asked for. That's about two screens, so most people never see that something was missing. */
private const val NEAR = 12

/**
 * Says to the core which posts are on the screen and which ones are up to a screen away, so that it asks whether the files are there that these name. As in
 * a chat, that's when the page has come to rest and once for each screen that is scrolled, and only when they are others than before.
 */
@Composable
private fun TellsNear(talk: TalkState, page: RoomShown, does: (OnRoomPage) -> Unit) {
    val now by rememberUpdatedState(page)
    val hears by rememberUpdatedState(does)
    // Another core has heard nothing yet.
    LaunchedEffect(talk, page.core) {
        var said: OnRoomPage.Near? = null
        var first: RowKey? = null
        var hadLinks = false
        snapshotFlow { Triple(talk.inSight, talk.isMoving, now) }.collect { (seen, isMoving, page) ->
            // The core has begun the room anew, for example after another page was shown. It has forgotten what was near then.
            if (hadLinks && page.links.isEmpty()) said = null
            hadLinks = page.links.isNotEmpty()
            if (seen.isEmpty() || seen.first > page.rows.lastIndex) return@collect
            val away = seen.last - seen.first + 1
            val wasNear = (maxOf(0, seen.first - away)..minOf(page.rows.lastIndex, seen.last)).any { page.rows[it].key == first }
            if (isMoving && said != null && wasNear) return@collect
            val near = near(page.rows, seen)
            first = page.rows[seen.first].key
            if (near != said) {
                said = near
                hears(near)
            }
        }
    }
}

/** The posts in sight, and those up to a screen away, the nearest first. Only a post can have links. */
internal fun near(rows: List<RoomPageRow>, seen: IntRange): OnRoomPage.Near {
    fun post(at: Int) = (rows.getOrNull(at) as? RoomPageRow.There)?.takeIf { it.row.what is Shown.Post }?.key
    val beside = (1..seen.last - seen.first + 1).flatMap { away -> listOfNotNull(post(seen.last + away), post(seen.first - away)) }
    return OnRoomPage.Near(seen.mapNotNull(::post), beside)
}

/** Tells the core that the person goes on by themselves. */
@Stable
private class Moved {
    private var goal: Goal? = null
    private var does: (OnRoomPage) -> Unit = {}

    /** The goal for which it was said last. Null before the first time, and empty when that goal is over or there was none. */
    private var said: String? = null

    fun hears(goal: Goal?, does: (OnRoomPage) -> Unit) {
        this.goal = goal
        this.does = does
        // The next one can have the same number, when the room was opened anew.
        if (goal == null && said != null) said = ""
    }

    /** Once, and then again only after they were led to another post. The core lets go of its goal with this, and that's no reason to say it once more. */
    fun says() {
        val now = goal?.let(::markOf)
        if (said != null && (now == null || now == said)) return
        said = now.orEmpty()
        does(OnRoomPage.Moved)
    }

    /** It can have been found while the word was on its way to the core. */
    fun isOver(goal: Goal) = said == markOf(goal)
}

@Composable
private fun rememberMoved(talk: TalkState, goal: Goal?, does: (OnRoomPage) -> Unit): Moved {
    val moved = remember(talk) { Moved() }
    SideEffect { moved.hears(goal, does) }
    LaunchedEffect(talk) { snapshotFlow { talk.moves }.drop(1).collect { moved.says() } }
    return moved
}

/** Each opening of a room counts its goals anew, so the number alone would name two of them. */
private fun markOf(goal: Goal) = "${goal.number} ${goal.seq}"

/** The number of a post that is still to come below the newest one, or null when none is awaited there. An older one is looked for above. */
private fun awaited(facts: RoomPageFacts, rows: List<RoomPageRow>, looksFor: Long?): Long? {
    // As long as nothing of the room was read, the whole page has a wheel.
    if (rows.isEmpty() && !facts.isEmpty) return null
    // Only the person's own posts that haven't arrived stand below it.
    val newest = rows.asReversed().firstNotNullOfOrNull { (it as? RoomPageRow.There)?.row?.seq } ?: -1
    return (facts.goal?.takeIf { it.way == Way.Coming }?.seq ?: looksFor)?.takeIf { it > newest }
}

/** What stands below the newest row. */
private enum class Foot { Wheel, Room }

/** As high as the wheel with its words, see [MissingRows]. */
private val FOOT = 48.dp

/**
 * The foot of a room in which a post is awaited. When it isn't awaited any more because the person has gone on, the place of the wheel stays empty until it's
 * out of sight or something comes below the last row. Otherwise the page would sink under the finger.
 */
@Composable
private fun footOf(talk: TalkState, rows: List<RoomPageRow>, isAwaited: Boolean): Foot? {
    var below by remember(talk) { mutableStateOf<String?>(null) }
    val last = rows.lastOrNull()?.key?.let(::textOf).orEmpty()
    if (isAwaited) {
        SideEffect { below = last }
        return Foot.Wheel
    }
    if (below != last) return null
    val count by rememberUpdatedState(rows.size)
    LaunchedEffect(talk) {
        snapshotFlow { talk.inSight.let { !it.isEmpty() && it.last < count } }.first { it }
        below = null
    }
    return Foot.Room
}

/** After a tap on what a post answers, or on an alert: goes there once for each tap, as soon as the core has found it. */
@Composable
private fun GoesTo(talk: TalkState, facts: RoomPageFacts, moved: Moved) {
    val goal = facts.goal
    val way = goal?.way
    // One that has been found when the page opens was reached before.
    var last by rememberSaveable { mutableStateOf(goal?.takeIf { it.way != Way.Coming }?.let(::markOf)) }
    var isGone by remember { mutableStateOf(false) }
    // The room was opened anew, and its goals are counted from the beginning.
    if (goal == null) SideEffect { last = null }
    if (goal != null && markOf(goal) != last && way != Way.Coming) LaunchedEffect(goal) {
        last = markOf(goal)
        if (moved.isOver(goal)) return@LaunchedEffect
        if (way is Way.Here) talk.goTo(textOf(way.row)) else isGone = true
    }
    if (isGone) RoomWords.way(Way.Gone)?.let { Said(say(it)) { isGone = false } }
}

/** Whoever has just posted something wants to see it, wherever they were reading, and doesn't want to be taken away from it a moment later. */
@Composable
private fun FollowsOwn(talk: TalkState, page: RoomShown, moved: Moved) {
    val waiting = page.rows.takeLastWhile { it is RoomPageRow.Waits }.map { it.key }
    val known = remember(talk) { waiting.toHashSet() }
    LaunchedEffect(talk, waiting) {
        if (!known.addAll(waiting)) return@LaunchedEffect
        moved.says()
        talk.toNewest()
    }
}

/** The key of a row as a text, because Android has to be able to save it. */
internal fun textOf(key: RowKey): String = when (key) {
    is RowKey.Event -> "event ${key.seq}"
    is RowKey.Sent -> "sent ${key.command}"
    is RowKey.Gap -> "gap ${key.after}"
    RowKey.New -> "new"
}

private fun keyOf(row: Any): String = if (row is RoomPageRow) textOf(row.key) else "foot"

private fun sortOf(row: Any): Any = if (row is RoomPageRow) sortOf(row) else 6

private fun sortOf(row: RoomPageRow): Int = when (row) {
    is RoomPageRow.Waits -> 1
    is RoomPageRow.There -> when (row.row.what) {
        is Shown.Post -> 0
        is Shown.Unreadable -> 2
        is Shown.Happened -> 3
        is Shown.Gap -> 4
        Shown.New -> 5
    }
}

/**
 * The moment whose day begins with this row, or null when the row above is of the same day. Below a gap nobody knows what stands above, so the day is
 * named again.
 */
internal fun beginsDay(rows: List<RoomPageRow>, at: Int, isSameDay: (Long, Long) -> Boolean): Long? {
    val now = rows[at].moment() ?: return null
    var before = at - 1
    while (before >= 0) {
        val row = rows[before]
        val moment = row.moment()
        if (moment != null) return now.takeUnless { isSameDay(moment, now) }
        if ((row as? RoomPageRow.There)?.row?.what is Shown.Gap) return now
        before--
    }
    return now
}

private fun RoomPageRow.moment(): Long? = when (this) {
    is RoomPageRow.There -> row.at
    is RoomPageRow.Waits -> post.written
}
