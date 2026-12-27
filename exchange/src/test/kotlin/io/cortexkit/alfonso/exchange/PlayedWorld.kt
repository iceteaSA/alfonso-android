package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.InField
import io.cortexkit.alfonso.bridge.InShare
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.ToShare
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.files.Limits
import io.cortexkit.alfonso.files.KeepResult
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.PhotoResult
import io.cortexkit.alfonso.files.Trouble
import java.util.PriorityQueue
import java.util.concurrent.Executor
import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue

const val OUR_PACKAGE = "io.cortexkit.alfonso"

internal fun from(name: String) = Address("content://com.example.gallery/$name", "content", "com.example.gallery")

/** What another app does with one of its files. */
internal class Theirs(val type: String, val size: Long = 1_000, val name: String? = "a", val trouble: Trouble? = null, val answers: Boolean = true)

/**
 * The folder, the core and the clock, all played. Nothing happens by itself: each [step] does one of the things that are under way, by
 * chance or in the order in which they began.
 */
internal class PlayedWorld(private val random: Random? = null) : Outgoing, Commands, Clock {
    /** What lies in the folder now. */
    val folder = HashMap<String, KeptFile>()
    val theirs = HashMap<Address, Theirs>()

    /** How often each address was read. */
    val reads = HashMap<Address, Int>()

    // What the core has on the storage.
    val fields = HashMap<FileField, MutableList<File>>()
    val staged = HashMap<Long, MutableList<File>>()
    val sent = HashMap<Long, ToShare>()
    var limits = Limits(photos = 4, files = 4, filesBytes = null, photoBytes = null, photoSide = null)

    /** What the core says to the next commands of this kind instead of doing them. */
    var refuses: (Kind) -> End? = { null }
    val commands = ArrayList<Kind>()

    private class Copying(val address: Address, val then: (KeepResult) -> Unit, val onPiece: () -> Unit) {
        var isCancelled = false
    }

    private val copies = ArrayList<Copying>()
    private val photos = ArrayDeque<() -> Unit>()
    private val waiting = ArrayDeque<Pair<Kind, (End) -> Unit>>()
    private var names = 0

    private class Timer(val at: Long, val number: Int, val then: () -> Unit)

    private val timers = PriorityQueue(compareBy(Timer::at, Timer::number))
    private var time = 5_000L
    private var timerNumbers = 0

    private fun namedByCore() = (fields.values.flatten() + staged.values.flatten()).map { it.storedAs }

    /** Every file has somebody who names it, and everything that is named is there. */
    fun nothingIsLeftBehind(where: String = "") = assertEquals(where, namedByCore().sorted(), folder.keys.sorted())

    // ---- The folder ----

    override fun keep(address: Address, then: (KeepResult) -> Unit) = keepAside(address, {}, then)

    override fun keepAside(address: Address, onPiece: () -> Unit, then: (KeepResult) -> Unit): Cancel {
        reads.merge(address, 1, Int::plus)
        val copying = Copying(address, then, onPiece)
        copies += copying
        return Cancel { copying.isCancelled = true }
    }

    /** The board has written one with this name. */
    fun draws(name: String) {
        folder[name] = KeptFile(name, "Photo.jpg", "image/jpeg", 900, "00", 40, 40, isNamed = false)
    }

    override fun keepDrawn(name: String, shownName: String?, then: (KeepResult) -> Unit) {
        photos += { then(folder[name]?.let { KeepResult.Kept(it.copy(shownName = shownName ?: it.shownName)) } ?: KeepResult.NotKept(Trouble.Gone)) }
    }

    private fun new(kept: KeptFile) = kept.copy(name = "file${++names}").also { folder[it.name] = it }

    private fun does(copying: Copying) {
        copies -= copying
        // The end of it can be on its way just when it's cancelled.
        if (copying.isCancelled && random?.nextBoolean() != true) return
        val file = theirs.getValue(copying.address)
        val side = 40.takeIf { file.type.startsWith("image/") }
        copying.then(
            if (file.trouble != null) KeepResult.NotKept(file.trouble)
            else KeepResult.Kept(new(KeptFile("", file.name ?: "File", file.type, file.size, "00", side, side, isNamed = file.name != null))),
        )
    }

    /** `image/gif` stands for one that moves, `image/tiff` for one that Android can't read, and `image/bad` for one that isn't given away. */
    override fun makeAnew(photo: KeptFile, longestSide: Int, mostBytes: Long, types: Set<String>, then: (PhotoResult) -> Unit) {
        photos += {
            val old = folder[photo.name]
            then(
                when {
                    old == null -> PhotoResult.NotMade(Trouble.Gone)
                    photo.type == "image/bad" -> PhotoResult.NotMade(Trouble.SaysPlace)
                    photo.type == "image/tiff" -> PhotoResult.NotAsPhoto(old.asItIs())
                    photo.type == "image/gif" && photo.type in types && photo.size <= mostBytes -> PhotoResult.AsItIs(old.asItIs())
                    else -> PhotoResult.MadeAnew(
                        new(photo.copy(type = "image/jpeg", size = minOf(500, mostBytes), width = minOf(4_000, longestSide), height = 30)).asItIs(),
                        onlyFirstPicture = photo.type == "image/gif",
                    )
                },
            )
        }
    }

    override fun delete(name: String) {
        assertTrue("$name belongs to the core", name !in namedByCore())
        folder.remove(name)
    }

    // ---- The core ----

    override fun give(kind: Kind, computer: ComputerKey?, then: (End) -> Unit) {
        commands += kind
        waiting += kind to then
    }

    private fun obeys(kind: Kind): End = refuses(kind) ?: when (kind) {
        is Kind.ReadDraft -> {
            val files = fields[FileField.Draft(kind.field)].orEmpty()
            End.Draft(InField("words", null, 0, null, answers = null, urgent = false, files.toList(), limits.takeIf { kind.field is Field.Fonso }, null))
        }
        is Kind.AddFile -> takes(kind.file) { fields.getOrPut(kind.field, ::ArrayList) += it }
        is Kind.RemoveFile -> {
            fields[kind.field]?.removeAll { file -> (file.id == kind.file).also { if (it) folder.remove(file.storedAs) } }
            End.Done
        }
        is Kind.Stage -> takes(kind.file) { staged.getOrPut(kind.staged, ::ArrayList) += it }
        is Kind.Unstage -> {
            staged.remove(kind.staged)?.forEach { folder.remove(it.storedAs) }
            End.Done
        }
        is Kind.ReadStaged -> {
            val files = staged[kind.staged].orEmpty().mapIndexed { place, file -> file.copy(name = file.name.ifEmpty { "Shared ${place + 1}" }) }
            End.Staged(InShare(files, wasSent = kind.staged in sent))
        }
        is Kind.Share -> {
            val share = kind.share
            assertEquals("every file of a share is there", share.given.files.toSet(), staged[share.staged].orEmpty().map { it.id }.toSet())
            if (share.staged !in sent) sent[share.staged] = share
            End.Done
        }
        else -> error("nobody here says $kind")
    }

    private fun takes(file: File, take: (File) -> Unit): End {
        if (file.storedAs !in folder) return End.Refused(Refused.Storage)
        take(file)
        return End.Done
    }

    /** The phone leaves its account. The core deletes everything and answers nobody any more. */
    fun leaves() {
        waiting.clear()
        fields.clear()
        staged.clear()
        folder.clear()
    }

    /** Android ends the app. The next process does what the core was told already, and nobody hears of it. */
    fun ends() {
        copies.clear()
        photos.clear()
        timers.clear()
        while (waiting.isNotEmpty()) obeys(waiting.removeFirst().first)
        // The core finds them at its next start.
        folder.keys.retainAll(namedByCore().toSet())
    }

    // ---- The clock ----

    override fun now() = time

    override fun later(milliseconds: Long, then: () -> Unit): Cancel {
        val timer = Timer(time + milliseconds, ++timerNumbers, then)
        timers += timer
        return Cancel { timers -= timer }
    }

    /** Lets the time pass, and with it everything that has waited for it. */
    fun waits(milliseconds: Long) {
        val until = time + milliseconds
        while (timers.isNotEmpty() && timers.peek()!!.at <= until) timers.poll()!!.let { time = it.at; it.then() }
        time = until
    }

    /** One more piece of this file has come. */
    fun piece(address: Address) = copies.first { it.address == address }.onPiece()

    // ---- What happens ----

    fun copies(address: Address) = does(copies.first { it.address == address })

    /** Does the next thing that is under way. False when there's none. */
    fun step(): Boolean {
        val possible = ArrayList<() -> Unit>()
        copies.filter { theirs.getValue(it.address).answers || it.isCancelled }.mapTo(possible) { { does(it) } }
        if (photos.isNotEmpty()) possible += { photos.removeFirst()() }
        if (waiting.isNotEmpty()) possible += { waiting.removeFirst().let { (kind, then) -> then(obeys(kind)) } }
        val next = (if (random == null) possible.firstOrNull() else possible.randomOrNull(random)) ?: return false
        next()
        return true
    }

    fun settles() {
        do {
            val goesOn = step()
        } while (goesOn)
    }
}

/** Runs what it gets only when the test says so. */
internal class Turns : Executor {
    private val waiting = ArrayDeque<Runnable>()

    override fun execute(work: Runnable) {
        waiting += work
    }

    fun run() {
        while (waiting.isNotEmpty()) waiting.removeFirst().run()
    }
}
