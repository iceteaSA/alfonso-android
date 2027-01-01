package io.cortexkit.alfonso

import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.StepPage
import io.cortexkit.alfonso.bridge.chat.Goal
import io.cortexkit.alfonso.bridge.chat.StepPage as DrawnPage
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.documents.Opens as LinkOpens
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.features.OpenThread
import io.cortexkit.alfonso.bridge.shells.Copied
import io.cortexkit.alfonso.calls.ConversationScreen
import io.cortexkit.alfonso.calls.ToConversation
import io.cortexkit.alfonso.exchange.GivingOut
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.step.AroundStep
import io.cortexkit.alfonso.step.StepPictures
import io.cortexkit.alfonso.step.StepScreen
import io.cortexkit.alfonso.step.ToStep
import io.cortexkit.alfonso.step.shown
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Named
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.WholePageOver
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.words.DocumentWords
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.fonsoName
import java.io.File

/** Opens one step of the work in the chat that is open, by the name that its row has. The chat's page gives its own number. */
internal fun Navigator.openStep(fonso: FonsoId, chat: Long, call: String) = open(Destination.Step(fonso, chat, call))

/** The sheet of a step over its chat. While a document that was opened from it lies over both, it waits, and it's found again at the same place. */
@Composable
internal fun AboveStep(where: Where, core: Core, navigator: Navigator, home: HomePage?) {
    val waits = rememberSaveableStateHolder()
    val open = where.above.lastOrNull { it is Destination.Step }
    val step = where.above.lastOrNull() as? Destination.Step
    // No step is open any more, so the next one doesn't begin where this one was scrolled to.
    if (open == null) LaunchedEffect(Unit) { waits.removeState(STEP) }
    if (step != null && where.sheet == null) waits.SaveableStateProvider(STEP) { AtStep(step, core, navigator, home) }
}

private const val STEP = "step"

@Composable
private fun AtStep(place: Destination.Step, core: Core, navigator: Navigator, home: HomePage?) {
    val context = LocalContext.current
    val application = context.applicationContext as AlfonsoApplication
    val newest by core.pages.step.collectAsStateWithLifecycle()
    val page = newest?.takeIf { application.screens.isStepOf(place, it) }
    var hasCome by rememberSaveable { mutableStateOf(false) }
    if (page != null) hasCome = true
    // A new core can't open the page of the one before again, so the sheet closes and the chat below is shown.
    if (hasCome && newest == null) LaunchedEffect(Unit) { navigator.back() }

    var said by remember { mutableStateOf<Sentence?>(null) }
    var tooLarge by remember { mutableStateOf<Pair<Long, Long>?>(null) }
    var asked by remember { mutableStateOf<OnStep?>(null) }
    val row = home?.rows?.find { it.fonso == place.fonso }

    fun now(): StepPage? = core.pages.step.value?.takeIf { application.screens.isStepOf(place, it) }
    val does: (OnStep) -> Unit = remember(core, place) {
        { what ->
            // The core has the whole text, and what it gives would go to the clipboard or to another app.
            val leaves = what is OnStep.Copy || what is OnStep.Share
            if (!leaves || WaysOut.leads()) now()?.let {
                if (leaves) asked = what
                core.command(Kind.OnPage(it.number, PageInput.Step(what)))
            }
        }
    }
    LaunchedEffect(core, place) {
        var last: StepPage? = null
        core.pages.step.collect { new ->
            if (new != null && application.screens.isStepOf(place, new)) {
                when (val copied = new.copiedSince(last)) {
                    is Copied.Text -> said = if (application.exchange.copy(copied.text)) DocumentWords.copied(copied) else DocumentWords.notCopied(copied.text.length.toLong())
                    is Copied.TooLarge -> (asked as? OnStep.Copy)?.let { tooLarge = it.number to copied.bytes }
                    null -> Unit
                }
                val file = new.news.file
                if (asked is OnStep.Share && file is CopyIs.There && file != last?.news?.file) {
                    asked = null
                    application.exchange.givingOut.share(File(file.path), null) { result ->
                        when (result) {
                            is GivingOut.Result.Opens -> application.startActivity(result.page.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
                            is GivingOut.Result.Not -> said = DocumentWords.notHanded()
                        }
                    }
                }
            }
            last = new
        }
    }

    fun destinationOf(what: Opens): Destination? = when (what) {
        is Opens.Question -> Destination.Question(QuestionId(what.id), null)
        is Opens.Artifact -> {
            val chat = core.pages.chat.value?.chat
            val computer = chat?.computer ?: row?.on
            computer?.let { Destination.Document(OpenDocument.Linked(chat?.let(LinkIn::Chat) ?: LinkIn.Elsewhere, LinkOpens.Document(Source.Artifact(it, what.id), null, null, null))) }
        }
        is Opens.Fonso -> (core.pages.chat.value?.chat?.computer ?: row?.on)?.let { Destination.Thread(OpenThread(place.fonso, FonsoId(what.id), it, null)) }
        // It belongs to the page of this one step, whose number the core has given.
        is Opens.File -> now()?.let { Destination.Document(OpenDocument.InCall(it.number, what)) }
        // Not a page of its own: it's behind the Fonso, below.
        is Opens.Shell -> null
        // Opened on the Fonso's details as a card, rather than as a page of its own.
        is Opens.Work -> null
    }

    fun canOpen(what: Opens) = what is Opens.File || what is Opens.Shell || what is Opens.Work || destinationOf(what) != null

    /** A document only covers the step. Every other page ends the chat for the core, and the step with it, so that one closes first. */
    fun opens(what: Destination) {
        if (what !is Destination.Document) navigator.back()
        navigator.open(what)
    }

    fun opens(what: Opens) {
        if (what is Opens.Shell) {
            application.screens.chats.showsCommand(place.fonso, what.id)
            navigator.show(Pane.Details)
        } else if (what is Opens.Work) {
            application.screens.open.showsWork(place.fonso, what.id)
            navigator.showDetails(place.fonso)
        } else {
            destinationOf(what)?.let(::opens)
        }
    }

    val drawn = page?.news?.step?.page
    if (drawn is DrawnPage.VoiceCall) {
        val with = row?.named() ?: Named.Fonso(fonsoName(row?.name), FaceOf(null))
        WholePageOver {
            BackHandler { navigator.back() }
            ConversationScreen(drawn.conversation, with) { to ->
                navigator.back()
                if (to is ToConversation.Message) core.pages.chat.value?.let { core.command(Kind.OnPage(it.number, PageInput.Chat(OnChat.LookFor(Goal.Message(to.message), null)))) }
            }
        }
        return
    }
    // Some calls stand for a page of the app, such as a question, and a tap on their row opens that one. Somebody who comes to such a call with the arrows
    // of the sheet only passes it, so there the sheet stays.
    if (drawn is DrawnPage.Goes && page?.news?.step?.call == place.call && canOpen(drawn.opens)) LaunchedEffect(drawn.opens) { opens(drawn.opens) }
    val pictures = remember(application) {
        object : StepPictures {
            override fun picture(stored: Stored) = application.screens.chats.pictures.picture(stored)
        }
    }
    val around = remember(tooLarge, row?.on, newest?.core) { AroundStep(tooLarge, pictures, ::canOpen) }
    StepScreen(remember(page) { page?.shown() }, around, does) { to ->
        when (to) {
            ToStep.Close -> navigator.back()
            is ToStep.Document -> navigator.open(Destination.Document(to.document))
            is ToStep.Thing -> opens(to.opens)
            // Words can name one that the person's own computers don't have. The step is a sheet over the chat, so it closes first.
            is ToStep.Fonso -> if (home?.rows?.any { it.fonso == to.fonso } == true) {
                navigator.back()
                navigator.showFonso(to.fonso)
            }
            is ToStep.Web -> application.linksInTexts.open(to.target)
            is ToStep.Copies -> {
                if (WaysOut.leads()) said = if (application.exchange.copy(to.text)) DocumentWords.copied(Copied.Text(to.text, 0)) else DocumentWords.notCopied(to.text.length.toLong())
            }
        }
    }
    said?.let { Said(say(it)) { said = null } }
}

/** The numbers of the pages begin anew with each core. */
internal fun StepPage.named() = "$core $number"
