package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.FakeLibrary.Moment
import io.cortexkit.alfonso.bridge.alerts.Gone
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.bridge.alerts.AlertText
import io.cortexkit.alfonso.bridge.alerts.Fixed
import io.cortexkit.alfonso.bridge.alerts.Show
import io.cortexkit.alfonso.bridge.alerts.Tells
import io.cortexkit.alfonso.bridge.alerts.Ticket
import io.cortexkit.alfonso.bridge.approval.At as CardAt
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Check
import io.cortexkit.alfonso.bridge.approval.CheckAbout
import io.cortexkit.alfonso.bridge.approval.Checked
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.bridge.bytes.Reader
import io.cortexkit.alfonso.bridge.chat.Aim
import io.cortexkit.alfonso.bridge.chat.FileKey
import io.cortexkit.alfonso.bridge.chat.FileOpens
import io.cortexkit.alfonso.bridge.deletion.HoldId
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Place
import io.cortexkit.alfonso.bridge.devices.PromptFor
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.join.AndroidAnswer
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.notes.Document
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.host.NetworkState
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.security.Signature
import java.util.Collections
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference
import kotlin.random.Random
import io.cortexkit.alfonso.bridge.approval.Place as ComputerPlace
import io.cortexkit.alfonso.host.Answer as PhoneAnswer
import io.cortexkit.alfonso.host.Question as PhoneQuestion
import io.cortexkit.alfonso.host.Signal as PhoneSignal

private const val SECOND = 1_000L
private const val MINUTE = 60 * SECOND
private const val HOUR = 60 * MINUTE

/**
 * The life of the core, line by line of what the app promises: with cores that panic, hang and wake up when a test says
 * so, and with a clock that the test moves. All threads are real.
 *
 * After each test, every command has exactly one end, and no core has got them in another order.
 */
class CoreTest {
    @get:Rule val folder = TemporaryFolder()
    private val phone = FakePhone()
    private val library = FakeLibrary(phone)
    // Read here while threads of the core still write into it.
    private val lines = CopyOnWriteArrayList<String>()

    /** The ends of all commands, across all processes. */
    private val ends = ConcurrentHashMap<Long, List<End>>()
    private val given = ArrayList<Long>()

    /** What the random test has done, for whoever has to understand a failure. */
    private val story = ArrayList<String>()

    /** A process that Android or the app has ended delivers nothing any more. */
    private inner class Process(
        library: Library = this@CoreTest.library,
        notifications: Notifications = NoNotifications,
        appLanguage: (() -> String)? = null,
        deliver: (Runnable) -> Unit = { it.run() },
    ) {
        @Volatile var isAlive = true
            private set
        private val setup = setup(folder.root, null, notifications, appLanguage) { if (isAlive) deliver(it) }
        val core = Core({ library }, phone, setup) { lines += it }

        init {
            phone.onEnd = { isAlive = false }
        }

        fun end() {
            isAlive = false
            core.close()
            // A command can have got its end in the moment in which the note about it was written. The person has seen that
            // one, and nobody waits for the second.
            core.before.value?.ends?.value?.forEach { (id, end) -> ends.putIfAbsent(id, listOf(end)) }
        }
    }

    /** Each core has to hear it, and again after each return to the front. */
    private val noAlerts = Signal.Alerts(AlertsAre.NotAvailable)

    private lateinit var process: Process
    private val core get() = process.core

    @Before
    fun theFirstProcess() {
        process = Process()
    }

    private fun start() {
        core.start()
        eventually("a core is open") { library.look { cores.isNotEmpty() && !last.isClosed } && core.pages.app.value != null }
    }

    /** What Android does after the end of a process, or when the person starts the app again. */
    private fun startAgain() {
        val before = library.look { cores.size }
        process.end()
        story += "note ${NoteFile(folder.root, "1").read()?.commands?.map { given.indexOf(it.id) }}, ended ${given.indices.filter { given[it] in ends.keys }.takeLast(12)}"
        process = Process()
        core.start()
        eventually("the next process has a core") { library.look { cores.size } > before }
    }

    private fun tap(kind: Kind = Kind.KeysAgain): Long {
        // The end can come before the number is known here.
        val id = CompletableFuture<Long>()
        core.command(kind) { end -> id.thenAccept { ends.merge(it, listOf(end)) { a, b -> a + b } } }.let(id::complete)
        // Nobody can tap on an app that is gone. One that was still alive has kept it.
        if (process.isAlive) given += id.get()
        return id.get()
    }

    private fun signal(signal: PhoneSignal) {
        if (signal == PhoneSignal.Front) phone.inFront = true
        if (signal == PhoneSignal.Back) phone.inFront = false
        core.signal(signal)
    }

    /** Only stops a test that hangs. No test passes or fails because of how long something takes. */
    private fun eventually(what: String, done: () -> Boolean) {
        val end = System.nanoTime() + 30_000_000_000
        while (!done()) {
            assertTrue("never happened: $what. ${story.joinToString("; ")} The last lines: ${lines.takeLast(5)}", System.nanoTime() < end)
            Thread.sleep(1)
        }
    }

    /** Time goes by in small steps, and everybody does meanwhile what is due. */
    private fun live(span: Long) {
        repeat((span / SECOND).toInt()) {
            phone.advance(SECOND)
            Thread.sleep(1)
        }
    }

    /** Until the core in the library with this number has begun. */
    private fun isOpen(number: Int) = eventually("core $number is open") { library.look { cores.size } >= number }

    private fun everyCommandHasItsEnd() {
        eventually("every command has its end: ${given.filter { it !in ends.keys }.size} of ${given.size} are missing") {
            // The ends of the commands from the last process are there.
            core.before.value?.ends?.value?.keys.orEmpty().let { late -> given.all { it in ends.keys || it in late } }
        }
    }

    @After
    fun exactlyOneEndAndTheSameOrder() {
        process.end()
        phone.close()
        for (id in given) assertEquals("the ends of command ${given.indexOf(id)}", 1, ends[id]?.size)
        for (core in library.cores) {
            val order = core.commands.map { given.indexOf(it.id) }.filter { it >= 0 }
            assertEquals("core ${core.number}", order.sorted(), order)
        }
        assertFalse("a word of the person is in the log", lines.any { "word of the person" in it })
    }

    // ---- The demo ----

    private val demoFolder get() = java.io.File(folder.root, "cache/demo")

    private fun beginsDemo() {
        library.change { offersDemo = true }
        start()
        assertTrue(core.beginDemo())
        eventually("a core for the demo") { library.look { last.config.computers == Computers.Demo } && core.pages.app.value != null }
    }

    @Test
    fun `a demo has folders of its own, and Android hears nothing of it`() {
        beginsDemo()
        val (real, demo) = library.look { cores.first() to last }
        assertTrue("two at the same time", real.isClosed)
        val paths = with(demo.opening) { listOf(config.folder, config.cacheFolder, config.filesFolder, config.voiceFolder, alertsFolder) }
        assertTrue("$paths", paths.all { java.io.File(it).startsWith(demoFolder) })
        assertTrue(core.picturesFolder.startsWith(demoFolder) && core.outgoingFolder.startsWith(demoFolder))
        assertEquals("only the real core has asked", listOf(PhoneQuestion.OpeningState), phone.asked.toList())
        signal(PhoneSignal.Network(NetworkState.None))
        signal(PhoneSignal.Locked)
        signal(PhoneSignal.Back)
        eventually("it's in the back") { library.look { Signal.Back in demo.signals } }
        assertTrue(library.look { demo.signals.none { it is Signal.Network || it == Signal.Locked } })
        assertFalse(NoteFile(folder.root, "1").read() != null)

        core.endDemo()
        eventually("the real core again") { library.look { last.config.computers == Computers.Real && cores.size == 3 } && !core.isDemo.value }
        assertFalse(library.look { last.config.front })
        assertFalse(core.picturesFolder.startsWith(demoFolder))
    }

    @Test
    fun `a demo whose core panics again and again ends by itself, and each panic is noted`() {
        beginsDemo()
        repeat(4) { round ->
            library.change { panicsAt = Moment.BeforeItIsRead }
            core.command(Kind.KeysAgain)
            // The time stands still until it's gone. On a busy machine it would look like one that hangs.
            eventually("panic ${round + 1}") { lines.count { "has stopped" in it } == round + 1 && library.look { cores[round + 1].isClosed } }
            // The next one waits a moment after the last one.
            eventually("the core after it") {
                phone.advance(SECOND)
                library.look { cores.size } > round + 2
            }
        }
        eventually("the first page") { !core.isDemo.value && library.look { last.config.computers == Computers.Real } }
        assertFalse("nobody has to restart the app", core.offersRestart.value)
        assertEquals(0, phone.ends)
    }

    @Test
    fun `without the word of the core there is no demo`() {
        start()
        assertFalse(core.beginDemo())
        core.endDemo()
        assertFalse(core.isDemo.value)
        assertEquals(1, library.look { cores.size })
    }

    @Test
    fun `what a process has left of a demo goes at the next start`() {
        java.io.File(demoFolder, "store/sent.db").apply { parentFile!!.mkdirs() }.writeText("left")
        start()
        assertFalse(demoFolder.exists())
    }

    // ---- Opening ----

    @Test
    fun `a new core begins with the state of the phone and with the page that is shown`() {
        phone.inFront = false
        tap(Kind.Show(View.Home))
        start()
        val first = library.look { last }
        assertFalse(first.config.front)
        assertEquals(View.Home, first.config.view)

        tap(Kind.Show(View.Bell))
        signal(PhoneSignal.Front)
        library.change { panicsAt = Moment.BeforeItIsRead }
        tap()
        isOpen(2)
        val second = library.look { last }
        assertTrue("the state of the first opening", second.config.front)
        assertEquals("the page of the first opening", View.Bell, second.config.view)
        everyCommandHasItsEnd()
    }

    @Test
    fun `what is tapped before the first core is open waits for it, and isn't called a second time`() {
        process.end()
        // The first tap begins the opening by itself, and another thread does it. It mustn't be done before the third one.
        val mayOpen = java.util.concurrent.CountDownLatch(1)
        process = Process(object : Library by library {
            override fun open(opening: ByteArray): Long {
                mayOpen.await()
                return library.open(opening)
            }
        })
        val taps = List(3) { tap() }
        assertEquals("nobody can have answered", 0, ends.size)
        mayOpen.countDown()
        start()
        everyCommandHasItsEnd()
        assertEquals(taps.map { it to false }, library.look { last.commands.map { it.id to it.again } })
    }

    @Test
    fun `every new core hears how the pages fit, before the pages`() {
        val desk = Kind.Layout(Layout.Desk(atChat = false))
        core.command(desk)
        start()
        eventually("the first core knows it") { desk in library.look { last.commands.map { it.kind } } }
        core.command(Kind.Layout(Layout.Desk(atChat = true)))
        library.change { panicsAt = Moment.BeforeItIsRead }
        tap()
        isOpen(2)
        // It's there a moment before anybody has told it anything.
        val heard = { library.look { last.commands.map { it.kind } }.filterIsInstance<Kind.Layout>() }
        eventually("the new core hears it") { heard().isNotEmpty() }
        everyCommandHasItsEnd()
        assertEquals("only the last one", listOf(Kind.Layout(Layout.Desk(atChat = true))), heard())
    }

    @Test
    fun `a signal during the opening reaches the new core`() {
        process.end()
        // While the library opens, signals come in from the main thread.
        process = Process(object : Library by library {
            override fun open(opening: ByteArray): Long {
                core.signal(PhoneSignal.Network(NetworkState.None))
                core.signal(PhoneSignal.TimeChanged)
                return library.open(opening)
            }
        })
        core.start()
        val expected = listOf(Signal.LocalNetwork(true), noAlerts, Signal.Network(null), Signal.TimeChanged)
        eventually("both signals are there") { library.look { cores.lastOrNull()?.signals == expected } }
    }

    @Test
    fun `without an answer about the phone the app opens all the same`() {
        phone.failures = 99
        core.start()
        eventually("a core is open") { phone.advance(SECOND).let { library.look { cores.size } == 1 } }
        assertTrue(library.look { last.config.front })
        assertNull("a guess would say that there's no proxy", library.look { last.config.network })
        phone.failures = 0
    }

    // ---- Panics ----

    @Test
    fun `at a panic in any moment of a command it has one end, and the page stays`() {
        for (moment in Moment.entries) {
            process.end()
            process = Process()
            val before = library.look { cores.size }
            core.start()
            isOpen(before + 1)
            eventually("the page is there") { core.pages.app.value != null }
            tap()
            everyCommandHasItsEnd()
            library.change { panicsAt = moment }
            tap()
            tap()
            tap()
            isOpen(before + 2)
            assertNotNull("the page is gone", core.pages.app.value)
            everyCommandHasItsEnd()
        }
        assertEquals("the app has ended itself", 0, phone.ends)
    }

    @Test
    fun `what another core has got is marked, and only the newest page and draft goes on`() {
        start()
        library.change { last.hangs = true }
        val field = Field.Fonso(FonsoId("a"))
        tap(Kind.Draft(field, "a", edition = 0, cursor = null, answers = null, urgent = false))
        tap(Kind.Show(View.Bell))
        val other = tap(Kind.Draft(Field.Room(RoomId("a")), "another field", edition = 0, cursor = null, answers = null, urgent = false))
        tap(Kind.Draft(field, "ab", edition = 0, cursor = null, answers = null, urgent = false))
        val dock = tap(Kind.Dock(DockCommand.Touched(true)))
        val shown = tap(Kind.Show(View.Home))
        val draft = tap(Kind.Draft(field, "abc", edition = 0, cursor = null, answers = null, urgent = false))
        library.change { last.isStopped = true }
        isOpen(2)
        everyCommandHasItsEnd()
        assertEquals(listOf(other, dock, shown, draft), library.look { last.commands.map { it.id } })
        assertTrue(library.look { last.commands.all { it.again } })
    }

    @Test
    fun `the last Fonso that came into the middle is the shown page of the next core`() {
        start()
        library.change { last.hangs = true }
        tap(Kind.Dock(DockCommand.Passes(FonsoId("a"))))
        val last = tap(Kind.Dock(DockCommand.Passes(FonsoId("b"))))
        library.change { this.last.isStopped = true }
        isOpen(2)
        everyCommandHasItsEnd()
        assertEquals(View.Fonso(FonsoId("b")), library.look { this.last.opening.config.view })
        assertEquals(listOf(last), library.look { this.last.commands.map { it.id } })
    }

    @Test
    fun `what means something only to its core ends with it, and somebody hears that`() {
        start()
        library.change { last.hangs = true }
        val given = listOf(tap(Kind.OnRecord(3, OnRecord.Piece(0))), tap(Kind.Account(OnAccount.Delete(OnDeleting.Held(HoldId(1))))), tap(Kind.RemovePhone(7)), tap(Kind.Removing(OnRemoval.Open(8))))
        library.change { last.isStopped = true }
        isOpen(2)
        everyCommandHasItsEnd()
        for (one in given) assertEquals(listOf<End>(End.Refused(Refused.Gone)), ends[one])
        assertEquals(emptyList<Long>(), library.look { last.commands.map { it.id } })
    }

    @Test
    fun `panics that come back are slowed down, then without the old answers, and in the end the page stays`() {
        library.opensWithPanic = 4
        tap()
        core.start()
        isOpen(2)
        // The second one within a minute waits.
        eventually("the second panic is known") { lines.any { "wait=5000" in it } }
        assertEquals(2, library.look { cores.size })
        phone.advance(4_999)
        Thread.sleep(20)
        assertEquals("it didn't wait for five seconds", 2, library.look { cores.size })
        phone.advance(1)
        isOpen(3)
        eventually("the third panic is known") { lines.count { "wait=5000" in it } == 2 }
        phone.advance(5 * SECOND)
        isOpen(4)
        assertEquals(listOf(false, false, false, true), library.look { cores.map { it.config.freshCache } })
        eventually("the app offers to start again") { core.offersRestart.value }
        live(HOUR)
        assertEquals(4, library.look { cores.size })
        assertEquals("nobody has tapped", 0, phone.ends)
        assertNotNull(core.pages.app.value)

        // Whatever is tapped now waits for the next process.
        val late = tap()
        core.restart()
        eventually("the process ends") { phone.ends == 1 }
        startAgain()
        everyCommandHasItsEnd()
        assertTrue(late in library.look { last.commands.map { it.id } })
    }

    @Test
    fun `panics that are far apart are each like the first`() {
        start()
        repeat(6) { round ->
            library.change { panicsAt = Moment.AfterTheReply }
            tap()
            isOpen(round + 2)
            live(4 * MINUTE + 1 * SECOND)
        }
        assertFalse(core.offersRestart.value)
        assertTrue(library.look { cores.any { it.config.freshCache } })
    }

    @Test
    fun `a core whose threads don't end is as bad as one that hangs`() {
        start()
        library.change {
            last.leavesThread = true
            last.isStopped = true
        }
        eventually("the app has heard of it") { library.look { last.stopTold == 1 } }
        phone.advance(2 * SECOND)
        Thread.sleep(20)
        assertEquals("two seconds aren't over", 0, phone.ends)
        eventually("the process ends") { phone.advance(1).let { phone.ends == 1 } }
    }

    // ---- Hangs ----

    @Test
    fun `the foreground app restarts if opening never gets an alert list`() {
        val screen = OnTheScreen()
        process.end()
        process = Process(notifications = screen)
        core.start()
        val answer = checkNotNull(screen.looks.poll(30, TimeUnit.SECONDS))
        try {
            // The app is in front since before the answer about the phone, so no signal says so.
            eventually("the foreground app restarts instead of staying on its opening screen") {
                phone.advance(SECOND)
                phone.ends == 1
            }
        } finally {
            answer(OnDisplay(emptyList(), AlertsAre.NotAllowed))
        }
    }

    @Test
    fun `after a hang the next process has the page, the words and all taps`() {
        val words = FieldWords(ComputerKey("c"), Field.Fonso(FonsoId("a")), "not sent yet", 5)
        core.onScreen = { ScreenNote("fonso", "row 7", listOf(words)) }
        start()
        library.change { last.hangs = true }
        val taps = List(5) { tap() }
        live(39 * SECOND)
        assertEquals(0, phone.ends)
        live(4 * SECOND)
        eventually("the process ends") { phone.ends == 1 }
        startAgain()
        eventually("the note was read") { core.before.value != null }
        val before = core.before.value!!
        assertEquals(ScreenNote("fonso", "row 7", listOf(words)), before.screen)
        assertTrue(before.endedItself)
        assertTrue("the note is from just now", core.timeOfDay() - before.at!! in 0..5 * SECOND)
        everyCommandHasItsEnd()
        assertEquals(taps.map { it to true }, library.look { last.commands.map { it.id to it.again } })
        eventually("the note is gone when all have their end") { !folder.root.resolve("note").exists() }
    }

    @Test
    fun `the second time within ten minutes the page stays, and a core that wakes up is used again`() {
        fun hangs() {
            library.change { last.hangs = true }
            live(45 * SECOND)
        }
        start()
        hangs()
        eventually("the process ends") { phone.ends == 1 }
        startAgain()
        live(2 * MINUTE)
        tap()
        hangs()
        eventually("the app offers to start again") { core.offersRestart.value }
        val during = tap()
        live(5 * MINUTE)
        assertEquals("it has ended itself twice", 1, phone.ends)

        library.change {
            last.wakesUp()
        }
        eventually("the core is used again") { !core.offersRestart.value }
        eventually("the tap from meanwhile has its end") { during in ends.keys }

        hangs()
        eventually("the app offers to start again") { core.offersRestart.value }
        core.restart()
        eventually("the process ends") { phone.ends == 2 }
        startAgain()
        eventually("the note was read") { core.before.value != null }
        assertFalse("the person has ended it", core.before.value!!.endedItself)
        // Ten minutes after the app has ended itself, it may do so again. The person's tap doesn't count.
        live(3 * MINUTE)
        hangs()
        eventually("the process ends") { phone.ends == 3 }
        startAgain()
        everyCommandHasItsEnd()
    }

    @Test
    fun `when the note can't be written, only the person ends the process`() {
        start()
        // A folder in the place of the file, so that nobody can write it.
        folder.root.resolve("note.next/something").mkdirs()
        library.change { last.hangs = true }
        val tap = tap()
        live(45 * SECOND)
        eventually("the app offers to start again") { core.offersRestart.value }
        assertEquals(0, phone.ends)
        core.restart()
        eventually("the process ends") { phone.ends == 1 }
        // Nothing could be saved. That's what this test is about, and not that the tap is gone.
        given -= tap
    }

    /** No command holds a secret yet. The note is ready for the first one: it names the command and nothing of it. */
    @Test
    fun `a command with a secret from before the restart wasn't sent, and no core hears of it`() {
        val commands = listOf(NotedCommand(5, null))
        NoteFile(folder.root, "1").write(Note(emptyList(), "1", "", "", 5, false, null, commands))
        start()
        eventually("its end") { core.before.value?.ends?.value == mapOf<Long, End>(5L to End.NotSent) }
        assertTrue(library.look { last.commands.none { it.id == 5L } })
    }

    /** The main thread is what delivers, and it may be busy when the process ends. */
    @Test
    fun `a reply that nobody has heard before the process ended comes again in the next one`() {
        val waiting = ArrayList<Runnable>()
        process.end()
        process = Process(deliver = { waiting += it })
        start()
        val tap = tap()
        eventually("the core has replied") { waiting.isNotEmpty() }
        core.restart()
        eventually("the process ends") { phone.ends == 1 }
        startAgain()
        eventually("the end of the command") { core.before.value?.ends?.value?.keys == setOf(tap) }
        assertEquals("it was done twice", 1, library.look { done.getValue(tap) })
    }

    // ---- In the back ----

    @Test
    fun `an hour in the back is no hang, however Android freezes the app`() {
        start()
        live(MINUTE)
        signal(PhoneSignal.Back)
        live(MINUTE)
        // A frozen app gets no time at all, and sees the hour all at once.
        phone.advance(HOUR)
        phone.sleepsFor(HOUR)
        signal(PhoneSignal.Front)
        live(10 * MINUTE)
        // The order in which Android sometimes says it: the time has passed before the return is known.
        signal(PhoneSignal.Back)
        phone.advance(HOUR)
        signal(PhoneSignal.Front)
        signal(PhoneSignal.Back)
        signal(PhoneSignal.Front)
        live(MINUTE)
        assertEquals(0, phone.ends)
        assertFalse(core.offersRestart.value)
        assertEquals(1, library.look { cores.size })
    }

    @Test
    fun `a core that has hung in the back is found after the return`() {
        start()
        signal(PhoneSignal.Back)
        library.change { last.hangs = true }
        live(5 * MINUTE)
        assertEquals("nobody counts in the back", 0, phone.ends)
        signal(PhoneSignal.Front)
        live(39 * SECOND)
        assertEquals("the time counts anew from the return", 0, phone.ends)
        live(5 * SECOND)
        eventually("the process ends") { phone.ends == 1 }
    }

    @Test
    fun `when Android ends the app in the back, the place and the taps are there again`() {
        core.onScreen = { ScreenNote("bell", "", emptyList()) }
        start()
        library.change { last.hangs = true }
        val tap = tap()
        signal(PhoneSignal.Back)
        val file = NoteFile(folder.root, "1")
        eventually("the note is there") { file.read()?.commands?.map { it.id } == listOf(tap) }
        assertNull("this isn't an end by the app itself", file.read()?.restartedAt)
        phone.inFront = true
        startAgain()
        everyCommandHasItsEnd()
        assertEquals("bell", core.before.value?.screen?.page)
        assertFalse("Android has ended it", core.before.value!!.endedItself)
        assertNotNull(core.before.value?.at)

        // A return to the front makes the note old. Nobody may read it after that.
        signal(PhoneSignal.Back)
        eventually("the note is there") { file.read() != null }
        signal(PhoneSignal.Front)
        eventually("the note is gone") { file.read() == null }
        phone.inFront = true
    }

    // ---- The rest of the border ----

    @Test
    fun `a key is gone from memory once it has crossed`() {
        start()
        val key = ByteArray(32) { 7 }
        library.change { last.out += Given.Question(Question(5, Ask.WrapKey(Bytes(key)))) }
        eventually("the answer has crossed") { library.look { last.commands.any { it.kind is Kind.Answer } } }
        val question = phone.asked.filterIsInstance<PhoneQuestion.WrapKey>().single()
        eventually("the arrays of the question") { library.look { given.all { it.isWiped() } } && question.key.isWiped() }
        eventually("the arrays of the answer") { library.look { arrays.all { it.isWiped() } } }
    }

    @Test
    fun `an answer of Android for an earlier core goes nowhere`() {
        start()
        library.change { last.out += Given.Question(Question(5, Ask.WrapKey(Bytes(ByteArray(32))))) }
        library.change { last.isStopped = true }
        isOpen(2)
        live(3 * SECOND)
        assertTrue(library.look { cores[1].commands.none { it.kind is Kind.Answer } })
    }

    @Test
    fun `a batch that can't be read is asked for as a whole, but not for ever`() {
        start()
        library.change { last.out += home(9, isWhole = false) }
        eventually("the whole page has come") { core.pages.home.value?.revision == 100L }
        assertTrue(lines.any { "Home" in it && "can't be read" in it })

        // When the whole page can't be read either, the last one stays.
        library.change {
            canGiveWhole = false
            last.out += app(10)
        }
        library.change { last.out += home(11, isWhole = false, isBroken = true) }
        eventually("the core was asked once more") { library.look { asked.size } == 2 }
        live(MINUTE)
        assertEquals(2, library.look { asked.size })
        assertEquals(100L, core.pages.home.value?.revision)
        assertEquals("nothing else is held up", 10L, core.pages.app.value?.revision)
    }

    // ---- What Android shows over the app ----

    private val check = Ask.Check(Check(CardText("Really?", CardAt.Piece), Who.NotNamed, ComputerPlace.On("Workshop"), CardText("Yes", CardAt.Piece), CheckAbout.TheCard),
        io.cortexkit.alfonso.bridge.approvalwords.CheckWords(io.cortexkit.alfonso.bridge.approvalwords.CheckTitle.Card(CardText("Really?", CardAt.Piece)),
            io.cortexkit.alfonso.bridge.sentences.Sentence(io.cortexkit.alfonso.bridge.sentences.Language.English, emptyList())))
    private val signIn = Ask.SignIn(io.cortexkit.alfonso.bridge.join.Ask.Google(Secret("nonce")))

    private fun answers() = library.look { last.commands.map { it.kind }.filterIsInstance<Kind.Answer>() }

    @Test
    fun `several sheets are open at once, beside the questions to the phone, and each gets one answer`() {
        start()
        library.change {
            last.out += Given.Question(Question(1, check))
            last.out += Given.Question(Question(2, signIn))
            last.out += Given.Question(Question(3, Ask.NewProofKey("release-1", Bytes(ByteArray(32)))))
            last.out += Given.Question(Question(4, Ask.Sign("release-1", Bytes(ByteArray(32)))))
        }
        eventually("both sheets are open") { core.sheets.value.size == 2 }
        eventually("the keys didn't wait for them") { answers().size == 2 }
        assertEquals(
            listOf(
                Kind.Answer(3, Answer.Proof(ProofAnswer.Chain(listOf(Bytes(byteArrayOf(1)), Bytes(byteArrayOf(2)))))),
                Kind.Answer(4, Answer.Proof(ProofAnswer.Signature(Bytes(byteArrayOf(3))))),
            ),
            answers(),
        )
        val (person, google) = core.sheets.value
        (google as Sheet.SignIn).answer(AndroidAnswer.Cancelled)
        google.answer(AndroidAnswer.NotAvailable)
        assertEquals("the other one is still open", listOf(person), core.sheets.value)
        val signature = checkNotNull((person as Sheet.CheckPerson).begins())
        phone.released += signature
        person.confirmed(signature)
        person.cancelled()
        assertEquals(emptyList<Sheet>(), core.sheets.value)
        eventually("the check is answered") { answers().size == 4 }
        assertEquals(listOf(Kind.Answer(2, Answer.SignIn(AndroidAnswer.Cancelled)), Kind.Answer(1, Answer.Checked(Checked.Verified))), answers().drop(2))
    }

    /** The person has passed the check, but perhaps nobody wants it any more. */
    private fun PersonSheet.passes() {
        val signature = checkNotNull(begins())
        phone.released += signature
        confirmed(signature)
    }

    private fun asksForACheck(number: Long, ask: Ask = check): PersonSheet {
        library.change { last.out += Given.Question(Question(number, ask)) }
        eventually("the sheet is open") { core.sheets.value.size == 1 }
        return core.sheets.value.single() as PersonSheet
    }

    /** A computer believes "verified" without asking further. So a page of Android's that only says it must not be enough. */
    @Test
    fun `nobody is verified when Android hasn't released the signature`() {
        start()
        val asks = listOf(check, Ask.CheckFor(CheckFor.DeleteHistory(ComputerName("home-pc", null))), Ask.CheckToRun("Clear the chat"))
        for ((at, ask) in asks.withIndex()) {
            val sheet = asksForACheck(at + 1L, ask)
            sheet.confirmed(checkNotNull(sheet.begins()))
            eventually("it's answered") { answers().size == at + 1 }
            assertEquals(Kind.Answer(at + 1L, Answer.Failed), answers().last())
        }
        // One that was released for another check counts for nothing the second time.
        val sheet = asksForACheck(4)
        val signature = checkNotNull(sheet.begins())
        phone.released += signature
        sheet.confirmed(signature)
        eventually("this one is real") { answers().lastOrNull() == Kind.Answer(4, Answer.Checked(Checked.Verified)) }
        asksForACheck(5).confirmed(signature)
        eventually("it's answered") { answers().size == 5 }
        assertEquals(Kind.Answer(5, Answer.Failed), answers().last())
    }

    @Test
    fun `a check can end in four other ways`() {
        start()
        asksForACheck(1).cancelled()
        asksForACheck(2).failed()
        asksForACheck(3).notPossible(NoCheck.Other)
        phone.whyNoCheck = PhoneAnswer.NoScreenLock
        assertNull(asksForACheck(4).begins())
        phone.whyNoCheck = PhoneAnswer.CantCheckNow
        assertNull(asksForACheck(5).begins())
        phone.whyNoCheck = PhoneAnswer.Failed("java.security.ProviderException")
        assertNull(asksForACheck(6).begins())
        assertEquals(
            listOf(
                Answer.Checked(Checked.Cancelled), Answer.Failed, Answer.Checked(Checked.NotPossible(NoCheck.Other)),
                Answer.Checked(Checked.NotPossible(NoCheck.NoScreenLock)), Answer.Checked(Checked.NotPossible(NoCheck.Other)), Answer.Failed,
            ),
            answers().map { it.answer },
        )
        assertTrue("the record names the exception", lines.any { it == "BeginCheck: java.security.ProviderException" })
    }

    @Test
    fun android10BiometricsReasonsCrossTheBridge() {
        for ((phone, key, check) in listOf(
            Triple(PhoneAnswer.NoFinger, ApprovalKeyIs.NoFinger, NoCheck.NoFinger),
            Triple(PhoneAnswer.NoSensor, ApprovalKeyIs.NoSensor, NoCheck.NoSensor),
        )) {
            assertEquals(Answer.ApprovalKey(key), phone.forCore())
            assertEquals(Answer.Checked(Checked.NotPossible(check)), phone.forCheck())
        }
    }

    @Test
    fun `a sheet that is taken back, or whose core is gone, closes and has no answer`() {
        start()
        library.change { last.out += Given.Question(Question(1, check)) }
        eventually("it's open") { core.sheets.value.size == 1 }
        val first = core.sheets.value.single() as Sheet.CheckPerson
        library.change { last.out += Given.TakeBack(1) }
        eventually("it closes") { core.sheets.value.isEmpty() }
        first.passes()
        library.change { last.out += Given.Question(Question(2, check)) }
        eventually("the second one is open") { core.sheets.value.size == 1 }
        val second = core.sheets.value.single() as Sheet.CheckPerson
        library.change { last.isStopped = true }
        isOpen(2)
        assertEquals(emptyList<Sheet>(), core.sheets.value)
        second.passes()
        library.change { last.out += Given.Question(Question(2, check)) }
        eventually("the next core asks, too, and counts from the beginning again") { core.sheets.value.size == 1 }
        second.cancelled()
        assertEquals("the sheet of the last core closes nothing of this one", 1, core.sheets.value.size)
        assertTrue(library.look { cores.all { core -> core.commands.none { it.kind is Kind.Answer } } })
    }

    @Test
    fun `a file of a web page that Android has deleted is named to the core and asked for once more`() {
        start()
        library.change { pageFiles += listOf(Stored.Folder("one"), Stored.Folder("two")) }
        val found = process.core.pageFile(1, 7, 3) { if (it.name == "one") throw java.io.FileNotFoundException() else it }
        assertEquals(java.io.File(folder.root, "cache/documents/two").name, found?.name)
        assertEquals("documents", found?.parentFile?.name)
        assertEquals(listOf(Signal.DocumentGone("one")), library.look { last.signals.filter { it is Signal.DocumentGone } })
        assertNull("the core has none", process.core.pageFile(1, 7, 3) { it })
    }

    @Test
    fun `the numbers of an earlier core get no file`() {
        start()
        library.change { last.isStopped = true }
        isOpen(2)
        library.change { pageFiles += Stored.Folder("another one") }
        assertNull(core.pageFile(1, 7, 3) { it })
        // It gets its number a moment after the library has opened it.
        eventually("the one of today gets it") { core.pageFile(2, 7, 3) { it }?.name == "another one" }
    }

    // ---- What is open when a core takes the place of another one ----

    private val chat = OpenPage.Chat(OpenChat(FonsoId("a"), Aim.Usual))
    private val document = OpenPage.Document(OpenDocument.Noted(Document.File(FonsoId("a"), "/plan.md")))
    private val inChat = OpenPage.Document(OpenDocument.InChat(4, FileOpens(FileKey.Checksum("00"), null, null)))
    private val step = OpenPage.Step(OpenStep(4, "call-1"))

    /** What the second core was opened with, and what it was told then. */
    private fun next(vararg given: Kind): Pair<Pair<View, OpenPage?>, List<Kind>> {
        start()
        given.forEach { tap(it) }
        everyCommandHasItsEnd()
        library.change { last.isStopped = true }
        isOpen(2)
        eventually("it has given its first page") { core.pages.app.value?.core == 2 }
        return library.look { (last.config.view to last.config.open) to last.commands.map { it.kind } }
    }

    @Test
    fun `a chat lies under its document again`() {
        val (first, then) = next(Kind.Open(chat), Kind.Open(document))
        assertEquals(View.Chat to chat, first)
        assertEquals(listOf<Kind>(Kind.Open(document)), then)
    }

    @Test
    fun `the transcript under a step comes back but the step ends with its core`() {
        val work = OpenPage.Transcript(OpenTranscript(ComputerKey("a"), "claude-code", "session-1", "Handout", FonsoId("a")))
        assertTrue("the title doesn't go in the restart note", Kind.Open(work).isSecret)
        assertFalse("the title doesn't go in the record", work.toString().contains("Handout"))
        assertEquals((View.Chat to work) to emptyList<Kind>(), next(Kind.Open(work), Kind.Open(step)))
    }

    @Test
    fun `a chat that was shown again is opened again`() {
        assertEquals((View.Chat to chat) to emptyList<Kind>(), next(Kind.Open(chat), Kind.Open(document), Kind.Show(View.Chat)))
    }

    @Test
    fun `a step ends with its core, and the chat below comes back`() {
        assertEquals((View.Chat to chat) to emptyList<Kind>(), next(Kind.Open(chat), Kind.Open(step)))
        assertNull(core.pages.step.value)
    }

    @Test
    fun `a file that was tapped in a chat ends with its core, too`() {
        assertEquals((View.Chat to chat) to emptyList<Kind>(), next(Kind.Open(chat), Kind.Open(inChat)))
    }

    @Test
    fun `a page that covers nothing leaves nothing open`() {
        assertEquals((View.Home to null) to emptyList<Kind>(), next(Kind.Open(chat), Kind.Open(document), Kind.Show(View.Home)))
    }

    @Test
    fun `a step that no core has opened is refused by the next one's keeper`() {
        start()
        tap(Kind.Open(chat))
        everyCommandHasItsEnd()
        library.change { last.hangs = true }
        val opens = tap(Kind.Open(step))
        library.change { last.isStopped = true }
        isOpen(2)
        everyCommandHasItsEnd()
        assertEquals(listOf<End>(End.Refused(Refused.Gone)), ends[opens])
        assertTrue(library.look { last.commands.none { it.kind == Kind.Open(step) } })
    }

    @Test
    fun `the text of an approval goes with its page, and none that was on its way comes back`() {
        TestHooks.begin(13)
        val approvals = generateSequence { (Reader().next(TestHooks.change()).next.given as Given.Batch).batch }
        val batch = approvals.first { (it.content as? Content.Approval)?.text != null }
        start()
        // Shown and not opened, because the name of the approval makes no difference here.
        tap(Kind.Show(View.Approval))
        library.change { last.out += Given.Batch(batch) }
        eventually("the text is there") { core.pages.approval.value?.text != null }
        tap(Kind.Show(View.Home))
        assertNull(core.pages.approval.value)
        library.change {
            last.out += Given.Batch(batch)
            last.out += app(200)
        }
        eventually("the late one was read") { core.pages.app.value?.revision == 200L }
        assertNull(core.pages.approval.value)
    }

    private fun asksForASignature(number: Long): Sheet.SignApproval {
        val ask = Ask.SignApproval("approval-1", Prompt.Account(PromptFor.ApproveDevice), null, Bytes(byteArrayOf(1, 2)))
        library.change { last.out += Given.Question(Question(number, ask)) }
        eventually("the sheet is open") { core.sheets.value.size == 1 }
        return core.sheets.value.single() as Sheet.SignApproval
    }

    private fun PromptSheet.begins(): Signature? =
        CompletableFuture<Signature?>().also { begun -> open { begun.complete(it) } }.get(30, TimeUnit.SECONDS)

    @Test
    fun `the approval key signs once after the person has confirmed, and a prompt can be opened again before`() {
        val signature = Signature.getInstance("SHA256withECDSA")
        phone.approvalKey = signature
        start()
        val sheet = asksForASignature(1)
        assertEquals(Prompt.Account(PromptFor.ApproveDevice), sheet.what)
        assertSame(signature, sheet.begins())
        // Android has made the screen anew, and with it the prompt.
        assertSame(signature, sheet.begins())
        assertEquals(emptyList<Kind.Answer>(), answers())
        sheet.confirmed(signature)
        sheet.confirmed(signature)
        sheet.cancelled()
        assertEquals(emptyList<Sheet>(), core.sheets.value)
        eventually("the signature is there") { answers().isNotEmpty() }
        assertEquals(1, phone.asked.count { it is PhoneQuestion.FinishApproval })
        assertEquals(listOf(Kind.Answer(1, Answer.Signed(Bytes(byteArrayOf(1, 2, 9))))), answers())

        asksForASignature(2).cancelled()
        asksForASignature(3).failed()
        assertEquals(listOf(Kind.Answer(2, Answer.Cancelled), Kind.Answer(3, Answer.Failed)), answers().drop(1))
    }

    @Test
    fun `an approval key that is gone closes the prompt before it opens`() {
        start()
        assertNull(asksForASignature(1).begins())
        assertEquals(emptyList<Sheet>(), core.sheets.value)
        assertEquals(listOf(Kind.Answer(1, Answer.Gone)), answers())
    }

    /** Otherwise the message would wait for minutes, because the core gives Android time for it. */
    @Test
    fun `a photo that should be smaller goes as it is`() {
        start()
        val photo = SmallerPhoto(File(FileId("f"), "f.jpg", "fox.jpg", "image/jpeg", 5, "00", 4_000), maxBytes = 1, maxSide = null)
        library.change { last.out += Given.Question(Question(1, Ask.MakeSmaller(photo))) }
        eventually("it's answered") { answers() == listOf(Kind.Answer(1, Answer.Smaller(null))) }
    }

    /** Nobody sees anything of this key, and it knows nothing of a screen lock. So each other answer is a failure. */
    @Test
    fun `the key for taps is made and signs without a sheet`() {
        start()
        val message = Bytes(byteArrayOf(1, 2))
        fun asks(number: Long, ask: Ask): Answer {
            library.change { last.out += Given.Question(Question(number, ask)) }
            eventually("the answer to $number") { answers().any { it.question == number } }
            return answers().single { it.question == number }.answer
        }
        fun makes(number: Long) = asks(number, Ask.TapKey("tap-1", Bytes(ByteArray(32))))
        fun signs(number: Long) = asks(number, Ask.SignByTap("tap-1", message))
        assertEquals(Answer.ApprovalKey(ApprovalKeyIs.There(Bytes(byteArrayOf(4)), listOf(Bytes(byteArrayOf(5))))), makes(1))
        assertEquals(Answer.Signed(Bytes(byteArrayOf(6))), signs(2))
        assertEquals(message, Bytes(phone.asked.filterIsInstance<PhoneQuestion.SignByTap>().single().message))
        phone.tapKeyMade = PhoneAnswer.NoScreenLock
        assertEquals(Answer.Failed, makes(3))
        phone.tapSigned = PhoneAnswer.KeyGone
        assertEquals(Answer.Gone, signs(4))
        phone.tapSigned = PhoneAnswer.NoApprovalKey
        assertEquals(Answer.Failed, signs(5))
        assertEquals("nobody sees anything of it", emptyList<Sheet>(), core.sheets.value)
    }

    /** Android starts the process for it, so there's no core yet, and the job waits for the end of the command. */
    @Test
    fun `a job of Android's opens the first core and hears its end`() {
        val ends = ArrayList<End>()
        val job = core.command(Kind.SendWhatWaits) { ends += it }
        eventually("its end") { ends == listOf<End>(End.Done) }
        assertEquals(listOf(job), library.look { last.commands.filter { it.kind == Kind.SendWhatWaits }.map { it.id } })
        core.workEnds()
        eventually("the core has heard it") { library.look { Signal.WorkEnds in last.signals } }
    }

    private fun ByteArray.isWiped() = all { it == 0.toByte() }

    /** Somebody can have saved the file a moment before its page was closed, and then it's saved. */
    @Test
    fun `a page of Android for a feature is answered also after it was taken back, and nothing of a file stays`() {
        start()
        val file = ByteArray(100_000) { 7 }
        val save = Ask.ForAFeature(AskAndroid.SaveFile("a file", WipedBytes(Bytes(file))))
        val open = Ask.ForAFeature(AskAndroid.OpenFile(most = 9))
        library.change { listOf(save, open).forEachIndexed { at, ask -> last.out += Given.Question(Question(at + 1L, ask)) } }
        eventually("both are open") { core.sheets.value.size == 2 }
        val (saving, opening) = core.sheets.value.map { it as Sheet.ForAFeature }
        assertEquals(save.what, saving.what)
        eventually("the bytes in which it came") { library.look { given.all { it.isWiped() } } }

        library.change { last.out += Given.TakeBack(1) }
        eventually("it closes") { core.sheets.value == listOf(opening) }
        saving.answer(AndroidEnd.Saved)
        saving.answer(AndroidEnd.Cancelled)
        val chosen = ByteArray(9) { 5 }
        opening.answer(AndroidEnd.Opened(WipedBytes(Bytes(chosen))))
        val expected = listOf(Kind.Answer(1, Answer.ForAFeature(AndroidEnd.Saved)), Kind.Answer(2, Answer.ForAFeature(AndroidEnd.Opened(WipedBytes(Bytes(ByteArray(9) { 5 }))))))
        assertEquals(expected, answers())
        assertTrue((saving.what as AskAndroid.SaveFile).bytes.bytes.array.isWiped())
        assertTrue(chosen.isWiped())
        assertTrue(library.look { arrays.all { it.isWiped() } })
        assertEquals(emptyList<Sheet>(), core.sheets.value)
    }

    /** The main thread was busy for a moment. The feature waits for the answer all the same. */
    @Test
    fun `a page of Android for a feature that was taken back at once can still be answered`() {
        start()
        val file = ByteArray(9) { 7 }
        library.change {
            last.out += Given.Question(Question(1, Ask.ForAFeature(AskAndroid.SaveFile("a file", WipedBytes(Bytes(file))))))
            last.out += Given.TakeBack(1)
        }
        val sheet = runBlocking { withTimeout(MINUTE) { core.featureSheets.first() } }
        eventually("it isn't open any more") { core.sheets.value.isEmpty() }
        sheet.answer(AndroidEnd.Cancelled)
        assertEquals(listOf(Kind.Answer(1, Answer.ForAFeature(AndroidEnd.Cancelled))), answers())
        assertTrue((sheet.what as AskAndroid.SaveFile).bytes.bytes.array.isWiped())
    }

    @Test
    fun `a page of Android whose core has ended is answered to nobody, and its bytes go all the same`() {
        start()
        library.change { last.out += Given.Question(Question(1, Ask.ForAFeature(AskAndroid.OpenFile(most = 9)))) }
        eventually("it's open") { core.sheets.value.size == 1 }
        val opening = core.sheets.value.single() as Sheet.ForAFeature
        library.change { last.isStopped = true }
        isOpen(2)
        assertEquals(emptyList<Sheet>(), core.sheets.value)
        val chosen = ByteArray(9) { 5 }
        opening.answer(AndroidEnd.Opened(WipedBytes(Bytes(chosen))))
        assertTrue(chosen.isWiped())
        assertTrue(library.look { cores.all { core -> core.commands.none { it.kind is Kind.Answer } } })
    }

    /** Every core counts its questions from the beginning. If the wrong sheet closed, the new core would wait for ever. */
    @Test
    fun `a late answer to a page of an ended core leaves the page of the next core with the same number open`() {
        start()
        val question = Given.Question(Question(1, Ask.ForAFeature(AskAndroid.OpenFile(most = 9))))
        library.change { last.out += question }
        eventually("it's open") { core.sheets.value.size == 1 }
        val old = core.sheets.value.single() as Sheet.ForAFeature
        library.change { last.isStopped = true }
        isOpen(2)
        library.change { last.out += question }
        eventually("the next one is open") { core.sheets.value.size == 1 }
        val new = core.sheets.value.single() as Sheet.ForAFeature

        old.answer(AndroidEnd.Failed)
        assertEquals(listOf<Sheet>(new), core.sheets.value)
        new.answer(AndroidEnd.Cancelled)
        assertEquals(listOf(Kind.Answer(1, Answer.ForAFeature(AndroidEnd.Cancelled))), answers())
        assertEquals(emptyList<Sheet>(), core.sheets.value)
    }

    /** Nobody collects them until the end. A call costs money, so it mustn't go on when its core is gone. */
    @Test
    fun `the orders for a call come in their order, and a core that ends in the middle of one hangs up`() {
        start()
        val call = CallNumber(high = 1, low = 2)
        val orders = listOf(CallOrder.HangUpAll, CallOrder.Prepare(call, FonsoId("a"), "Quill"), CallOrder.Activate(call))
        library.change { orders.forEach { last.out += Given.Call(it) } }
        core.says(CallReport.Active(call))
        eventually("the core has heard it") { library.look { Signal.Call(CallReport.Active(call)) in last.signals } }
        eventually("the core has given all of it") { library.look { last.out.isEmpty() } }
        library.change { last.isStopped = true }
        isOpen(2)
        library.change {
            last.out += Given.Call(CallOrder.HangUpAll)
            last.isStopped = true
        }
        // The second panic in a row has a pause behind it.
        eventually("the pause has begun") { lines.count { "the core has stopped" in it } == 2 }
        live(6 * SECOND)
        isOpen(3)
        library.change { last.out += Given.Call(CallOrder.HangUp(call)) }
        val all = runBlocking { withTimeout(MINUTE) { core.callOrders.take(6).toList() } }
        assertEquals("one from here, one of the second core, and none after that", orders + CallOrder.HangUpAll + CallOrder.HangUpAll + CallOrder.HangUp(call), all)
    }

    /** Nobody collects them until the end, and still each is there. A core that is gone can't stop the recorder any more. */
    @Test
    fun `the orders to the recorder come once and in their order, and a core that ends stops what runs`() {
        start()
        fun record(name: String) = RecorderOrder.Record(RecordingId(name), "/voice/$name")
        val done = listOf(record("a"), RecorderOrder.Stop(RecordingId("a")), record("b"), RecorderOrder.Stop(RecordingId("b")))
        library.change { done.forEach { last.out += Given.Recorder(it) } }
        library.change { last.out += Given.Recorder(record("c")) }
        eventually("the core has given all of it") { library.look { last.out.isEmpty() } }
        library.change { last.isStopped = true }
        isOpen(2)
        // It comes after everything of the first core.
        library.change { last.out += Given.Recorder(record("d")) }
        val orders = runBlocking { withTimeout(MINUTE) { core.recorderOrders.take(done.size + 3).toList() } }
        assertEquals(done + listOf(record("c"), RecorderOrder.Stop(RecordingId("c")), record("d")), orders)
    }

    @Test
    fun `a smaller photo is answered once`() {
        start()
        val photo = SmallerPhoto(File(FileId("f"), "f.jpg", "fox.jpg", "image/jpeg", 5, "00", 4_000), maxBytes = 1, maxSide = null)
        val smaller = photo.file.copy(storedAs = "g.jpg", size = 1)
        core.photoMaker = PhotoMaker { asked, then ->
            assertEquals(photo, asked)
            then(smaller)
            then(null)
        }
        library.change { last.out += Given.Question(Question(1, Ask.MakeSmaller(photo))) }
        eventually("it's answered") { answers() == listOf(Kind.Answer(1, Answer.Smaller(smaller))) }
        core.photoMaker = PhotoMaker { _, _ -> error("it can't") }
        library.change { last.out += Given.Question(Question(2, Ask.MakeSmaller(photo))) }
        eventually("it's answered") { answers().last() == Kind.Answer(2, Answer.Smaller(null)) }
        assertEquals(2, answers().size)
    }

    @Test
    fun `a tapped alert leads to its card, also when the core or the screen begins anew`() {
        start()
        val card = CardId(io.cortexkit.alfonso.bridge.devices.Kind.Device, "a card")
        library.change { last.out += Given.Show(Place.Page(card)) }
        eventually("the screen can go there") { core.goTo.value == Place.Page(card) }
        library.change { last.isStopped = true }
        isOpen(2)
        assertEquals(View.Account to OpenPage.Card(card), library.look { last.config.view to last.config.open })
        assertEquals("nobody has gone there yet", Place.Page(card), core.goTo.value)
        core.went(Place.Bell)
        assertEquals("that was another one", Place.Page(card), core.goTo.value)
        core.went(Place.Page(card))
        assertNull(core.goTo.value)
    }

    // ---- Secrets, and the end of an account ----

    @Test
    fun `what signs the person in goes to the next core, and never on the storage`() {
        start()
        library.change { last.hangs = true }
        val secret = "0123-secret"
        val returned = tap(Kind.Joining(OnJoining.Returned(Secret(secret))))
        signal(PhoneSignal.Back)
        val file = NoteFile(folder.root, "1")
        eventually("the note is there") { file.read()?.commands?.map { it.id } == listOf(returned) }
        assertNull("only its number is in it", file.read()?.commands?.single()?.bytes)
        assertFalse(secret in String(folder.root.resolve("note").readBytes(), Charsets.ISO_8859_1))
        signal(PhoneSignal.Front)
        library.change { last.isStopped = true }
        isOpen(2)
        everyCommandHasItsEnd()
        assertEquals(Kind.Joining(OnJoining.Returned(Secret(secret))), library.look { last.commands.single().kind })
        assertFalse(lines.any { secret in it })
    }

    @Test
    fun `an artifact label stays out of the restart note`() {
        start()
        library.change { last.hangs = true }
        val target = Target.Artifact("art_1", "reports.example")
        val command = Kind.Open(OpenPage.Document(OpenDocument.OnBoard(FonsoId("one"), target)))
        val id = tap(command)
        signal(PhoneSignal.Back)
        val note = NoteFile(folder.root, "1")
        eventually("the note names the opening") { note.read()?.commands?.map { it.id } == listOf(id) }
        assertNull(note.read()?.commands?.single()?.bytes)
        signal(PhoneSignal.Front)
        library.change { last.isStopped = true }
        isOpen(2)
        everyCommandHasItsEnd()
    }

    @Test
    fun `a content report is private and never goes to the next core`() {
        start()
        library.change { last.hangs = true }
        val report = ContentReport("013456789abcdef0013456789abcdef0", ReportReason.Other, "report words", "report note")
        val kind = Kind.ReportContent(report)
        assertTrue(kind.isSecret)
        val id = tap(kind)
        val retained = tap(Kind.KeysAgain)
        signal(PhoneSignal.Back)
        val note = NoteFile(folder.root, "1")
        eventually("the note keeps only the other command") { note.read()?.commands?.map { it.id } == listOf(retained) }
        val bytes = String(folder.root.resolve("note").readBytes(), Charsets.ISO_8859_1)
        for (text in listOf(report.id, report.words, report.note)) {
            assertFalse(text in bytes || text in kind.toString() || text in report.toString() || lines.any { text in it })
        }
        signal(PhoneSignal.Front)
        library.change { last.isStopped = true }
        isOpen(2)
        everyCommandHasItsEnd()
        assertEquals(listOf<End>(End.Refused(Refused.Gone)), ends[id])
        assertEquals(listOf(retained), library.look { last.commands.map { it.id } })
    }

    @Test
    fun `a content report does not wait for a core or for the app to return`() {
        val kind = Kind.ReportContent(ContentReport("013456789abcdef0013456789abcdef0", ReportReason.Other, "report words", ""))
        val tooEarly = tap(kind)
        eventually("the report was refused") { ends[tooEarly] == listOf(End.ContentReported(ReportStatus.Failed)) }
        assertTrue(library.look { cores.isEmpty() })
        start()
        signal(PhoneSignal.Back)
        val inBack = tap(kind)
        eventually("the report was refused in the background") { ends[inBack] == listOf(End.ContentReported(ReportStatus.Failed)) }
        signal(PhoneSignal.Front)
        assertTrue(library.look { last.commands.none { it.kind is Kind.ReportContent } })
    }

    @Test
    fun `an input on an open page has no end, and no other core gets it`() {
        start()
        library.change { last.hangs = true }
        var ends = 0
        core.command(Kind.OnPage(7, PageInput.Question(OnQuestion.AskBack(1)))) { ends++ }
        library.change { last.isStopped = true }
        isOpen(2)
        live(SECOND)
        assertEquals(0, ends)
        assertTrue(library.look { cores[0].commands.size == 1 && cores[1].commands.isEmpty() })
    }

    @Test
    fun `when the phone leaves its account, nothing of it stays, and the next core begins at home`() {
        core.onScreen = { ScreenNote("fonso", "row 7", listOf(FieldWords(ComputerKey("c"), Field.Fonso(FonsoId("a")), "old words", 5))) }
        start()
        tap(Kind.Show(View.Bell))
        everyCommandHasItsEnd()
        library.change { last.hangs = true }
        val old = AtomicInteger()
        core.command(Kind.ForgetLost) { old.incrementAndGet() }
        library.change { last.out += Given.DeleteTheOld(listOf("release-1", "release-2")) }
        library.change { last.out += Given.StartOver }
        isOpen(2)
        assertEquals(listOf(listOf("release-1", "release-2")), phone.deleted.toList())
        eventually("the screens hear of it") { core.leftAccounts.value == 1 }
        assertEquals(View.Home, library.look { last.config.view })
        assertNull(core.onScreen())
        tap()
        everyCommandHasItsEnd()
        assertEquals("a command of the old account", 1, library.look { last.commands.size })
        assertEquals(0, old.get())
        // It counts as no failure: three panics can still follow before the app gives up.
        assertFalse(library.look { last.config.freshCache })
        assertFalse(core.offersRestart.value)
        signal(PhoneSignal.Back)
        eventually("the next note") { NoteFile(folder.root, "1").read() != null }
        assertEquals(emptyList<FieldWords>(), NoteFile(folder.root, "1").read()?.words)
    }

    @Test
    fun `each core hears what the network costs before anything else, and the sizes as they are then`() {
        phone.network = NetworkState.Connected(setOf(1), emptySet(), isMetered = false, proxy = null)
        start()
        val beginning = listOf(Signal.Metered(false), Signal.LocalNetwork(true), noAlerts)
        eventually("the first core has heard it") { library.look { last.signals.toList() } == beginning }
        core.sizesAre(SIZES.copy(dock = 200))
        library.change { last.isStopped = true }
        isOpen(2)
        eventually("the second core has heard it") { library.look { last.signals.toList() } == beginning }
        assertEquals(200L, library.look { last.config.sizes.dock })
        val proxy = io.cortexkit.alfonso.host.PhoneProxy("proxy.example", 8080, listOf("*.example"))
        core.signal(PhoneSignal.Network(NetworkState.Connected(setOf(2), emptySet(), isMetered = true, proxy)))
        val forCore = PhoneProxy("proxy.example", 8080, listOf("*.example"))
        assertEquals("nobody reads where somebody works", "PhoneProxy(..)", forCore.toString())
        val another = listOf(Signal.Metered(true), Signal.Network(PhoneNetwork(setOf(2), emptyList(), forCore)))
        core.signal(PhoneSignal.Front)
        val front = listOf(Signal.Front(emptyList()), noAlerts)
        assertEquals(beginning + another + front, library.look { last.signals.toList() })
    }

    @Test
    fun `the core hears the app language on opening and after a resource change`() {
        val language = AtomicReference("en")
        process = Process(appLanguage = language::get)
        start()
        val heard = listOf("en", "de", "zh-Hans").map { Signal.AppLanguage(it) }
        for (many in 2..heard.size) {
            assertEquals(heard.take(many - 1), library.look { last.signals.filterIsInstance<Signal.AppLanguage>() })
            language.set(heard[many - 1].code)
            core.appLanguageChanged()
        }
        assertEquals(heard, library.look { last.signals.filterIsInstance<Signal.AppLanguage>() })
        library.change { last.isStopped = true }
        isOpen(2)
        eventually("the new core knows the current language") { library.look { Signal.AppLanguage("zh-Hans") in last.signals } }
    }

    @Test
    fun `whatever happens in whatever order, every command has one end`() {
        // More of them are a matter of patience: -Palfonso.cases=1000. The threads are real, so one case can go in several ways.
        // -Palfonso.case=50 repeats that one so often.
        val only: Int? = Integer.getInteger("alfonso.case")
        repeat(Integer.getInteger("alfonso.cases", 40)) { round ->
            val seed = only ?: round
            val random = Random(seed)
            library.change { panicsAt = null }
            phone.inFront = true
            story.clear()
            startAgain()
            // The last process of the case before can have ended itself just now.
            phone.ends = 0
            repeat(25) {
                val what = random.nextInt(12)
                story += "$what at ${phone.awake() / SECOND}, core ${library.look { cores.size }}, given ${given.size}"
                when (what) {
                    0, 1, 2, 3 -> tap(if (random.nextBoolean()) Kind.KeysAgain else Kind.Show(listOf(View.Home, View.Bell, View.Rooms, View.Fonso(FonsoId("a"))).random(random)))
                    4 -> library.change { panicsAt = Moment.entries.random(random) }
                    5 -> library.change { last.hangs = true }
                    6 -> library.change { last.wakesUp() }
                    7 -> signal(PhoneSignal.Back)
                    8 -> signal(PhoneSignal.Front)
                    9 -> live(random.nextLong(1, 50) * SECOND)
                    10 -> library.change { last.isStopped = true }
                    else -> if (core.offersRestart.value) core.restart()
                }
                if (phone.ends > 0) {
                    phone.ends = 0
                    startAgain()
                }
            }
            // From here on everything is well.
            signal(PhoneSignal.Front)
            library.change { panicsAt = null }
            eventually("the case $seed ends well") {
                library.change { last.wakesUp() }
                phone.advance(SECOND)
                if (core.offersRestart.value) core.restart()
                if (phone.ends > 0) {
                    phone.ends = 0
                    startAgain()
                }
                val late = core.before.value?.ends?.value?.keys.orEmpty()
                val missing = given.indices.filter { given[it] !in ends.keys && given[it] !in late }
                if (missing.isNotEmpty() && !story.last().startsWith("missing")) {
                    story += "missing: $missing, the last cores got ${library.look { cores.takeLast(9).map { one -> one.commands.map { got -> this@CoreTest.given.indexOf(got.id) } } }}"
                }
                missing.isEmpty()
            }
        }
        assertTrue("something was done twice", library.look { done.values.all { it == 1 } })
    }

    /** A screen full of notifications that a test looks at. A look ends only when the test says so. */
    private class OnTheScreen : Notifications {
        val calls = Collections.synchronizedList(ArrayList<String>())
        val looks = LinkedBlockingQueue<(OnDisplay) -> Unit>()
        override fun look(then: (OnDisplay) -> Unit) = looks.put(then)
        override fun show(show: Show, receipt: Long) {
            calls += "show ${show.tag} $receipt"
        }

        override fun takeAway(gone: List<Gone>) {
            calls += "away ${gone.map { it.tag }}"
        }

        override fun takeAllAway() {
            calls += "all away, ${this.calls.size} before"
        }

        fun found(vararg tags: String) = looks.poll(30, TimeUnit.SECONDS)!!(OnDisplay(tags.toList(), AlertsAre.NotAllowed))
    }

    private fun startWith(screen: OnTheScreen) {
        process.end()
        process = Process(notifications = screen)
        core.start()
        screen.found("before")
        eventually("a core is open") { library.look { cores.isNotEmpty() } && core.pages.app.value != null }
    }

    private fun alertSignals() = library.look { last.signals.filter { it is Signal.Front || it is Signal.Alerts || it == Signal.Back } }

    @Test
    fun `the core hears at its start and at each return what is on the screen and how alerts stand`() {
        val screen = OnTheScreen()
        startWith(screen)
        assertEquals(listOf("before"), library.look { last.config.onScreen })
        val how = Signal.Alerts(AlertsAre.NotAllowed)
        eventually("it's told") { alertSignals() == listOf(how) }

        signal(PhoneSignal.Back)
        signal(PhoneSignal.Front)
        assertEquals("nobody knows yet what is there", listOf(how, Signal.Back), alertSignals())
        screen.found("a", "b")
        val front = Signal.Front(listOf("a", "b"))
        assertEquals(listOf(how, Signal.Back, front, how), alertSignals())

        // The person has gone before the look has ended.
        signal(PhoneSignal.Back)
        signal(PhoneSignal.Front)
        signal(PhoneSignal.Back)
        screen.found("late")
        assertEquals(listOf(how, Signal.Back, front, how, Signal.Back, Signal.Back), alertSignals())

        core.alertsAre(AlertsAre.Address(PushAddress("somewhere")))
        core.hears(Tells.Account)
        core.hears(Tells.Review("r"))
        core.hears(Tells.Additions)
        val told = listOf(Signal.Alerts(AlertsAre.Address(PushAddress("somewhere"))), Signal.AccountAlert, Signal.ReviewAlert(ReviewId("r")), Signal.AdditionAlert)
        assertEquals(told, library.look { last.signals.takeLast(4) })
    }

    @Test
    fun `an address that comes while a core is being opened reaches it`() {
        val screen = OnTheScreen()
        process.end()
        process = Process(notifications = screen)
        core.start()
        eventually("the core has asked") { screen.looks.isNotEmpty() }
        val address = AlertsAre.Address(PushAddress("somewhere"))
        core.alertsAre(address)
        screen.looks.take()(OnDisplay(emptyList(), null))
        eventually("it's told") { library.look { cores.isNotEmpty() } && alertSignals() == listOf(Signal.Alerts(address)) }
    }

    @Test
    fun `what the core says about notifications reaches them in its order`() {
        val screen = OnTheScreen()
        startWith(screen)
        val show = Show("own", Group.Notices, AlertText.Fixed(Fixed.App), AlertText.Fixed(Fixed.UnsentTo("Mila")), AlertText.Fixed(Fixed.Notice), null, null, null, null, true)
        library.change {
            last.out += Given.Alert(show, 7)
            last.out += Given.TakeAway(listOf(Gone("a", Ticket("1")), Gone("b", Ticket("2"))))
            last.out += Given.DeleteTheOld(listOf("key"))
        }
        eventually("all of it is said") { screen.calls.size == 3 && phone.deleted.isNotEmpty() }
        assertEquals(listOf("show own 7", "away [a, b]", "all away, 2 before"), screen.calls.toList())
    }

    /** Google wakes the process for each alert, and nobody looks at the app then. */
    @Test
    fun `no core opens before a screen or a command needs one`() {
        core.alertsAre(AlertsAre.NotAllowed)
        core.hears(Tells.Account)
        Thread.sleep(50)
        assertTrue(library.look { cores.isEmpty() } && phone.asked.isEmpty())
        tap()
        eventually("the command has begun one") { library.look { cores.size == 1 } }
        core.start()
        eventually("the command is done") { given.all { it in ends.keys } }
        assertEquals(1, library.look { cores.size })
    }
}
