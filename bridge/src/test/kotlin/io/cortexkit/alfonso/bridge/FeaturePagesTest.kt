package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.FakeLibrary.Moment
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.OnJourney
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.features.OnRun
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenJourney
import io.cortexkit.alfonso.bridge.features.OpenMakeup
import io.cortexkit.alfonso.bridge.features.OpenPrograms
import io.cortexkit.alfonso.bridge.features.OpenRun
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.features.Whom
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.run.Stands
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.util.Collections
import io.cortexkit.alfonso.bridge.features.Page as FeaturesPage

/** The pages of the features, with cores that say and do what the test wants. */
class FeaturePagesTest {
    @get:Rule val folder = TemporaryFolder()
    private val phone = FakePhone()
    private val library = FakeLibrary(phone)
    private val lines = Collections.synchronizedList(ArrayList<String>())
    private lateinit var core: Core
    private var revision = 10L

    @Before
    fun start() {
        core = Core({ library }, phone, setup(folder.root, null) { it.run() }) { lines += it }
        core.start()
        eventually("a core is open") { core.pages.app.value != null }
    }

    @After
    fun end() {
        core.close()
        phone.close()
    }

    private fun eventually(what: String, done: () -> Boolean) {
        val end = System.nanoTime() + 30_000_000_000
        while (!done()) {
            assertTrue("never happened: $what. The last lines: ${lines.takeLast(5)}", System.nanoTime() < end)
            Thread.sleep(1)
        }
    }

    private fun run(name: String) = Open.Run(OpenRun(ComputerKey("a computer"), name, fonso = null, text = 100))
    private val programs = Open.Programs(OpenPrograms(emptyList(), emptyList(), sheet = null))
    private fun say(what: OnFeature, then: (End) -> Unit = {}) = core.command(Kind.Feature(what), then = then)

    /** What the newest core has got about the features. */
    private fun got() = library.look { last.commands.mapNotNull { got -> (got.kind as? Kind.Feature)?.let { got.id to it.what } } }

    private fun shows(number: Long, isOver: Boolean = false, stands: Stands = Stands.Good) = library.change {
        val page = RunPage(computer = null, by = null, stands, shown = null)
        last.out += feature(number, revision++, FeaturesPage.Run(page), isOver)
    }

    /** The next core opens as soon as this one has ended. */
    private fun panic() {
        val before = library.look { cores.size }
        fun stops() = synchronized(lines) { lines.count { STOPPED in it } }
        val stopsBefore = stops()
        library.change { panicsAt = Moment.BeforeItIsRead }
        core.command(Kind.KeysAgain)
        eventually("the panic is known") { stops() > stopsBefore }
        // The core that follows a second panic waits a little.
        if ("wait=5000" in synchronized(lines) { lines.last { STOPPED in it } }) phone.advance(5_000)
        eventually("the next core") { library.look { cores.size } > before }
        eventually("it has begun") { library.look { last.commands.any { it.kind == Kind.KeysAgain } } }
    }

    @Test
    fun `a page is opened, watched, fed and closed`() {
        val ends = ArrayList<End>()
        val opening = say(OnFeature.Open(run("one"))) { ends += it }
        eventually("it's open") { ends == listOf<End>(End.Done) }
        assertNull("the core hasn't said anything yet", core.pages.run.value)
        shows(opening)
        eventually("the page") { core.pages.run.value != null }
        val page = core.pages.run.value!!
        assertEquals(opening to opening, page.opening to page.number)
        assertEquals(Stands.Good, page.page?.stands)

        say(OnFeature.OnTop(opening))
        say(OnFeature.Input(page.number, Input.Run(OnRun.Finger(true)))) { ends += it }
        say(OnFeature.Close(opening))
        assertNull("it's gone at once", core.pages.run.value)
        val expected = listOf(
            OnFeature.Open(run("one")), OnFeature.OnTop(opening), OnFeature.Input(opening, Input.Run(OnRun.Finger(true))), OnFeature.Close(opening),
        )
        eventually("the core knows it all") { got().map { it.second } == expected }
        // One that was on its way.
        shows(opening)
        val rooms = say(OnFeature.OnTop(null))
        eventually("a later command") { got().last().first == rooms }
        assertNull(core.pages.run.value)
        assertEquals("an input has no end", 1, ends.size)
    }

    @Test
    fun `several are open at once, and each at most once`() {
        val first = say(OnFeature.Open(run("one")))
        val other = say(OnFeature.Open(programs))
        val second = say(OnFeature.Open(run("two")))
        shows(first)
        shows(second, stands = Stands.NotRefreshed)
        eventually("the second one") { core.pages.run.value?.opening == second }
        // The screen of the first one goes away behind the opening of the second one.
        say(OnFeature.Close(first))
        assertEquals(second, core.pages.run.value?.opening)
        panic()
        val opened = got().map { it.second }.filterIsInstance<OnFeature.Open>().map { it.page }
        assertEquals(listOf(programs, run("two")), opened)
        assertNotEquals(other, got().first().first)
    }

    @Test
    fun `a new core opens them once more, and nothing that was meant for the old page reaches the new one`() {
        val opening = say(OnFeature.Open(run("one")))
        say(OnFeature.OnTop(opening))
        shows(opening)
        eventually("the page") { core.pages.run.value != null }
        val old = core.pages.run.value!!
        panic()
        assertSame("the page stays until there is another one", old, core.pages.run.value)
        val (number, open) = got()[0]
        assertEquals(OnFeature.Open(run("one")), open)
        assertNotEquals(opening, number)
        assertEquals(OnFeature.OnTop(number), got()[1].second)

        // A tap on what is still on the screen keeps its number, and with that the new core does nothing.
        say(OnFeature.Input(old.number, Input.Run(OnRun.Finger(true))))
        shows(number, stands = Stands.NotRefreshed)
        eventually("the new page") { core.pages.run.value?.number == number }
        assertEquals("for the screen it's still the same opening", opening, core.pages.run.value?.opening)
        eventually("the tap") { got().last().second == OnFeature.Input(opening, Input.Run(OnRun.Finger(true))) }
        say(OnFeature.Close(opening))
        eventually("it's closed by the number that the core knows") { got().last().second == OnFeature.Close(number) }
    }

    @Test
    fun `what the person has changed and not saved is still there with the next core, on the tab in front`() {
        val fonso = FonsoId("a")
        fun shows(number: Long, draft: Bytes?) = library.change {
            val page = MakeupPage(
                Whom(fonso, name = null, Face(file = null, Rgb(0))), persona = null, personaChange = null, computer = null, summary = null, frame = null, rows = null, tool = null, bar = null,
                sheet = null, cannotSign = null, running = emptyList(), owners = emptyList(), refused = emptyList(), draft = draft,
            )
            last.out += feature(number, revision++, FeaturesPage.Makeup(page), false)
        }
        val opening = say(OnFeature.Open(Open.Makeup(OpenMakeup(fonso, Tab.Tools, draft = null))))
        say(OnFeature.Input(opening, Input.Makeup(OnMakeup.Shows(Tab.Skills))))
        val draft = Bytes(byteArrayOf(1, 2, 3))
        shows(opening, draft)
        eventually("the change") { core.pages.makeup.value?.page?.draft == draft }
        panic()
        val (number, open) = got()[0]
        assertEquals(OnFeature.Open(Open.Makeup(OpenMakeup(fonso, Tab.Skills, draft))), open)
        // Now they save it or throw it away.
        shows(number, draft = null)
        eventually("nothing is changed any more") { core.pages.makeup.value?.let { it.number == number && it.page?.draft == null } == true }
        panic()
        assertEquals(OnFeature.Open(Open.Makeup(OpenMakeup(fonso, Tab.Skills, draft = null))), got()[0].second)
    }

    @Test
    fun `a page that something else covers is still covered with the next core`() {
        val journey = Open.Journey(OpenJourney(FonsoId("a")))
        fun isInFront(number: Long, on: Boolean) = OnFeature.Input(number, Input.Journey(OnJourney.InFront(on)))
        val opening = say(OnFeature.Open(journey))
        say(isInFront(opening, false))
        panic()
        val number = got()[0].first
        assertEquals(listOf(OnFeature.Open(journey), isInFront(number, false)), got().map { it.second })
        say(isInFront(number, true))
        panic()
        assertEquals("it's in front as soon as it's open", listOf(OnFeature.Open(journey)), got().map { it.second })
    }

    @Test
    fun `one that is over stays until it's closed, and isn't opened again`() {
        val opening = say(OnFeature.Open(run("one")))
        shows(opening, isOver = true)
        eventually("its last word") { core.pages.run.value?.isOver == true }
        panic()
        assertEquals(emptyList<Any>(), got())
        assertEquals(true, core.pages.run.value?.isOver)
        say(OnFeature.Close(opening))
        assertNull(core.pages.run.value)
    }

    @Test
    fun `what was said when no core was open is done when one is`() {
        library.change { panicsAt = Moment.BeforeItIsDone }
        val ends = Collections.synchronizedList(ArrayList<End>())
        say(OnFeature.Open(run("one"))) { ends += it }
        eventually("its one end") { ends.toList() == listOf<End>(End.Done) }
        eventually("the next core has it") { library.look { cores.size } == 2 && got().size == 1 }
    }

    @Test
    fun `where a page leads stays until somebody has gone there`() {
        val question = GoTo.Question(QuestionId("one"))
        library.change {
            last.out += Given.GoTo(GoTo.Fonso(FonsoId("a")))
            last.out += Given.GoTo(question)
            val opens = Given.Opens("run")
            boxes[opens] = OfFeature.Opens(run("one"))
            last.out += opens
        }
        eventually("both") { core.leads.value.size == 2 && core.leads.value.last() is Lead.Opens }
        val (to, opens) = core.leads.value
        assertEquals("only the newest place counts", question, (to as Lead.To).place)
        assertEquals(run("one"), (opens as Lead.Opens).page)
        core.followed(to)
        assertEquals(listOf(opens), core.leads.value)
        panic()
        eventually("the feature of the new core says it again") { core.leads.value.isEmpty() }
    }

    @Test
    fun `nothing of them stays when the phone has left its account`() {
        val opening = say(OnFeature.Open(run("one")))
        shows(opening)
        eventually("the page") { core.pages.run.value != null }
        library.change { last.out += Given.StartOver }
        eventually("the account is left") { core.leftAccounts.value == 1 }
        assertNull(core.pages.run.value)
        eventually("the next core") { library.look { cores.size } == 2 }
        assertEquals(emptyList<Any>(), got())
    }
}

/** How a line of the record about the end of a core begins. */
private const val STOPPED = "the core has stopped"
