package io.cortexkit.alfonso.exchange

import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ThreadLocalRandom
import java.util.concurrent.atomic.AtomicReference
import kotlin.random.Random
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class FilesInMemoryTest {
    private val places = PlayedPlaces()
    private val threads = Turns()
    private val main = Turns()
    private val files = FilesInMemory(places, Writes(), threads, main)
    private val said = ArrayList<Any?>()
    private val key = ByteArray(3_000) { 7 }

    private fun runs() {
        threads.run()
        main.run()
    }

    @Test
    fun `it's saved when every byte is written, and otherwise nothing is left`() {
        files.save(from("key"), key, said::add)
        assertEquals("not on the main thread", emptyList<Any?>(), places.seen.keys.toList())
        runs()
        assertArrayEquals(key, places.seen[from("key").text])
        for ((room, failsAt) in listOf(0 to null, 2_999 to null, Int.MAX_VALUE to "begin", Int.MAX_VALUE to "finish")) {
            places.room = room
            places.failsAt = failsAt
            files.save(from("other"), key, said::add)
            runs()
            assertEquals("$room, $failsAt", setOf(from("key").text), places.seen.keys)
        }
        assertEquals(listOf<Any?>(true, false, false, false, false), said)
    }

    /** The person hears that it has failed, tries again and chooses the same document. */
    @Test
    fun `while a write to a document hangs, a second one fails at once and touches nothing`() {
        val first = files.save(from("key"), key, said::add)
        assertTrue(first.giveUp())
        places.seen[from("key").text] = ByteArray(0)
        files.save(from("key"), key) { said += "second $it" }
        main.run()
        assertEquals("it doesn't wait for the first one", listOf<Any?>("second false"), said)
        assertEquals(0, places.seen[from("key").text]?.size)
    }

    @Test
    fun restartingDoesNotLeaveAPartialRecoveryFileLookingSaved() {
        val address = from("backup.ckrecovery")
        val stopped = AssertionError("process ended")
        val provider = object : Places by places {
            override fun at(address: Address): Begun {
                val begun = places.at(address)
                return object : Begun by begun {
                    override val out = object : OutputStream() {
                        override fun write(byte: Int) {
                            places.seen[address.text] = byteArrayOf(byte.toByte())
                            throw stopped
                        }
                    }
                }
            }
        }
        FilesInMemory(provider, Writes(), threads, main).save(address, key, said::add)
        assertTrue(stopped === assertThrows(AssertionError::class.java) { threads.run() })
        assertEquals(1, places.seen.getValue(address.text)?.size)
        assertTrue(said.isEmpty())

        FilesInMemory(places, Writes(), threads, main)
        runs()
        assertNull("an incomplete recovery file remains visible after restart", places.seen[address.text])
    }

    @Test
    fun `one that is finished after it was given up deletes its file, and never that of a later one`() {
        // A place that takes all bytes and then doesn't come back.
        lateinit var first: FilesInMemory.Writing
        var hangs = true
        val slow = object : Places by places {
            override fun at(address: Address): Begun {
                val begun = places.at(address)
                return object : Begun by begun {
                    override fun finish() {
                        if (hangs) assertTrue(first.giveUp())
                        begun.finish()
                    }
                }
            }
        }
        val files = FilesInMemory(slow, Writes(), threads, main)
        first = files.save(from("key"), key, said::add)
        runs()
        assertEquals(listOf<Any?>(false), said)
        assertEquals("the late one is gone", emptySet<String>(), places.seen.keys)

        hangs = false
        files.save(from("key"), key, said::add)
        runs()
        assertEquals(listOf<Any?>(false, true), said)
        assertArrayEquals(key, places.seen[from("key").text])
    }

    @Test
    fun `giving up a file that is there already doesn't take it away`() {
        val writing = files.save(from("key"), key, said::add)
        threads.run()
        assertFalse(writing.giveUp())
        runs()
        assertEquals(listOf<Any?>(true), said)
        assertArrayEquals(key, places.seen[from("key").text])
    }

    /** With real threads. The person tries again with the same document until it's saved, and gives each one up after a while or not. */
    @Test
    fun `whatever is said about a document is true in the end`() {
        var saved = 0
        var notSaved = 0
        var refused = 0
        repeat(300) { seed ->
            val random = Random(seed)
            val document = AtomicReference<ByteArray?>()
            val slow = object : Places by places {
                override fun at(address: Address): Begun {
                    val (writes, returns, deletes) = List(3) { ThreadLocalRandom.current().nextLong(3) }
                    return object : Begun {
                        override val out = ByteArrayOutputStream()
                        override fun finish() {
                            Thread.sleep(writes)
                            document.set(out.toByteArray())
                            Thread.sleep(returns)
                        }
                        override fun delete() {
                            Thread.sleep(deletes)
                            document.set(null)
                        }
                    }
                }
            }
            val started = ArrayList<Thread>()
            val files = FilesInMemory(slow, Writes(), { work -> started += Thread(work).apply { start() } }, { it.run() })
            val savedIn = (0 until 8).firstOrNull { round ->
                val before = started.size
                val isSaved = CompletableFuture<Boolean>()
                val writing = files.save(from("key"), ByteArray(10) { round.toByte() }, isSaved::complete)
                if (started.size == before) refused++
                Thread.sleep(random.nextLong(4))
                if (random.nextInt(4) != 0) !writing.giveUp() && isSaved.get() else isSaved.get()
            }
            started.forEach(Thread::join)
            if (savedIn != null) saved++ else notSaved++
            assertArrayEquals("seed $seed", savedIn?.let { round -> ByteArray(10) { round.toByte() } }, document.get())
        }
        assertTrue("$saved, $notSaved, $refused", saved > 50 && refused > 50)
    }

    @Test
    fun `at most one byte more than allowed is read, and what can't be read is nothing`() {
        places.seen[from("exact").text] = ByteArray(9) { 1 }
        places.seen[from("long").text] = ByteArray(200_000) { 2 }
        places.seen[from("empty").text] = ByteArray(0)
        val read = ArrayList<ByteArray?>()
        for (name in listOf("exact", "long", "empty", "gone")) files.read(from(name), most = 9, read::add)
        runs()
        assertArrayEquals(ByteArray(9) { 1 }, read[0])
        assertArrayEquals(ByteArray(10) { 2 }, read[1])
        assertEquals(0, read[2]?.size)
        assertNull(read[3])
    }

    /** Keeps the arrays into which it was read. */
    private class Watched(private val bytes: ByteArray, private val breaks: Boolean = false) : InputStream() {
        val into = HashSet<ByteArray>()
        private var at = 0
        override fun read() = throw UnsupportedOperationException()
        override fun read(to: ByteArray, from: Int, most: Int): Int {
            into += to
            if (at == bytes.size) return if (breaks) throw IOException() else -1
            to[from] = bytes[at++]
            return 1
        }
    }

    @Test
    fun `no copy of a file that was read stays in memory`() {
        val whole = Watched(ByteArray(5) { 3 })
        val read = readUpTo(whole, 9)
        assertArrayEquals(ByteArray(5) { 3 }, read)
        assertTrue(whole.into.none { it === read })
        assertTrue(whole.into.all { array -> array.all { it == 0.toByte() } })

        val broken = Watched(ByteArray(5) { 3 }, breaks = true)
        assertTrue(runCatching { readUpTo(broken, 9) }.isFailure)
        assertTrue(broken.into.single().all { it == 0.toByte() })

        val tooLong = Watched(ByteArray(50) { 3 })
        assertTrue("then there's only the one", tooLong.into.isEmpty() && readUpTo(tooLong, 9) === tooLong.into.single())
    }
}
