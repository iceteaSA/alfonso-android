package io.cortexkit.alfonso.push

import io.cortexkit.alfonso.bridge.AlertFile
import io.cortexkit.alfonso.bridge.AlertSays
import io.cortexkit.alfonso.bridge.alerts.AlertText
import io.cortexkit.alfonso.bridge.alerts.Fixed
import io.cortexkit.alfonso.bridge.Came
import io.cortexkit.alfonso.bridge.Does
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.alerts.Gone
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.bridge.alerts.Show
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.alerts.Tells
import io.cortexkit.alfonso.bridge.alerts.Ticket
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What becomes of an alert between Rust, which says what it means, and Android, which shows it. Each step in its order. */
class AlertDeskTest {
    /** Everything that happens, in its order. */
    private val steps = ArrayList<String>()
    private val notes = ArrayList<String>()
    private var now = 1_000L
    private var seen: Target? = null

    /** What Rust says next. */
    private var says: AlertSays? = null
    private var keyOfFile: ByteArray? = null
    private var usedKey: ByteArray? = null

    private val file = object : AlertFile {
        override fun key() = keyOfFile
        override fun arrived(came: Came, onScreen: List<String>, key: ByteArray?, timeOfDay: Long, language: String): AlertSays? {
            usedKey = key?.copyOf()
            steps += "asked with $onScreen"
            return says
        }

        override fun done(receipt: Long) {
            steps += "done $receipt"
        }

        override fun tap(ticket: Ticket) = error("nobody taps here")
        override fun wasOpened(ticket: Ticket) = error("nobody taps here")
    }

    /** A screen that forgets one a while after it was told to, as Android does. */
    private inner class Screen : Display {
        val there = LinkedHashMap<String, Showing>()
        val leaving = HashMap<String, Long>()
        var refusesFaces = false
        var refusesAll = false
        var isBroken = false
        var most = 0
        override fun showing(): List<Showing> {
            if (isBroken) throw SecurityException("the words of an alert")
            leaving.filterValues { it <= now }.keys.toList().forEach { there.remove(it); leaving.remove(it) }
            return there.values.toList()
        }

        override fun show(show: Show, endsIn: Long?) {
            if (refusesAll || refusesFaces && show.face != null) throw IllegalArgumentException("the words of an alert")
            there[show.tag] = Showing(show.tag, show.ticket?.text, show.group, now)
            leaving.remove(show.tag)
            most = maxOf(most, there.size)
            steps += "show ${show.tag}" + (show.face?.let { " with $it" } ?: "") + (endsIn?.let { " for $it" } ?: "")
        }

        override fun showSomething() {
            steps += "something"
        }

        override fun remove(tag: String) {
            leaving[tag] = now + 30
            steps += "remove $tag"
        }

        override fun removeAll() {
            there.clear()
            steps += "remove all"
        }

        override fun isAllowed() = true
    }

    private val screen = Screen()
    private val around = object : Around {
        override fun steady() = now
        override fun timeOfDay() = now
        override fun pause(milliseconds: Long) {
            assertTrue(milliseconds > 0)
            now += milliseconds
        }

        override fun isSeen(target: Target) = target == seen
        override fun note(line: String) {
            notes += line
        }
    }
    private var unwraps = 0
    private val key = OpenedKey { unwraps++; it.reversedArray() }
    private val desk = AlertDesk(file, screen, key, around)

    private fun show(tag: String, ticket: String = "1", group: Group = Group.Asks, face: String? = null, timeout: Long? = null) =
        Show(tag, group, AlertText.Written("Mila"), AlertText.Written("Which one?"), AlertText.Fixed(Fixed.Decision), face, Ticket(ticket), Target.Chat(FonsoId(tag)), timeout, false)

    private fun arrives(does: Does, tells: Tells? = null): Tells? {
        says = AlertSays(does, 7, tells)
        return desk.arrived(Came.Dropped)
    }

    private fun steps() = steps.toList().also { steps.clear() }

    @Test
    fun `it's remembered only after it's on the screen`() {
        assertEquals(Tells.Account, arrives(Does.Show(show("a", timeout = 500)), Tells.Account))
        assertEquals(listOf("asked with []", "show a for 500", "done 7"), steps())
        assertNull(arrives(Does.Remove("a")))
        assertEquals(listOf("asked with [a]", "remove a", "done 7"), steps())
        assertEquals(Tells.Review("r"), arrives(Does.Nothing, Tells.Review("r")))
        assertEquals(listOf("asked with [a]", "done 7"), steps())
    }

    @Test
    fun `whatever Android refuses, something shows, and no record quotes it`() {
        screen.refusesFaces = true
        arrives(Does.Show(show("a", face = "picture")))
        assertEquals(listOf("asked with []", "show a", "done 7"), steps())
        screen.refusesAll = true
        arrives(Does.Show(show("b", face = "picture")))
        assertEquals(listOf("asked with [a]", "something", "done 7"), steps())
        screen.isBroken = true
        screen.refusesAll = false
        arrives(Does.Show(show("c")))
        assertEquals(listOf("asked with []", "show c", "done 7"), steps())
        says = null
        assertNull(desk.arrived(Came.Dropped))
        assertEquals(listOf("asked with []", "something"), steps())
        assertTrue(notes.any { "IllegalArgumentException" in it } && notes.any { "SecurityException" in it })
        assertTrue("$notes", notes.none { "words" in it || "Which" in it || "Mila" in it })
    }

    @Test
    fun `what the person has in front of them doesn't show, and an older one about it goes`() {
        seen = Target.Chat(FonsoId("a"))
        arrives(Does.Show(show("a")))
        assertEquals(listOf("asked with []", "done 7"), steps())
        seen = null
        arrives(Does.Show(show("a")))
        seen = Target.Chat(FonsoId("a"))
        steps()
        arrives(Does.Show(show("a", "2")))
        assertEquals(listOf("asked with [a]", "remove a", "done 7"), steps())
    }

    @Test
    fun `only the notification with the same ticket is taken away`() {
        arrives(Does.Show(show("a", "1")))
        arrives(Does.Show(show("b", "2")))
        steps()
        desk.takeAway(listOf(Gone("a", Ticket("0")), Gone("b", Ticket("2")), Gone("c", Ticket("3"))))
        assertEquals(listOf("remove b"), steps())
        desk.show(show("a", "9"), 8)
        assertEquals(listOf("show a", "done 8"), steps())
        desk.takeAway(listOf(Gone("a", Ticket("1"))))
        assertEquals(emptyList<String>(), steps())
    }

    /** Android drops the twenty-sixth without a word, and on Android 10 that's soon. */
    @Test
    fun `a hundred at once stay under what Android takes, and notices make room first`() {
        val asks = 15
        repeat(asks) { arrives(Does.Show(show("ask $it", group = Group.Asks))); now++ }
        repeat(100) { arrives(Does.Show(show("notice $it", group = Group.Notices))); now++ }
        assertTrue("${screen.most}", screen.most <= MOST_SHOWING)
        val there = screen.showing().map { it.tag }
        assertEquals(List(asks) { "ask $it" } + (95..99).map { "notice $it" }, there)
        repeat(10) { arrives(Does.Show(show("approval $it", group = Group.Approvals))); now++ }
        val left = screen.showing().map { it.tag }
        assertTrue("the newest is always there: $left", "approval 9" in left && left.none { it.startsWith("notice") } && "ask 0" !in left)
    }

    /** `RateEstimator` in Android's NotificationManagerService, by which it drops what replaces another one. */
    private class Rate {
        var last: Long? = null
        var between = 1_000.0
        private fun at(now: Long) = 0.7 * between + 0.3 * maxOf((now - last!!).toDouble(), 0.5)
        fun isTooMuch(now: Long) = last != null && 1_000 / at(now) > 5.0
        fun one(now: Long) {
            if (last != null) between = at(now)
            last = now
        }
    }

    @Test
    fun `an alert that takes the place of another one comes slowly enough for Android`() {
        val rate = Rate()
        repeat(15) { arrives(Does.Show(show("ask $it"))); rate.one(now); now++ }
        repeat(20) {
            arrives(Does.Show(show("ask 3", "$it")))
            assertFalse("the ${it}th is dropped", rate.isTooMuch(now))
            rate.one(now)
        }
        val before = now
        now += 5_000
        arrives(Does.Show(show("ask 3", "last")))
        assertEquals("nobody waits without a reason", before + 5_000, now)
    }

    @Test
    fun `the key is opened once, and wiped when Android wants memory`() {
        keyOfFile = byteArrayOf(1, 2, 3)
        repeat(3) { arrives(Does.Nothing) }
        assertEquals(1, unwraps)
        assertArrayEquals(byteArrayOf(3, 2, 1), usedKey)
        key.forget()
        arrives(Does.Nothing)
        assertEquals(2, unwraps)
        keyOfFile = byteArrayOf(4, 5)
        arrives(Does.Nothing)
        assertArrayEquals("the file has another key", byteArrayOf(5, 4), usedKey)
        assertEquals(3, unwraps)
        keyOfFile = null
        arrives(Does.Nothing)
        assertNull(usedKey)
    }

    @Test
    fun `nothing of a key stays in memory after it was forgotten`() {
        lateinit var opened: ByteArray
        val key = OpenedKey { wrapped -> wrapped.copyOf().also { opened = it } }
        val given = key.of(byteArrayOf(1, 2, 3))!!
        key.forget()
        assertArrayEquals(ByteArray(3), opened)
        assertArrayEquals("whoever uses it just now still can", byteArrayOf(1, 2, 3), given)
        val refused = OpenedKey { null }
        assertNull(refused.of(byteArrayOf(1)))
    }

    @Test
    fun `a sign-out leaves nothing`() {
        keyOfFile = byteArrayOf(1)
        arrives(Does.Show(show("a")))
        steps()
        desk.takeAllAway()
        assertEquals(listOf("remove all"), steps())
        arrives(Does.Nothing)
        assertEquals("the key was forgotten", 2, unwraps)
    }
}
