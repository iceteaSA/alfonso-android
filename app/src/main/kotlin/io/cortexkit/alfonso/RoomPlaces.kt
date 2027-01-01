package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.Goal
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnRoom
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.changes.AgreeToPost
import io.cortexkit.alfonso.bridge.changes.Tap
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.members.Did
import io.cortexkit.alfonso.bridge.rooms.Way
import io.cortexkit.alfonso.bridge.threads.OnThread
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.rooms.Known
import io.cortexkit.alfonso.rooms.MembersSheet
import io.cortexkit.alfonso.rooms.NewRoomSheet
import io.cortexkit.alfonso.rooms.Offered
import io.cortexkit.alfonso.rooms.OnPost
import io.cortexkit.alfonso.rooms.OnRoomPage
import io.cortexkit.alfonso.rooms.RoomScreen
import io.cortexkit.alfonso.rooms.RoomsScreen
import io.cortexkit.alfonso.rooms.ThreadScreen
import io.cortexkit.alfonso.rooms.ToRoom
import io.cortexkit.alfonso.rooms.ToRooms
import io.cortexkit.alfonso.rooms.ToThread
import io.cortexkit.alfonso.rooms.shown
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.TapWords
import io.cortexkit.alfonso.writing.InRoom
import io.cortexkit.alfonso.writing.To
import io.cortexkit.alfonso.writing.ToWriting
import io.cortexkit.alfonso.writing.WithMessageBar
import io.cortexkit.alfonso.writing.Written
import io.cortexkit.alfonso.bridge.members.Page as MembersAt

// Where the pages of rooms/ meet the core, the navigator and the message bar.

@Composable
internal fun OpenRooms(core: Core, navigator: Navigator, open: OpenPages, makes: Boolean) {
    val page by core.pages.rooms.collectAsStateWithLifecycle()
    RoomsScreen(remember(page) { page?.shown() }, { core.does(it) }, rememberOutboxActions(navigator)) { to ->
        when (to) {
            ToRooms.Back -> navigator.back()
            is ToRooms.Room -> navigator.open(Destination.Room(to.room))
            ToRooms.NewRoom -> navigator.turnsInto(Destination.NewRoom)
        }
    }
    if (makes) AtFeature(core, open, newRoom, core.pages.members) { members, send ->
        val made = (members?.page?.its as? MembersAt.Made)?.made
        // The core has closed the form with this. A room that isn't there yet stands in the list as one that is being made.
        if (made != null) LaunchedEffect(made) {
            navigator.turnsInto(Destination.Rooms)
            if (made.isThere) navigator.open(Destination.Room(made.room))
        }
        NewRoomSheet(members?.page, { send(Input.Members(it)) }) { navigator.turnsInto(Destination.Rooms) }
    }
}

@Composable
internal fun OpenRoom(core: Core, navigator: Navigator, open: OpenPages, place: Destination.Room, isTop: Boolean, facts: AppFacts?, home: HomePage?) {
    val room = place.id
    val activity = LocalActivity.current ?: return
    val app = activity.application as AlfonsoApplication
    val view = remember(room) { View.Room(room) }
    val now by core.pages.room.collectAsStateWithLifecycle()
    val page = now?.takeIf { it.view == view }
    var remark by remember { mutableStateOf<Sentence?>(null) }
    val writing = remember(room) { app.screens.writings.of(Field.Room(room)).writing }
    var isCopied by remember { mutableStateOf(false) }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }
    val its = page?.facts
    val reports = sendsReport(core)
    val offered = Offered(answers = true, reports = reports != null)
    val written = Written(
        Field.Room(room), its?.computer, To.ARoom(its?.title, its?.computerName, canPost = its?.canPost != false),
        room = InRoom(its?.names.orEmpty(), its?.offersAll == true, its?.answers),
    )
    fun leads(to: ToRoom) = when (to) {
        ToRoom.Back -> { navigator.back(); Unit }
        is ToRoom.Answer -> writing.answer(to.seq)
        is ToRoom.Copy -> isCopied = activity.copies(to.text)
        is ToRoom.Report -> if (reports != null) app.reports.begins(to.words, reports) else Unit
        is ToRoom.Question -> navigator.open(Destination.Question(to.question, null))
        is ToRoom.Link -> {
            when (val opens = to.opens) {
                is Opens.Web -> app.linksInTexts.open(Target.Web(opens.address, opens.misled))
                is Opens.Question -> navigator.open(Destination.Question(QuestionId(opens.question), null))
                is Opens.Document -> navigator.open(Destination.Document(OpenDocument.Linked(to.from, opens)))
                Opens.Not -> Unit
            }
            Unit
        }
        is ToRoom.Web -> app.linksInTexts.open(to.target)
        is ToRoom.Fonso -> navigator.showIfThere(core, to.fonso)
        is ToRoom.Whole -> navigator.open(Destination.Document(OpenDocument.RoomWhole(room, to.seq, to.block, to.within)))
        is ToRoom.SentWhole -> navigator.open(Destination.Document(OpenDocument.SentWhole(to.command, to.block, to.within)))
    }
    // The posts are drawn anew for another function, and the page has them all.
    val hears = remember(core, room, navigator) {
        { does: OnRoomPage ->
            val seen = core.pages.room.value?.takeIf { it.view == view }?.facts
            when (does) {
                is OnRoomPage.Older -> core.command(Kind.OnRoom(room, OnRoom.Older(does.gap)))
                is OnRoomPage.LooksFor -> {
                    core.command(Kind.OnRoom(room, OnRoom.GoTo(does.seq)))
                    navigator.isAtPost(room)
                }
                OnRoomPage.Moved -> {
                    core.command(Kind.OnRoom(room, OnRoom.Moved))
                    navigator.isAtPost(room)
                }
                is OnRoomPage.Near -> core.command(Kind.OnRoom(room, OnRoom.Near(does.onScreen, does.beside)))
                is OnRoomPage.HasRead -> core.command(Kind.OnRoom(room, OnRoom.Read(does.seq)))
                is OnRoomPage.Agrees -> core.command(Kind.Tap(Tap.AgreeToPost(AgreeToPost(room.text, does.seq))), seen?.computer) { remark = TapWords.end(it, seen?.computerName, null) }
                is OnRoomPage.WithPost -> core.does(does.what) { remark = it }
                is OnRoomPage.Sees -> {
                    val posts = does.posts
                    // The page of another room may have come in already while this one goes.
                    if (posts != null) app.screens.seenPosts = SeenPosts(room, posts) else if (app.screens.seenPosts?.room == room) app.screens.seenPosts = null
                }
                OnRoomPage.HasReadRemark -> remark = null
            }
            Unit
        }
    }
    val goes = remember(core, room, activity, reports) { { to: ToRoom -> leads(to) } }
    val outboxActions = rememberOutboxActions(navigator)
    val post = place.post
    if (post != null && isTop && page != null && open.isTold(place)) {
        val way = remember(room, post) { WayToPost(post) }
        LaunchedEffect(way, page) {
            when (way.next(page.core, page.revision, page.facts.goal)) {
                WayToPost.Next.Ask -> core.command(Kind.OnRoom(room, OnRoom.GoTo(post)))
                WayToPost.Next.Wait -> Unit
                WayToPost.Next.IsThere -> navigator.isAtPost(room)
            }
        }
    }
    AtFeature(core, open, membersOf(room), core.pages.members) { members, send ->
        val changes = remember(send) { { did: Did -> send(Input.Members(did)) } }
        WithMessageBar(
            core, app.screens.writings, app.exchange, written,
            goes = { to -> if (to is ToWriting.Approval) (to.computer ?: its?.computer)?.let { navigator.open(Destination.Approval(it, ApprovalId(to.id))) } },
            troubleActions = rememberCauseActions(navigator),
        ) { covered -> RoomScreen(room, remember(page) { page?.shown() }, known(facts, home), offered, remark, covered, members?.page, hears, changes, goes, looksFor = post, outboxActions = outboxActions) }
        if (isTop) members?.page?.let { MembersSheet(it, changes) }
    }
}

/**
 * The way to the post that an alert has named, which may not have come yet. The core waits for it, but only as long as it shows the room: when another page
 * lies over it, or when the core itself begins anew, it has to be asked once more.
 */
internal class WayToPost(private val post: Long) {
    enum class Next { Ask, Wait, IsThere }

    private var core: Int? = null
    private var asked = 0L
    private var hasHeard = false

    /** What to do with each page of the room that comes. @param goal what it says about the way to a post. */
    fun next(core: Int, revision: Long, goal: Goal?): Next {
        if (this.core != core || hasHeard && goal == null) {
            this.core = core
            asked = revision
            hasHeard = false
            return Next.Ask
        }
        // An earlier page can still say how an earlier way has ended.
        if (revision <= asked || goal?.seq != post) return Next.Wait
        hasHeard = true
        return if (goal.way == Way.Coming) Next.Wait else Next.IsThere
    }
}

/** The person is at the post of an alert or has gone on by themselves, so nobody is led there again when they come back to the room. */
private fun Navigator.isAtPost(room: RoomId) {
    val top = where.value.above.lastOrNull() as? Destination.Room ?: return
    if (top.id == room && top.post != null) turnsInto(Destination.Room(room))
}

/** What two Fonsos have written to each other. */
@Composable
internal fun OpenThreadPage(core: Core, navigator: Navigator, open: OpenPages, place: Destination.Thread, facts: AppFacts?, home: HomePage?) {
    val activity = LocalActivity.current ?: return
    val app = activity.application as AlfonsoApplication
    AtFeature(core, open, threadOf(place), core.pages.threads) { page, send ->
        val does = remember(send) { { what: OnThread -> send(Input.Threads(what)) } }
        ThreadScreen(page?.page, known(facts, home), does) { to ->
            when (to) {
                ToThread.Back -> navigator.back()
                is ToThread.Fonso -> navigator.showIfThere(core, to.fonso)
                is ToThread.Web -> app.linksInTexts.open(to.target)
                is ToThread.Whole -> page?.let { navigator.open(Destination.Document(OpenDocument.ThreadWhole(it.number, to.message, to.block, to.within))) }
            }
        }
    }
}

private fun Core.does(what: OnPost, says: (Sentence?) -> Unit = {}) {
    command(Kind.OnMessage(what.post, what.what)) { says(TapWords.end(it, null, null)) }
}

/** The same object for as long as no computer and no face is another one, although the home page comes anew every few seconds. */
@Composable
private fun known(facts: AppFacts?, home: HomePage?): Known {
    val faces = remember(home?.rows) { home?.rows.orEmpty().associate { it.fonso to it.face.shown() } }
    val computers = remember(facts?.computers) { facts?.computers.orEmpty().associate { it.key to it.name } }
    return remember(faces, computers) { Known(computers::get, faces::get) }
}
