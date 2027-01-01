package io.cortexkit.alfonso.chat

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.chat.Edge
import io.cortexkit.alfonso.bridge.chat.Facts
import io.cortexkit.alfonso.bridge.chat.Looking
import io.cortexkit.alfonso.bridge.chat.Place
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Shows
import io.cortexkit.alfonso.bridge.chat.Whose
import io.cortexkit.alfonso.bridge.chat.Why
import io.cortexkit.alfonso.bridge.chat.Window
import io.cortexkit.alfonso.ui.AboveField
import io.cortexkit.alfonso.ui.BarButton
import io.cortexkit.alfonso.ui.BarGroup
import io.cortexkit.alfonso.ui.ChatBar
import io.cortexkit.alfonso.ui.DeskChatBar
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.GroupButton
import io.cortexkit.alfonso.ui.LocalLifts
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.TalkPage
import io.cortexkit.alfonso.ui.TalkPlace
import io.cortexkit.alfonso.ui.TalkState
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WithBar
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.rememberIsCovered
import io.cortexkit.alfonso.ui.rememberLifts
import io.cortexkit.alfonso.ui.rememberTalk
import io.cortexkit.alfonso.ui.rememberTalkSlide
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.ChatWords
import io.cortexkit.alfonso.ui.things.OutboxActions
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.computerName
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.written.MarkBar
import io.cortexkit.alfonso.written.OpensWhat
import io.cortexkit.alfonso.written.PeopleOf
import io.cortexkit.alfonso.written.rememberLetters
import io.cortexkit.alfonso.written.rememberWordsInList
import io.cortexkit.alfonso.bridge.documents.Opens as LinkOpens
import io.cortexkit.alfonso.bridge.words.Target
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged

/** No page is wider, see `Page`. */
private val WIDEST = 600.dp

/** For so many milliseconds the message that somebody was looking for has its color, until it's gone. */
internal const val LIT = 2_400

/**
 * The chat of a Fonso. It stands inside of a `WithBar`, whose bar has the message field.
 *
 * **It never moves by itself under somebody who reads,** and nothing of it is measured on the main thread, see [Pieces].
 *
 * @param page null while the core has said nothing about this chat.
 * @param remark what became of something that the person wanted here, when it wasn't done.
 * @param covered how much of the page the bar takes.
 * @param pictures where the small pictures of its messages come from. It has to stay the same object.
 * @param onBack for the chat at a message that was found: the page is only looked at then, and its bar has only the way back to the search. What stands
 *   below it leads to the newest messages.
 * @param start the button at the left of the bar. It isn't there with [onBack].
 * @param onNewest hears whether the newest message is in sight to its end with nothing over it, also when more comes in there. False when the chat goes.
 */
@Composable
fun ChatScreen(
    page: ChatShown?, around: AroundChat, offered: OfferedInChat, remark: Sentence?, covered: Covered?, pictures: ChatPicturesFrom, does: (OnChatPage) -> Unit, goes: (ToChat) -> Unit,
    onBack: (() -> Unit)? = null, onNewest: (Boolean) -> Unit = {}, transcriptTitle: String? = null,
    onDetails: (() -> Unit)? = null, retainedPlace: TalkPlace? = null, isLive: Boolean = true, programs: ChatPrograms? = null,
    troubleActions: TroubleActions? = null, outboxActions: OutboxActions? = null, start: @Composable () -> Unit = {},
) = BoxWithConstraints(Modifier.fillMaxSize()) {
    val density = LocalDensity.current
    val direction = LocalLayoutDirection.current
    val edges = WindowInsets.safeDrawing
    val letters = rememberLetters()
    val widest = if (onDetails == null) WIDEST else 720.dp
    val width = minOf(constraints.maxWidth - edges.getLeft(density, direction) - edges.getRight(density, direction), with(density) { widest.roundToPx() }).coerceAtLeast(1)
    val zone = clock().zone
    val setting = remember(width, density, letters, zone) { Setting(width, density.density, density.fontScale, letters, zone) }
    InWidth(page, around, offered, remark, covered, pictures, does, goes, onBack, onNewest, start, setting, transcriptTitle, widest, onDetails, retainedPlace, isLive,
        programs, troubleActions, outboxActions)
}

/** A work uses the chat's rows, but never opens a message field. */
@Composable
fun TranscriptScreen(
    page: ChatShown?, title: String, around: AroundChat, pictures: ChatPicturesFrom, does: (OnChatPage.Chat) -> Unit, goes: (ToChat) -> Unit, onBack: () -> Unit,
) = ChatScreen(page, around, ReadOnly, null, null, pictures, { if (it is OnChatPage.Chat) does(it) }, goes, onBack = onBack, transcriptTitle = title)

private val ReadOnly = OfferedInChat(calls = false, quotes = false, takesBackWaiting = false)

/**
 * The chat at a message that was found, over the search. Nothing is written here: at its foot stands only the way to the newest messages.
 *
 * @param onNewest the search is over then.
 */
@Composable
fun ChatAtMessage(
    page: ChatShown?, around: AroundChat, offered: OfferedInChat, pictures: ChatPicturesFrom, does: (OnChatPage) -> Unit, goes: (ToChat) -> Unit, onBack: () -> Unit, onNewest: () -> Unit,
    programs: ChatPrograms? = null, troubleActions: TroubleActions? = null, outboxActions: OutboxActions? = null,
) = WithBar({ BarButton(say(R.string.chat_to_newest), onNewest) }) { covered ->
    ChatScreen(page, around, offered, null, covered, pictures, does, goes, onBack, programs = programs, troubleActions = troubleActions, outboxActions = outboxActions)
}

@Composable
private fun InWidth(
    page: ChatShown?, around: AroundChat, offered: OfferedInChat, remark: Sentence?, covered: Covered?, pictures: ChatPicturesFrom, does: (OnChatPage) -> Unit, goes: (ToChat) -> Unit,
    onBack: (() -> Unit)?, onNewest: (Boolean) -> Unit, start: @Composable () -> Unit, setting: Setting, transcriptTitle: String?,
    widest: Dp, onDetails: (() -> Unit)?, retainedPlace: TalkPlace?, isLive: Boolean, programs: ChatPrograms?, troubleActions: TroubleActions?, outboxActions: OutboxActions?,
) {
    val facts = page?.facts
    val work = (facts?.whose as? Whose.Work)?.title ?: transcriptTitle
    val noTranscript = work != null && facts?.shows == Shows.Closed(Why.NotPaired)
    val kept = rememberChat(page.takeUnless { noTranscript }, setting, isWork = work != null, atDesk = around.fonso.takeIf { onDetails != null })
    // The rows of the chat before this one are never shown below another name.
    val list = kept.list?.takeIf { !noTranscript && page != null && it.page.number == page.number }
    val talk = rememberTalk(around.fonso to work, isCalm = true, retainedPlace = retainedPlace)
    val slide = rememberTalkSlide()
    val quote = remember(goes) { MarkBar(quotes = { goes(ToChat.Quote(it)) }) }
    val links = page?.links.orEmpty()
    val faces = remember(page?.faces) { page?.faces.orEmpty().let { faces -> FacesOf { id -> faces[FonsoId(id)]?.shown() } } }
    val texts = rememberWordsInList(
        remember(links) { OpensWhat { it is Target.Web || links[it].let { opens -> opens != null && opens != LinkOpens.Not } } },
        remember(faces) { PeopleOf(faces::face) },
    ) { key ->
        val usual = if (offered.quotes) quote else UsualBar
        val row = if (offered.reports && work == null) list?.rowOfText(key) else null
        if (row != null && isReply(row.says)) MarkBar(usual.quotes, atEnd = listOf(MarkBar.Own(REPORT) { _, _, words -> goes(ToChat.Report(words)) })) else usual
    }
    var lit by remember { mutableStateOf<String?>(null) }
    val last = remember(kept) { arrayOfNulls<ChatList>(1) }
    SideEffect {
        if (list == null || last[0] === list) return@SideEffect
        last[0] = list
        texts.shows { list.texts[it] }
        val goal = kept.goal ?: return@SideEffect
        kept.goal = null
        val at = goal.at as? Place.Row
        val piece = at?.let { list.of(it.key) }
        if (piece == null) talk.goesToNewest() else {
            // A place that somebody was looking for stands a little below the fading edge.
            talk.goesTo(piece.key, if (at.offset == 0L) setting.px(BELOW_EDGE) else at.offset.toInt())
            if (around.looksFor != null) lit = at.key
        }
    }
    if (isLive && page != null && list != null) {
        Tells(talk, list, kept, page.facts, does)
        if (work == null) FollowsOwn(talk, list)
        if (work == null) TellsNewest(talk, list, page.facts, onNewest)
    }
    val approvals = remember(facts?.approvals) { facts?.approvals.orEmpty().toMap() }
    val known = remember(around, offered, pictures, faces, texts, slide, talk, does, goes, programs, approvals, troubleActions, outboxActions) {
        InPieces(around, offered, pictures, faces, texts, slide, talk::keeps, does, goes, programs, approvals, troubleActions, outboxActions)
    }
    // Not inside of the bar, whose letters grow less than those of the page.
    var choosesLevel by rememberSaveable { mutableStateOf(false) }
    if (choosesLevel && !noTranscript) Levels(facts?.level, around.name, does) { choosesLevel = false }
    val shown = facts?.shows
    val why = shown?.why
    val rows = list?.pieces.orEmpty()
    // The computer can explain a missing chat before there is a session to read.
    val explained = facts?.admission != null && work == null && onBack == null && (shown == Shows.Nothing || shown == Shows.NoMessages)
    val instead = if (explained) null else (why as? Why.Restoring)?.text?.let(::own) ?: facts?.let { ChatWords.shows(it.shows, around.name, around.computer, rows.isNotEmpty())?.let { words -> say(words) } }
    val trouble = facts?.trouble?.takeIf { work == null && rows.isEmpty() }
    val atFoot = why == Why.NotBackedUp && rows.isNotEmpty()
    CompositionLocalProvider(LocalLifts provides rememberLifts()) {
        TalkPage(
            work?.let(::own) ?: say(fonsoName(around.name)), onBack ?: {}, say(R.string.page_back), rows, { it.key }, ::sortOf, covered, talk,
            bar = if (onBack != null || work != null) null else ({ TopOf(around, offered, start, { choosesLevel = true }, goes, onDetails) }),
            second = if (work != null && around.computer != null) say(computerName(around.computer)) else null,
            actions = if (work != null && !noTranscript) ({ GroupButton(Sign.Gear, say(R.string.chat_detail), { choosesLevel = true }) }) else null,
            under = { Under(remark, facts, around, hasRows = rows.isNotEmpty(), instead.takeUnless { atFoot }) { does(OnChatPage.HasReadRemark) } },
            empty = {
                if (trouble != null) TroubleLines(trouble, troubleActions)
                else if (instead != null) Empty(instead, if (shown == Shows.NoMessages) Sign.Bubble else Sign.Away)
            },
            hasCome = explained || noTranscript || list != null && (rows.isNotEmpty() || shown != Shows.Nothing),
            over = if (!noTranscript && (onBack == null || work != null) && (talk.isAway || facts?.below == Edge.More)) ({
                RoundButton(Sign.Down, say(R.string.chat_to_newest), { if (facts?.below == Edge.More) does(OnChatPage.Chat(OnChat.ToEnd)) else talk.toNewest() })
            }) else null,
            heightOf = { it.height }, slide = slide, isLow = true, widest = widest, centerEmpty = trouble != null,
        ) { _, piece -> OnePiece(piece, known, isLit = piece.row.key == lit) { lit = null } }
    }
}

private val UsualBar = MarkBar()
private val REPORT = Sentence(R.string.report_open, null, emptyList())

/**
 * Whether these are a Fonso's own words to the person, and so can be reported. That's also so when the person has stopped them halfway. What the person
 * wrote isn't, and neither is what the Fonso thought or wrote to nobody.
 */
internal fun isReply(says: Says): Boolean = says is Says.Words

/** In dp. */
private const val BELOW_EDGE = 28f

/** What has other things in it is made anew and not used again. */
private fun sortOf(piece: Piece): Any = when (piece.what) {
    is What.Text -> piece.what.on.ground
    is What.Whole -> piece.row.says.javaClass
    else -> piece.what.javaClass
}

@Composable
private fun TopOf(around: AroundChat, offered: OfferedInChat, start: @Composable () -> Unit, onLevels: () -> Unit, goes: (ToChat) -> Unit, onDetails: (() -> Unit)?) {
    // The home page holds what is offered for as long as somebody looks at the chat, so the button doesn't go away under a finger.
    val canSearch = LocalOffers.current.has(AppPart.Search, around.on)
    val name = say(fonsoName(around.name))
    val call = say(R.string.call_voice_call_label)
    val calls = if (offered.calls) ({ goes(ToChat.Call) }) else null
    val tools: @Composable () -> Unit = {
        BarGroup {
            if (canSearch) GroupButton(Sign.Search, say(R.string.chat_search), { goes(ToChat.Search) })
            if (onDetails == null) GroupButton(Sign.Bell, say(R.string.bell_title), { goes(ToChat.Bell) }, count = around.waiting)
            GroupButton(if (onDetails == null) Sign.Gear else Sign.Sliders, say(R.string.chat_detail), onLevels)
        }
    }
    if (onDetails == null) ChatBar(start, name, calls, call, tools) else DeskChatBar(name, onDetails, calls, call, tools)
}

/**
 * One line below the bar that doesn't scroll. It says the first of these that is so: something that the person wanted wasn't done; what becomes of the
 * message that they are looking for; why nothing new comes; what may be missing or old.
 */
@Composable
private fun Under(remark: Sentence?, facts: Facts?, around: AroundChat, hasRows: Boolean, instead: Words?, onRead: () -> Unit) {
    if (remark != null) return AboveField(say(remark), say(R.string.command_dismiss), onRead, tone = Tone.Brick)
    if (facts == null) return
    val looking = facts.looking.takeIf { it != Looking.No }?.let(ChatWords::looking)
    val line = looking?.let { say(it) } ?: instead?.takeIf { hasRows } ?: ChatWords.note(facts, around.name, around.computer)?.let { say(it) } ?: return
    Note(line)
}

/**
 * Whoever has just sent something wants to see it, wherever they were reading. What was already waiting when the chat opened moves nothing. While the
 * page shows a stretch from further back, the core leads to the end by itself.
 */
@Composable
private fun FollowsOwn(talk: TalkState, list: ChatList) {
    val own = remember(list) { list.page.rows.mapNotNull { row -> row.key.takeIf { row.says is Says.Own } } }
    val known = remember(talk) { own.toHashSet() }
    LaunchedEffect(talk, own) { if (known.addAll(own)) talk.toNewest() }
}

/** Says to the core what is in sight and what is near, when the page has come to rest and once for each screen that is scrolled. Never in each frame. */
@Composable
private fun Tells(talk: TalkState, list: ChatList, kept: KeptChat, facts: Facts, does: (OnChatPage) -> Unit) {
    val now by rememberUpdatedState(list)
    val hears by rememberUpdatedState(does)
    val goesOn by rememberUpdatedState(facts.below == Edge.More)
    val on = LocalMeasuring.current
    val told = remember(talk) { Told() }
    fun tells() {
        val window = windowOf(talk, now, isAtEnd = talk.isAtNewest && now.isWholeBelow && !goesOn) ?: return
        if (told.isNews(window)) hears(OnChatPage.Chat(OnChat.Sees(window)))
    }
    LaunchedEffect(talk, kept) {
        snapshotFlow { Triple(talk.inSight, talk.isMoving, now) }.collectLatest { (seen, isMoving, list) ->
            if (seen.isEmpty() || seen.last > list.pieces.lastIndex) return@collectLatest
            if (isMoving && told.isNear(list.pieces[seen.first].key, list, seen)) return@collectLatest
            tells()
            val (onScreen, beside) = rowsAround(list, seen)
            if (told.isNews(onScreen, beside)) hears(OnChatPage.Chat(OnChat.Near(onScreen, beside)))
            told.key = list.pieces[seen.first].key
            kept.sees(list, seen, on)
        }
    }
    DisposableEffect(talk) { onDispose { tells() } }
}

/** Says whether somebody reads at the newest message, so that no alert comes for what they see there. */
@Composable
private fun TellsNewest(talk: TalkState, list: ChatList, facts: Facts, tells: (Boolean) -> Unit) {
    val now by rememberUpdatedState(list)
    val goesOn by rememberUpdatedState(facts.below == Edge.More)
    val isCovered = rememberIsCovered()
    // Not the newest function: the last word about one chat has to be about that one, and not about the next.
    LaunchedEffect(talk, tells) {
        snapshotFlow { !isCovered() && !talk.inSight.isEmpty() && talk.isAtNewest && now.isWholeBelow && !goesOn }.distinctUntilChanged().collect { tells(it) }
    }
    DisposableEffect(talk, tells) { onDispose { tells(false) } }
}

private class Told {
    /** The first piece in sight when something was said last. */
    var key: String? = null
    private var window: Window? = null
    private var rows: Pair<List<String>, List<String>>? = null

    /** Less than a screen was scrolled since then. */
    fun isNear(first: String, list: ChatList, seen: IntRange): Boolean {
        val key = key ?: return false
        if (key == first) return true
        val away = seen.last - seen.first + 1
        return (maxOf(0, seen.first - away)..minOf(list.pieces.lastIndex, seen.last)).any { list.pieces[it].key == key }
    }

    fun isNews(now: Window): Boolean {
        val before = window
        // While words come in at the end, the first row goes up line by line, and the core needn't hear of that.
        if (before == now || before != null && before.isAtEnd && now.isAtEnd && before.first == now.first && before.last == now.last) return false
        window = now
        return true
    }

    fun isNews(onScreen: List<String>, beside: List<String>): Boolean {
        val now = onScreen to beside
        if (now == rows) return false
        rows = now
        return true
    }
}

/** What the person sees, in rows of the core and not in pieces. */
internal fun windowOf(talk: TalkState, list: ChatList, isAtEnd: Boolean): Window? {
    val seen = talk.seen { it !in list.between } ?: return null
    val at = list.pieces.indexOfFirst { it.key == seen.first }
    val last = list.pieces.lastOrNull { it.key == seen.last } ?: return null
    if (at < 0) return null
    val row = list.pieces[at].row.key
    var top = seen.top
    var above = at - 1
    // The core knows only the row, so its own upper edge counts, however far above the screen it is.
    while (above >= 0 && list.pieces[above].row.key == row) top -= maxOf(0, list.pieces[above--].height)
    return Window(row, top.toLong(), last.row.key, isAtEnd, talk.isMoved)
}

/** The rows in sight, and those up to a screen away, the nearest first. */
internal fun rowsAround(list: ChatList, seen: IntRange): Pair<List<String>, List<String>> {
    fun row(at: Int) = list.pieces[at].row.key
    val onScreen = seen.mapTo(LinkedHashSet(), ::row)
    val beside = LinkedHashSet<String>()
    for (away in 1..seen.last - seen.first + 1) {
        if (seen.first - away >= 0) beside += row(seen.first - away)
        if (seen.last + away <= list.pieces.lastIndex) beside += row(seen.last + away)
    }
    return onScreen.toList() to (beside - onScreen).toList()
}
