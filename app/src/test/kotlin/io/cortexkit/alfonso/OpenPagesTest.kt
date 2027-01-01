package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Layout
import io.cortexkit.alfonso.bridge.OnDetails
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OpenChat
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.SavedForm
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.chat.Aim
import io.cortexkit.alfonso.bridge.details.WorkKey
import io.cortexkit.alfonso.bridge.details.WorkKind
import io.cortexkit.alfonso.bridge.features.ComputerDevicesPage
import io.cortexkit.alfonso.bridge.features.DevicesStatus
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnComputerDevices
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenComputerDevices
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.bridge.features.OpenNotices
import io.cortexkit.alfonso.bridge.features.OpenQuotas
import io.cortexkit.alfonso.bridge.features.OpenSecrets
import io.cortexkit.alfonso.bridge.features.OpenSetup
import io.cortexkit.alfonso.bridge.features.OpenShells
import io.cortexkit.alfonso.bridge.features.OpenWorker
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.notes.Document
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.words.Misled
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.flows.allFlows
import io.cortexkit.alfonso.navigation.AtNotices
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.FlowKey
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.bridge.chat.AdmissionPage
import io.cortexkit.alfonso.navigation.SettingsPage
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.settings.NameEditor
import io.cortexkit.alfonso.settings.OnComputer
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

/** Pages of the app stand here for made-up needs, because the rules are the same for all of them. */
class OpenPagesTest {
    @Test
    fun `a restore opens the original folder list or all computers, never the replacement by name`() {
        assertEquals(Destination.Folders(ComputerKey("a")), admissionDestination(AdmissionPage.Folders("a")))
        assertEquals(Destination.Computers, admissionDestination(AdmissionPage.Computers))
    }

    private val sent = ArrayList<Kind>()
    private var number = 0L
    private val pages = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHomeHere, ::needsHere)

    private fun chat(its: Needs.OfChat) = Kind.Open(OpenPage.Chat(OpenChat(its.fonso, Aim.Usual)))

    private val juniper = FonsoId("agent_juniper")
    private val moss = FonsoId("agent_moss")
    private val wren = FonsoId("agent_wren")

    private val budgets = Destination.Computers
    private val quotas = Destination.Computer(ComputerKey("a"))
    private val otherQuotas = Destination.Computer(ComputerKey("b"))
    private val rooms = Destination.AddComputer
    private val nothing = Destination.Settings(SettingsPage.All)

    private val itsBudgets = Needs.OfFeature("budgets", Open.Budgets)
    private fun itsQuotas(page: Destination) = Needs.OfFeature(page, Open.Quotas(OpenQuotas(null)))

    private fun needsHere(page: Destination): List<Needs> = when (page) {
        budgets -> listOf(itsBudgets)
        quotas, otherQuotas -> listOf(itsQuotas(page))
        rooms -> listOf(Needs.OfCore(Kind.Show(View.Rooms)))
        is Destination.Document, is Destination.Step, is Destination.Flows, is Destination.SignIns, is Destination.SearchInChat -> needs(page)
        // This fixture leaves out the chat's secondary features on both the home and search-result pages.
        is Destination.FoundInChat -> needs(page).filterNot { it is Needs.OfFeature && it.isPart }
        else -> emptyList()
    }

    private fun needsAtHomeHere(pane: Pane, fonso: FonsoId?, sheet: Sheet?): List<Needs> {
        val (ofCore, features) = needsAtHome(pane, fonso, sheet).partition { it is Needs.OfCore }
        return ofCore + when {
            fonso == null -> emptyList()
            pane == Pane.Details -> listOf(Needs.OfFeature(fonso, Open.Shells(OpenShells(fonso))))
            else -> features.filterNot { it is Needs.OfFeature && it.isPart }
        }
    }

    /** What the core hears when the person goes there. */
    private fun goes(vararg above: Destination, sheet: Sheet? = null, pane: Pane = Pane.Board, fonso: FonsoId? = juniper) =
        hears { pages.follows(Where(pane, above.toList(), sheet), fonso) }

    private fun hears(happens: () -> Unit): List<Any?> {
        sent.clear()
        happens()
        return sent.map { kind ->
            if (kind is Kind.Dock) return@map kind.command
            when (val what = (kind as? Kind.Feature)?.what) {
                is OnFeature.Open -> what.page.javaClass.simpleName
                is OnFeature.Close -> "close ${what.page}"
                is OnFeature.OnTop -> "top ${what.page}"
                else -> (kind as? Kind.Open)?.page?.javaClass?.simpleName ?: (kind as Kind.Show).view
            }
        }
    }

    /** The home page is open, and the core knows it. */
    private fun begins() = assertEquals(listOf(View.Fonso(juniper)), goes())

    @Test
    fun `only the open computer gets a restore reader and Programs stays in front`() {
        val open = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHomeHere, ::needs)
        fun visit(vararg pages: Destination) = open.follows(Where(above = pages.toList()), juniper)
        val list = Destination.Computers
        val first = Destination.Computer(ComputerKey("garden"))
        val second = Destination.Computer(ComputerKey("orchard"))
        visit(list)
        assertNull(open.openingOf(restoreOn(first)))
        visit(list, first)
        val reader = checkNotNull(open.openingOf(restoreOn(first)))
        val programs = checkNotNull(open.openingOf(programsOn(first)))
        assertEquals(programs, sent.filterIsInstance<Kind.Feature>().mapNotNull { it.what as? OnFeature.OnTop }.last().page)
        assertEquals(Open.Restore(io.cortexkit.alfonso.bridge.features.OpenRestore(first.key)), open.formOf(restoreOn(first)))
        visit(list, first)
        assertEquals(reader, open.openingOf(restoreOn(first)))
        visit(list, first, second)
        assertNull(open.openingOf(restoreOn(first)))
        assertTrue(checkNotNull(open.openingOf(restoreOn(second))) > reader)
        visit(list)
        assertNull(open.openingOf(restoreOn(second)))
    }

    /** One answer of a computer counts on all pages that show something of it, and what is open on the page with the updates outlives a page over it. */
    @Test
    fun `the versions of all computers are one page for as long as any of theirs is open`() {
        val open = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHomeHere, ::needs)
        fun visit(vararg pages: Destination) = open.follows(Where(above = pages.toList()), juniper)
        val list = Destination.Computers
        val computer = Destination.Computer(ComputerKey("garden"))
        visit()
        assertNull(open.openingOf(versionsOfAll))
        visit(list)
        val opening = checkNotNull(open.openingOf(versionsOfAll))
        for (pages in listOf(
            arrayOf(list, Destination.Updates), arrayOf(list, computer), arrayOf(list, computer, Destination.Parts(computer.key)),
            arrayOf(list, computer, Destination.Folders(computer.key)), arrayOf(list),
        )) {
            visit(*pages)
            assertEquals(opening, open.openingOf(versionsOfAll))
        }
        visit()
        assertNull(open.openingOf(versionsOfAll))
        assertTrue(Kind.Feature(OnFeature.Close(opening)) in sent)
    }

    @Test
    fun `only the open computer has its devices read, and an unsaved name goes with its page`() {
        val open = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHomeHere, ::needs)
        fun visit(vararg pages: Destination) = open.follows(Where(above = pages.toList()), juniper)
        val list = Destination.Computers
        val first = Destination.Computer(ComputerKey("garden"))
        val second = Destination.Computer(ComputerKey("orchard"))
        fun editorOn(page: Destination.Computer) = open.keptWith(devicesOn(page), ::NameEditor)
        visit(list)
        assertNull(open.openingOf(devicesOn(first)))
        visit(list, first)
        val reader = checkNotNull(open.openingOf(devicesOn(first)))
        val programs = checkNotNull(open.openingOf(programsOn(first)))
        assertEquals(programs, sent.filterIsInstance<Kind.Feature>().mapNotNull { it.what as? OnFeature.OnTop }.last().page)
        assertEquals(Open.ComputerDevices(OpenComputerDevices(first.key)), open.formOf(devicesOn(first)))
        val editor = checkNotNull(editorOn(first))
        visit(list, first, Destination.Reach(first.key))
        visit(list, first)
        assertEquals(reader, open.openingOf(devicesOn(first)))
        assertSame(editor, editorOn(first))
        sent.clear()
        visit(list, first, second)
        assertTrue(Kind.Feature(OnFeature.Close(reader)) in sent)
        assertNull(editorOn(first))
        assertEquals(Open.ComputerDevices(OpenComputerDevices(second.key)), open.formOf(devicesOn(second)))
        val last = checkNotNull(open.openingOf(devicesOn(second)))
        visit(list, first)
        assertTrue(checkNotNull(open.openingOf(devicesOn(first))) > last)
        assertNotSame(editor, editorOn(first))
        visit(list)
        assertNull(open.openingOf(devicesOn(first)))
        assertNull(editorOn(first))
    }

    @Test
    fun `a tap in the list of devices reaches only the page of the same computer`() {
        val here = ComputerKey("garden")
        val other = ComputerKey("orchard")
        val tap = OnComputerDevices.Unpair(7)
        fun page(of: ComputerKey) = ComputerDevicesPage(of, DevicesStatus.Current, section = null, approvalKey = null, busy = false, confirmation = null, outcome = null)
        assertEquals(Input.ComputerDevices(tap), devicesInput(OnComputer.Devices(here, tap), here, page(here)))
        assertNull(devicesInput(OnComputer.Devices(other, tap), here, page(here)))
        assertNull(devicesInput(OnComputer.Devices(here, tap), here, page(other)))
        assertNull(devicesInput(OnComputer.Devices(here, tap), here, null))
    }

    @Test
    fun `the page of a Fonso's makeup closes only for a page that lies below it`() {
        val makeup = Destination.MadeOf(FonsoId("juniper"), Tab.Tools)
        val where = Where(above = listOf(Destination.Catalog, makeup))
        assertTrue("the catalog comes to the top", where.losesMakeupTo(Destination.Catalog))
        assertFalse("the budgets lie over it", where.losesMakeupTo(Destination.Budgets))
        assertFalse(Where(above = listOf(makeup, Destination.Catalog)).losesMakeupTo(Destination.Catalog))
    }

    @Test
    fun `desk layout is sent before pages and presence alone opens nothing`() {
        val pages = atDesk()
        val chat = Where(pane = Pane.Chat)
        pages.followsWindow(chat, juniper, null)
        assertEquals(listOf(one, this.chat(Needs.OfChat(juniper))), sent.corePages())
        sent.clear()

        pages.followsWindow(chat, juniper, DeskLayout(false))
        pages.followsWindow(chat, juniper, DeskLayout(false))
        pages.followsWindow(chat, juniper, DeskLayout(true))
        assertEquals(listOf(desk(atChat = false), desk(atChat = true)), sent.corePages())
        sent.clear()

        pages.followsWindow(chat, juniper, null)
        assertEquals(listOf(one), sent.corePages())
    }

    @Test
    fun `a chat below the question about a link doesn't count as read`() {
        val pages = atDesk()
        val chat = Where(pane = Pane.Chat)
        val target = Target.Web("https://elsewhere.example", Misled("harbour.example", "elsewhere.example", "https://elsewhere.example"))
        val door = LinksInTexts { error("the link must not open") }
        fun reports() = pages.followsWindow(chat, juniper, deskLayoutFor(chat, juniper, juniper, door.asked.value != null))

        reports()
        sent.clear()
        door.open(target)
        reports()
        door.cancel()
        reports()

        assertEquals(listOf(desk(atChat = false), desk(atChat = true)), sent.corePages())
    }

    @Test
    fun `picking another Fonso drops the previous chat presence before choosing`() {
        val pages = atDesk()
        val chat = Where(pane = Pane.Chat)
        pages.followsWindow(chat, juniper, DeskLayout(true))
        sent.clear()

        pages.preparesDeskPick()
        pages.chooses(moss)
        pages.followsWindow(chat, moss, DeskLayout(false))
        assertEquals(listOf(desk(atChat = false), Kind.Dock(DockCommand.Chosen(moss)), this.chat(Needs.OfChat(moss))), sent.corePages())
    }

    @Test
    fun `the bell filter and details cover the desk chat without reopening it`() {
        val pages = atDesk()
        val at = DeskLayout(false)
        val chat = Where()
        pages.followsWindow(chat, juniper, at)
        assertEquals(listOf(desk(atChat = false), this.chat(Needs.OfChat(juniper))), sent.corePages())
        sent.clear()

        pages.followsWindow(chat.copy(sheet = Sheet.Bell), juniper, at)
        pages.followsWindow(chat.copy(sheet = Sheet.Filter), juniper, at)
        pages.followsWindow(chat.copy(pane = Pane.Details), juniper, at)
        pages.followsWindow(chat, juniper, at)
        assertEquals(listOf(View.Bell, View.Filter, View.Details(juniper), View.Chat).map(Kind::Show), sent.corePages())

        sent.clear()
        pages.followsWindow(chat.copy(isAll = true), juniper, at)
        pages.followsWindow(chat, moss, at)
        assertEquals(listOf(Kind.Show(View.Home), this.chat(Needs.OfChat(moss))), sent.corePages())
    }

    private val one = Kind.Layout(Layout.One)
    private fun desk(atChat: Boolean) = Kind.Layout(Layout.Desk(atChat))
    private fun List<Kind>.corePages() = filterNot { it is Kind.Feature }

    private fun atDesk() = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHome, ::needsHere)

    @Test
    fun `the notes are opened over their document, both once, and again when the person comes back`() {
        val file = Document.File(juniper, "/walk.md")
        val document = Destination.Document(OpenDocument.Noted(file), OpenNotes.On(file))
        begins()
        assertEquals(listOf("Document", "Notes"), goes(document))
        assertEquals("nothing is new", emptyList<Any>(), goes(document))
        assertEquals(listOf(View.Rooms), goes(document, rooms))
        assertEquals(listOf("Document", "Notes"), goes(document))
        assertEquals("a picture has no notes", listOf("Document"), goes(Destination.Document(OpenDocument.Noted(file))))
    }

    @Test
    fun `a chat is shown again after what only covers it, and opened anew after everything else`() {
        val picture = Destination.Document(OpenDocument.Noted(Document.File(juniper, "/walk.md")))
        begins()
        assertEquals(listOf("Chat"), goes(pane = Pane.Chat))
        assertEquals(listOf("Document"), goes(picture, pane = Pane.Chat))
        assertEquals(listOf(View.Chat), goes(pane = Pane.Chat))
        assertEquals(listOf(View.Rooms), goes(rooms, pane = Pane.Chat))
        assertEquals(listOf("Chat"), goes(pane = Pane.Chat))
        assertEquals(listOf(View.Fonso(juniper)), goes())
        assertEquals(listOf("Chat"), goes(pane = Pane.Chat))
        assertEquals("the chat of another Fonso", listOf("Chat"), goes(pane = Pane.Chat, fonso = moss))
    }

    @Test
    fun `the details are shown before opening the work from a call`() {
        goes(Destination.Step(juniper, 7, "call_1"), pane = Pane.Chat)
        sent.clear()
        pages.showsWork(juniper, "wi_123")
        pages.follows(Where(Pane.Details), juniper)
        assertEquals(listOf(Kind.Show(View.Details(juniper)), Kind.OnDetails(juniper, OnDetails.Work("wi_123"))), sent.filterNot { it is Kind.Feature })
    }

    @Test
    fun `the offer to wake a Fonso keeps Setup behind only that chat`() {
        val setup = Needs.OfFeature(juniper, Open.Setup(OpenSetup(juniper, Place.Chat, zoneNow())), isPart = true)
        goes(pane = Pane.Chat)
        assertEquals(listOf("Setup"), hears { pages.offersWake(juniper, setup) })
        val opening = checkNotNull(pages.openingOf(setup))
        assertEquals(listOf("close $opening"), hears { pages.offersWake(juniper, null) })
        assertNull(pages.openingOf(setup))
        hears { pages.offersWake(juniper, setup) }
        goes(rooms, pane = Pane.Chat)
        assertNull(pages.openingOf(setup))
    }

    @Test
    fun `worker controls belong to an open work card and not to the details list`() {
        val first = workerOf(OpenWorker(juniper, WorkKey(WorkKind.Mason, "wi_first")))
        val second = workerOf(OpenWorker(juniper, WorkKey(WorkKind.Mason, "wi_second")))
        goes(pane = Pane.Details)
        assertNull(pages.openingOf(first))
        assertEquals(listOf("Worker"), hears { pages.holdsWorker(juniper, first, true) })
        val opening = checkNotNull(pages.openingOf(first))
        assertEquals(listOf("close $opening", "Worker"), hears { pages.holdsWorker(juniper, second, true) })
        assertEquals(emptyList<Any>(), hears { pages.holdsWorker(juniper, first, false) })
        val next = checkNotNull(pages.openingOf(second))
        assertEquals(listOf("close $next"), hears { pages.holdsWorker(juniper, second, false) })
        assertNull(pages.openingOf(second))
    }

    /** The question about stopping belongs to the core's page, so a page that is opened anew has lost it. */
    @Test
    fun `turning the phone keeps the worker controls and their question`() {
        val worker = workerOf(OpenWorker(juniper, WorkKey(WorkKind.Mason, "wi_first")))
        goes(pane = Pane.Details)
        hears { pages.holdsWorker(juniper, worker, true) }
        val opening = checkNotNull(pages.openingOf(worker))
        assertEquals(emptyList<Any>(), hears { pages.holdsWorker(juniper, worker, false, isTurning = true) })
        assertEquals(emptyList<Any>(), hears { pages.holdsWorker(juniper, worker, true) })
        assertEquals(opening, pages.openingOf(worker))
        assertEquals(listOf("close $opening"), hears { pages.holdsWorker(juniper, worker, false) })
    }

    @Test
    fun `the search stays under the message that was found, and ends with the way back to the chat`() {
        val search = Destination.SearchInChat(juniper, 4)
        val found = Destination.FoundInChat(juniper, "m1")
        begins()
        goes(pane = Pane.Chat)
        assertEquals(listOf("Search"), goes(search, pane = Pane.Chat))
        assertEquals(listOf(View.Chat), goes(search, found, pane = Pane.Chat))
        assertEquals(listOf(View.Search), goes(search, pane = Pane.Chat))
        assertEquals(listOf(View.Chat), goes(pane = Pane.Chat))
        assertEquals(listOf("Search"), goes(search, pane = Pane.Chat))
        goes(search, found, pane = Pane.Chat)
        assertEquals("a question ends both", listOf(View.Rooms), goes(search, found, rooms, pane = Pane.Chat))
        assertEquals(listOf("Chat"), goes(search, found, pane = Pane.Chat))
    }

    @Test
    fun `a step of the work stays open below a document, and every other page ends it`() {
        val step = Destination.Step(juniper, 7, "a call")
        val file = Destination.Document(OpenDocument.Noted(Document.File(juniper, "/walk.md")))
        begins()
        assertEquals(listOf("Step"), goes(step))
        assertEquals(listOf("Document"), goes(step, file))
        assertEquals("it's shown as it was", listOf(View.Step), goes(step))
        assertEquals(listOf(View.Rooms), goes(step, rooms))
        assertEquals("the core has closed it", listOf("Step"), goes(step))
    }

    @Test
    fun `a step of the work leaves its chat open`() {
        val step = Destination.Step(juniper, 7, "a call")
        begins()
        goes(pane = Pane.Chat)
        assertEquals(listOf("Step"), goes(step, pane = Pane.Chat))
        assertEquals(listOf(View.Chat), goes(pane = Pane.Chat))
        assertEquals("another opening is another step", listOf("Step"), goes(step, pane = Pane.Chat))
    }

    @Test
    fun `a feature stays open below another page, and the core hears which one is on top`() {
        begins()
        assertEquals(listOf("Budgets", "top 2"), goes(budgets))
        assertEquals(2L, pages.openingOf(itsBudgets))
        assertEquals(listOf("Quotas", "top 4"), goes(budgets, quotas))
        assertEquals(listOf("top null"), goes(budgets, quotas, nothing))
        assertEquals(listOf("top 4"), goes(budgets, quotas))
        assertEquals(listOf("close 4", "top 2"), goes(budgets))
        assertNull(pages.openingOf(itsQuotas(quotas)))
        assertEquals(listOf("close 2", "top null"), goes())
    }

    @Test
    fun `the panel of the creature has three pages for as long as it's open, and that of the model is on top`() {
        begins()
        assertEquals(listOf("Setup", "Context", "Panel", "top 4", "Chat"), goes(pane = Pane.Chat, sheet = Sheet.Creature))
        assertEquals(emptyList<Any>(), goes(pane = Pane.Chat, sheet = Sheet.Creature))
        assertEquals(listOf("close 2", "close 3", "close 4", "top null"), goes(pane = Pane.Chat).sortedBy { it.toString() })
        assertEquals("the menu needs nothing", emptyList<Any>(), goes(pane = Pane.Chat, sheet = Sheet.Menu))
    }

    @Test
    fun `while the sheet over another app has the page of the core, the app's own window waits`() {
        begins()
        goes(budgets)
        assertEquals(listOf("top null", View.Share("")), hears { pages.lends(Kind.Show(View.Share(""))) })
        // Each letter of the search is another page of the same sheet.
        assertEquals(listOf(View.Share("Mo")), hears { pages.lends(Kind.Show(View.Share("Mo"))) })
        // The features themselves open and close as always. Only what is shown has to wait.
        assertEquals(listOf("close 2"), goes(rooms))
        assertEquals(listOf(View.Rooms), hears(pages::takesBack))
        assertEquals(emptyList<Any?>(), hears(pages::takesBack))

        assertEquals(listOf("Quotas", "top 9"), goes(rooms, quotas))
        hears { pages.lends(Kind.Show(View.Share(""))) }
        assertEquals(listOf("top 9", View.Rooms), hears(pages::takesBack))
    }

    @Test
    fun `two pages of one feature take turns, because the core has only one`() {
        begins()
        goes(quotas)
        assertEquals(listOf("close 2", "Quotas", "top 5"), goes(quotas, otherQuotas))
        assertNull(pages.openingOf(itsQuotas(quotas)))
        assertEquals(listOf("close 5", "Quotas", "top 8"), goes(quotas))
        assertEquals(8L, pages.openingOf(itsQuotas(quotas)))
    }

    @Test
    fun `a form goes on once with what was filled in before the app has ended`() {
        begins()
        pages.goesOnWith("budgets", Open.Shells(OpenShells(moss)))
        assertTrue(pages.isOnItsWay("budgets", null))
        assertEquals(listOf("Shells", "top 2"), goes(budgets))
        // Nobody else has the words until the first page is there, so a second end of the app must still find them.
        assertTrue(pages.isOnItsWay("budgets", null))
        assertFalse(pages.isOnItsWay("budgets", 2))
        goes()
        assertFalse(pages.isOnItsWay("budgets", null))
        assertEquals(listOf("Budgets", "top 6"), goes(budgets))
        assertFalse(pages.isOnItsWay("budgets", 2))
    }

    @Test
    fun `a form that Android gives back late is opened anew, and the core hears again that it's on top`() {
        begins()
        goes(budgets)
        sent.clear()
        pages.goesOnWith("budgets", Open.Shells(OpenShells(moss)))
        val (close, open, top) = sent.map { (it as Kind.Feature).what }
        assertEquals(OnFeature.Close(2), close)
        assertEquals(Open.Shells(OpenShells(moss)), (open as OnFeature.Open).page)
        assertEquals(OnFeature.OnTop(5), top)
        assertEquals(emptyList<Any>(), goes(budgets))
    }

    @Test
    fun `the plain hiring entry opens with the exact saved form only once`() {
        val common = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHomeHere, ::needs)
        val entry = Destination.Hiring()
        val where = Where(above = listOf(entry))
        val reopen = Open.Hiring(OpenHiring.Again(SavedForm(Bytes(byteArrayOf(91, 4, 17)))))
        common.follows(where, null)
        assertEquals(1L, common.openingOf(hiringOf(entry)))
        sent.clear()

        common.goesOnWith(HIRING_PAGE, reopen)
        assertEquals(listOf(OnFeature.Close(1), OnFeature.Open(reopen), OnFeature.OnTop(4)), sent.map { (it as Kind.Feature).what })
        common.follows(Where(), null)
        sent.clear()

        common.follows(where, null)
        assertEquals(OnFeature.Open(Open.Hiring(OpenHiring.New(null))), (sent.first() as Kind.Feature).what)
    }

    @Test
    fun `a page of the core itself is shown whenever it comes to the top again, and the home page after it`() {
        begins()
        assertEquals(listOf(View.Rooms), goes(rooms))
        assertEquals(emptyList<Any>(), goes(rooms, nothing))
        assertEquals(emptyList<Any>(), goes(rooms))
        assertEquals(listOf(View.Bell), goes(rooms, sheet = Sheet.Bell))
        assertEquals(listOf(View.Rooms), goes(rooms))
        assertEquals(listOf(View.Fonso(juniper)), goes())
    }

    @Test
    fun `the bell lies over a feature, and a menu doesn't`() {
        begins()
        goes(budgets)
        assertEquals(listOf("top null", View.Bell), goes(budgets, sheet = Sheet.Bell))
        assertEquals(listOf("top 2", View.Fonso(juniper)), goes(budgets))
        assertEquals(emptyList<Any>(), goes(budgets, sheet = Sheet.Menu))
    }

    @Test
    fun `the home page goes by its pane and by the Fonso that is chosen, also below another page`() {
        assertEquals(emptyList<Any>(), goes(fonso = null))
        begins()
        assertEquals(listOf("Shells", "top 2", View.Details(juniper)), goes(pane = Pane.Details))
        assertEquals(listOf("close 2", "Shells", "top 6", View.Details(moss)), goes(pane = Pane.Details, fonso = moss))
        assertEquals(listOf("top null"), goes(nothing, pane = Pane.Details, fonso = moss))
        assertEquals(listOf("top 6"), goes(pane = Pane.Details, fonso = moss))
        assertEquals(listOf("close 6", "top null", View.Fonso(moss)), goes(fonso = moss))
    }

    @Test
    fun `the core hears of each that passes in the dock, and nothing else until it has chosen one`() {
        begins()
        assertEquals("nobody turns it when the page opens", emptyList<Any>(), hears { pages.passes(juniper) })
        assertEquals(listOf(DockCommand.Passes(moss), DockCommand.Passes(wren)), hears { listOf(moss, wren).forEach(pages::passes) })
        assertEquals("Moss had rested for a moment, and the thumb has gone on since", emptyList<Any>(), goes(fonso = moss))
        assertEquals(emptyList<Any>(), goes(fonso = wren))
        assertEquals("back to somebody that the core has named before", listOf(DockCommand.Passes(moss), DockCommand.Passes(wren)), hears { listOf(moss, wren).forEach(pages::passes) })
        assertEquals("an old word", emptyList<Any>(), goes(fonso = moss))
        assertEquals("somebody has left the dock, and the core has chosen by itself", listOf(View.Fonso(juniper)), goes(fonso = juniper))
    }

    @Test
    fun `whoever is asked for stays asked for when the page changes before the core has answered`() {
        begins()
        goes(budgets)
        assertEquals("an alert about Moss, with a page open", listOf(DockCommand.Chosen(moss), View.Fonso(moss)), hears { pages.chooses(moss) })
        assertEquals("Juniper is still chosen, and the chat is that of whoever was asked for", listOf("close 2", "top null", "Chat"), goes(pane = Pane.Chat, fonso = juniper))
        assertEquals(moss, ((sent.last() as Kind.Open).page as OpenPage.Chat).chat.fonso)
        assertEquals(emptyList<Any>(), goes(pane = Pane.Chat, fonso = moss))
        assertEquals(listOf(View.Rooms), goes(rooms, fonso = moss))
        assertEquals(listOf(View.Fonso(moss)), goes(fonso = moss))
    }

    @Test
    fun `the dock that turns to whoever an alert leads to takes nothing away from their chat`() {
        begins()
        hears { pages.chooses(moss) }
        assertEquals(listOf("Chat"), goes(pane = Pane.Chat, fonso = juniper))
        assertEquals("the dock follows before the core has chosen them", emptyList<Any>(), hears { pages.passes(moss) })
        assertEquals("the chat is still open", emptyList<Any>(), goes(pane = Pane.Chat, fonso = moss))
    }

    @Test
    fun `one that rests under the details is chosen, and its details are shown at once`() {
        begins()
        goes(pane = Pane.Details)
        val heard = hears { pages.chooses(moss) }
        assertEquals(DockCommand.Chosen(moss), heard.first())
        assertEquals(View.Details(moss), heard.last())
        assertEquals("the core hasn't said it yet, and says it now", emptyList<Any>(), goes(pane = Pane.Details, fonso = moss))
    }

    @Test
    fun `somebody that the core doesn't know is forgotten with the next page`() {
        begins()
        hears { pages.chooses(moss) }
        assertEquals(listOf(View.Rooms), goes(rooms))
        assertEquals(listOf(View.Fonso(juniper)), goes())
        assertEquals(emptyList<Any>(), goes())
    }

    @Test
    fun `the place for the key of a flow opens over the flows, and they stay open`() {
        begins()
        val flows = Destination.Flows(allFlows)
        val key = flows.copy(key = FlowKey(ComputerKey("a"), "tide-tables", "harbour-tides"))
        assertEquals(listOf("Automations", "top 2"), goes(flows))
        assertEquals(listOf("Secrets", "top 4"), goes(key))
        assertEquals(OpenSecrets.Service(ComputerKey("a"), "tide-tables", "harbour-tides"), ((sent[0] as Kind.Feature).what as OnFeature.Open).page.let { (it as Open.Secrets).openSecrets })
        assertEquals(listOf("close 4", "top 2"), goes(flows))
        assertEquals(flows.name, key.name)
    }

    @Test
    fun `the place for a key takes the secrets from the page with their list, which gets them back`() {
        begins()
        val list = Destination.SignIns(isSecrets = true)
        val flows = Destination.Flows(allFlows)
        goes(list, flows)
        val key = flows.copy(key = FlowKey(ComputerKey("a"), "tide-tables", "harbour-tides"))
        assertNotNull(pages.openingOf(secrets))
        goes(list, key)
        assertNull(pages.openingOf(secrets))
        assertNotNull(pages.openingOf(keyOf(key.key!!)))
        goes(list, flows)
        assertNotNull(pages.openingOf(secrets))
    }

    @Test
    fun `the tab beside the board opens with it and never lies on top, because the person looks at the page of the Fonso`() {
        val real = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHome, ::needsHere)
        fun goesAtHome(where: Where, fonso: FonsoId?) = hears { real.follows(where, fonso) }
        assertEquals(listOf("Artifacts", View.Fonso(juniper)), goesAtHome(Where(), juniper))
        assertEquals("it stays open below another page", listOf("Budgets", "top 3"), goesAtHome(Where(above = listOf(budgets)), juniper))
        assertEquals(listOf("close 3", "top null"), goesAtHome(Where(), juniper))
        assertEquals(listOf("close 1", "Artifacts", View.Fonso(moss)), goesAtHome(Where(), moss))
        assertEquals(listOf(DockCommand.Passes(juniper)), hears { real.passes(juniper) })
    }

    @Test
    fun `the filter's sheet has a page of its own, and after it the Fonso is shown that is chosen by then`() {
        begins()
        assertEquals(listOf(View.Filter), goes(sheet = Sheet.Filter))
        assertEquals("the filter hides Juniper, and the core has chosen Moss", emptyList<Any>(), goes(sheet = Sheet.Filter, fonso = moss))
        assertEquals(listOf(View.Fonso(moss)), goes(fonso = moss))
    }

    @Test
    fun `a question below the bell is opened again when the bell has closed`() {
        val question = Destination.Question(QuestionId("ask"), null)
        val opens = Kind.Open(OpenPage.Question(question.id, null))
        val real = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHomeHere, ::needs)
        for (sheet in listOf(null, Sheet.Bell, null)) real.follows(Where(above = listOf(question), sheet = sheet), juniper)
        assertEquals(listOf(opens, Kind.Show(View.Bell), opens), sent)
    }

    @Test
    fun `the notices are open for as long as the bell is there, also below a page that was opened from it`() {
        val real = OpenPages({ sent += it; ++number }, ::chat, ::needsAtHome, ::needsHere, ::needsInBell)
        fun hears(where: Where): List<OnFeature> {
            sent.clear()
            real.follows(where, juniper)
            return sent.mapNotNull { (it as? Kind.Feature)?.what }
        }
        val one = NoticeKey(ComputerKey("a"), 7)
        val opensOne = OnFeature.Open(Open.Notices(OpenNotices.One(one)))
        hears(Where())
        assertEquals(listOf(OnFeature.Open(Open.Notices(OpenNotices.List))), hears(Where(sheet = Sheet.Bell)))
        val list = real.openingOf(noticesOf(null))!!
        assertEquals("an alert while the bell is open", listOf(OnFeature.Close(list), opensOne), hears(Where(sheet = Sheet.Bell, notices = AtNotices(one, 1))))
        val first = real.openingOf(noticesOf(AtNotices(one, 1)))!!
        assertEquals("its attachment lies over it", emptyList<OnFeature>(), hears(Where(above = listOf(nothing), underBell = 0, notices = AtNotices(one, 1))))
        assertEquals(emptyList<OnFeature>(), hears(Where(sheet = Sheet.Bell, notices = AtNotices(one, 1))))
        assertEquals("another alert about the same one", listOf(OnFeature.Close(first), opensOne), hears(Where(sheet = Sheet.Bell, notices = AtNotices(one, 2))))
        val second = real.openingOf(noticesOf(AtNotices(one, 2)))!!
        assertEquals(listOf(OnFeature.Close(second)), hears(Where()))
    }
}
