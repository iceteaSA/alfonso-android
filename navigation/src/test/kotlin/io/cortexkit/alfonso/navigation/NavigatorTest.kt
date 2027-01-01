package io.cortexkit.alfonso.navigation

import io.cortexkit.alfonso.bridge.AddingFacts
import io.cortexkit.alfonso.bridge.AddingPage
import io.cortexkit.alfonso.bridge.addcomputerpage.Ground
import io.cortexkit.alfonso.bridge.addcomputerpage.PageWords
import io.cortexkit.alfonso.bridge.addcomputerpage.Title
import io.cortexkit.alfonso.bridge.AllTold
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.Closed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Leaves
import io.cortexkit.alfonso.bridge.LeavingFacts
import io.cortexkit.alfonso.bridge.LeavingStep
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.OpenTranscript
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.SetupRequest
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.WouldBeLost
import io.cortexkit.alfonso.bridge.alerts.Ticket
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.chat.FileKey
import io.cortexkit.alfonso.bridge.chat.FileOpens
import io.cortexkit.alfonso.bridge.display.CallFile
import io.cortexkit.alfonso.bridge.display.Opens as OpensInCall
import io.cortexkit.alfonso.bridge.connections.ConnectionKey
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.documents.Chat
import io.cortexkit.alfonso.bridge.documents.Opening
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.documents.Within
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.devices.Dismissal
import io.cortexkit.alfonso.bridge.devices.DisplayedActions
import io.cortexkit.alfonso.bridge.devices.EffectiveAction
import io.cortexkit.alfonso.bridge.devices.LossFactsStatus
import io.cortexkit.alfonso.bridge.devices.RemovalPage
import io.cortexkit.alfonso.bridge.devices.RemovalSheet
import io.cortexkit.alfonso.bridge.features.OpenConnection
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.bridge.features.OpenRecovery
import io.cortexkit.alfonso.bridge.features.OpenThread
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview
import io.cortexkit.alfonso.bridge.join.Page as JoinPage
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.setup.Place
import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import io.cortexkit.alfonso.bridge.devices.Kind as CardKind
import io.cortexkit.alfonso.bridge.devices.Sheet as RemovalSheetId
import io.cortexkit.alfonso.bridge.removecomputer.Page as RemovalWords
import io.cortexkit.alfonso.bridge.notes.Document as Notable

class NavigatorTest {
    private val chosen = ArrayList<FonsoId>()
    private val navigator = Navigator { chosen += it }
    private val where get() = navigator.where.value

    private val question = Destination.Question(QuestionId("ask_1"), null)
    private val approval = Destination.Approval(ComputerKey("k"), ApprovalId("el_1"))

    private fun app(stage: Stage = Stage.Ready, joining: JoinPage? = null, leaving: LeavingFacts? = null) = AppFacts(
        stage, computers = emptyList(), storageFull = false, lost = null, joining = joining, offersDemo = false, leaving = leaving, removal = noRemoval, adding = AddingFacts(false, null, null, emptyList(), emptyList(), null, before = null),
        accountTrouble = null,
        signedOut = null, alertsCantReach = false, untold = emptyList(), waits = null, departureWork = null, settled = emptyList(), done = emptyList(),
        told = AllTold(technical = null, asks = emptyList(), personas = emptyList()), ownDevice = null, ownName = null, accountAddress = null, accountComputers = null, unfinished = emptyList(), offer = null, lacks = emptyList(), hasVaultHold = false,
    )

    private fun isReady() = navigator.stands(app(), isAsked = false)

    /** The sheet with which a computer is removed from the account. Only the core can say which one it is, so this goes around the locked door. */
    private val addsComputer = AddingPage(
        life = 1, Title.AddAComputer, Ground.Usual, field = null,
        PageWords(Sentence(Language.English, emptyList()), null, emptyList(), null, emptyList(), emptyList(), null, null, null), later = null, marks = emptyList(), main = null, second = null, waitsToBeDrawn = false,
    )

    private fun aRemoval(): RemovalSheet {
        fun made(of: Class<*>, vararg by: Any) = of.declaredConstructors.first { it.parameterCount == by.size }.newInstance(*by)
        val words = Sentence(Language.English, listOf(Piece.Words("Close")))
        return RemovalSheet(
            made(DisplayedActions::class.java, made(RemovalSheetId::class.java, 1L, 3L), 1L) as DisplayedActions,
            RemovalPage(RemovalWords(words, null, emptyList(), emptyList(), null, words), emptyList()), EffectiveAction.None, Dismissal.Allowed, LossFactsStatus.Readable, openChecklist = false,
        )
    }

    @Test
    fun `settings back stack survives pairing and process restart`() {
        val unpaired = app(Stage.NoComputer, JoinPage.NoComputer(false))
        val settings = Destination.Settings(SettingsPage.All)
        val diagnostics = Destination.Settings(SettingsPage.Diagnostics)
        navigator.stands(unpaired, isAsked = false)
        navigator.opensSettingsBeforePairing()
        navigator.opensSettingsBeforePairing()
        assertEquals(listOf(settings), where.above)
        navigator.open(diagnostics)
        // A tap delivered by the setup page as it moves away cannot reopen Settings over its subpage.
        navigator.opensSettingsBeforePairing()
        assertEquals(listOf(settings, diagnostics), where.above)
        isReady()
        assertEquals(listOf(settings, diagnostics), where.above)
        assertTrue(navigator.back())
        assertEquals(listOf(settings), where.above)
        assertTrue(navigator.back())
        assertFalse(navigator.back())

        navigator.stands(unpaired, isAsked = false)
        navigator.opensSettingsBeforePairing()
        navigator.open(diagnostics)
        val next = Navigator {}
        next.goesOn(navigator.note(10), 11, endedItself = false)
        next.stands(unpaired, isAsked = false)
        assertEquals(listOf(settings, diagnostics), next.where.value.above)
        next.startsOver()
        next.opensSettingsBeforePairing()
        assertEquals(emptyList<Destination>(), next.where.value.above)
    }

    @Test
    fun `restoring settings without a pairing does not reopen a computer page`() {
        val settings = Destination.Settings(SettingsPage.All)
        for (page in listOf(Destination.Settings(SettingsPage.Personalization), Destination.Recovery(OpenRecovery.File))) {
            val before = Navigator {}
            before.open(settings)
            before.open(page)
            val next = Navigator {}
            next.goesOn(before.note(10), 11, endedItself = false, stage = Stage.NoComputer)
            assertEquals(listOf(settings), next.where.value.above)
            assertTrue(next.back())
            assertFalse(next.back())
        }
    }

    @Test
    fun `back closes the sheet, then the pages from the last one on, then leads to the board and out`() {
        navigator.show(Pane.Chat)
        navigator.open(Destination.Computers)
        navigator.open(Destination.Computer(ComputerKey("k")))
        navigator.open(Sheet.Bell)
        val seen = generateSequence { if (navigator.back()) where else null }.toList()
        assertEquals(
            listOf(
                Where(Pane.Chat, listOf(Destination.Computers, Destination.Computer(ComputerKey("k")))),
                Where(Pane.Chat, listOf(Destination.Computers)), Where(Pane.Chat), Where(Pane.Board),
            ),
            seen,
        )
    }

    @Test
    fun `a page that is open already isn't opened twice`() {
        navigator.open(Destination.Computers)
        navigator.open(question)
        navigator.open(Destination.Computers)
        assertEquals(listOf(Destination.Computers), where.above)
    }

    @Test
    fun `a page that turns into another one leaves the way back as it was`() {
        navigator.open(Destination.Computers)
        navigator.open(question)
        navigator.turnsInto(approval)
        assertEquals(listOf(Destination.Computers, approval), where.above)
        navigator.turnsInto(Destination.Computers)
        assertEquals(listOf(Destination.Computers), where.above)
        navigator.back()
        navigator.open(Sheet.Bell)
        navigator.open(question)
        navigator.turnsInto(approval)
        assertTrue(navigator.back())
        assertEquals(Where(sheet = Sheet.Bell), where)
    }

    @Test
    fun `a page that is opened from the bell closes the bell`() {
        navigator.open(Sheet.Bell)
        navigator.open(question)
        assertEquals(listOf(question) to null, where.above to where.sheet)
    }

    @Test
    fun `back from a page that was opened from the bell leads to the bell, and from there to what lay below it`() {
        navigator.show(Pane.Chat)
        navigator.open(Destination.Computers)
        navigator.open(Sheet.Bell)
        navigator.open(question)
        // What the page of the question opens itself comes before the bell.
        navigator.open(Destination.AddComputer)
        val seen = generateSequence { if (navigator.back()) where else null }.take(4).toList()
        val below = Where(Pane.Chat, listOf(Destination.Computers))
        assertEquals(listOf(Where(Pane.Chat, listOf(Destination.Computers, question), underBell = 1), below.copy(sheet = Sheet.Bell), below, Where(Pane.Chat)), seen)
        navigator.open(question)
        navigator.back()
        assertEquals("a page that wasn't opened from the bell doesn't lead there", Where(Pane.Chat), where)
    }

    @Test
    fun `an alert waits until pages can be shown, whatever stands before them`() {
        val lost = WouldBeLost(emptyList(), emptyList(), emptyList(), approvals = 0, emptyList(), emptyList(), emptyList(), recordings = 0)
        val notYet = listOf(
            null, app(Stage.Starting), app(Stage.CantOpen(Closed.Keys, leaves = null)), app(Stage.SignedOut), app(Stage.NoComputer),
            app(joining = JoinPage.NoComputer(afterAll = false)), app(leaving = LeavingFacts(Leaves.Phone, lost, LeavingStep.Asks, anyway = null)),
            app().copy(removal = noRemoval.copy(page = aRemoval())), app().copy(adding = AddingFacts(true, addsComputer, null, emptyList(), emptyList(), null, before = null)),
        )
        navigator.fromOutside("1", Target.Page(question))
        for (facts in notYet) {
            navigator.stands(facts, isAsked = false)
            assertEquals("$facts", Where(), where)
        }
        navigator.stands(app(), isAsked = true)
        assertEquals("while Android asks for the person", Where(), where)
        isReady()
        assertEquals(Where(above = listOf(question)), where)
    }

    @Test
    fun `only an account alert can open during setup and its result uses one page`() {
        val setup = app(Stage.NoComputer, JoinPage.NoComputer(false))
        val device = CardId(CardKind.Device, "first")
        navigator.stands(setup, isAsked = false)
        navigator.setupWaits(true)
        navigator.fromOutside("question", Target.Page(question))
        assertEquals(Where(), where)
        navigator.fromOutside(Ticket("account"), Target.Page(Destination.Arrived))
        assertEquals(listOf(Destination.SetupArrival), where.above)
        navigator.finishesSetupAlert(device)
        assertEquals(listOf(Destination.Device(device, overSetup = true)), where.above)
        isReady()
        assertEquals(listOf(Destination.Device(device, overSetup = true)), where.above)
        assertTrue(navigator.back())
        assertEquals(Where(), where)
        navigator.finishesSetupAlert(device)
        assertEquals(Where(), where)
    }

    @Test
    fun `setup takes an offer only when it is visible and not doing anything else`() {
        val setup = app(Stage.NoComputer, JoinPage.NoComputer(false))
        val offer = SetupRequest(card = CardId(CardKind.Device, "first"), handle = 7)
        navigator.stands(setup, isAsked = false, request = offer)
        assertEquals(Where(), where)
        navigator.stands(setup, isAsked = true, request = offer)
        navigator.setupWaits(true)
        assertEquals(Where(), where)
        navigator.stands(setup, isAsked = false, isSetupCovered = true, request = offer)
        assertEquals(Where(), where)
        navigator.stands(setup, isAsked = false, isDeleting = true, request = offer)
        assertEquals(Where(), where)
        navigator.stands(app(Stage.NoComputer, JoinPage.Joining(null)), isAsked = false, request = offer)
        assertEquals(Where(), where)
        navigator.stands(setup, isAsked = false, request = offer)
        assertEquals(listOf(Destination.Device(offer.card, offer.handle)), where.above)
    }

    @Test
    fun `back takes the next offer but the saved page cannot bring back an old request`() {
        val setup = app(Stage.NoComputer, JoinPage.NoComputer(false))
        val first = SetupRequest(card = CardId(CardKind.Device, "first"), handle = 7)
        val second = SetupRequest(card = CardId(CardKind.Device, "second"), handle = 8)
        navigator.setupWaits(true)
        navigator.stands(setup, isAsked = false, request = first)
        assertTrue(navigator.back())
        navigator.stands(setup, isAsked = false, request = first)
        assertEquals(Where(), where)
        navigator.stands(setup, isAsked = false, request = second)
        assertEquals(listOf(Destination.Device(second.card, second.handle)), where.above)
        val restored = Navigator {}
        restored.goesOn(navigator.note(10), 11, endedItself = false, stage = Stage.NoComputer)
        restored.stands(setup, isAsked = false)
        restored.setupWaits(true)
        assertEquals(Where(), restored.where.value)
        navigator.stands(setup, isAsked = false, isDeleting = true)
        assertEquals(Where(), where)
        navigator.startsOver()
        navigator.setupWaits(true)
        assertEquals(Where(), where)
    }

    @Test
    fun `a real return can reopen a closed request but rotation and Android pages cannot`() {
        val setup = app(Stage.NoComputer, JoinPage.NoComputer(false))
        val first = SetupRequest(card = CardId(CardKind.Device, "first"), handle = 7)
        navigator.setupWaits(true)
        navigator.stands(setup, isAsked = false, request = first)
        assertTrue(navigator.back())
        // The activity can be remade without a new visit, and the same navigator is kept.
        repeat(2) {
            navigator.setupWentBehind(hasLeftApp = false)
            assertNull(navigator.returnsToSetup())
            navigator.stands(setup, isAsked = true, request = first)
            navigator.stands(setup, isAsked = false, request = first)
            assertEquals(Where(), where)
        }

        navigator.setupWentBehind(hasLeftApp = true)
        val visit = navigator.returnsToSetup()
        assertNotNull(visit)
        navigator.stands(setup, isAsked = false, request = first.copy(handle = 9))
        assertEquals("an offer from before the return isn't enough", Where(), where)
        val fresh = first.copy(handle = 10)
        navigator.stands(setup, isAsked = false, request = fresh, visit = visit)
        assertEquals(listOf(Destination.Device(fresh.card, fresh.handle)), where.above)
        assertTrue(navigator.back())
        navigator.stands(setup, isAsked = false, request = fresh, visit = visit)
        assertEquals(Where(), where)
    }

    @Test
    fun `an alert opens over the home page and nothing else`() {
        isReady()
        navigator.show(Pane.Details)
        navigator.open(Destination.Settings(SettingsPage.Storage))
        navigator.open(Sheet.Menu)
        repeat(10) { navigator.fromOutside("$it", Target.Page(if (it % 2 == 0) question else approval)) }
        assertEquals(Where(above = listOf(approval)), where)
        navigator.back()
        assertEquals("back leads home", Where(), where)
    }

    @Test
    fun `an alert about a notice opens the bell at it, and the bell stays there until it has gone`() {
        isReady()
        val notice = NoticeKey(ComputerKey("k"), 7)
        navigator.open(approval)
        navigator.fromOutside("1", Target.Notices(notice))
        val open = Where(sheet = Sheet.Bell, notices = AtNotices(notice, 1))
        assertEquals(open, where)
        navigator.open(question)
        assertTrue("the bell lies below it", where.hasBell)
        navigator.back()
        assertEquals("back leads to the same notice", open, where)
        navigator.fromOutside("2", Target.Notices(notice))
        assertEquals("the second alert is another visit", open.copy(notices = AtNotices(notice, 2)), where)
        navigator.closeSheet()
        assertEquals(Where(), where)
        navigator.open(Sheet.Bell)
        assertEquals("the bell's own button leads to no notice", Where(sheet = Sheet.Bell), where)
        navigator.fromOutside("3", Target.Notices(null))
        assertEquals(Where(sheet = Sheet.Bell, notices = AtNotices(null, 3)), where)
    }

    @Test
    fun `an old intent opens nothing a second time, also in the next process`() {
        isReady()
        navigator.fromOutside("1", Target.Page(question))
        navigator.back()
        navigator.fromOutside("1", Target.Page(question))
        assertEquals(Where(), where)

        val next = Navigator {}
        // Android gives the intent to the new activity before the core or the note is there.
        next.fromOutside("1", Target.Page(question))
        next.goesOn(navigator.note(0), now = 100 * HOUR, endedItself = false)
        next.stands(app(), isAsked = false)
        assertEquals(Where(), next.where.value)
    }

    @Test
    fun `an alert that never opened anything opens it in the next process`() {
        navigator.fromOutside("1", Target.Page(question))
        val next = Navigator {}
        next.fromOutside("1", Target.Page(question))
        next.goesOn(navigator.note(0), now = 1, endedItself = false)
        next.stands(app(), isAsked = false)
        assertEquals(Where(above = listOf(question)), next.where.value)
    }

    @Test
    fun `a ticket is acknowledged once and only after its page opens`() {
        val opened = ArrayList<Pair<Ticket, Where>>()
        lateinit var navigator: Navigator
        navigator = Navigator(wasOpened = { opened += it to navigator.where.value }) {}
        val ticket = Ticket("first")
        assertTrue(navigator.fromOutside(ticket, Target.Page(question)))
        assertFalse(navigator.fromOutside(ticket, Target.Page(question)))
        navigator.stands(app(), isAsked = true)
        assertTrue(opened.isEmpty())
        assertEquals(Where(), navigator.where.value)
        navigator.stands(app(), isAsked = false)
        assertEquals(listOf(ticket to Where(above = listOf(question))), opened)
        navigator.back()
        assertFalse(navigator.fromOutside(ticket, Target.Page(question)))
        assertEquals(Where(), navigator.where.value)
        assertEquals(1, opened.size)
    }

    @Test
    fun `a later tap acknowledges the earlier one without opening its page`() {
        val opened = ArrayList<Ticket>()
        val navigator = Navigator(wasOpened = { opened += it }) {}
        val first = Ticket("first")
        val next = Ticket("next")
        navigator.fromOutside(first, Target.Page(question))
        navigator.fromOutside(next, Target.Page(approval))
        assertEquals(listOf(first), opened)
        assertFalse(navigator.fromOutside(first, Target.Page(question)))
        assertEquals(Where(), navigator.where.value)
        navigator.stands(app(), isAsked = false)
        assertEquals(Where(above = listOf(approval)), navigator.where.value)
        assertEquals(listOf(first, next), opened)
    }

    @Test
    fun `a tap with no page is acknowledged at once and leaving drops a waiting tap`() {
        val opened = ArrayList<Ticket>()
        val navigator = Navigator(wasOpened = { opened += it }) {}
        val noPage = Ticket("no page")
        assertTrue(navigator.fromOutside(noPage, null))
        assertFalse(navigator.fromOutside(noPage, null))
        navigator.fromOutside(Ticket("later"), Target.Page(question))
        navigator.startsOver()
        navigator.stands(app(), isAsked = false)
        assertEquals(listOf(noPage), opened)
        assertEquals(Where(), navigator.where.value)
    }

    @Test
    fun `the message of a Fonso chooses the Fonso, shows the chat, and stays wanted until the chat is there`() {
        val target = Target.Message(FonsoId("f"), "m")
        navigator.fromOutside("1", target)
        assertEquals("nothing is chosen before pages can be shown", emptyList<FonsoId>(), chosen)
        isReady()
        assertEquals(listOf(FonsoId("f")), chosen)
        assertEquals(Where(Pane.Chat), where)
        assertEquals(target, navigator.message.value)
        navigator.isAtMessage(Target.Message(FonsoId("f"), "another one"))
        assertEquals("only this message counts", target, navigator.message.value)
        navigator.isAtMessage(target)
        assertNull(navigator.message.value)
    }

    @Test
    fun `the next process goes on at the same page for an hour, and after a hang always`() {
        navigator.show(Pane.Details)
        navigator.open(approval)
        val open = where
        val note = navigator.note(1_000)
        fun after(now: Long, endedItself: Boolean) = Navigator {}.also { it.goesOn(note, now, endedItself) }.where.value
        assertEquals(open, after(1_000 + HOUR - 1, endedItself = false))
        assertEquals(Where(), after(1_000 + HOUR, endedItself = false))
        assertEquals("the clock was set back", Where(), after(999, endedItself = false))
        assertEquals(open, after(1_000 + 9 * HOUR, endedItself = true))
    }

    @Test
    fun `money pages keep their place and the way back after a start`() {
        navigator.open(Destination.Quotas)
        navigator.open(Destination.Budgets)
        val restored = Navigator {}.also { it.goesOn(navigator.note(5), now = 6, endedItself = false) }
        assertEquals(listOf(Destination.Quotas, Destination.Budgets), restored.where.value.above)
        restored.back()
        assertEquals(listOf(Destination.Quotas), restored.where.value.above)
    }

    @Test
    fun `what was opened since the start isn't replaced by the page from before`() {
        val before = Navigator {}.also { it.open(approval) }.note(0)
        isReady()
        navigator.fromOutside("1", Target.Page(question))
        navigator.goesOn(before, now = 1, endedItself = true)
        assertEquals(Where(above = listOf(question)), where)
    }

    @Test
    fun `a form leaves its place and bell route in the note without its opening details`() {
        navigator.open(question)
        navigator.open(Sheet.Bell)
        navigator.open(Destination.Hiring(OpenHiring.ChangeFirst(ComputerKey("studio"), QuestionId("proposed-hire"))))
        navigator.open(approval)
        val note = navigator.note(10)
        assertEquals("+hiring", note.lines()[3])
        val next = Navigator {}
        next.goesOn(note, 11, endedItself = false)
        assertEquals(Where(above = listOf(question, Destination.Hiring(), approval), underBell = 1), next.where.value)
        next.back()
        next.back()
        assertEquals(Where(above = listOf(question), sheet = Sheet.Bell), next.where.value)
    }

    @Test
    fun `an alert that waits goes before the page from before the start`() {
        val before = Navigator {}.also { it.open(approval) }.note(0)
        navigator.fromOutside("1", Target.Page(question))
        navigator.goesOn(before, now = 1, endedItself = true)
        isReady()
        assertEquals(Where(above = listOf(question)), where)
    }

    @Test
    fun `a note that can't be read leads to the home page`() {
        val whole = Navigator {}.also {
            it.open(question)
            it.open(Sheet.Bell)
        }.note(5)
        for (end in 0 until whole.length) {
            navigator.goesOn(whole.take(end), now = 6, endedItself = false)
            // Half of a note can be a shorter whole one, but never a page that nobody has opened.
            assertTrue(where.above.all { it is Destination.Question })
        }
        for (text in listOf("", "\n", "+5\t+Board\t-\t-\n\n+nothing", "+5\t+Cellar\t-\t-\n", "+x\t+Board\t-\t-\n", "+5\t+Board\t-\n")) assertNull(text, Written.read(text))
    }

    @Test
    fun `nothing of an account is left when the phone has left it`() {
        navigator.fromOutside("1", Target.Message(FonsoId("f"), "m"))
        isReady()
        navigator.open(question)
        navigator.stands(null, isAsked = false)
        navigator.fromOutside("2", Target.Page(approval))
        navigator.startsOver()
        isReady()
        assertEquals(Where(), where)
        assertNull(navigator.message.value)
    }

    /**
     * Everything that can happen, in any order. After each step: there is a way back to the home page and out, no page is open twice,
     * what is written down is read again as the same, and an alert has led to "home, this page" or still waits.
     */
    @Test
    fun `any walk keeps its promises`() {
        val kinds = HashSet<Any>()
        for (seed in 1..300) {
            val random = Random(seed)
            var tickets = 0
            var now = 0L
            var walker = Navigator {}
            val opened = HashSet<String>()
            repeat(100) {
                val before = walker.where.value
                when (random.nextInt(9)) {
                    0 -> walker.show(Pane.entries.random(random))
                    1, 2 -> walker.open(page(random))
                    3 -> walker.open(Sheet.entries.random(random))
                    4 -> walker.closeSheet()
                    5 -> assertEquals(before.back() != null, walker.back())
                    6 -> {
                        walker.stands(app(), isAsked = false)
                        val isOld = tickets > 0 && random.nextBoolean()
                        val ticket = if (isOld) "${random.nextInt(tickets)}" else "${tickets++}"
                        val page = page(random)
                        val there = walker.where.value
                        walker.fromOutside(ticket, Target.Page(page))
                        assertEquals(if (opened.add(ticket)) Where(above = listOf(page)) else there, walker.where.value)
                    }
                    7 -> walker.stands(if (random.nextBoolean()) app() else null, random.nextBoolean())
                    else -> {
                        now += random.nextLong(2 * HOUR)
                        val note = walker.note(now)
                        val later = now + random.nextLong(2 * HOUR)
                        walker = Navigator {}.also { it.goesOn(note, later, endedItself = false) }
                        assertEquals(if (later - now < HOUR) before else Where(), walker.where.value)
                        now = later
                    }
                }
                val where = walker.where.value
                where.above.mapTo(kinds) { it::class }
                assertEquals("a page is open twice", where.above.distinctBy { it.name }, where.above)
                assertEquals(where, Written.read(walker.note(now))?.where)
                val steps = generateSequence(where) { it.back() }.toList()
                assertEquals("the last step is the home page", Where(), steps.last())
                // Each page, a sheet, the bell once more, one of the three pages of the home page, and that page itself.
                assertTrue("back takes too long", steps.size <= where.above.size + 4)
            }
        }
        // The setup alert has a separate walk above: it needs a live account and cannot be restored from a note.
        val notKept = setOf(
            Destination.Persona::class, Destination.SearchInChat::class, Destination.FoundInChat::class,
            Destination.Step::class, Destination.WorkTranscript::class, Destination.SetupArrival::class,
        )
        assertEquals("a page that no walk has opened", Destination::class.sealedSubclasses.toSet() - notKept, kinds)
    }

    /** What was filled in on the form below it isn't in the text, so after an end of the app there's nothing that it could lie on. */
    @Test
    fun `what a persona is made of isn't opened again after an end of the app`() {
        navigator.open(Destination.Computers)
        navigator.open(Destination.Persona(ComputerKey("studio"), PersonaPreview("swe-head", null)))
        val next = Navigator {}
        next.goesOn(navigator.note(5), 6, endedItself = false)
        assertEquals(listOf(Destination.Computers), next.where.value.above)
    }

    /** The panel hears Back itself, and it can't while Back is switched off for the pages. Then Back would leave the app. */
    @Test
    fun `the panel in the chat leaves Back to the pages, and what lies over them doesn't`() {
        val chat = Where(pane = Pane.Chat)
        assertFalse(chat.isCovered)
        assertFalse(chat.copy(sheet = Sheet.Creature).isCovered)
        assertTrue(chat.copy(sheet = Sheet.Bell).isCovered)
        assertTrue(chat.copy(sheet = Sheet.Filter).isCovered)
        val program = ProgramPlace(ComputerKey("studio"), io.cortexkit.alfonso.bridge.programs.Program.OpenCode)
        assertTrue(chat.copy(sheet = Sheet.Creature, program = program).isCovered)
    }

    @Test
    fun `a program sheet closes before the sheet below it and survives a new process`() {
        val computer = ComputerKey("studio")
        navigator.open(Sheet.Creature)
        navigator.openProgram(ProgramPlace(computer, io.cortexkit.alfonso.bridge.programs.Program.OpenCode))
        val next = Navigator {}
        next.goesOn(navigator.note(5), 6, endedItself = false)
        assertEquals(navigator.where.value, next.where.value)
        assertTrue(next.back())
        assertEquals(Where(sheet = Sheet.Creature), next.where.value)
        assertTrue(next.back())
        assertEquals(Where(), next.where.value)
    }

    @Test
    fun `a work transcript is never written into the note of the process`() {
        val work = OpenTranscript(ComputerKey("studio"), "opencode2", "ses_1", "Harbour map for Mila", FonsoId("f"))
        navigator.open(Destination.WorkTranscript(work))
        val note = navigator.note(5)
        assertTrue(!note.contains("Harbour map for Mila"))
        val next = Navigator {}
        next.goesOn(note, 6, endedItself = false)
        assertEquals(Where(), next.where.value)
    }

    private fun linked(from: LinkIn, source: Source, line: Long?, name: String?) = Destination.Document(OpenDocument.Linked(from, Opens.Document(source, line, null, name)))

    @Test
    fun `the search in a chat isn't opened again after an end of the app, and its chat is`() {
        navigator.show(Pane.Chat)
        navigator.open(Destination.SearchInChat(FonsoId("f"), 4))
        navigator.open(Destination.FoundInChat(FonsoId("f"), "m"))
        val next = Navigator {}
        next.goesOn(navigator.note(5), 6, endedItself = false)
        assertEquals(Where(Pane.Chat), next.where.value)
    }

    @Test
    fun `a file that only its row knows isn't opened again after an end of the app, and what lies below it is`() {
        val file = CallFile("/work/harbor/gauge.rs", "a computer", "gauge.rs", "")
        for (row in listOf(OpenDocument.InChat(4, FileOpens(FileKey.Checksum("00"), null, null)), OpenDocument.InCall(4, OpensInCall.File(file, null)))) {
            val before = Navigator {}
            before.show(Pane.Chat)
            before.open(Destination.Computers)
            before.open(Destination.Document(row))
            assertFalse("no path is written down", "gauge.rs" in before.note(5).toString())
            val next = Navigator {}
            next.goesOn(before.note(5), 6, endedItself = false)
            assertEquals(Where(Pane.Chat, listOf(Destination.Computers)), next.where.value)
        }
    }

    @Test
    fun `an artifact from the list of a Fonso is opened again, and one from a chat isn't`() {
        fun artifact(within: Within) = Destination.Document(OpenDocument.Named(Opening(Source.Artifact(ComputerKey("home"), "art_1"), "Harbour map", "text/html", null, within, artifactIsPage = true)))
        for ((within, isKept) in listOf(Within.Elsewhere to true, Within.Chat(Chat(ComputerKey("home"), "a", "s")) to false)) {
            val before = Navigator {}
            before.open(artifact(within))
            val next = Navigator {}
            next.goesOn(before.note(5), 6, endedItself = false)
            assertEquals(if (isKept) listOf(artifact(within)) else emptyList(), next.where.value.above)
        }
    }

    @Test
    fun `the sign-ins list keeps the provider from a cause when reopened`() {
        val page = Destination.SignIns(provider = SignInsAt.Provider("anthropic", ComputerKey("studio")))
        val before = Navigator {}
        before.open(page)
        val next = Navigator {}
        next.goesOn(before.note(5), 6, endedItself = false)
        assertEquals(listOf(page), next.where.value.above)
    }

    /** Few different ones, so that the same page is often opened again, and ids that could tear the text of a note apart. */
    private fun page(random: Random): Destination {
        val id = listOf("a", "", "-", "+", "tab\tand\nline", "\\t \\ \\\\n").random(random)
        // One in each line, so that areas that come at the same time don't meet in one.
        val pages = listOf(
            Destination.Question(QuestionId(id), null),
            Destination.Question(QuestionId(id), ComputerKey(id)),
            Destination.Approval(ComputerKey(id), ApprovalId("1")),
            Destination.History(FonsoId(id)),
            Destination.History(null),
            Destination.Computers,
            Destination.Computer(ComputerKey(id)),
            Destination.Parts(ComputerKey(id)),
            Destination.Updates,
            Destination.Folders(ComputerKey(id)),
            Destination.Reach(ComputerKey(id)),
            Destination.AddComputer,
            Destination.ScanCode,
            Destination.Settings(SettingsPage.entries.random(random)),
            Destination.Hiring(),
            Destination.Budgets,
            Destination.Quotas,
            Destination.Run(ComputerKey(id), id, null),
            Destination.Run(ComputerKey(id), id, FonsoId(id)),
            Destination.Flows(View.All(id, Filter(emptyList(), emptyList()))),
            Destination.Flows(View.All("", Filter(listOf(FonsoId(id), FonsoId("f")), listOf(id)))),
            Destination.Flows(View.Templates(id)),
            Destination.Flows(View.Kind(id, Filter(emptyList(), listOf(id)))),
            Destination.Flows(View.Paused(Filter(listOf(FonsoId(id)), emptyList()))),
            Destination.Flows(View.Template(id)),
            Destination.Flows(View.Removed),
            Destination.Flows(View.Removed, FlowKey(ComputerKey(id), id, id)),
            Destination.Catalog,
            Destination.CatalogPackage(PackageId(id, "b")),
            Destination.Project(ComputerKey(id), id),
            Destination.Connections(ConnectionsAt.List),
            Destination.Connections(ConnectionsAt.One(OpenConnection(ConnectionKey(ComputerKey(id), id), null))),
            Destination.Connections(ConnectionsAt.Tools(OpenConnection(ConnectionKey(ComputerKey("a"), id), null))),
            Destination.Connections(ConnectionsAt.History(OpenConnection(ConnectionKey(ComputerKey(id), "b"), null))),
            Destination.Permissions(),
            Destination.Permissions(HolderKey.Fonso(FonsoId(id))),
            Destination.Permissions(HolderKey.FonsoAndWorkers(FonsoId(id))),
            Destination.Permissions(HolderKey.Project(id)),
            Destination.Permissions(HolderKey.Installed(id)),
            Destination.Permissions(HolderKey.Programs),
            Destination.Removal(ComputerKey(id), id, "rule $id"),
            Destination.SignIns(random.nextBoolean()), Destination.SignIns(random.nextBoolean(), seeks = SignInsAt.Credential(ComputerKey(id), id)),
            Destination.Recovery(OpenRecovery.File), Destination.Recovery(OpenRecovery.Card(ComputerKey(id), id)),
            Destination.Behind(FonsoId(id), Place.entries.random(random)),
            Destination.MadeOf(FonsoId(id), Tab.entries.random(random), random.nextInt(3)),
            Destination.Mail(FonsoId(id)),
            Destination.Device(CardId(CardKind.entries.random(random), id)),
            Destination.Arrived,
            Destination.Rooms,
            Destination.NewRoom,
            Destination.Room(RoomId("rm_${random.nextInt(9)}")),
            Destination.Room(RoomId(id), random.nextLong(99)),
            Destination.Thread(OpenThread(FonsoId(id), FonsoId("other"), ComputerKey(id), null)),
            Destination.Thread(OpenThread(FonsoId(id), FonsoId("other"), ComputerKey(id), "pm_4")),
            Destination.Notes(ReviewId(id), ComputerKey(id)),
            Destination.Document(OpenDocument.Noted(Notable.File(FonsoId(id), id)), OpenNotes.On(Notable.File(FonsoId(id), id))),
            Destination.Document(OpenDocument.Noted(Notable.File(FonsoId(id), id)), OpenNotes.Review(ReviewId(id), null), isLastCopy = true),
            Destination.Document(OpenDocument.Noted(Notable.Attachment(QuestionId(id), id))),
            linked(LinkIn.Chat(Chat(ComputerKey(id), id, "s")), Source.File(ComputerKey(id), id), 8, id), linked(LinkIn.Board(FonsoId(id)), Source.Artifact(ComputerKey(id), id), null, null),
            linked(LinkIn.Elsewhere, Source.File(ComputerKey(id), "/walk.md"), null, id),
            Destination.Document(OpenDocument.Named(Opening(Source.Artifact(ComputerKey(id), id), id, "text/html", null, Within.Elsewhere, artifactIsPage = random.nextBoolean()))),
            Destination.Document(OpenDocument.Named(Opening(Source.Artifact(ComputerKey(id), id), null, null, 8, Within.Elsewhere, artifactIsPage = null))),
        )
        return pages.random(random)
    }

    private companion object {
        const val HOUR = 60 * 60 * 1_000L
    }
}
