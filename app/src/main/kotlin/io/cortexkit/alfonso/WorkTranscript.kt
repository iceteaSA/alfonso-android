package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.ChatPage
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.OpenTranscript
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.chat.Whose
import io.cortexkit.alfonso.bridge.details.Transcript
import io.cortexkit.alfonso.bridge.documents.Opens as LinkOpens
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.features.OpenThread
import io.cortexkit.alfonso.bridge.notes.Document as Notable
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.chat.AroundChat
import io.cortexkit.alfonso.chat.OnChatPage
import io.cortexkit.alfonso.chat.ToChat
import io.cortexkit.alfonso.chat.TranscriptScreen
import io.cortexkit.alfonso.chat.shown
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

/** Opens the read-only transcript of a piece of work over the page it is on. The core shows it on `View.Chat`. */
internal fun openWorkTranscript(navigator: Navigator, computer: ComputerKey, transcript: Transcript, title: String, fonso: FonsoId) {
    navigator.open(Destination.WorkTranscript(OpenTranscript(computer, transcript.harness, transcript.session, title, fonso)))
}

/** The transcript page over whatever page led to it. Back returns there, and the core brings back what lay below. */
@Composable
internal fun AtWorkTranscript(destination: Destination.WorkTranscript, core: Core, navigator: Navigator) {
    val activity = LocalActivity.current ?: return
    val app = activity.application as AlfonsoApplication
    val context = LocalContext.current
    val open = destination.open
    val newest by core.pages.chat.collectAsStateWithLifecycle()
    val facts by core.pages.app.collectAsStateWithLifecycle()
    var isCopied by remember { mutableStateOf(false) }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }

    // Only a page of a work is shown here. The Fonso's chat that core.pages.chat still holds until the core answers is never drawn.
    fun now(): ChatPage? = core.pages.chat.value?.takeIf { it.batch.facts.whose is Whose.Work }
    val shown = newest?.takeIf { it.batch.facts.whose is Whose.Work }?.shown()
    val title = (shown?.facts?.whose as? Whose.Work)?.title ?: open.title

    val paired = facts?.facts?.computers
    val computers = remember(paired) { paired.orEmpty().associate { it.key to it.name } }
    val computerName = computers[open.computer]
    val around = remember(open.fonso, computerName, title) {
        AroundChat(open.fonso, title, FaceOf(null), computerName, 0L, on = open.computer)
    }
    val does: (OnChatPage.Chat) -> Unit = { what ->
        now()?.let { core.command(Kind.OnPage(it.number, PageInput.Chat(what.what))) }
    }
    val goes: (ToChat) -> Unit = { to ->
        when (to) {
            is ToChat.Step -> now()?.let { navigator.openStep(open.fonso, it.number, to.call) }
            is ToChat.File -> now()?.let { navigator.open(Destination.Document(OpenDocument.InChat(it.number, to.file))) }
            is ToChat.Whole -> now()?.let { navigator.open(Destination.Document(OpenDocument.Whole(it.number, to.row, to.all))) }
            is ToChat.Changes -> now()?.chat?.let { chat ->
                navigator.open(Destination.Document(OpenDocument.Linked(LinkIn.Chat(chat), LinkOpens.Document(Source.Artifact(chat.computer, to.artifact), null, null, null))))
            }
            is ToChat.Link -> when (val target = to.target) {
                is Target.Web -> app.linksInTexts.open(target)
                else -> now()?.let { page ->
                    val chatIn = page.chat?.let { chat -> LinkIn.Chat(chat) }
                    when (val opens = page.links[target]) {
                        is LinkOpens.Document -> if (chatIn != null) {
                            val notes = (opens.source as? Source.File)?.let { OpenNotes.On(Notable.File(open.fonso, it.path)) }
                            navigator.open(Destination.Document(OpenDocument.Linked(chatIn, opens), notes))
                        }
                        is LinkOpens.Question -> navigator.open(Destination.Question(QuestionId(opens.question), null))
                        is LinkOpens.Web -> app.linksInTexts.open(Target.Web(opens.address, opens.misled))
                        else -> Unit
                    }
                }
            }
            is ToChat.Web -> app.exchange.follow(context, to.address)
            is ToChat.Fonso -> navigator.showIfThere(core, to.fonso)
            is ToChat.Question -> navigator.open(Destination.Question(to.question, null))
            is ToChat.Approval -> navigator.open(Destination.Approval(open.computer, to.approval))
            is ToChat.Copy -> isCopied = activity.copies(to.text)
            is ToChat.Thread -> navigator.open(Destination.Thread(OpenThread(open.fonso, FonsoId(to.thread.other), open.computer, to.thread.message)))
            // Writing, quoting, calling, the creature panel, the bell and the search don't belong to a transcript.
            else -> Unit
        }
    }
    TranscriptScreen(shown, title, around, app.screens.chats.pictures, does, goes) { navigator.back() }
}
