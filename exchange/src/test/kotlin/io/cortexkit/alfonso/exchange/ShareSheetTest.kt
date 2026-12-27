package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.Trouble
import java.io.File
import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private const val NUMBER = 7L
private val TO = listOf(ShareTo.Fonso(FonsoId("ada")))

class ShareSheetTest {
    @Test
    fun `a share goes to as many as the core allows`() {
        val core = Regex("""const TARGETS: usize = (\d+);""").find(File(System.getProperty("alfonso.sharing")!!).readText())!!.groupValues[1]
        assertEquals(core.toInt(), ShareSheet.MOST_TARGETS)
    }

    @Test
    fun `what can't change isn't tried again`() {
        shares(from("large") to Theirs("application/pdf", trouble = Trouble.TooLarge))
        world.settles()
        assertEquals(listOf(NotThere.Phone(Trouble.TooLarge)), whyNot())
        assertEquals("nothing goes, and nothing can be tried", false to false, state.canSend to state.canTryAgain)
    }

    private var world = PlayedWorld()
    private var sheet = open()

    private fun open() = ShareSheet(NUMBER, world, world, world, OUR_PACKAGE) {}

    private fun begin(random: Random? = null) {
        world = PlayedWorld(random)
        sheet = open()
    }

    private fun given(vararg files: Pair<Address, Theirs>, text: String? = null): GivenByApp {
        world.theirs += files
        return GivenByApp("*/*", null, listOfNotNull(text), files.map { it.first })
    }

    private fun shares(vararg files: Pair<Address, Theirs>, text: String? = null) = given(*files, text = text).also { sheet.begin(it, cameBack = false) }

    private val state get() = sheet.state.value
    private fun whyNot() = state.files.map { (it.state as? SharedFile.State.Not)?.why }
    private fun names() = state.files.map { (it.state as? SharedFile.State.There)?.file?.name }

    @Test
    fun `words alone can go at once`() {
        shares(text = "Look at this")
        assertTrue(state.canSend)
        sheet.send("A note", TO)
        assertEquals("nothing is said before it's on the disk", Stands.Storing, state.stands)
        world.settles()
        assertEquals(Stands.Sent, state.stands)
        val sent = world.sent.getValue(NUMBER)
        assertEquals(listOf("A note", listOf("Look at this"), TO), listOf(sent.note, sent.given.texts, sent.to))
        sheet.close()
        assertTrue("a share that was sent stays", world.commands.none { it is Kind.Unstage })
    }

    @Test
    fun `send waits for the files, and they go in the order in which they were given`() {
        val (a, b, c) = listOf(from("a"), from("b"), from("c"))
        shares(a to Theirs("image/jpeg", name = "fox.jpg"), b to Theirs("image/png", name = null), c to Theirs("application/pdf", name = "c.pdf"))
        world.copies(c)
        world.copies(b)
        sheet.send("", TO)
        assertEquals(Stands.WaitsForFiles, state.stands)
        assertFalse("not twice", state.canSend)
        world.settles()
        assertEquals(Stands.Sent, state.stands)
        assertEquals("the names that the Fonso gets", listOf("fox.jpg", "Shared 2", "c.pdf"), names())
        assertEquals(listOf(true, true, false), state.files.map { it.isPhoto })
        world.nothingIsLeftBehind()
    }

    @Test
    fun `too much and nothing are said at once, and nothing is copied`() {
        for ((given, stands) in listOf(
            GivenByApp("image/jpeg", null, emptyList(), (1..5).map { from("$it") }) to Stands.TooMany(arePhotos = true),
            GivenByApp("*/*", null, listOf("words"), (1..5).map { from("$it") }) to Stands.TooMany(arePhotos = false),
            GivenByApp("text/plain", "A title says nothing", listOf(" "), emptyList()) to Stands.Empty,
        )) {
            begin()
            sheet.begin(given, cameBack = false)
            assertEquals(stands, state.stands)
            assertFalse(state.canSend)
            sheet.send("note", TO)
            assertEquals(emptyList<Kind>(), world.commands)
            assertEquals(emptyMap<Address, Int>(), world.reads)
        }
    }

    @Test
    fun `an app that never answers is over after ten seconds, and only its file is read again`() {
        val (slow, quick) = listOf(from("slow"), from("quick"))
        shares(slow to Theirs("image/jpeg", answers = false), quick to Theirs("image/jpeg"))
        world.settles()
        sheet.send("", TO)
        world.waits(9_999)
        assertEquals(Stands.WaitsForFiles, state.stands)
        world.waits(1)
        assertEquals(listOf(NotThere.TooSlow, null), whyNot())
        assertEquals("never less than was given", Stands.Open to false, state.stands to state.canSend)
        assertNull(world.sent[NUMBER])
        assertTrue(state.canTryAgain)

        world.theirs[slow] = Theirs("image/jpeg")
        sheet.tryAgain()
        world.settles()
        assertEquals(mapOf(slow to 2, quick to 1), world.reads)
        assertTrue(state.canSend)
        sheet.send("", TO)
    }

    @Test
    fun `a slow one is waited for as long as something comes`() {
        val slow = from("slow")
        shares(slow to Theirs("image/jpeg", answers = false))
        repeat(20) {
            world.waits(9_000)
            world.piece(slow)
        }
        assertEquals(listOf(null), whyNot())
        world.waits(9_999)
        assertEquals(listOf(null), whyNot())
        world.waits(1)
        assertEquals(listOf(NotThere.TooSlow), whyNot())
    }

    @Test
    fun `our own files and the old kind of address are never read`() {
        shares(
            Address("file:///data/data/$OUR_PACKAGE/no_backup/core/store", "file", "") to Theirs("image/jpeg"),
            Address("content://$OUR_PACKAGE.camera/camera/a.jpg", "content", "$OUR_PACKAGE.camera") to Theirs("image/jpeg"),
            Address("content://$OUR_PACKAGE%2Eout/1/a.jpg", "content", "$OUR_PACKAGE.out") to Theirs("image/jpeg"),
            Address("content://10@$OUR_PACKAGE.page/page/1/1", "content", "10@$OUR_PACKAGE.page") to Theirs("image/jpeg"),
            text = "words that go with them",
        )
        world.settles()
        assertEquals(List(4) { NotThere.Phone(Trouble.NotAllowed) }, whyNot())
        assertEquals(emptyMap<Address, Int>(), world.reads)
        assertFalse(state.canSend)
    }

    @Test
    fun `a share that the core refuses can be sent once more`() {
        shares(text = "words")
        world.refuses = { if (it is Kind.Share) End.Refused(Refused.TooLong) else null }
        sheet.send("a long note", TO)
        world.settles()
        assertEquals(End.Refused(Refused.TooLong), state.refused)
        assertTrue(state.canSend)
        world.refuses = { null }
        sheet.send("a note", TO)
        assertNull("the old reason is gone", state.refused)
        world.settles()
        assertEquals("a note", world.sent.getValue(NUMBER).note)
    }

    @Test
    fun `cancelling at any moment leaves nothing`() {
        eachMoment { steps ->
            sheet.close()
            world.settles()
            assertEquals("after $steps steps", emptyMap<String, KeptFile>(), world.folder)
            assertNull(world.sent[NUMBER])
        }
    }

    @Test
    fun `leaving the account and having no computer leave nothing either`() {
        eachMoment { steps ->
            world.leaves()
            sheet.left()
            world.settles()
            assertEquals("after $steps steps", emptyMap<String, KeptFile>(), world.folder)
            assertEquals(Stands.Over, state.stands)
        }
        eachMoment { steps ->
            sheet.appIs(Stage.NoComputer)
            world.settles()
            assertEquals("after $steps steps", emptyMap<String, KeptFile>(), world.folder)
            assertEquals(Stands.NotSetUp, state.stands)
        }
    }

    /** Everything is found by the number, and what is there isn't copied again. */
    @Test
    fun `when Android has ended the app at any moment, the sheet comes back with everything in it`() {
        eachMoment { steps ->
            val before = world.staged[NUMBER].orEmpty().size
            world.ends()
            val kept = world.staged[NUMBER].orEmpty().toList()
            val reads = world.reads.values.sum()
            sheet = open()
            sheet.begin(given(*FILES), cameBack = true)
            world.settles()
            assertTrue("after $steps steps", kept.size >= before)
            assertEquals("after $steps steps", FILES.size - kept.size, world.reads.values.sum() - reads)
            assertEquals("after $steps steps", listOf("1", "2", "3"), names())
            sheet.send("", TO)
            world.settles()
            assertEquals("after $steps steps", Stands.Sent, state.stands)
            world.nothingIsLeftBehind("after $steps steps")
        }
    }

    @Test
    fun `one that was sent before the app ended says so`() {
        shares(*FILES)
        world.settles()
        sheet.send("", TO)
        world.ends()
        assertEquals("the next process has sent it", setOf(NUMBER), world.sent.keys)
        sheet = open()
        sheet.begin(given(*FILES), cameBack = true)
        world.settles()
        assertEquals(Stands.Sent, state.stands)
        assertEquals("nothing looks as if it still came", listOf("1", "2", "3"), names())
        assertFalse(state.canSend)
        val commands = world.commands.size
        sheet.coreIsNew()
        assertEquals("a new core has to be asked for it", listOf(Kind.ReadStaged(NUMBER)), world.commands.drop(commands))
    }

    @Test
    fun `a restored share still says that it sends only the first picture`() {
        val animation = from("animation") to Theirs("image/gif", size = MOST_OF_A_FILE + 1, name = "animation.gif")
        val photo = from("photo") to Theirs("image/jpeg", name = "photo.jpg")
        val original = shares(animation, photo)
        world.settles()
        fun warnings() = state.files.map { (it.state as SharedFile.State.There).onlyFirstPicture }
        assertEquals(listOf(true, false), warnings())
        val reads = world.reads.toMap()

        world.ends()
        sheet = open()
        sheet.begin(original, cameBack = true)
        world.settles()

        assertEquals("the restored share must still warn about the missing frames", listOf(true, false), warnings())
        assertEquals("the staged files do not need to be read again", reads, world.reads)
        sheet.send("", TO)
        world.settles()
        assertEquals(Stands.Sent, state.stands)
    }

    @Test
    fun `whatever happens, a share goes whole and once, or not at all`() {
        val types = listOf("image/jpeg", "image/gif", "image/bad", "text/plain")
        repeat(2_000) { seed ->
            val random = Random(seed)
            begin(random)
            world.refuses = { if (it is Kind.Stage && random.nextInt(8) == 0) End.Refused(Refused.StorageFull) else null }
            val files = Array(random.nextInt(5)) { from("$it") to Theirs(types.random(random), name = "$it", answers = random.nextInt(6) > 0) }
            shares(*files, text = "words")
            var isClosed = false
            repeat(random.nextInt(40)) {
                when (random.nextInt(12)) {
                    0 -> sheet.send("", TO)
                    1 -> sheet.tryAgain()
                    2 -> world.waits(random.nextLong(6_000))
                    3 -> if (random.nextInt(4) == 0) {
                        sheet.close()
                        isClosed = true
                    }
                    4 -> if (!isClosed && random.nextInt(4) == 0) {
                        world.ends()
                        sheet = open()
                        sheet.begin(given(*files, text = "words"), cameBack = true)
                    }
                    else -> world.step()
                }
            }
            world.settles()
            world.waits(20_000)
            world.settles()
            // The core looks whether every file is there, with each "Send" that it gets.
            world.nothingIsLeftBehind("seed $seed")
            assertTrue("seed $seed: nothing hangs", state.files.none { it.state is SharedFile.State.Coming })
            if (state.stands == Stands.Sent) assertTrue("seed $seed", NUMBER in world.sent)
            // The app has ended right after the tap, and the person has closed the window that came back before it could say so.
            else if (NUMBER in world.sent) assertTrue("seed $seed: ${state.stands}", isClosed && state.stands == Stands.Over)
        }
    }

    private fun eachMoment(check: (steps: Int) -> Unit) {
        var steps = 0
        do {
            begin()
            shares(*FILES)
            var goesOn = true
            repeat(steps) { goesOn = world.step() }
            check(steps)
            steps++
        } while (goesOn)
        assertTrue("only $steps steps", steps > 8)
    }

    private companion object {
        val FILES = arrayOf(from("a") to Theirs("image/jpeg", name = "1"), from("b") to Theirs("text/plain", name = "2"), from("c") to Theirs("image/gif", name = "3"))
    }
}
