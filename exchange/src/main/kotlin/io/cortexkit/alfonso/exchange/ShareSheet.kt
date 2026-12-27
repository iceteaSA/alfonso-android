package io.cortexkit.alfonso.exchange

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.ShareFacts
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.bridge.Shared
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.ToShare
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.files.KeepResult
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.Trouble
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/** What the sheet over another app has to draw. The list of Fonsos and rooms and what became of a share are in `core.pages.share`. */
@Immutable
data class ShareState(
    /** The share, as [ShareFacts.sent] of the page names it. */
    val number: Long,
    val stands: Stands,
    /** The words that are shared. Null until they were read. */
    val words: SharedWords?,
    /** The files, in the order in which the other app has given them. */
    val files: List<SharedFile>,
    /** The Fonso that the person has tapped in Android's own sheet. To be chosen when the sheet opens, if it's in the list. */
    val target: FonsoId?,
    /** Why the last "Send" has sent nothing. `TapWords.end` has the words. */
    val refused: End?,
) {
    /** "Send" can be tapped as soon as somebody is chosen and [SharedWords.fits] says yes. It waits by itself for files that still come. */
    val canSend get() = stands == Stands.Open && files.none { it.state is SharedFile.State.Not }

    /** Some file couldn't be read, and another try can change that. "Try again" is [ShareSheet.tryAgain]. */
    val canTryAgain get() = stands == Stands.Open && files.any { it.state is SharedFile.State.Not && it.state.why.canPass }
}

/** How far a share is. */
sealed interface Stands {
    /** For a moment, until it's known what the other app has given. */
    data object Reading : Stands

    /** "Set up Alfonso first". Nothing was kept. */
    data object NotSetUp : Stands

    /** The other app has given nothing that can be sent. */
    data object Empty : Stands

    /** "A share can carry up to four photos.", or "… four items.". Nothing was copied. */
    data class TooMany(val arePhotos: Boolean) : Stands

    data object Open : Stands

    /** The person has tapped "Send", and files still come. Then it goes by itself. */
    data object WaitsForFiles : Stands

    /** It's being written down. Nothing may be said of sending yet. */
    data object Storing : Stands

    /** Every message is on the disk. `ShareFacts.sent` of the page says what becomes of each, once it names this share. */
    data object Sent : Stands

    /** The phone has left its account meanwhile, or the window has closed. Nothing of it is left. */
    data object Over : Stands
}

/** One shared file. */
data class SharedFile(val isPhoto: Boolean, val state: State) {
    sealed interface State {
        data object Coming : State

        /** It's on the storage and in the share. Its name is the one that the Fonso gets. */
        data class There(val file: File, val onlyFirstPicture: Boolean) : State

        /** "A shared photo couldn't be read." */
        data class Not(val why: NotThere) : State
    }
}

/**
 * One share from another app, from the moment in which its sheet opens. It outlives the window when Android makes that anew, and when
 * Android has ended the app, everything is found again by its [number].
 *
 * All of it belongs to the main thread, and nothing of it waits.
 *
 * @property number random, and kept in the window's saved state. The core sends each number once.
 */
class ShareSheet internal constructor(
    val number: Long,
    private val core: Commands,
    private val outgoing: Outgoing,
    private val clock: Clock,
    private val ourPackage: String,
    private val hasClosed: () -> Unit,
) {
    private inner class Item(val place: Int, val address: Address, var isPhoto: Boolean) {
        /** The same one after the app was ended, so that a file that is there is recognized. Nobody else ever has it. */
        val id = FileId("${number.toULong().toString(16).padStart(16, '0')}-f$place")

        /** The same for a file that has only the first picture of one that moves. Only the core keeps something of a file, so its id says it. */
        val firstPictureId = FileId("${id.text}-first")
        var state: SharedFile.State = SharedFile.State.Coming
        var copying: Cancel? = null

        /** Rises with each try, so that what comes of an earlier one is only deleted. */
        var round = 0
        @Volatile var movedAt = 0L

        /** It's ready and waits until those before it are in the share, because the core keeps the order in which it's told. */
        var ready: Pair<KeptFile, Ready.Is>? = null
        var isBeingStaged = false
    }

    private var items = emptyList<Item>()
    private var words: SharedWords? = null
    private var target: FonsoId? = null
    private var stands: Stands = Stands.Reading
    private var refused: End? = null

    /** What the person wants to send, while files still come. */
    private var wish: Pair<String, List<ShareTo>>? = null

    /** The window has gone for good. */
    private var isClosed = false

    /** The core may have files of this share. */
    private var wasStaged = false
    private val shown = MutableStateFlow(ShareState(number, stands, null, emptyList(), null, null))

    val state: StateFlow<ShareState> get() = shown

    /** @param cameBack Android has made the window anew, perhaps after the app was ended. */
    internal fun begin(given: GivenByApp, cameBack: Boolean) {
        if (isClosed || stands != Stands.Reading) return
        target = given.target?.let(::FonsoId)
        when (val what = given.toSend()) {
            is ToSend.TooMany -> stands = Stands.TooMany(what.arePhotos)
            ToSend.Nothing -> stands = Stands.Empty
            is ToSend.Things -> {
                words = what.words
                val arePhotos = given.type?.startsWith("image/", ignoreCase = true) == true
                items = what.files.mapIndexed { place, address -> Item(place, address, arePhotos) }
                // Also when it came back only because the phone was turned while this was read: then nothing is there yet.
                if (cameBack) return find()
                stands = Stands.Open
                items.forEach(::copy)
            }
        }
        show()
    }

    /** Copies again what couldn't be read, and only that. */
    fun tryAgain() {
        if (stands != Stands.Open) return
        items.filter { it.state is SharedFile.State.Not }.forEach(::copy)
        show()
    }

    /**
     * The person has tapped "Send".
     *
     * @param to one to eight, in the order in which they were chosen. Only Fonsos when there are files.
     */
    fun send(note: String, to: List<ShareTo>) {
        if (!shown.value.canSend) return
        refused = null
        if (items.all { it.state is SharedFile.State.There }) store(note, to)
        else {
            wish = note to to
            stands = Stands.WaitsForFiles
        }
        show()
    }

    /**
     * The window has gone, and not only because Android makes it anew (`isFinishing`). Before "Send" that means "Cancel": everything that
     * was copied for it is deleted.
     */
    fun close() {
        if (isClosed) return
        isClosed = true
        if (stands != Stands.Storing && stands != Stands.Sent) {
            throwAway()
            stands = Stands.Over
            show()
        }
        hasClosed()
    }

    /** Where the app stands now. Without a computer there's nobody to share with, and then nothing of it is kept. */
    internal fun appIs(stage: Stage) {
        if (stage != Stage.SignedOut && stage != Stage.NoComputer) return
        if (isClosed || stands in listOf(Stands.Storing, Stands.Sent, Stands.Over)) return
        throwAway()
        stands = Stands.NotSetUp
        show()
    }

    /** A new core knows nothing of the open sheet, and says what became of the share only when it's asked. */
    internal fun coreIsNew() {
        if (stands == Stands.Sent) core.give(Kind.ReadStaged(number), null) {}
    }

    internal fun left() {
        dropAll()
        wasStaged = false
        stands = Stands.Over
        show()
    }

    private fun throwAway() {
        dropAll()
        // After everything else that the core was told of this share, so it takes back a file that it's only just noting.
        if (wasStaged) core.give(Kind.Unstage(number), null) {}
        wasStaged = false
    }

    private fun dropAll() {
        for (item in items) {
            item.round++
            item.copying?.cancel()
            item.ready?.takeUnless { item.isBeingStaged }?.let(::delete)
        }
        items = emptyList()
        words = null
        wish = null
    }

    /** Everything that is there already isn't copied again. */
    private fun find() {
        wasStaged = true
        core.give(Kind.ReadStaged(number), null) { end ->
            if (isClosed || stands != Stands.Reading) return@give
            val share = (end as? End.Staged)?.share
            val files = share?.files.orEmpty().associateBy { it.id }
            stands = if (share?.wasSent == true) Stands.Sent else Stands.Open
            // Of one that was sent long ago, the core may not know the files any more.
            if (stands == Stands.Sent) items = items.filter { it.id in files || it.firstPictureId in files }
            for (item in items) {
                val file = files[item.id] ?: files[item.firstPictureId]
                if (file == null) copy(item) else isThere(item, file)
            }
            show()
        }
    }

    private fun copy(item: Item) {
        val round = ++item.round
        item.state = SharedFile.State.Coming
        item.ready = null
        // An old way of naming a file, or a way into our own folders. Nothing is opened for it.
        if (!item.address.isFromOutside(ourPackage)) return isNot(item, NotThere.Phone(Trouble.NotAllowed))
        item.movedAt = clock.now()
        item.copying = outgoing.keepAside(item.address, onPiece = { item.movedAt = clock.now() }) { result ->
            when {
                result is KeepResult.Kept && round != item.round -> outgoing.delete(result.file.name)
                round != item.round -> {}
                result is KeepResult.Kept -> isCopied(item, result.file)
                result is KeepResult.NotKept -> {
                    item.copying = null
                    isNot(item, NotThere.Phone(result.why))
                }
            }
        }
        watch(item, round, PATIENCE)
    }

    /** Looks whether anything has come for ten seconds. Not each piece moves a clock: there are thousands of them. */
    private fun watch(item: Item, round: Int, time: Long) {
        clock.later(time) {
            if (round != item.round || item.copying == null) return@later
            val left = item.movedAt + PATIENCE - clock.now()
            if (left > 0) return@later watch(item, round, left)
            item.round++
            item.copying?.cancel()
            item.copying = null
            isNot(item, NotThere.TooSlow)
        }
    }

    private fun isCopied(item: Item, kept: KeptFile) {
        val round = item.round
        item.copying = null
        item.isPhoto = kept.isPicture
        outgoing.makeReady(kept, LONGEST_SIDE, MOST_OF_A_FILE) { ready ->
            when {
                round != item.round -> {
                    outgoing.delete(kept.name)
                    if (ready is Ready.Is && ready.file.name != kept.name) outgoing.delete(ready.file.name)
                }
                ready is Ready.Is -> {
                    item.ready = kept to ready
                    stage()
                }
                ready is Ready.Not -> {
                    outgoing.delete(kept.name)
                    isNot(item, ready.why)
                }
            }
        }
    }

    /** Tells the core of the next file. One that couldn't be read holds up nobody. */
    private fun stage() {
        val item = items.find { it.state is SharedFile.State.Coming } ?: return
        val (kept, ready) = item.ready ?: return
        if (item.isBeingStaged) return
        item.isBeingStaged = true
        wasStaged = true
        val round = item.round
        // Without a name, the core gives it one of its own that no other file has.
        val id = if (ready.onlyFirstPicture) item.firstPictureId else item.id
        val file = ready.file.forCore(id, name = if (ready.file.isNamed) ready.file.shownName else "")
        core.give(Kind.Stage(number, file), null) { end ->
            item.isBeingStaged = false
            item.ready = null
            if (ready.file.name != kept.name) outgoing.delete(kept.name)
            if (end != End.Done) outgoing.delete(ready.file.name)
            when {
                round != item.round -> {}
                end == End.Done -> {
                    isThere(item, file.copy(name = ready.file.shownName))
                    if (items.none { it.state is SharedFile.State.Coming }) allHaveCome() else stage()
                    show()
                }
                else -> isNot(item, NotThere.Core((end as? End.Refused)?.why ?: Refused.Storage))
            }
        }
    }

    private fun isThere(item: Item, file: File) {
        item.isPhoto = isPicture(file.mime)
        item.state = SharedFile.State.There(file, onlyFirstPicture = file.id == item.firstPictureId)
    }

    private fun isNot(item: Item, why: NotThere) {
        item.state = SharedFile.State.Not(why)
        // The person decides once more: a share never goes with less than was given.
        if (stands == Stands.WaitsForFiles) stands = Stands.Open
        wish = null
        stage()
        show()
    }

    private fun allHaveCome() {
        wish?.let { (note, to) -> store(note, to) }
        // Their names are only known when all of them are there, because no two are the same.
        core.give(Kind.ReadStaged(number), null) { end ->
            val files = (end as? End.Staged)?.share?.files.orEmpty().associateBy { it.id }
            for (item in items) {
                val there = item.state as? SharedFile.State.There ?: continue
                files[there.file.id]?.let { item.state = there.copy(file = it) }
            }
            show()
        }
    }

    private fun store(note: String, to: List<ShareTo>) {
        val words = words ?: return
        wish = null
        stands = Stands.Storing
        val given = Shared(words.title, words.all, items.map { (it.state as SharedFile.State.There).file.id })
        core.give(Kind.Share(ToShare(number, note, given, to)), null) { end ->
            if (stands != Stands.Storing) return@give
            stands = if (end == End.Done) Stands.Sent else Stands.Open
            if (end != End.Done) refused = end
            // The window has gone in the meantime, and with it whoever could try again.
            if (end != End.Done && isClosed) throwAway()
            show()
        }
    }

    private fun delete(ready: Pair<KeptFile, Ready.Is>) = setOf(ready.first.name, ready.second.file.name).forEach(outgoing::delete)

    private fun show() {
        shown.value = ShareState(number, stands, words, items.map { SharedFile(it.isPhoto, it.state) }, target, refused)
    }

    companion object {
        /** To so many one share goes at most. The core has the same number (`TARGETS` in `rust/phone-core/src/sharing.rs`), and refuses more. */
        const val MOST_TARGETS = 8

        /** A copy that doesn't begin or stands still for so long is over. */
        private const val PATIENCE = 10_000L

        /** In points. A photo from another app is only looked at, so it needn't be larger, whatever the chat takes. */
        private const val LONGEST_SIDE = 2048
    }
}

/** The open sheets. One is found again by its number after Android has made its window anew. Main thread. */
class ShareSheets internal constructor(private val make: (number: Long, hasClosed: () -> Unit) -> ShareSheet) {
    private val open = HashMap<Long, ShareSheet>()
    private var stage: Stage? = null

    internal fun find(number: Long): ShareSheet? = open[number]

    internal fun begin(number: Long): ShareSheet = make(number) { open.remove(number) }.also { sheet ->
        open[number] = sheet
        stage?.let(sheet::appIs)
    }

    internal fun appIs(stage: Stage) {
        this.stage = stage
        open.values.toList().forEach { it.appIs(stage) }
    }

    internal fun coreIsNew() = open.values.toList().forEach(ShareSheet::coreIsNew)

    internal fun left() {
        open.values.toList().forEach(ShareSheet::left)
        open.clear()
    }
}
