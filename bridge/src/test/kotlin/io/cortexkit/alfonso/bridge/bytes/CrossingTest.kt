package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ApprovalPage
import io.cortexkit.alfonso.bridge.Batch
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.ChatPage
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Content
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.DocumentPage
import io.cortexkit.alfonso.bridge.Given
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Made
import io.cortexkit.alfonso.bridge.OfFeature
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.OpenFeatures
import io.cortexkit.alfonso.bridge.Pages
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.RowPictures
import io.cortexkit.alfonso.bridge.SearchPage
import io.cortexkit.alfonso.bridge.StepNews
import io.cortexkit.alfonso.bridge.StepPage
import io.cortexkit.alfonso.bridge.TestHooks
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chatRowsAfter
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.bridge.features.ProgramsPage
import io.cortexkit.alfonso.bridge.isSecret
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.stepPageAfter
import io.cortexkit.alfonso.bridge.shells.Copied
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.concurrent.atomic.AtomicInteger
import io.cortexkit.alfonso.bridge.features.Page as FeaturesPage

/**
 * Everything that crosses, in both directions, between the real Rust code and the real Kotlin code.
 *
 * Rust makes values by chance, with a fixed seed. The first ones go through every variant of every type one after the other. The
 * code for both sides is generated, and what is compared here isn't: `toString` comes from Kotlin's compiler, and the bytes that Rust
 * has read are compared with those that it had written.
 */
class CrossingTest {
    private val reader = Reader()

    private fun text() = String(TestHooks.exampleText())

    @Test
    fun `Kotlin reads what Rust writes`() {
        TestHooks.begin(1)
        repeat(3_000) {
            val bytes = TestHooks.example()
            assertEquals(text(), reader.next(bytes).toString())
        }
    }

    /** What a type hides in its text is seen here: Kotlin writes what it has read, and that has to be the same value for Rust. */
    @Test
    fun `Rust gets back what it has given, also where the text hides it`() {
        TestHooks.begin(6)
        repeat(1_000) {
            val bytes = TestHooks.example()
            val down = reader.next(bytes)
            assertEquals(down, reader.next(down.write()))
        }
    }

    @Test
    fun `Rust reads everything that Kotlin writes`() {
        val ways = listOf<(ByteArray) -> Pair<Any, ByteArray>>(
            { bytes -> readCommand(bytes).let { it to it.write() } },
            { bytes -> readSignal(bytes).let { it to it.write() } },
            { bytes -> readOpening(bytes).let { it to it.write() } },
            { bytes -> readView(bytes).let { it to it.write() } },
            { bytes -> readArrived(bytes).let { it to it.write() } },
        )
        for ((which, way) in ways.withIndex()) {
            TestHooks.begin(2)
            repeat(3_000) {
                val written = TestHooks.up(which)
                val text = text()
                val (value, again) = way(written)
                assertEquals(text, value.toString())
                assertArrayEquals(text, written, TestHooks.again(which, again))
            }
        }
    }

    /** Rust leaves out what is the same piece of memory as in the last page, and Kotlin takes the object that it has. */
    @Test
    fun `the page of a feature is whole, and what hasn't changed is the same object`() {
        TestHooks.begin(4)
        var last: OfFeature.Page? = null
        var (kept, compared, pages) = Triple(0, 0, 0)
        // The features take turns by chance, so the more there are, the longer it takes to see enough of one.
        while (pages < 5_000 || compared <= 200) {
            assertTrue("$pages pages, and only $compared pieces of this feature", pages++ < 50_000)
            val now = reader.next(TestHooks.featurePage()).feature as OfFeature.Page
            assertEquals(text(), now.page.toString())
            val (before, after) = last?.page to now.page
            if (before is FeaturesPage.Programs && after is FeaturesPage.Programs && now.follows != null) {
                val lists = { page: ProgramsPage -> listOf(page.cards, page.signIns, page.computers) }
                val pairs = lists(before.programsPage).zip(lists(after.programsPage)).filter { (one) -> one.isNotEmpty() }
                compared += pairs.size
                kept += pairs.count { (one, other) -> one === other }
            }
            last = now
        }
        // Rust keeps each piece with a chance of one half.
        assertTrue("of $compared pieces only $kept were left out", kept * 3 > compared)
    }

    @Test
    fun `a page that follows one that nobody has is asked for as a whole`() {
        TestHooks.begin(5)
        val follows = generateSequence { TestHooks.featurePage() }.first { (Reader().runCatching { next(it) }.isFailure) }
        assertThrows(BadBytes::class.java) { Reader().next(follows) }
        assertTrue(Reader().viewOf(follows) is View.Feature)
    }

    @Test
    fun `what an alert says and what its tap opens cross as they are`() {
        TestHooks.begin(7)
        repeat(1_000) {
            val says = reader.alertSays(TestHooks.alertSays())
            assertEquals(text(), says.toString())
            assertEquals(says, reader.alertSays(says.write()))
            val target = reader.target(TestHooks.target())
            assertEquals(text(), target.toString())
            assertEquals(target, reader.target(target.write()))
        }
    }

    @Test
    fun `half of a sign becomes a question mark and doesn't stop anything`() {
        val field = Field.Fonso(FonsoId("a"))
        val cut = Command(1, false, ComputerKey("b"), null, Kind.Draft(field, "Fox \uD83E", edition = 0, cursor = null, answers = null, urgent = false))
        assertEquals(Kind.Draft(field, "Fox ?", edition = 0, cursor = null, answers = null, urgent = false), readCommand(TestHooks.again(0, cut.write())).kind)
    }

    @Test
    fun `a long text makes the buffer grow, and arrives whole`() {
        val draft = Kind.Draft(Field.Fonso(FonsoId("a")), "Grüße 🦊 ".repeat(20_000), edition = 0, cursor = null, answers = null, urgent = false)
        val command = Command(1, false, null, null, draft)
        assertEquals(command, readCommand(TestHooks.again(0, command.write())))
    }

    @Test
    fun `any way of changes leads to the same rows on both sides`() {
        TestHooks.begin(3)
        val pages = Pages()
        var most = 0
        repeat(5_000) {
            val batch = (reader.next(TestHooks.change()).next.given as Given.Batch).batch
            pages.take(1, batch)
            val lists: List<Collection<Any?>> = when (batch.view) {
                View.Home -> listOf(pages.home.value!!.rows)
                View.Bell -> listOf(pages.bell.value!!.rows)
                is View.Fonso -> pages.fonso.value!!.let { listOf(it.needs, it.lanes) }
                View.Chat -> pages.chat.value!!.let { page ->
                    when (batch.content) {
                        is Content.Chat -> listOf(page.rows)
                        is Content.ChatFaces -> listOf(page.faces.toList())
                        is Content.ChatLinks -> listOf(page.links.toList(), listOfNotNull(page.chat))
                        else -> listOf(page.pictures.map { (row, its) -> RowPictures(row, its) })
                    }
                }
                is View.Room -> pages.room.value!!.let { listOf(if (batch.content is Content.Room) it.rows else it.links.values) }
                View.Approval -> listOf(listOfNotNull(pages.approval.value!!.text))
                View.Search -> listOf(pages.search.value!!.hits)
                View.Step -> pages.step.value!!.let { page -> page.news.step.run { listOfNotNull((first as First.Arguments).text, output?.text) }.map(page::linesOf) }
                View.Notes -> listOf(pages.notes.value!!.notes)
                View.Document -> listOf(pages.document.value!!.rows)
                else -> error("it has no rows")
            }
            assertEquals("step $it, ${batch.content.javaClass.simpleName}", text(), lists.joinToString("\n") { it.toList().toString() })
            most = maxOf(most, lists.sumOf { it.size })
        }
        assertTrue("the lists never grew", most > 50)
    }

    /** What a slow screen of a chat does: it takes some of the pages and never compares two lists. */
    @Test
    fun `a slow screen gets all steps of a chat and every place to go to`() {
        TestHooks.begin(9)
        val pages = Pages()
        val random = kotlin.random.Random(9)
        var shown: ChatPage? = null
        var rows = emptyList<io.cortexkit.alfonso.bridge.chat.Row>()
        var place: Any? = null
        // What it would have, if it had missed nothing. The faces stay when the page begins anew, until the core has said them once more.
        var faces = emptyMap<FonsoId, Face>()
        val links = LinkedHashMap<Any, Any>()
        var chat: Any? = null
        var missed = 0
        val (steps, anew) = listOf(AtomicInteger(), AtomicInteger())
        repeat(12_000) {
            val batch = (reader.next(TestHooks.change()).next.given as Given.Batch).batch
            pages.take(1, batch)
            when (val content = batch.content) {
                is Content.Chat -> {
                    if (content.batch.isNew) {
                        place = null
                        links.clear()
                        chat = null
                    }
                    place = content.batch.opens ?: place
                }
                is Content.ChatPictures -> {}
                is Content.ChatFaces -> faces = content.faces.toMap()
                is Content.ChatLinks -> {
                    if (content.links.chat != chat) links.clear()
                    chat = content.links.chat
                    links += content.links.links
                }
                else -> return@repeat
            }
            if (random.nextInt(4) > 0) {
                if (batch.content is Content.ChatFaces || batch.content is Content.ChatLinks) missed++
                return@repeat
            }
            val page = pages.chat.value!!
            val changes = page.changesFrom(shown)
            (if (changes == null) anew else steps).incrementAndGet()
            rows = if (changes == null) page.rows else chatRowsAfter(rows, changes)
            assertEquals(page.rows, rows)
            assertEquals(place, page.opensFrom(shown))
            assertEquals(faces, page.faces)
            assertEquals(links, page.links)
            assertEquals(chat, page.chat)
            place = null
            shown = page
        }
        assertTrue("$steps by steps, $anew anew", steps.get() > 100 && anew.get() > 10)
        assertTrue("it has missed only $missed of the faces and links", missed > 100)
        val now = pages.chat.value!!
        assertEquals("another core", null, now.changesFrom(ChatPage(Made(2, now.batchOfTheTest(), null), 1, now.batch, now.rows, emptyMap(), emptyMap(), emptyMap(), null, emptyList(), null)))
        assertEquals("nothing is new", emptyList<Any>(), now.changesFrom(now))
    }

    @Test
    fun `a slow screen gets all rows of a document`() {
        TestHooks.begin(11)
        val pages = Pages()
        val random = kotlin.random.Random(11)
        var shown: DocumentPage? = null
        var (more, anew) = 0 to 0
        repeat(12_000) {
            val batch = (reader.next(TestHooks.change()).next.given as Given.Batch).batch
            pages.take(1, batch)
            if (batch.content !is Content.Document || random.nextInt(4) > 0) return@repeat
            val page = pages.document.value!!
            val new = page.rowsSince(shown)
            if (new == null) anew++ else more++
            if (new != null) {
                // Each piece is one that the screen has already, as the same object, or it's among the new ones: those behind the last one, and those
                // whose blocks have got colors.
                val before = shown!!.rows
                val expected = page.rows.filterIndexed { at, piece -> before.getOrNull(at) !== piece }
                assertEquals(expected, new)
                assertTrue(new.size >= page.rows.size - before.size)
            }
            shown = page
        }
        assertTrue("$more times more, $anew times anew", more > 30 && anew > 30)
    }

    @Test
    fun `a slow screen gets all hits of a search`() {
        TestHooks.begin(12)
        val pages = Pages()
        val random = kotlin.random.Random(12)
        var shown: SearchPage? = null
        var hits = emptyList<Any>()
        var (more, anew) = 0 to 0
        repeat(12_000) {
            val batch = (reader.next(TestHooks.change()).next.given as Given.Batch).batch
            pages.take(1, batch)
            if (batch.content !is Content.Search || random.nextInt(4) > 0) return@repeat
            val page = pages.search.value!!
            val new = page.hitsSince(shown)
            if (new == null) anew++ else more++
            hits = if (new == null) page.hits else hits + new
            assertEquals(page.hits, hits)
            shown = page
        }
        assertTrue("$more times more, $anew times anew", more > 30 && anew > 30)
    }

    /** A proposal whose form can't open yet is opened again as it was opened first. */
    @Test
    fun `the form of a hire is opened again with what was filled in`() {
        TestHooks.begin(15)
        fun page(wanted: (HiringAt) -> Boolean) = generateSequence { reader.next(TestHooks.example()) }.take(200_000)
            .mapNotNull { (it.feature as? OfFeature.Page)?.page as? FeaturesPage.Hiring }.first { wanted(it.hiringPage.at) }
        val withForm = page { it is HiringAt.Form }
        val without = page { it !is HiringAt.Form }
        val first = Open.Hiring(OpenHiring.New(null))
        fun nextOpens(page: FeaturesPage): Open {
            val open = OpenFeatures()
            open.forCore(1, OnFeature.Open(first)) {}
            open.withNumber(1)!!.shows(page)
            return (open.forTheNextCore { 2 }.single().second as OnFeature.Open).page
        }
        val form = withForm.hiringPage.at as HiringAt.Form
        assertEquals(Open.Hiring(OpenHiring.Again(form.saved)), nextOpens(withForm))
        assertEquals(first, nextOpens(without))
    }

    @Test
    fun `a slow screen gets a copied text once`() {
        TestHooks.begin(14)
        val contents = generateSequence { (reader.next(TestHooks.change()).next.given as Given.Batch).batch.content }
        val news = contents.filterIsInstance<Content.Step>().first { it.news.isWhole }.news.copy(copied = null)
        val copied = Copied.Text("a line", 0)
        fun after(last: StepPage?, revision: Long, news: StepNews) =
            Content.Step(news).let { stepPageAfter(last, Made(1, Batch(View.Step, revision, it), null), it) }
        val first = after(null, 1, news)
        val second = after(first, 2, news.copy(isWhole = false, lines = emptyList(), copied = copied))
        val third = after(second, 3, news.copy(isWhole = false, lines = emptyList()))
        assertEquals("the second page was missed", copied, third.copiedSince(first))
        assertEquals("it was seen", null, third.copiedSince(second))
        assertEquals("a screen that was made anew", null, third.copiedSince(null))
        assertEquals("a page that is there by itself", null, first.copiedSince(first))
    }

    private fun ChatPage.batchOfTheTest() = Batch(View.Chat, revision, Content.Chat(number, batch))

    /** Nobody checks these bytes before they are read, so all that can happen is an exception that the reader's thread catches. */
    @Test
    fun `damaged bytes end in an exception of the usual kind or in nothing`() {
        TestHooks.begin(4)
        val random = kotlin.random.Random(4)
        repeat(3_000) {
            val bytes = TestHooks.example()
            repeat(3) { bytes[random.nextInt(bytes.size)] = random.nextInt().toByte() }
            try {
                reader.next(bytes)
            } catch (_: RuntimeException) {
            } catch (_: OutOfMemoryError) {
            }
        }
    }

    @Test
    fun `the page of a batch is known even when its rows can't be read`() {
        TestHooks.begin(5)
        val batches = generateSequence { TestHooks.example() }.filter { reader.next(it).next.given is Given.Batch }.take(50)
        for (bytes in batches) assertEquals((reader.next(bytes).next.given as Given.Batch).batch.view, reader.viewOf(bytes))
        assertEquals(null, reader.viewOf(ByteArray(8)))
        assertThrows(RuntimeException::class.java) { reader.next(ByteArray(0)) }
    }

    /** A screen has single rows of the page in its hands, and what is allowed to whom is nobody's business but the person's. */
    @Test
    fun `no part of the page of the permissions says in its text what it holds`() {
        TestHooks.begin(8)
        val pages = generateSequence { reader.next(TestHooks.example()).next.given }
            .filterIsInstance<Given.Batch>().map { it.batch.content }.filterIsInstance<Content.Permissions>().take(300)
        val texts = HashSet<String>()
        for (page in pages) {
            texts += page.toString().replace(Regex("number=-?\\d+"), "number=1")
            texts += page.facts.asking.toString()
            when (val shown = page.facts.shown) {
                is PermissionsShown.Holders -> (shown.page.holders + shown.page.notes + shown.page.said).mapTo(texts) { it.toString() }
                is PermissionsShown.Holder -> shown.page.rows.forEach { row -> texts += listOf(row, row.key, row.subject, row.mail, row.places).map(Any?::toString) }
                is PermissionsShown.Search -> texts += shown.found.toString()
                PermissionsShown.Question -> {}
            }
        }
        val words = Regex("\\[?((\\w+(\\(\\.\\.\\))?)(, )?)*]?")
        assertEquals(setOf("Permissions(number=1, facts=PermissionsFacts(..))"), texts.filterNot(words::matches).toSet())
        assertTrue(texts.containsAll(listOf("Row(..)", "RowKey(..)", "HolderRow(..)", "TheirWords(..)", "PermissionsFound(..)")))
    }

    @Test
    fun `nothing that is secret stands in a text`() {
        val secret = "0123-secret"
        val returned = Command(1, false, null, null, Kind.Joining(OnJoining.Returned(Secret(secret))))
        assertFalse(returned.toString(), secret in returned.toString())
        assertFalse(secret in OnJoining.EnterCode(Secret(secret)).toString())
        assertEquals("3 bytes", Bytes(byteArrayOf(1, 2, 3)).toString())
        assertFalse("a page isn't a text", ApprovalPage::class.java.declaredMethods.any { it.name == "toString" })
    }

    @Test
    fun `the call locale stays out of text and restart notes`() {
        val language = "zh-Hant-TW"
        val begin = OnCall.Begin(FonsoId("juniper"), language)
        val kind = Kind.Call(CallNumber(1, 2), begin)
        assertTrue(kind.isSecret)
        assertFalse(language in begin.toString())
        assertFalse(language in kind.toString())
    }
}
