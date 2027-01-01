package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.write
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.Phase
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.join.SignInWith
import io.cortexkit.alfonso.host.Answer
import io.cortexkit.alfonso.host.GivenNames
import io.cortexkit.alfonso.host.NetworkState
import io.cortexkit.alfonso.host.Question
import io.cortexkit.alfonso.host.Signal as PhoneSignal
import io.cortexkit.alfonso.bridge.join.Page as Joining
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.io.IOException
import java.io.InterruptedIOException
import java.util.Collections
import java.util.concurrent.CompletableFuture
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

/**
 * The whole bridge without a phone: the real Rust library in an ordinary Java program, with its threads, its files and the
 * test world. Only Android is missing.
 */
class WholeBridgeTest {
    @get:Rule val folder = TemporaryFolder()
    // Read here while threads of the core still write into it.
    private val lines = CopyOnWriteArrayList<String>()

    /** A computer that plays a phone. Its clocks are the real ones, and a test can let them jump. */
    private class ComputerAsPhone : Phone {
        private val host = Executors.newSingleThreadExecutor()
        @Volatile var ahead = 0L
        @Volatile var inFront = true
        @Volatile var ends = 0

        /** The questions that Android has got. */
        val asked: MutableList<Question> = Collections.synchronizedList(ArrayList())

        /** Since when no time goes by for the app. */
        @Volatile private var stands: Long? = null

        /** The same clock that Rust reads, on Linux and on macOS. */
        override fun awake() = stands ?: (System.nanoTime() / 1_000_000 + ahead)

        /** For a test about what the app does without having waited in vain. On a busy machine the threads of a core need longer than the app gives them. */
        fun standsStill() {
            stands = awake()
        }
        override fun steady() = awake()
        override fun timeOfDay() = System.currentTimeMillis()
        override fun starts() = 1

        @Suppress("PLATFORM_CLASS_MAPPED_TO_KOTLIN")
        override fun wait(lock: Any, until: Long?) {
            // Never long, because nobody wakes it when a test lets the clock jump.
            val span = if (until == null) 20 else minOf(until - awake(), 20)
            if (span > 0) (lock as Object).wait(span)
        }

        override fun ask(question: Question, then: (Answer) -> Unit) = host.execute {
            asked += question
            fun turned(key: ByteArray) = ByteArray(key.size) { (key[it].toInt() xor 0x55).toByte() }
            then(
                when (question) {
                    is Question.OpeningState -> Answer.OpeningState(GivenNames("A computer", "", ""), inFront, NetworkState.Connected(setOf(1), emptySet(), isMetered = false, proxy = null), isLocalNetworkAllowed = true)
                    is Question.WrapKey -> Answer.KeyWrapped(turned(question.key))
                    is Question.UnwrapKey -> Answer.KeyUnwrapped(turned(question.wrapped))
                    is Question.MakeReleaseKey -> Answer.ReleaseKeyMade(listOf(byteArrayOf(1)))
                    is Question.DeleteKey -> Answer.KeyDeleted
                    else -> Answer.KeyGone
                },
            )
        }

        val deleted: MutableList<String> = Collections.synchronizedList(ArrayList())

        override fun isShownElsewhere(isShown: Boolean) = Unit
        override fun isWorking(works: Boolean) = Unit
        override fun deleteTheOld(keys: List<String>) {
            deleted += keys
        }

        override fun end() {
            ends++
        }

        fun close() {
            host.shutdown()
            check(host.awaitTermination(30, TimeUnit.SECONDS))
        }
    }

    /** Knows the number of the core that is open, which is needed to plant something in it. */
    private class Watched : Library by NativeLibrary {
        @Volatile var handle = 0L
        override fun open(opening: ByteArray) = NativeLibrary.open(opening).also { handle = it }
    }

    private val phone = ComputerAsPhone()
    private val library = Watched()
    private lateinit var core: Core

    private fun start(world: String? = "story"): Core {
        val setup = setup(folder.root, world) { it.run() }
        return Core({ library }, phone, setup) { lines += it }.also { it.start() }
    }

    @After
    fun close() {
        if (::core.isInitialized) core.close()
        phone.close()
    }

    /** Only stops a test that hangs. */
    private fun eventually(what: String, done: () -> Boolean) {
        val end = System.nanoTime() + 60_000_000_000
        while (!done()) {
            assertTrue("never happened: $what. ${state()} $lines", System.nanoTime() < end)
            Thread.sleep(2)
        }
    }

    /** What the pages say, for whoever has to understand a failure. */
    private fun state(): String {
        if (!::core.isInitialized) return ""
        val home = core.pages.home.value
        return "${core.pages.app.value?.facts}, core ${home?.core}, ${home?.facts}, ${home?.rows?.groupingBy { "${it.mood} ${it.reach}" }?.eachCount()}."
    }

    private fun endOf(kind: Kind): End {
        val end = CompletableFuture<End>()
        core.command(kind) { end.complete(it) }
        return end.get(60, TimeUnit.SECONDS)
    }

    private fun theFonsosAreThere() = eventually("twenty Fonsos, of which some work") {
        core.pages.home.value?.rows.orEmpty().let { rows -> rows.size == 20 && rows.any { it.mood == Mood.Working } }
    }

    @Test
    fun `the Fonsos come, the dock is moved, and the app goes to the back and returns`() {
        core = start()
        theFonsosAreThere()
        assertEquals(Stage.Ready, core.pages.app.value?.facts?.stage)
        val rows = core.pages.home.value!!.rows
        assertEquals(setOf("Workshop", "Studio", "Attic"), rows.mapTo(HashSet()) { it.computer?.name })
        val one = rows.last().fonso
        assertEquals(End.Done, endOf(Kind.Dock(DockCommand.Chosen(one))))
        eventually("the chosen Fonso is in the middle") { core.pages.home.value?.facts?.chosen == one }
        // One moved Fonso isn't a new page.
        val page = core.pages.home.value!!
        assertTrue("the whole page came again", page.from != null)

        core.signal(PhoneSignal.Back)
        eventually("the note is there") { File(folder.root, "note").exists() }
        core.signal(PhoneSignal.Front)
        eventually("the note is gone") { !File(folder.root, "note").exists() }
        assertEquals(End.Done, endOf(Kind.Show(View.Bell)))
        eventually("the first question waits") { core.pages.bell.value?.facts?.questions == 3L }
        assertEquals("the key was wrapped, and never asked for again", emptyList<String>(), lines)
    }

    private val joining get() = core.pages.app.value?.facts?.joining

    private fun joins(what: OnJoining) = assertEquals(End.Done, endOf(Kind.Joining(what)))

    /** Every page on the way in, as a person would go it, and the way out again. */
    @Test
    fun `an empty phone signs in, pairs a computer, and signs out`() {
        core = start(world = "empty")
        eventually("the page for signing in") { joining is Joining.SignIn }
        assertEquals(Stage.SignedOut, core.pages.app.value?.facts?.stage)
        joins(OnJoining.SignIn(SignInWith.Email(Address("somebody@example.test"))))
        eventually("the page for the code") { joining is Joining.EmailCode }
        joins(OnJoining.EnterCode(Secret("12345678")))
        eventually("no computer is paired") { joining is Joining.NoComputer }
        joins(OnJoining.Scanned(Secret("any text")))
        eventually("the words") { (joining as? Joining.Pairing)?.phase is Phase.Words }
        eventually("the question whether they were accepted") { (joining as? Joining.Pairing)?.phase == Phase.DidItAccept }
        joins(OnJoining.Accepted(true))
        eventually("it's paired") { joining is Joining.Paired }
        joins(OnJoining.Close)
        // The computer also names the Fonsos of the two others, which this phone can't reach.
        eventually("the Fonsos of the first computer") { core.pages.home.value?.rows.orEmpty().count { it.reach == Reach.Answering } == 7 }
        assertEquals(Stage.Ready, core.pages.app.value?.facts?.stage)

        val first = core.pages.home.value!!.core
        assertEquals(End.Done, endOf(Kind.Leave(OnLeaving.Ask)))
        eventually("the page says what would be lost") { core.pages.app.value?.facts?.leaving?.step is LeavingStep.Reviewed }
        val shown = core.pages.app.value!!
        core.command(Kind.RemovePhone((shown.facts.leaving!!.step as LeavingStep.Reviewed).review), seen = shown)
        eventually("the next account may come") { core.leftAccounts.value == 1 }
        eventually("the page for signing in") { joining is Joining.SignIn }
        assertTrue(core.pages.app.value!!.core > first)
        assertTrue("a Fonso of the old account", core.pages.home.value?.rows.isNullOrEmpty())
        assertTrue("the key of the pairing", phone.deleted.isNotEmpty())
    }

    private val offersDemo get() = core.pages.app.value?.facts?.offersDemo == true
    private val demoFolder get() = File(folder.root, "cache/demo")

    /** The files of the real app, each with its size. */
    private fun ownFiles() = folder.root.walk().filter { it.isFile && !it.startsWith(demoFolder) }.associate { it.path to it.length() }

    @Test
    fun `somebody looks around first, and nothing is left of it`() {
        core = start(world = "empty")
        eventually("the first page offers a demo") { offersDemo }
        assertFalse(core.isDemo.value)
        phone.asked.clear()

        assertTrue(core.beginDemo())
        assertFalse("a second one at the same time", core.beginDemo())
        eventually("the three invented Fonsos") { core.pages.home.value?.rows?.size == 3 }
        assertTrue(core.isDemo.value)
        assertEquals("the pages of the real app are gone", 1, core.leftAccounts.value)
        val own = ownFiles()
        eventually("a question and an approval") { core.pages.bell.value?.facts?.let { it.questions == 1L && it.approvals == 1L } == true }
        assertFalse("a demo in a demo", offersDemo || core.beginDemo())
        val refused = End.Refused(Refused.Code("not_in_the_demo"))
        assertEquals(refused, endOf(Kind.Joining(OnJoining.SignIn(SignInWith.Email(Address("somebody@example.test"))))))
        // In the back, the real app writes a note about where the person was.
        core.signal(PhoneSignal.Back)
        assertEquals(End.Done, endOf(Kind.Show(View.Rooms)))
        core.signal(PhoneSignal.Front)

        // The next core has the same demo, with everything that the person has done.
        val before = core.pages.app.value!!.core
        TestHooks.plant(library.handle, TestHooks.PANICS)
        assertEquals(End.Done, endOf(Kind.KeysAgain))
        eventually("the next core") { core.pages.app.value!!.core > before && core.pages.home.value?.rows?.size == 3 }
        assertTrue(core.isDemo.value)
        assertTrue(File(demoFolder, "store").exists())
        assertEquals("Android was asked for something", emptyList<Question>(), phone.asked.toList())
        assertEquals("a file of the real app has changed", own, ownFiles())

        core.endDemo()
        eventually("the first page") { !core.isDemo.value && offersDemo && joining is Joining.SignIn }
        assertFalse(demoFolder.exists())
        assertEquals(2, core.leftAccounts.value)
        assertTrue("an invented Fonso", core.pages.home.value?.rows.isNullOrEmpty())
        core.endDemo()
        assertFalse("there is none", core.isDemo.value)
    }

    /** The app's record is written by a thread that outlives each core and makes its folder when that's missing. A demo mustn't have such a thread. */
    @Test
    fun `nothing comes back into the folder of a demo that is over`() {
        core = start(world = "empty")
        eventually("the first page offers a demo") { offersDemo }
        assertTrue(core.beginDemo())
        eventually("its Fonsos") { core.pages.home.value?.rows?.size == 3 }
        core.endDemo()
        eventually("the first page") { !core.isDemo.value && offersDemo }
        // The record of the app writes after three seconds.
        val until = System.nanoTime() + 4_500_000_000
        while (System.nanoTime() < until) {
            assertFalse("these came back: ${demoFolder.walk().toList()}", demoFolder.exists())
            Thread.sleep(20)
        }
    }

    @Test
    fun `a demo that is ended at any moment leaves no file`() {
        core = start(world = "empty")
        repeat(20) { round ->
            eventually("the first page offers a demo") { !core.isDemo.value && offersDemo }
            assertFalse("round $round", demoFolder.exists())
            assertTrue(core.beginDemo())
            eventually("it has begun") { core.isDemo.value }
            // From before its core is open until its pages are there.
            Thread.sleep(round * 12L)
            core.endDemo()
        }
        eventually("the first page offers a demo") { !core.isDemo.value && offersDemo }
        assertFalse(demoFolder.exists())
    }

    @Test
    fun `starting after a process ended in the demo discards its world`() {
        core = start(world = "empty")
        eventually("the first page offers a demo") { offersDemo }
        assertTrue(core.beginDemo())
        eventually("the demo has written its store") {
            core.pages.home.value?.rows?.size == 3 && File(demoFolder, "store").exists()
        }
        // Close the threads without choosing Leave; the next start has to remove the old files.
        core.close()
        assertTrue(demoFolder.exists())
        core = start(world = "empty")
        eventually("the first page offers a demo again") { offersDemo }
        assertFalse(core.isDemo.value)
        assertFalse(demoFolder.exists())
        assertTrue(core.pages.home.value?.rows.isNullOrEmpty())
    }

    @Test
    fun `a phone with an account has no way into a demo`() {
        core = start()
        theFonsosAreThere()
        assertFalse(offersDemo)
        assertFalse(core.beginDemo())
        assertEquals(End.Done, endOf(Kind.Show(View.Bell)))
        assertFalse(core.isDemo.value)
        assertEquals(20, core.pages.home.value?.rows?.size)
    }

    @Test
    fun `the next process finds what the last one has kept`() {
        core = start()
        theFonsosAreThere()
        val one = core.pages.home.value!!.rows[7].fonso
        assertEquals(End.Done, endOf(Kind.Dock(DockCommand.Chosen(one))))
        // The core writes the dock down after a while, and at once when the app goes to the back.
        core.signal(PhoneSignal.Back)
        val draft = Kind.Draft(Field.Fonso(one), "not sent yet", edition = 0, cursor = null, answers = null, urgent = false)
        val computer = core.pages.home.value!!.rows[7].on
        val end = CompletableFuture<End>()
        core.command(draft, computer) { end.complete(it) }
        assertEquals(End.Done, end.get(60, TimeUnit.SECONDS))
        // The reply can come while the core is still busy with the signal, and closing it then drops the dock. It hands out
        // the news of a page only after everything that has to be written.
        core.command(Kind.BellOrder(BellOrder.NewestFirst))
        eventually("the bell has its new order") { core.pages.bell.value?.facts?.order == BellOrder.NewestFirst }
        core.close()
        core = start()
        theFonsosAreThere()
        eventually("the chosen Fonso is the same") { core.pages.home.value?.facts?.chosen == one }
        assertEquals(BellOrder.NewestFirst, core.pages.bell.value?.facts?.order)
    }

    @Test
    fun `after a panic the page stays, the next core goes on, and every tap has its end`() {
        core = start()
        theFonsosAreThere()
        val before = core.pages.home.value!!
        phone.standsStill()
        TestHooks.plant(library.handle, TestHooks.PANICS)
        val ends = List(5) { CompletableFuture<End>() }
        for (end in ends) core.command(Kind.KeysAgain) { end.complete(it) }
        assertEquals(20, core.pages.home.value?.rows?.size)
        for (end in ends) assertEquals(End.Done, end.get(60, TimeUnit.SECONDS))
        eventually("the page of the next core") { core.pages.home.value!!.core > before.core }
        assertFalse("steps from the page of another core", core.pages.home.value!!.leadsOnFrom(before))
        theFonsosAreThere()
        assertEquals(1, lines.count { "has stopped" in it })
        assertEquals(0, phone.ends)
    }

    @Test
    fun `after a hang the process ends, and the next one goes on with all taps`() {
        core = start()
        theFonsosAreThere()
        val hung = library.handle
        TestHooks.plant(hung, TestHooks.HANGS)
        val ends = List(3) { CompletableFuture<End>() }
        val taps = ends.map { end -> core.command(Kind.KeysAgain) { end.complete(it) } }
        // The loop stands still, and the other threads don't.
        assertEquals(20, core.pages.home.value?.rows?.size)
        phone.ahead += CoreWatch.HANGS_AFTER + 1_000
        eventually("the process ends") { phone.ends == 1 }
        assertTrue("a core that hangs has replied", ends.none { it.isDone })

        // A process that ends takes its threads along. Here the hung one has to wake up for that.
        core.close()
        TestHooks.plant(hung, TestHooks.WORKS)
        core = start()
        eventually("all taps have their end") { core.before.value?.ends?.value?.keys == taps.toSet() }
        assertEquals(setOf<End>(End.Done), core.before.value?.ends?.value?.values?.toSet())
        theFonsosAreThere()
        eventually("the note is gone") { !File(folder.root, "note").exists() }
    }

    /** The app has its own answer for bytes that can't be read. In a test it's a mistake that has to be seen at once. */
    @Test
    fun `bytes that can't be read are an exception in a test, and it quotes nobody`() {
        val words = "a word of the person"
        for (call in listOf<() -> Unit>(
            { NativeLibrary.command(1, 7, words.toByteArray()) },
            { NativeLibrary.signal(1, words.toByteArray()) },
            { NativeLibrary.open(words.toByteArray()) },
        )) {
            val thrown = assertThrows(RuntimeException::class.java) { call() }
            assertFalse("${thrown.message}", words in "${thrown.message}")
        }
    }

    @Test
    fun `in a picture the time of day stands still, and it's that of the world`() {
        core = start(world = "still")
        eventually("the Fonsos") { core.pages.home.value?.rows?.size == 20 }
        val asked = { core.timeOfDay() }
        // From the last thing that the core has said, the phone's own clock goes on.
        assertTrue("${asked()}", asked() in 1_806_305_445_000..1_806_305_445_000 + 30_000)
    }

    @Test
    fun `a thousand cores leave no thread behind`() {
        val tasks = File("/proc/self/task")
        assumeTrue("only Linux lists the threads", tasks.isDirectory)
        fun name(task: File) = runCatching { task.resolve("comm").readText().trim() }.getOrDefault("")
        fun ofCores() = tasks.listFiles().orEmpty().map(::name).filter { it.startsWith("core-") || it.startsWith("demo-") }
            // The record belongs to the folder and not to a core, so its thread stays. An app has only one folder.
            .filterNot { it == "core-record" }
        fun ofTheRecord() = tasks.listFiles().orEmpty().map(::name).count { it == "core-record" }
        // A core that was closed may still draw the picture that it has begun.
        eventually("the threads of the tests before are gone") { ofCores().isEmpty() }
        val recordsBefore = ofTheRecord()
        repeat(1_000) { round ->
            val handle = NativeLibrary.open(opening(folder.root, "story").write())
            NativeLibrary.nextBatch(handle, ByteArray(0))
            // Every second one ends with a panic.
            if (round % 2 == 0) {
                TestHooks.plant(handle, TestHooks.PANICS)
                NativeLibrary.signal(handle, Signal.LowMemory.write())
            }
            NativeLibrary.close(handle)
        }
        eventually("all threads are gone") { ofCores().isEmpty() }
        assertEquals("all cores of a folder share one record", recordsBefore + 1, ofTheRecord())
    }

    @Test
    fun `a file of a web page is opened where the core says`() {
        core = start()
        theFonsosAreThere()
        assertNull("no such page is open", core.pageFile(1, 1, 1) { it.readText() })
        assertNull(core.video(1, 1))
        val file = folder.newFile("Größe 🦊.html").apply { writeText("a page") }
        try {
            TestHooks.plantPageFile(file.path.toByteArray())
            assertEquals("a page", core.pageFile(1, 1, 1) { it.readText() })
            file.delete()
            val tries = ArrayList<File>()
            assertNull(core.pageFile(1, 1, 1) { tries += it; it.readText() })
            assertEquals("Android may have deleted it, so it's asked for once more", listOf(file, file), tries)
        } finally {
            TestHooks.plantPageFile(ByteArray(0))
        }
    }

    @Test
    fun `the bytes of a video come through the real library as they are`() {
        val bytes = ByteArray(200_000) { (it * 31 / 7).toByte() }
        val video = LoadingVideo(NativeLibrary, TestHooks.plantVideo(bytes, Long.MAX_VALUE))
        val got = ByteArray(bytes.size + 10)
        var at = 0
        while (true) {
            val into = ByteArray(70_000)
            val count = video.fill(into, at.toLong())
            if (count < 0) break
            into.copyInto(got, at, 0, count)
            at += count
        }
        assertEquals(bytes.size, at)
        assertTrue(bytes.contentEquals(got.copyOf(at)))

        val broken = LoadingVideo(NativeLibrary, TestHooks.plantVideo(bytes, 100))
        assertEquals(100, broken.fill(ByteArray(100), 0))
        assertThrows(IOException::class.java) { broken.fill(ByteArray(100), 100) }
        Thread.currentThread().interrupt()
        assertThrows(InterruptedIOException::class.java) { broken.fill(ByteArray(100), 1) }

        // One page is open at a time, and nobody says when a player is done.
        repeat(3) { TestHooks.plantVideo(bytes, 100) }
        assertThrows(IOException::class.java) { video.fill(ByteArray(1), 0) }
        assertEquals(1, broken.fill(ByteArray(1), 0))
    }
}
