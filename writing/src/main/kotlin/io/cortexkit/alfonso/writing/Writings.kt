package io.cortexkit.alfonso.writing

import android.content.Context
import android.graphics.BitmapFactory
import android.view.ViewConfiguration
import androidx.compose.runtime.RememberObserver
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FieldWords
import io.cortexkit.alfonso.bridge.FieldsFacts
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.exchange.Added
import io.cortexkit.alfonso.exchange.Exchange
import io.cortexkit.alfonso.ui.LittlePictures
import io.cortexkit.alfonso.voice.Hold
import io.cortexkit.alfonso.voice.HoldState
import io.cortexkit.alfonso.voice.MicrophonePermission
import io.cortexkit.alfonso.voice.RecordingEnd
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executor
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

/** One field with everything that is there of it. */
@Stable
class Place internal constructor(val writing: Writing, val speaking: Speaking)

/**
 * All fields in which somebody writes a message, for as long as the app lives. There is one. All of it belongs to the main thread, but for
 * [words].
 *
 * The fields of a question or a note are here only for speaking, because their page has their words, see [shows].
 */
class Writings internal constructor(
    private val core: ToCore, private val later: Later, private val timeOfDay: () -> Long, private val hold: () -> Hold, private val forgets: (number: Long) -> Unit, val previews: Previews,
) {
    /** Read on another thread by [words]. */
    private val places = ConcurrentHashMap<Field, Place>()

    /**
     * What the last process has left of the fields. Each of them gets its words back at once, and not only when somebody opens it: the next
     * note is written without those that nobody has opened.
     */
    internal fun begin(words: List<FieldWords>, again: Set<Long>) {
        for (one in words) of(one.field).writing.opens(one, again)
        hasBegun = true
    }

    /** Whether [words] has what the last process has left. Before that, only its note does. */
    @Volatile var hasBegun = false
        private set

    fun of(field: Field): Place = places.getOrPut(field) {
        val writing = Writing(field, core, later, timeOfDay)
        Place(writing, Speaking(WritingField.Message(field), core, later, hold(), writing::save))
    }

    /** Speaking into a field of a page, and in how many places that field is on the screen. */
    internal class OnPage(val speaking: Speaking) {
        var shown = 0
    }
    // A send button can be composed before the field it sends. Observe both
    // the arrival of that field and the local hold before the core replies.
    private val onPages = mutableStateMapOf<WritingField, OnPage>()

    internal fun isRecording(field: WritingField) = onPages[field]?.speaking?.state is HoldState.Recording

    /**
     * Speaking into a field of a question or a note, for as long as Compose remembers what this gives. Each field has one however often its page
     * is made anew, and it stays longer than its page while something is recorded without a finger.
     */
    internal fun shows(field: WritingField): Shown = Shown(onPages.getOrPut(field) { OnPage(Speaking(field, core, later, hold()) {}) })

    internal inner class Shown(private val its: OnPage) : RememberObserver {
        val speaking get() = its.speaking

        init {
            its.shown++
        }

        override fun onRemembered() = Unit
        override fun onForgotten() = goes()

        /** Compose has made it for a page that never came on the screen. */
        override fun onAbandoned() = goes()

        private fun goes() {
            its.shown--
            forgetsUnused()
        }
    }

    private fun forgetsUnused() {
        onPages.values.removeAll { it.shown == 0 && it.speaking.state == HoldState.Idle }
    }

    /** What the next process has to know of all fields. It can be asked on any thread. */
    fun words(): List<FieldWords> = places.values.mapNotNull { it.writing.words() }

    internal fun lastEnd(command: Long, end: io.cortexkit.alfonso.bridge.End) {
        for (place in places.values) place.writing.lastEnd(command, end)
    }

    /** The app goes into the back, where Android can end it at any moment. */
    fun leaves() {
        for (place in places.values) place.writing.leaves()
    }

    internal fun hears(facts: FieldsFacts) {
        for (one in facts.fields) {
            val field = (one.field as? WritingField.Message)?.field ?: continue
            of(field).writing.hears(one)
        }
        forgetsUnused()
    }

    internal fun added(all: List<Added>) {
        for ((field, its) in all.groupBy { it.field }) {
            if (field !is FileField.Draft) continue
            of(field.field).writing.added(its).forEach(forgets)
        }
    }

    // ---- From the recorder. Whoever has begun a recording hears of it ----

    fun level(recording: RecordingId, level: Float) {
        by(recording)?.level(level)
    }

    fun ended(recording: RecordingId, end: RecordingEnd) {
        by(recording)?.ended(end)
        forgetsUnused()
    }

    private fun by(recording: RecordingId) =
        places.values.find { it.speaking.recording == recording }?.speaking ?: onPages.values.find { it.speaking.recording == recording }?.speaking

    /** The phone has left its account. Nothing of it may stay. */
    internal fun forget() {
        for (place in places.values) place.writing.isOver()
        places.clear()
        onPages.clear()
        previews.forget()
    }

    companion object {
        /** Makes the one of the app and lets it follow the core. */
        fun of(context: Context, core: Core, exchange: Exchange, reads: Executor): Writings {
            val application = context.applicationContext
            val density = application.resources.displayMetrics.density
            val previews = Previews { storedAs, then ->
                exchange.littlePicture(storedAs) { file ->
                    if (file == null) return@littlePicture then(null)
                    reads.execute {
                        val image = BitmapFactory.decodeFile(file.path)?.also { it.prepareToDraw() }?.asImageBitmap()
                        application.mainExecutor.execute { then(image) }
                    }
                }
            }
            val all = Writings(
                { kind, computer, then -> core.command(kind, computer, null, then) }, OnMain, core::timeOfDay,
                { Hold(density, ViewConfiguration.getLongPressTimeout().toLong()) { MicrophonePermission.isGiven(application) } },
                exchange.intoFields::forget, previews,
            )
            CoroutineScope(application.mainExecutor.asCoroutineDispatcher()).apply {
                launch {
                    val before = core.before.filterNotNull().first()
                    all.begin(before.screen?.words.orEmpty(), before.again)
                    before.ends.collect { ends -> for ((command, end) in ends) all.lastEnd(command, end) }
                }
                launch { core.pages.fields.filterNotNull().collect { all.hears(it.facts) } }
                launch { exchange.intoFields.files.collect(all::added) }
                launch { core.leftAccounts.drop(1).collect { all.forget() } }
            }
            return all
        }
    }
}

/**
 * The small pictures of photos that stand beside words. Each is made once.
 *
 * @param load gives the picture later, on the main thread, or null when there's none.
 */
@Stable
class Previews(private val load: (storedAs: String, then: (ImageBitmap?) -> Unit) -> Unit) : LittlePictures {
    private val made = object : LinkedHashMap<String, State<ImageBitmap?>>(16, 0.75f, true) {
        override fun removeEldestEntry(eldest: Map.Entry<String, State<ImageBitmap?>>) = size > MOST
    }

    override fun picture(file: String): State<ImageBitmap?> = made.getOrPut(file) { mutableStateOf<ImageBitmap?>(null).also { new -> load(file) { new.value = it } } }

    internal fun forget() = made.clear()

    private companion object {
        /** A message has at most a handful, and somebody can write to several Fonsos at once. */
        const val MOST = 24
    }
}
