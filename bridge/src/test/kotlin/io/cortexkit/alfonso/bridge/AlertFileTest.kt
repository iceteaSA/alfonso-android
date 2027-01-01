package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.alerts.AlertText
import io.cortexkit.alfonso.bridge.alerts.Fixed
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.bridge.alerts.Show
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.alerts.Tells
import io.cortexkit.alfonso.bridge.alerts.Ticket
import io.cortexkit.alfonso.bridge.bytes.write
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.util.Base64
import java.util.Collections
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread
import kotlin.random.Random

/** The pinned key of the first computer in the demo's world. */
private const val COMPUTER = "e859145bcdc83090ed5ef1e82900189fc23c34b00eb8a3ac282f725d12932ffc"

/** The five functions for alerts through the real Rust library, in an ordinary Java program, with alerts that are really sealed. */
class AlertFileTest {
    @get:Rule val folder = TemporaryFolder()
    private val lines = Collections.synchronizedList(ArrayList<String>())
    private val key = ByteArray(32) { (it * 7).toByte() }
    private val wrapped = "the key as the phone has wrapped it".toByteArray()
    private val inIt by lazy { alertsFolder(folder.root).path }
    private val file: AlertFile by lazy { RustAlertFile({ NativeLibrary }, inIt, "1") { lines += it } }

    @After
    fun plantNothing() = TestHooks.plantInAlerts(ByteArray(0))

    private fun prepare() = TestHooks.prepareAlerts(inIt, "1", COMPUTER, key, wrapped)

    private fun question(id: String, at: Long, more: String = ""): Came.Message {
        val text = """{"kind": "delivery", "askId": "$id", "eventAtMs": $at, "question": "Which one?"$more}"""
        val sealed = Base64.getEncoder().encodeToString(TestHooks.seal(text.toByteArray()))
        return Came.Message(listOf("v" to "1", "kind" to "delivery", "id" to id, "cks" to sealed))
    }

    private fun arrives(came: Came, onScreen: List<String> = emptyList()) = file.arrived(came, onScreen, key, System.currentTimeMillis())!!

    private val AlertSays.shows: Show get() = (does as Does.Show).show

    @Test
    fun `an alert shows once without a core and gives its target until the page opens`() {
        assertNull("nobody has made the file yet", file.key())
        prepare()
        assertTrue(wrapped.contentEquals(file.key()))
        val question = question("a", 5, """, "agentName": "Mila", "quiet": true""")
        // Nothing is remembered before it's shown.
        repeat(2) { assertEquals(AlertText.Written("Which one?"), arrives(question).shows.text) }
        val says = arrives(question)
        val show = says.shows
        assertEquals(listOf("a", Group.Asks, AlertText.Written("Mila"), AlertText.Fixed(Fixed.Decision), true), listOf(show.tag, show.group, show.title, show.publicText, show.quiet))
        assertNull(says.tells)
        file.done(says.receipt)
        assertEquals(Does.Nothing, arrives(question).does)

        val target = Target.Question(ComputerKey(COMPUTER), QuestionId("a"))
        assertEquals(target, show.target)
        assertNull(file.tap(Ticket("0".repeat(32))))
        assertNull(file.tap(Ticket("Größe 🦊")))
        val ticket = show.ticket!!
        repeat(2) { assertEquals(target, file.tap(ticket)) }
        file.wasOpened(ticket)
        file.wasOpened(ticket)
        assertNull(file.tap(ticket))
        assertTrue("$lines", lines.isEmpty())
    }

    @Test
    fun `without the key, and with one that isn't right, the fixed text shows`() {
        prepare()
        for (bad in listOf(null, ByteArray(32), ByteArray(5))) {
            val says = file.arrived(question("a", 5), emptyList(), bad, System.currentTimeMillis())!!
            assertEquals(AlertText.Fixed(Fixed.Decision), says.shows.text)
            assertEquals(Target.Bell, file.tap(says.shows.ticket!!))
        }
    }

    @Test
    fun `what Google has thrown away, and an alert of the account`() {
        prepare()
        val dropped = arrives(Came.Dropped).shows
        assertEquals(AlertText.Fixed(Fixed.Notices) to Target.Bell, dropped.text to file.tap(dropped.ticket!!))
        val account = arrives(Came.Message(listOf("v" to "1", "server_notice" to "device", "id" to "n")))
        assertEquals(Tells.Account to Target.Account, account.tells to account.shows.target)
        val added = arrives(Came.Message(listOf("v" to "1", "server_notice" to "computer-added-v1", "id" to "c")))
        assertEquals(Tells.Additions to Target.Additions, added.tells to added.shows.target)
        assertEquals(AlertText.Fixed(Fixed.ComputerAdded), added.shows.text)
    }

    @Test
    fun `a panic in any of the five ends as an answer, and its words reach nobody`() {
        prepare()
        val question = question("a", 5)
        fun <T> planted(function: String, call: () -> T): T {
            TestHooks.plantInAlerts(function.toByteArray())
            return call().also { TestHooks.plantInAlerts(ByteArray(0)) }
        }
        assertNull(planted("alertKey") { file.key() })
        val says = planted("alert") { arrives(question) }
        assertEquals(listOf("a", AlertText.Fixed(Fixed.Decision), Group.Asks, null, 0L), says.shows.run { listOf(tag, text, group, ticket, says.receipt) })
        val good = arrives(question)
        planted("alertDone") { file.done(good.receipt) }
        assertEquals("it isn't remembered, so it shows once more", AlertText.Written("Which one?"), arrives(question).shows.text)
        val ticket = good.shows.ticket!!
        assertNull(planted("tap") { file.tap(ticket) })
        planted("wasOpened") { file.wasOpened(ticket) }
        assertNotNull("the ticket is still good", file.tap(ticket))
        assertTrue("none was an exception for Java: $lines", lines.isEmpty())
    }

    @Test
    fun `without the library there's no answer and no exception`() {
        val broken = RustAlertFile({ throw UnsatisfiedLinkError("a path of the phone") }, inIt, "1") { lines += it }
        assertNull(broken.key())
        assertNull(broken.arrived(Came.Dropped, emptyList(), null, 1))
        assertNull(broken.tap(Ticket("1")))
        broken.wasOpened(Ticket("1"))
        broken.done(1)
        assertEquals(5, lines.size)
        assertTrue("$lines", lines.none { "path" in it })
    }

    /** The core has the same file open. If they weren't one for Rust, an alert would wait for the lock of the other for two seconds. */
    @Test
    fun `a hundred alerts come while cores begin, run and end, and each shows once`() {
        prepare()
        val isOver = AtomicBoolean()
        val cores = thread {
            while (!isOver.get()) {
                val handle = NativeLibrary.open(opening(folder.root, "story").write())
                val until = System.nanoTime() + Random.nextLong(200_000_000)
                while (System.nanoTime() < until) NativeLibrary.nextBatch(handle, ByteArray(0))
                NativeLibrary.close(handle)
            }
        }
        val random = Random(1)
        val times = ArrayList<Long>()
        var opened = 0
        try {
            repeat(100) { number ->
                Thread.sleep(random.nextLong(30))
                // Each core puts the keys of its own phone there.
                prepare()
                val question = question("question-$number", 5)
                val began = System.nanoTime()
                val says = arrives(question)
                assertEquals("question-$number", says.shows.tag)
                val couldBeRead = says.shows.text == AlertText.Written("Which one?")
                if (couldBeRead) opened++
                file.done(says.receipt)
                times += System.nanoTime() - began
                val onScreen = listOf(says.shows.tag)
                var again = arrives(question, onScreen)
                // A core that begins puts its own keys there. An alert that came just then has only the fixed text, and shows its words when it comes
                // once more.
                if (!couldBeRead && again.does is Does.Show) {
                    assertEquals("$number", AlertText.Written("Which one?"), again.shows.text)
                    file.done(again.receipt)
                    again = arrives(question, onScreen)
                }
                assertEquals("$number shows twice. It could be read: $couldBeRead", Does.Nothing, again.does)
            }
        } finally {
            isOver.set(true)
            cores.join()
        }
        assertTrue("only $opened of them could be read", opened > 50)
        assertTrue("the longest took ${times.max() / 1_000_000} ms", times.max() < 2_000_000_000)
        assertTrue(File(inIt, "alerts.db").exists())
    }
}
