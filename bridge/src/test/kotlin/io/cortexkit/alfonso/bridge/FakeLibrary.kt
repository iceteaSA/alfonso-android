package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.readCommand
import io.cortexkit.alfonso.bridge.bytes.readOpening
import io.cortexkit.alfonso.bridge.bytes.readSignal
import io.cortexkit.alfonso.bridge.bytes.readView
import io.cortexkit.alfonso.bridge.bytes.write
import io.cortexkit.alfonso.bridge.documents.Stored

/** A command as a core got it. */
internal data class Got(val id: Long, val again: Boolean, val kind: Kind)

/**
 * Cores for tests, which panic, hang and wake up when a test says so. They keep the promises of the real ones: a reply
 * for each command that was read, a sign of life within 20 seconds in front, silence in the back, and the ids of the
 * commands on the storage.
 */
@Suppress("PLATFORM_CLASS_MAPPED_TO_KOTLIN")
internal class FakeLibrary(private val phone: FakePhone) : Library {
    /** Where a core panics in the life of the next command. */
    enum class Moment { BeforeItIsRead, BeforeItIsDone, BeforeTheReply, AfterTheReply }

    inner class FakeCore(opening: ByteArray, val number: Int) {
        val opening = readOpening(opening)
        val config = this.opening.config
        val openedAt = phone.awake()
        var front = config.front
        val commands = ArrayList<Got>()
        val signals = ArrayList<Signal>()
        val unread = ArrayDeque<Got>()
        val out = ArrayDeque<Given>()
        var loopRan = phone.awake()
        var hangs = false
        var isStopped = false

        /** Its threads don't end after a panic. */
        var leavesThread = false
        var stopTold = 0
        var isClosed = false
    }

    private val lock = Object()
    val cores = ArrayList<FakeCore>()

    /** The ids that are on the storage, and how often each was really done. */
    val done = HashMap<Long, Int>()

    /** What happens to the core that gets the next command. */
    var panicsAt: Moment? = null
    var opensWithPanic = 0

    /** The pages that had to come whole. */
    val asked = ArrayList<View>()
    var canGiveWhole = true

    /** The arrays that were given to the app. */
    val given = ArrayList<ByteArray>()

    /** The arrays that came with commands. */
    val arrays = ArrayList<ByteArray>()

    fun <T> look(look: FakeLibrary.() -> T): T = synchronized(lock) { look() }

    fun <T> change(change: FakeLibrary.() -> T): T = synchronized(lock) { change().also { lock.notifyAll() } }

    val last get() = cores.last()

    override fun open(opening: ByteArray): Long = change {
        val core = FakeCore(opening, cores.size + 1)
        cores += core
        core.out += app(core.number.toLong(), offersDemo && core.config.computers == Computers.Real)
        if (opensWithPanic > 0) {
            opensWithPanic--
            core.isStopped = true
        }
        core.number.toLong()
    }

    override fun close(handle: Long) = change { cores[handle.toInt() - 1].isClosed = true }

    override fun command(handle: Long, id: Long, command: ByteArray) = change {
        arrays += command
        val core = cores[handle.toInt() - 1]
        val from = readCommand(command)
        val got = Got(id, from.again, from.kind)
        core.commands += got
        core.unread += got
        core.work()
    }

    override fun signal(handle: Long, signal: ByteArray) = change {
        val core = cores[handle.toInt() - 1]
        val read = readSignal(signal)
        core.signals += read
        if (read is Signal.Front) core.front = true
        if (read == Signal.Back) core.front = false
    }

    fun FakeCore.wakesUp() {
        hangs = false
        work()
    }

    /** With the lock. Does what waits, as a work loop that is well does. */
    fun FakeCore.work() {
        while (!hangs && !isStopped && unread.isNotEmpty()) {
            loopRan = phone.awake()
            val moment = panicsAt.also { panicsAt = null }
            if (moment == Moment.BeforeItIsRead) return stop()
            val command = unread.removeFirst()
            if (moment == Moment.BeforeItIsDone) return stop()
            if (command.kind !is Kind.Answer) done[command.id] = maxOf(1, done[command.id] ?: 0)
            if (moment == Moment.BeforeTheReply) return stop()
            val isInput = command.kind is Kind.OnPage || (command.kind as? Kind.Feature)?.what is OnFeature.Input
            if (!isInput) out += Given.Reply(Reply(command.id, End.Done))
            if (moment == Moment.AfterTheReply) return stop()
        }
    }

    private fun FakeCore.stop() {
        isStopped = true
    }

    /** Where the files of the page of the web lie, one for each call. */
    val pageFiles = ArrayDeque<Stored>()

    override fun pageFile(handle: Long, page: Long, file: Long) = change { pageFiles.removeFirstOrNull()?.write() ?: ByteArray(0) }
    override fun video(handle: Long, page: Long) = 0L
    override fun fillVideo(video: Long, into: ByteArray, at: Long, patience: Long) = LoadingVideo.IS_OVER

    // Alerts have tests of their own, with the real library.
    override fun alertKey(folder: String, appVersion: String) = null
    override fun alert(folder: String, appVersion: String, arrived: ByteArray, key: ByteArray?, now: Long) = error("no alert here")
    override fun alertDone(folder: String, appVersion: String, receipt: Long) = Unit
    override fun tap(folder: String, appVersion: String, ticket: ByteArray) = null
    override fun wasOpened(folder: String, appVersion: String, ticket: ByteArray) = Unit

    override fun nextBatch(handle: Long, again: ByteArray): ByteArray = synchronized(lock) {
        val core = cores[handle.toInt() - 1]
        if (again.isNotEmpty()) {
            asked += readView(again)
            core.out += home(100, isWhole = true, isBroken = !canGiveWhole)
        }
        next(core)
    }

    private fun next(core: FakeCore): ByteArray {
        val began = phone.awake()
        while (true) {
            if (core.isClosed) return down(Given.Closed, 0)
            core.out.removeFirstOrNull()?.let { return down(it, core.loopRan) }
            if (core.isStopped) {
                val gone = !core.leavesThread
                if (core.stopTold == 0 || gone && core.stopTold == 1) {
                    core.stopTold++
                    return down(Given.Stopped(gone = core.stopTold == 2, "a word of the person"), core.loopRan)
                }
            }
            val until = maxOf(began + 1, core.loopRan + 20_000)
            if (core.front && !core.isStopped && phone.awake() >= until) {
                if (!core.hangs) core.loopRan = phone.awake()
                return down(Given.Nothing, core.loopRan)
            }
            phone.wait(lock, if (core.front) until else null)
        }
    }

    /** What a core gives in a box, by the page's number: a page, or a page that wants to be opened. */
    val boxes = HashMap<Given, OfFeature>()

    private fun down(given: Given, loopRan: Long) =
        Down(Next(given, loopRan), ahead = 0, feature = boxes.remove(given)).write().also { this.given += it }

    /** The page of a feature. */
    fun feature(number: Long, revision: Long, page: io.cortexkit.alfonso.bridge.features.Page?, isOver: Boolean = false): Given {
        val given = Given.Batch(Batch(View.Feature("run"), revision, Content.Feature(number, isOver)))
        if (page != null) boxes[given] = OfFeature.Page(follows = null, page)
        return given
    }

    /** Whether the cores with real computers say that a demo can begin. */
    var offersDemo = false

    fun app(revision: Long, offersDemo: Boolean = false): Given {
        val facts = AppFacts(
            Stage.Ready, storageFull = false, lost = null, joining = null, offersDemo = offersDemo, leaving = null, removal = noRemoval, adding = AddingFacts(false, null, null, emptyList(), emptyList(), null, before = null), accountTrouble = null, signedOut = null,
            untold = emptyList(), computers = emptyList(), waits = null, departureWork = null, settled = emptyList(), done = emptyList(), alertsCantReach = false,
            told = AllTold(technical = null, asks = emptyList(), personas = emptyList()),
            ownDevice = null, ownName = null, accountAddress = null, accountComputers = null, unfinished = emptyList(), offer = null, lacks = emptyList(), hasVaultHold = false,
        )
        return Given.Batch(Batch(View.App, revision, Content.App(facts)))
    }

    /**
     * A home page without a Fonso. One that isn't whole leads on from another one. A broken one says that a row has gone
     * that was never there.
     */
    fun home(revision: Long, isWhole: Boolean, isBroken: Boolean = false): Given {
        val gone = listOf(Change.Remove(FonsoId("nobody"))).takeIf { isBroken }.orEmpty()
        val rows = if (isWhole && !isBroken) ListChange.Fresh<HomeRow>(emptyList()) else ListChange.Changes(gone)
        val facts = HomeFacts(null, namesRead = false, paired = false, offline = false, roomsNameYou = false, filter = DockFilter.Off)
        return Given.Batch(Batch(View.Home, revision, Content.Home(rows, facts)))
    }
}
