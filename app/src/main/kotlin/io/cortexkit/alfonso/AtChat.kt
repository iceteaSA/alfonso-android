package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.ChatPage
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.OnSearch
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.chat.AdmissionPage
import io.cortexkit.alfonso.bridge.chat.ArrivalOpens
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.features.OpenThread
import io.cortexkit.alfonso.bridge.notes.Document as Notable
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.chat.AdmissionNote
import io.cortexkit.alfonso.chat.AroundChat
import io.cortexkit.alfonso.chat.ChatAtMessage
import io.cortexkit.alfonso.chat.ChatScreen
import io.cortexkit.alfonso.chat.OfferedInChat
import io.cortexkit.alfonso.chat.OnChatPage
import io.cortexkit.alfonso.chat.SearchScreen
import io.cortexkit.alfonso.chat.ToChat
import io.cortexkit.alfonso.chat.shown
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.LocalWindowLayout
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.TapWords
import io.cortexkit.alfonso.writing.To
import io.cortexkit.alfonso.writing.Written

// Where the pages of chat/ meet the core, the navigator and the message bar.

/** Everything about the chat with one Fonso that isn't in its page. The same object for as long as nothing in it is new, because the chat draws itself anew for another one. */
private class OneChat(
    val page: ChatPage?, val around: AroundChat, val offered: OfferedInChat, val remark: Sentence?, val does: (OnChatPage) -> Unit, val goes: (ToChat) -> Unit,
)

@Composable
private fun chatWith(fonso: FonsoId, core: Core, navigator: Navigator): OneChat {
    val activity = LocalActivity.current
    val app = activity?.application as? AlfonsoApplication ?: error("a chat stands outside of the app")
    val places = app.screens.chats
    val newest by core.pages.chat.collectAsStateWithLifecycle()
    val home by core.pages.home.collectAsStateWithLifecycle()
    val facts by core.pages.app.collectAsStateWithLifecycle()
    val calls by core.pages.calls.collectAsStateWithLifecycle()
    val bell by core.pages.bell.collectAsStateWithLifecycle()
    val page = newest?.takeIf { places.isOf(it, fonso) }
    var remark by remember(fonso) { mutableStateOf<Sentence?>(null) }
    var isCopied by remember { mutableStateOf(false) }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }

    val row = home?.rows?.find { it.fonso == fonso }
    val waiting = bell?.facts?.let { it.approvals + it.questions + it.account + it.features } ?: 0
    val face = row?.face?.shown() ?: FaceOf(null)
    val around = AroundChat(fonso, row?.name, face, row?.computer, waiting, places.looksFor, row?.on)
    val canBeCalled = calls?.facts?.canBeCalled?.contains(fonso) == true
    val reports = sendsReport(core)
    val offered = OfferedInChat(calls = canBeCalled, quotes = true, takesBackWaiting = true, reports = reports != null)

    fun now() = core.pages.chat.value?.takeIf { places.isOf(it, fonso) }
    val does: (OnChatPage) -> Unit = remember(core, fonso, places) {
        { what ->
            when (what) {
                is OnChatPage.Chat -> now()?.let { seen ->
                    core.command(Kind.OnPage(seen.number, PageInput.Chat(what.what)))
                }
                is OnChatPage.Message -> now()?.let { seen ->
                    val isTwice = isGivenTwice(seen.rows, what.id, what.what)
                    fun gives(isAgain: Boolean) {
                        core.command(Kind.OnMessage(what.id, what.what)) { end ->
                            if (end == End.Done && isTwice && !isAgain) gives(isAgain = true)
                            else TapWords.end(end, null, core.pages.home.value?.rows?.find { it.fonso == fonso }?.name)?.let { remark = it }
                        }
                    }
                    gives(isAgain = false)
                }
                OnChatPage.HasReadRemark -> remark = null
            }
        }
    }
    val goes: (ToChat) -> Unit = remember(core, fonso, navigator, activity, reports) {
        { to ->
            when (to) {
                ToChat.Bell -> navigator.open(Sheet.Bell)
                ToChat.Search -> now()?.let { navigator.open(Destination.SearchInChat(fonso, it.number)) }
                ToChat.Call -> app.screens.callPlace.begins(fonso)
                ToChat.Models -> {
                    // The panel stands below the chat itself, and this can be a message that was found.
                    navigator.show(Pane.Chat)
                    places.showsModels(fonso)
                    navigator.open(Sheet.Creature)
                }
                is ToChat.Copy -> isCopied = activity.copies(to.text)
                is ToChat.Report -> if (reports != null) app.reports.begins(to.words, reports)
                is ToChat.File -> now()?.let { navigator.open(Destination.Document(OpenDocument.InChat(it.number, to.file))) }
                is ToChat.Whole -> now()?.let { navigator.open(Destination.Document(OpenDocument.Whole(it.number, to.row, to.all))) }
                is ToChat.Changes -> now()?.chat?.let { chat ->
                    navigator.open(Destination.Document(OpenDocument.Linked(LinkIn.Chat(chat), Opens.Document(Source.Artifact(chat.computer, to.artifact), null, null, null))))
                }
                is ToChat.Link -> when (val target = to.target) {
                    is Target.Web -> app.linksInTexts.open(target)
                    else -> now()?.let { follows(target, it, fonso, navigator, app.linksInTexts::open) }
                }
                is ToChat.Web -> app.exchange.follow(activity, to.address)
                is ToChat.Fonso -> navigator.showIfThere(core, to.fonso)
                is ToChat.Question -> navigator.open(Destination.Question(to.question, null))
                is ToChat.Approval -> core.pages.home.value?.rows?.find { it.fonso == fonso }?.on?.let { navigator.open(Destination.Approval(it, to.approval)) }
                is ToChat.Arrival -> (to.opens as? ArrivalOpens.Room)?.let { navigator.open(Destination.Room(RoomId(it.room))) }
                is ToChat.Quote -> {
                    app.screens.writings.of(Field.Fonso(fonso)).writing.quotes(to.text)
                    // A passage can be marked at a message that was found, too, and the field stands below the chat itself.
                    navigator.show(Pane.Chat)
                }
                is ToChat.Thread -> core.pages.home.value?.rows?.find { it.fonso == fonso }?.on?.let {
                    navigator.open(Destination.Thread(OpenThread(fonso, FonsoId(to.thread.other), it, to.thread.message)))
                }
                is ToChat.Step -> now()?.let { navigator.openStep(fonso, it.number, to.call) }
            }
        }
    }
    TakesBackAgain(core, page)
    return OneChat(page, around, offered, remark, does, goes)
}

/**
 * Whether this has to be given to the core a second time once the first is done. A message that its computer has, because it waits there or because another
 * device has sent it, has only stopped after the first time. The words come into the field, or go, with the second.
 */
internal fun isGivenTwice(rows: List<Row>, id: MessageId, what: OnMessage): Boolean = when (what) {
    OnMessage.Edit, OnMessage.Delete -> rows.any { row ->
        when (val says = row.says) {
            is Says.Own -> says.own.id == id && says.own.takeBackFirst
            is Says.Person -> says.person.id == id
            else -> false
        }
    }
    else -> false
}

/** The app had ended after the computer had stopped a waiting message for "Edit", and before its words were put back into the field. So that is done now. */
@Composable
private fun TakesBackAgain(core: Core, page: ChatPage?) {
    val asked = remember { HashSet<String>() }
    LaunchedEffect(page) {
        for (row in page?.rows.orEmpty().takeLast(MESSAGES_AT_END)) {
            val own = (row.says as? Says.Own)?.own ?: continue
            if (own.finishEdit && asked.add(own.id.text)) core.command(Kind.OnMessage(own.id, OnMessage.Edit))
        }
    }
}

/** Messages that haven't arrived stand at the end of a chat. */
private const val MESSAGES_AT_END = 30

private fun follows(target: Target, page: ChatPage, fonso: FonsoId, navigator: Navigator, web: (Target.Web) -> Unit) {
    when (val opens = page.links[target]) {
        is Opens.Document -> {
            val source = opens.source
            // The core says on the page itself when a document takes no notes.
            val notes = (source as? Source.File)?.let { OpenNotes.On(Notable.File(fonso, it.path)) }
            navigator.open(Destination.Document(OpenDocument.Linked(page.chat?.let(LinkIn::Chat) ?: return, opens), notes))
        }
        is Opens.Question -> navigator.open(Destination.Question(QuestionId(opens.question), null))
        is Opens.Web -> web(Target.Web(opens.address, opens.misled))
        Opens.Not, null -> Unit
    }
}

/** The chat beside the board, with its message bar. @param menu the button of the home page's menu. */
internal fun admissionDestination(page: AdmissionPage): Destination = when (page) {
    is AdmissionPage.Folders -> Destination.Folders(ComputerKey(page.computer))
    AdmissionPage.Computers -> Destination.Computers
}

@Composable
internal fun AtChat(fonso: FonsoId, core: Core, navigator: Navigator, open: OpenPages, menu: @Composable () -> Unit) {
    val app = LocalActivity.current?.application as? AlfonsoApplication ?: return
    val chat = chatWith(fonso, core, navigator)
    val home by core.pages.home.collectAsStateWithLifecycle()
    val on = home?.rows?.find { it.fonso == fonso }?.on
    val troubleActions = rememberCauseActions(navigator)
    val outboxActions = rememberOutboxActions(navigator)
    val facts = chat.page?.batch?.facts
    val written = Written(
        Field.Fonso(fonso), on, To.AFonso(chat.around.name, chat.around.face, chat.around.computer), chat = chat.page?.number, stops = facts?.stops, thinks = facts?.thinks == true,
    )
    val onNewest: (Boolean) -> Unit = remember(app, fonso) { { app.screens.readsNewest(fonso, it) } }
    val admission = facts?.admission
    val note: (@Composable () -> Unit)? = if (admission == null && facts?.stillAsleep != true) null else ({
        if (admission != null) AdmissionNote(admission) { target ->
            val current = core.pages.chat.value
            if (current?.number == chat.page?.number && current?.batch?.facts?.admission == admission) navigator.open(admissionDestination(target))
        }
        if (facts?.stillAsleep == true) WakeInChat(chat.around, core, navigator, open)
    })
    val isDesk = LocalWindowLayout.current is WindowLayout.Desk
    val shown = remember(app, fonso, chat.page, isDesk) { app.screens.chats.shown(fonso, chat.page, keepsPrevious = isDesk) }
    val details = if (isDesk) ({ navigator.showDetails(fonso) }) else null
    val reading = remember(app, fonso) { app.screens.chats.reading(fonso) }
    val touches = if (!isDesk) Modifier else Modifier.pointerInput(app, fonso) {
        awaitPointerEventScope {
            while (true) {
                val type = awaitPointerEvent(PointerEventPass.Initial).type
                if (type == PointerEventType.Press || type == PointerEventType.Scroll) app.screens.chatTouch(fonso)
            }
        }
    }
    if (isDesk) DisposableEffect(app, fonso) { onDispose { app.screens.chatFocus(fonso, false) } }
    Box(Modifier.fillMaxSize().then(touches)) {
        WithBarOf(fonso, written, core, navigator, open, note = note, onCursor = { if (isDesk) app.screens.chatFocus(fonso, it) }) { covered ->
            ChatProgramsPlace(fonso, chat.page, core, open, navigator) { programs ->
                ChatScreen(shown, chat.around, chat.offered, chat.remark, covered, app.screens.chats.pictures, chat.does, chat.goes,
                    onNewest = onNewest, onDetails = details, retainedPlace = reading, isLive = chat.page != null, programs = programs,
                    troubleActions = troubleActions, outboxActions = outboxActions, start = menu)
            }
        }
    }
}

/** The search in the chat that is open. */
@Composable
internal fun AtSearch(page: Destination.SearchInChat, core: Core, navigator: Navigator) {
    val app = LocalActivity.current?.application as? AlfonsoApplication ?: return
    val now by core.pages.search.collectAsStateWithLifecycle()
    val home by core.pages.home.collectAsStateWithLifecycle()
    val its = now?.takeIf { app.screens.isSearchOf(page, it) }
    var text by rememberSaveable { mutableStateOf("") }
    var hasCome by rememberSaveable { mutableStateOf(false) }
    if (its != null) hasCome = true
    // It ends with its core or with the chat below it, and no other one can open it again.
    if (hasCome && now == null) LaunchedEffect(Unit) { navigator.back() }
    // Typed before the core had opened it.
    LaunchedEffect(its?.number) { if (its != null && text.isNotEmpty() && its.hits.isEmpty()) core.command(Kind.OnPage(its.number, PageInput.Search(OnSearch.Types(text)))) }
    fun tells(what: OnSearch) = core.pages.search.value?.takeIf { app.screens.isSearchOf(page, it) }?.let { core.command(Kind.OnPage(it.number, PageInput.Search(what))) }
    val row = home?.rows?.find { it.fonso == page.fonso }
    SearchScreen(
        remember(its) { its?.shown() }, row?.name, row?.computer, text,
        does = {
            if (it is OnSearch.Types) text = it.text
            tells(it)
        },
        onGoes = {
            tells(OnSearch.GoTo(it.message))
            app.screens.chats.goesTo(it.message)
            navigator.open(Destination.FoundInChat(page.fonso, it.message))
        },
        onBack = { navigator.back() },
    )
}

/** The chat at a message that was found. */
@Composable
internal fun AtFound(page: Destination.FoundInChat, core: Core, navigator: Navigator, open: OpenPages) {
    val app = LocalActivity.current?.application as? AlfonsoApplication ?: return
    val chat = chatWith(page.fonso, core, navigator)
    val troubleActions = rememberCauseActions(navigator)
    val outboxActions = rememberOutboxActions(navigator)
    ChatProgramsPlace(page.fonso, chat.page, core, open, navigator, at = page) { programs ->
        ChatAtMessage(
            remember(chat.page) { chat.page?.shown() }, chat.around, chat.offered, app.screens.chats.pictures, chat.does, chat.goes, onBack = { navigator.back() },
            onNewest = {
                chat.does(OnChatPage.Chat(OnChat.ToEnd))
                navigator.show(Pane.Chat)
            }, programs = programs, troubleActions = troubleActions, outboxActions = outboxActions,
        )
    }
}
