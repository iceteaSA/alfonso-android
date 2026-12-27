package io.cortexkit.alfonso

import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import io.cortexkit.alfonso.bridge.chat.Whose
import io.cortexkit.alfonso.bridge.ChatPage
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OpenChat
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.chat.Aim
import io.cortexkit.alfonso.bridge.chat.Goal
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.chat.ChatPicturesFrom
import io.cortexkit.alfonso.chat.ChatShown
import io.cortexkit.alfonso.chat.shown
import io.cortexkit.alfonso.chat.LastChat
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.TalkPlace
import java.io.File
import java.util.concurrent.Executor
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.launch

/**
 * How the chat of a Fonso is opened, and whose chat the core's page is. It outlives the activity. Only for the main thread.
 *
 * @param reads runs the reading of small pictures.
 */
internal class ChatPlaces(private val core: Core, private val navigator: Navigator, reads: Executor, main: Executor) {
    private val reading = LruCache<FonsoId, TalkPlace>(40)

    fun reading(fonso: FonsoId): TalkPlace = reading[fonso] ?: TalkPlace().also { reading.put(fonso, it) }

    private class LastShown(val page: ChatPage, val shown: ChatShown)
    private val lastShown = LruCache<FonsoId, LastShown>(3)

    /** A recent chat can be drawn while the core switches to it. Only a current page receives commands. */
    fun shown(fonso: FonsoId, page: ChatPage?, keepsPrevious: Boolean): ChatShown? {
        val before = lastShown[fonso]
        if (page == null) return before?.shown.takeIf { keepsPrevious }
        if (before?.page === page) return before.shown
        return page.shown().also { lastShown.put(fonso, LastShown(page, it)) }
    }

    /** @property before the page that was there before this opening. It belongs to the chat that was open then. */
    private class Opened(val fonso: FonsoId, val before: Pair<Int, Long>?)

    private var opened: Opened? by mutableStateOf(null)

    /** What the chat was sent to last: it's in color when the chat gets there. */
    var looksFor: String? by mutableStateOf(null)
        private set

    /** Whose list of models is wanted, until the panel of the creature can open it. The panel has a page of its own, which comes only after it was opened. */
    var wantsModels: FonsoId? by mutableStateOf(null)
        private set

    /** Whose command somebody comes for, and which, until the page with the commands can open it. */
    var wantsCommand: Pair<FonsoId, String>? by mutableStateOf(null)
        private set

    val pictures: ChatPicturesFrom = PicturesOfChats(core, reads, main)

    init {
        // A message that is looked for in the chat that is open already. In one that opens now it's a part of the opening.
        CoroutineScope(main.asCoroutineDispatcher()).launch {
            combine(navigator.message, core.pages.chat) { message, page -> message to page }.collect { (message, page) ->
                val call = message?.message ?: return@collect
                if (page == null || !isOf(page, message.fonso)) return@collect
                navigator.isAtMessage(message)
                looksFor = call
                core.command(Kind.OnPage(page.number, PageInput.Chat(OnChat.LookFor(Goal.Call(call), message.sent))))
            }
        }
    }

    /** Whether this page is that of the chat with this Fonso. */
    fun isOf(page: ChatPage, fonso: FonsoId) =
        // The transcript of a work takes the chat's place in the core while it's open.
        page.batch.facts.whose !is Whose.Work && opened?.let { it.fonso == fonso && it.before != page.core to page.number } == true

    /** The person goes to a message that the search has found. */
    fun goesTo(message: String) {
        looksFor = message
    }

    /** The panel of the creature is about to open, and it's to show the models at once. */
    fun showsModels(fonso: FonsoId) {
        wantsModels = fonso
    }

    /** Its list is open, or the panel has gone. */
    fun hasShownModels() {
        wantsModels = null
    }

    /** The Fonso's details are about to show, and this command of it is to be open there at once. */
    fun showsCommand(fonso: FonsoId, command: String) {
        wantsCommand = fonso to command
    }

    /** It's open. */
    fun hasShownCommand() {
        wantsCommand = null
    }

    /** What the core has to be told to open this chat, for [OpenPages]. */
    fun opens(its: Needs.OfChat): Kind {
        opened = Opened(its.fonso, core.pages.chat.value?.let { it.core to it.number })
        val asked = navigator.message.value?.takeIf { it.fonso == its.fonso }
        asked?.let(navigator::isAtMessage)
        val goal = its.message?.let(Goal::Message) ?: asked?.message?.let(Goal::Call)
        looksFor = its.message ?: asked?.message
        return Kind.Open(OpenPage.Chat(OpenChat(its.fonso, if (goal == null) Aim.Usual else Aim.At(goal, asked?.sent?.takeIf { its.message == null }))))
    }

    /** The phone has left its account. */
    fun forget() {
        reading.evictAll()
        lastShown.evictAll()
        opened = null
        looksFor = null
        wantsModels = null
        wantsCommand = null
        (pictures as PicturesOfChats).forget()
        LastChat.forget()
    }
}

/** The small pictures in the chats. The core has made them small already, or has none, and then the photo of the person is made small here. */
private class PicturesOfChats(private val core: Core, private val reads: Executor, private val main: Executor) : ChatPicturesFrom {
    private class Picture : State<ImageBitmap?> {
        override var value by mutableStateOf<ImageBitmap?>(null)
    }

    private val kept = object : LruCache<Any, Picture>(MOST) {
        override fun sizeOf(key: Any, value: Picture) = value.value?.let { it.width * it.height * 4 } ?: 1
    }

    override fun picture(stored: Stored): State<ImageBitmap?> = of(stored, { core.placeOf(stored) }) { core.documentIsGone(stored) }

    override fun own(id: FileId): State<ImageBitmap?> = of(id, { core.outgoingFolder.listFiles { file -> file.name.substringBefore('.') == id.text }?.firstOrNull() }) {}

    private fun of(key: Any, place: () -> File?, isGone: () -> Unit): State<ImageBitmap?> {
        kept[key]?.let { return it }
        val new = Picture()
        kept.put(key, new)
        reads.execute {
            val image = place()?.let(::small)
            main.execute {
                if (image == null) {
                    // It's asked for again the next time that somebody sees it.
                    if (kept[key] === new) kept.remove(key)
                    isGone()
                } else {
                    // Out before it and in again after it, because it weighs something only now.
                    val isKept = kept[key] === new
                    if (isKept) kept.remove(key)
                    new.value = image
                    if (isKept) kept.put(key, new)
                }
            }
        }
        return new
    }

    private fun small(file: File): ImageBitmap? {
        val size = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(file.path, size)
        if (size.outWidth <= 0 || size.outHeight <= 0) return null
        var by = 1
        while (maxOf(size.outWidth, size.outHeight) / (by * 2) >= SIDE) by *= 2
        return BitmapFactory.decodeFile(file.path, BitmapFactory.Options().apply { inSampleSize = by })?.also { it.prepareToDraw() }?.asImageBitmap()
    }

    fun forget() = kept.evictAll()

    private companion object {
        /** In bytes: about ten screens full of pictures. */
        const val MOST = 16 * 1024 * 1024

        /** The longest side of a picture in a chat, on the sharpest displays. */
        const val SIDE = 540
    }
}
