@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.PagesInWords
import io.cortexkit.alfonso.bridge.approval.At as CardAt
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Kind
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.Target
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.features.AboutHistory
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.HistoryPage
import io.cortexkit.alfonso.bridge.features.HistoryTrouble
import io.cortexkit.alfonso.bridge.features.OnHistory
import io.cortexkit.alfonso.bridge.history.Answer
import io.cortexkit.alfonso.bridge.history.By
import io.cortexkit.alfonso.bridge.history.Choices
import io.cortexkit.alfonso.bridge.history.Deleting
import io.cortexkit.alfonso.bridge.history.Deletion
import io.cortexkit.alfonso.bridge.history.Detail
import io.cortexkit.alfonso.bridge.history.Device
import io.cortexkit.alfonso.bridge.history.Effect
import io.cortexkit.alfonso.bridge.history.Empty
import io.cortexkit.alfonso.bridge.history.Given
import io.cortexkit.alfonso.bridge.history.Missing
import io.cortexkit.alfonso.bridge.history.More
import io.cortexkit.alfonso.bridge.history.Named
import io.cortexkit.alfonso.bridge.history.Note
import io.cortexkit.alfonso.bridge.history.Page
import io.cortexkit.alfonso.bridge.history.Question
import io.cortexkit.alfonso.bridge.history.QuestionId
import io.cortexkit.alfonso.bridge.history.Row
import io.cortexkit.alfonso.bridge.history.What
import io.cortexkit.alfonso.bridge.history.Who
import io.cortexkit.alfonso.bridge.history.Whose
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

class HistoryTest : ScreenTest() {
    private val studio = ComputerName(ComputerKey("studio"), "studio", null)
    private val laptop = ComputerName(ComputerKey("laptop"), "laptop", null)
    private val juniper = Named(FonsoId("juniper"), "Juniper")
    private val wren = Named(FonsoId("wren"), "Wren")
    private val request = What.Request(Kind.Consent)
    private val here = By.You(Device.ThisPhone)
    private val there = By.You(Device.AlfonsoOn("studio"))

    private fun row(id: String, ago: Long, who: Named, asked: String, effect: Effect, answer: String?, by: By, what: What = request) =
        Row(RowKey(id), NOW - ago * MINUTE, Who.Fonso(who), emptyList(), what, CardText(asked, CardAt.Piece), Given(effect, answer?.let { CardText(it, CardAt.Piece) }), by, null, wording = null)

    private val today = listOf(
        row("1", 4, juniper, "Run a command outside the sandbox", Effect.Allowed, "Allowed once", here),
        row("2", 19, juniper, "Use “printer-key” for harbour-print.example", Effect.Allowed, "Always allowed", there),
        row("3", 166, wren, "Install the plugin Notion", Effect.NotAllowed, null, there),
    )
    private val yesterday = listOf(
        row("4", 1_175, wren, "Send an email with Gmail", Effect.Allowed, "Allowed once", here),
        row("5", 1_731, juniper, "Always email anna@harbour-print.example", Effect.Removed, null, here, What.PermissionRemoved),
    )
    private val page = Page(
        today + yesterday, Choices(Whose.You, null), false, listOf(juniper, wren), isReading = false, isRefreshing = false, More.None, null, emptyList(), listOf(studio), emptyList(),
    )

    private fun shown(page: Page = this.page) =
        PagesInWords().history(page).copy(faces = listOf(juniper, wren).map { FaceOf(it.id, Face("${it.name}.png", null)) })

    private fun opened(answer: Answer, face: Face? = null) = shown().copy(answer = checkNotNull(PagesInWords().history(page, answer).answer).copy(face = face))

    /** The page with the sentences that the core has for what stands on it by now, in the language of the phone. */
    @Composable
    private fun Shown(page: HistoryPage?, does: (OnHistory) -> Unit = {}, goes: (ToHistory) -> Unit = {}, actions: TroubleActions? = null) {
        val language = LocalConfiguration.current.locales[0].toLanguageTag()
        val worded = remember(page, language) {
            page?.run {
                val said = PagesInWords(language).history(its, answer?.its, question)
                copy(words = said.words, answer = answer?.copy(words = checkNotNull(said.answer).words))
            }
        }
        HistoryScreen(worded, Means.Fingerprint, does, goes, actions)
    }

    /** Only the core can make one, so that no page answers a question that it didn't get. */
    private val question = QuestionId::class.java.getDeclaredMethod("box-impl", Long::class.java).invoke(null, 4L) as QuestionId

    private fun text(vararg lines: String) = lines.map { Paragraph(listOf(Part.Words(it))) }
    private fun detail(label: String?, text: String, isCommand: Boolean = false) = Detail(label?.let { CardText(it, CardAt.Piece) }, text(text), isCommand)

    private val answer = Answer(
        RowKey("2"), NOW - 19 * MINUTE + 9_000, studio, Who.Fonso(juniper), emptyList(), request, null, CardText("Use “printer-key” for harbour-print.example", CardAt.Piece), emptyList(), null,
        listOf(detail("Secret", "printer-key"), detail("Sent only to", "harbour-print.example"), detail("What for", "“Order 200 prints of the handout.”")), emptyList(), emptyList(), emptyList(),
        Given(Effect.Allowed, CardText("Always allowed", CardAt.Piece)), there, isVerified = true, isShortened = false, isIncomplete = false, listOf(juniper), wording = null,
    )
    private val opened = opened(answer, Face("Juniper.png", null))

    @Test
    fun history() = looks("history", Display.all) { Shown(shown()) }

    @Test
    fun `one answer`() = looks("answer", Display.all) { Shown(opened) }

    @Test
    fun `an answer reads its display words without replacing the filed command`() {
        val language = io.cortexkit.alfonso.bridge.sentences.Language.German
        fun line(text: String) = listOf(io.cortexkit.alfonso.bridge.causes.Paragraph(listOf(
            io.cortexkit.alfonso.bridge.sentences.Sentence(language, listOf(io.cortexkit.alfonso.bridge.sentences.Piece.Words(text))),
        )))
        val read = io.cortexkit.alfonso.bridge.history.EntryWording("de", listOf(
            "choice/answer" to line("Einmal erlaubt"),
            "details/0/value" to line("Not the command"),
            "title" to line("Drucker verwenden"),
        ))
        val one = answer.copy(wording = read, facts = emptyList(), details = listOf(detail("Command", "echo orchard", true)))
        screen({ Shown(opened(one)) }, Display.Long) {
            onNodeWithText("Drucker verwenden").assertExists()
            onNodeWithText("echo orchard").assertExists()
            onNodeWithText("Einmal erlaubt").assertExists()
            onNodeWithText("Not the command").assertDoesNotExist()
        }
    }

    @Test
    fun `an answer with everything`() = looks("answer-parts") {
        val more = answer.copy(
            who = Who.Worker(juniper, CardText("Drawing the map", CardAt.Piece)), forWhom = listOf(wren), title = null, prompt = text("May the worker run this on studio?"), target = Target("app", CardText("Terminal", CardAt.Piece), null, isNamed = false), facts = emptyList(),
            details = listOf(detail("Command", "apt-get install ghostscript --yes", true)), refused = listOf(detail(null, "The folder of the letters")), picked = listOf(CardText("Only this project", CardAt.Piece)),
            given = Given(Effect.NotKnown, null), by = By.NotKnown, isVerified = false, isShortened = true, isIncomplete = true, permissionsOf = emptyList(),
        )
        Shown(opened(more))
    }

    @Test
    fun `a permission change has no asker`() {
        val one = answer.copy(what = What.PermissionRemoved)
        screen({ Shown(opened(one)) }, Display.Long) {
            onNodeWithText("For Juniper, on studio").assertExists()
            onNodeWithText("Juniper asked", substring = true).assertDoesNotExist()
        }
    }

    @Test
    fun `a computer is away`() = looks("history-away") {
        Shown(
            shown(
                page.copy(
                    rows = today.take(1) + yesterday, more = More.Loading,
                    notes = listOf(Note(studio, Missing.Unreached, NOW - 1_731 * MINUTE), Note(laptop, Missing.NeedsUpdate, null), Note(laptop.copy(name = "home-pc"), Missing.Entries(3), null)),
                ),
            ),
        )
    }

    @Test
    fun `deleting it`() = looks("history-delete") { Shown(shown().copy(question = Question(question, studio))) }

    @Test
    fun `what became of deleting`() = looks("history-deleted") {
        val all = listOf(Deleting.Sending to false, Deleting.Done to true, Deleting.NoCheck(NoCheck.entries.first()) to true, Deleting.NotKnown to true)
        val deleted = Row(RowKey("d"), NOW - 2 * MINUTE, Who.NotNamed, emptyList(), What.HistoryDeleted, null, Given(Effect.Deleted, null), here, null, wording = null)
        val given = Row(RowKey("g"), NOW - 3 * MINUTE, Who.NotNamed, listOf(wren, juniper), What.PermissionGiven, CardText("Read tides.example", CardAt.Piece), Given(Effect.Allowed, CardText("Always allowed", CardAt.Piece)), here, studio, wording = null)
        Shown(shown(page.copy(rows = listOf(deleted, given), deletions = all.mapIndexed { at, (how, isOver) -> Deletion(studio.copy(key = ComputerKey("$at")), how, isOver) })))
    }

    @Test
    fun `none of these`() = looks("history-none") { Shown(shown(page.copy(rows = emptyList(), empty = Empty.NoneOfThese))) }

    @Test
    fun `nothing yet`() = looks("history-nothing") { Shown(shown(page.copy(rows = emptyList(), empty = Empty.NothingYet, isAboutOne = true, canDelete = emptyList()))) }

    @Test
    fun `being read`() = looks("history-reading") { Shown(shown(page.copy(rows = emptyList(), isReading = true, canDelete = emptyList(), notes = listOf(Note(studio, Missing.Reading, null))))) }

    // ---- Why, by the word of a computer ----

    private val german = System.getProperty("alfonso.language") == "de"
    private fun line(english: String, inGerman: String) = Sentence(if (german) Language.German else Language.English, listOf(Piece.Words(if (german) inGerman else english)))
    private fun because(says: Sentence, help: Sentence? = null, reason: Sentence? = null, code: String? = null, details: String? = null) = Trouble(
        says = says, short = null, help = help, doubt = null, reason = reason, command = null, link = null, quotes = emptyList(), step = null, canTryAgain = true, code = code,
        details = details, computer = "studio",
    )

    private val damaged = because(
        line("Nothing can be approved on studio at the moment. Your permissions stay as they are.", "Auf studio kann im Moment nichts genehmigt werden. Deine Berechtigungen bleiben, wie sie sind."),
        reason = line("The database of Approvals is damaged.", "Die Datenbank von „Genehmigungen“ ist beschädigt."),
    )
    private val unknownModules = because(
        line("Approvals couldn’t find out which parts of CortexKit are there.", "„Genehmigungen“ konnte nicht herausfinden, welche Teile von CortexKit es gibt."),
        line("Try again in a moment.", "Versuch es gleich noch einmal."),
    )
    private val newer = because(
        line("Approvals can’t read or save something. The disk may be full.", "„Genehmigungen“ kann etwas nicht lesen oder speichern. Vielleicht ist der Speicher voll."),
        code = "shelf_is_full", details = "cingulate: shelf_is_full\nComputer: laptop",
    )

    @Test
    fun `a lost answer is not a refusal to delete`() {
        // Approvals either deletes in one transaction or refuses. Only a lost result leaves the outcome open.
        val deletion = Deletion(laptop, Deleting.NotKnown, true)
        val its = shown(page.copy(rows = emptyList(), deletions = listOf(deletion))).copy(
            troubles = listOf(HistoryTrouble(AboutHistory.Deletion, laptop.key, newer)),
        )
        screen({ Shown(its) }) {
            onNodeWithText("It isn’t known whether laptop has deleted it. Check when it’s back.").assertExists()
            onNodeWithText("Not deleted. laptop refused it.").assertDoesNotExist()
            onNodeWithText("shelf_is_full").assertDoesNotExist()
        }
    }

    @Test
    fun `why answers are missing and why nothing was deleted`() = looks("history-reasons", Display.all) {
        val notes = listOf(Note(studio, Missing.Refused("consent_unavailable"), NOW - 1_731 * MINUTE), Note(laptop, Missing.Refused("permissions_unavailable"), null), Note(laptop.copy(key = ComputerKey("attic"), name = "attic"), Missing.Unreached, null))
        val its = page.copy(rows = today, notes = notes, deletions = listOf(Deletion(laptop, Deleting.Refused("store_error"), true)))
        Shown(
            shown(its).copy(
                troubles = listOf(
                    HistoryTrouble(AboutHistory.Note, studio.key, damaged), HistoryTrouble(AboutHistory.Note, laptop.key, unknownModules),
                    HistoryTrouble(AboutHistory.Deletion, laptop.key, newer),
                ),
            ),
        )
    }

    /** A reason appears only for its computer and subject, never for a missing row. */
    @Test
    fun `a reason stays with its computer and with what it's about`() {
        val says = "Nothing can be approved on studio"
        val refused = Missing.Refused("consent_unavailable")
        fun page(vararg notes: Note, deleting: Deleting = Deleting.Done, why: List<HistoryTrouble>) =
            shown(this.page.copy(rows = today.take(1), notes = notes.asList(), deletions = listOf(Deletion(studio, deleting, true)))).copy(troubles = why)
        val note = listOf(HistoryTrouble(AboutHistory.Note, studio.key, damaged))
        val deletion = listOf(HistoryTrouble(AboutHistory.Deletion, studio.key, damaged))
        for ((page, count) in listOf(
            page(Note(studio, refused, null), why = note) to 1, page(Note(studio, Missing.Unreached, null), why = note) to 1, page(Note(laptop, refused, null), why = note) to 0,
            page(Note(studio, Missing.Entries(2), null), why = note) to 0, page(Note(studio, refused, null), why = deletion) to 0,
            page(deleting = Deleting.Refused("store_error"), why = deletion) to 1, page(deleting = Deleting.NotKnown, why = deletion) to 0, page(why = emptyList()) to 0,
        )) screen({ Shown(page) }) {
            assertEquals(count, onAllNodesWithContentDescription(says, substring = true).fetchSemanticsNodes().size)
            onNodeWithText("Try again").assertDoesNotExist()
        }
    }

    @Test
    fun `the details of an unknown reason can be copied, and the page offers what it did`() {
        val copied = ArrayList<String>()
        val actions = TroubleActions({ _, _ -> }, {}, { copied += it; true })
        val its = shown(page.copy(rows = emptyList(), deletions = listOf(Deletion(laptop, Deleting.Refused("store_error"), true)))).copy(
            troubles = listOf(HistoryTrouble(AboutHistory.Deletion, laptop.key, newer)),
        )
        val heard = ArrayList<OnHistory>()
        screen({ Shown(its, { heard += it }, {}, actions) }) {
            press("Copy details")
            onNodeWithContentDescription("Done, laptop refused, so the history there wasn’t deleted.").performTouchInput { click() }
        }
        assertEquals(listOf(newer.details), copied)
        assertEquals(listOf<OnHistory>(OnHistory.PutAway(laptop.key)), heard)
    }

    private fun AndroidComposeUiTest<*>.press(words: String) {
        onNodeWithText(words).performTouchInput { click() }
        waitForIdle()
        mainClock.advanceTimeBy(1_000)
    }

    private fun taps(page: HistoryPage, does: AndroidComposeUiTest<*>.() -> Unit): List<Any> {
        val heard = ArrayList<Any>()
        screen({ Shown(page, { heard += it }, { heard += it }) }) { does() }
        return heard
    }

    @Test
    fun `everything that can be pressed gives its order`() {
        assertEquals(
            listOf(OnHistory.Open(RowKey("3")), ToHistory.AllowedNow, OnHistory.ChooseBy(Whose.Everybody), OnHistory.ChooseFonso(wren.id), OnHistory.PressDelete(studio.key), ToHistory.Back),
            taps(shown(page.copy(rows = today))) {
                press("Install the plugin Notion")
                press("Allowed now")
                press("Answered by")
                press("Everybody")
                press("All Fonsos")
                // The other one is the name in a row, below the menu.
                onNode(androidx.compose.ui.test.hasText("Wren") and androidx.compose.ui.test.hasClickAction()).performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                onNodeWithContentDescription("More").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                press("Delete history on studio…")
                onNodeWithContentDescription("Back").performTouchInput { click() }
            },
        )
        assertEquals(listOf(OnHistory.Delete(question)), taps(shown().copy(question = Question(question, studio))) { press("Delete") })
        assertEquals(listOf<Any>(OnHistory.Dismiss), taps(shown().copy(question = Question(question, studio))) { press("Cancel") })
        assertEquals(listOf(ToHistory.Permissions(juniper.id), OnHistory.Close), taps(opened) { press("Juniper’s permissions"); onNodeWithContentDescription("Back").performTouchInput { click() } })
        assertEquals(listOf<Any>(OnHistory.ShowAll), taps(shown(page.copy(rows = emptyList(), empty = Empty.NoneOfThese))) { press("Show all") })
        assertEquals(listOf<Any>(OnHistory.PutAway(studio.key)), taps(shown(page.copy(rows = emptyList(), deletions = listOf(Deletion(studio, Deleting.Done, true))))) {
            onNodeWithContentDescription("Done, The history on studio was deleted.").performTouchInput { click() }
        })
    }

    /** What is allowed now is a page about all computers, and what one Fonso may do is asked for where that answer was given. */
    @Test
    fun `the ways to the permissions are only there where a computer has them`() {
        fun isThere(words: String, page: HistoryPage, vararg lacks: AppPart): Boolean {
            val offers = Offers(listOf(studio.key), if (lacks.isEmpty()) emptyList() else listOf(Lacks(studio.key, lacks.toList())))
            var isThere = false
            screen({ CompositionLocalProvider(LocalOffers provides offers) { Shown(page) } }, Display.Long) { isThere = onAllNodesWithText(words).fetchSemanticsNodes().isNotEmpty() }
            return isThere
        }
        for ((words, page) in listOf("Allowed now" to shown(), "Juniper’s permissions" to opened)) {
            assertEquals("$words, on a computer without them", false, isThere(words, page, AppPart.Permissions))
            assertEquals("$words, on one that has them", true, isThere(words, page, AppPart.Flows))
            assertEquals("$words, and nobody knows yet", true, isThere(words, page))
        }
    }

    @Test
    fun `with several computers each entry of the menu names its own`() {
        val heard = taps(shown(page.copy(canDelete = listOf(studio, laptop)))) {
            onNodeWithContentDescription("More").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Delete history on studio…").assertExists()
            press("Delete history on laptop…")
        }
        assertEquals(listOf<Any>(OnHistory.PressDelete(laptop.key)), heard)
    }

    @Test
    fun `more is asked for only at the end of the list`() {
        val many = (1..60).map { today[0].copy(key = RowKey("$it"), at = NOW - it * MINUTE) }
        assertEquals(emptyList<Any>(), taps(shown(page.copy(rows = many, more = More.Can))) {})
        assertEquals(listOf<Any>(OnHistory.More), taps(shown(page.copy(rows = many.take(2), more = More.Can))) {})
    }
}
