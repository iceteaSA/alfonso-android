@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.asks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.CanAdd
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.question.Along
import io.cortexkit.alfonso.bridge.question.AnsweredBy
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.Armed
import io.cortexkit.alfonso.bridge.question.Attachment
import io.cortexkit.alfonso.bridge.question.AttachmentKind
import io.cortexkit.alfonso.bridge.question.AttachmentNews
import io.cortexkit.alfonso.bridge.question.Canceled
import io.cortexkit.alfonso.bridge.question.CannotAnswer
import io.cortexkit.alfonso.bridge.question.ChosenBy
import io.cortexkit.alfonso.bridge.question.Entry
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.FormField
import io.cortexkit.alfonso.bridge.question.FormOption
import io.cortexkit.alfonso.bridge.question.FormRow
import io.cortexkit.alfonso.bridge.question.HowFar
import io.cortexkit.alfonso.bridge.question.Kept
import io.cortexkit.alfonso.bridge.question.NoPhoto
import io.cortexkit.alfonso.bridge.question.NotYet
import io.cortexkit.alfonso.bridge.question.Notice
import io.cortexkit.alfonso.bridge.question.Opens
import io.cortexkit.alfonso.bridge.question.OwnWords
import io.cortexkit.alfonso.bridge.question.OwnWordsFor
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.PhotoProblem
import io.cortexkit.alfonso.bridge.question.PhotoRow
import io.cortexkit.alfonso.bridge.question.Photos
import io.cortexkit.alfonso.bridge.question.PhotosOf
import io.cortexkit.alfonso.bridge.question.Problem
import io.cortexkit.alfonso.bridge.question.QuestionText
import io.cortexkit.alfonso.bridge.question.QuestionReviewNews
import io.cortexkit.alfonso.bridge.question.RecordedAnswer
import io.cortexkit.alfonso.bridge.question.RecordedItem
import io.cortexkit.alfonso.bridge.question.RecordedWhole
import io.cortexkit.alfonso.bridge.question.ReviewedDocument
import io.cortexkit.alfonso.bridge.question.Round
import io.cortexkit.alfonso.bridge.question.Says
import io.cortexkit.alfonso.bridge.question.Sending
import io.cortexkit.alfonso.bridge.question.Settled
import io.cortexkit.alfonso.bridge.question.Silence
import io.cortexkit.alfonso.bridge.question.Speaker
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.bridge.question.Way
import io.cortexkit.alfonso.bridge.question.What
import io.cortexkit.alfonso.bridge.question.Why
import io.cortexkit.alfonso.bridge.words.Align
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.TableRow
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import org.junit.Assert.assertEquals
import org.junit.Test

class QuestionTest : ScreenTest() {
    private val can = page().can
    private val canAll = can.copy(send = Allowed.Yes, sendWords = Allowed.Yes, askBack = Allowed.Yes)

    @Composable
    private fun Shown(page: Page?, coming: List<Coming> = emptyList(), does: (OnQuestion) -> Unit = {}, goes: (ToQuestion) -> Unit = {}, opening: Long = 1) =
        QuestionScreen(page, opening, coming, BluePhotos, does, goes)

    private val talk = listOf(
        Entry(Speaker.Person, Says.Typed("Is there room for a second picture?"), NOW - 2 * MINUTE, emptyList(), Way.Reached(NOW - 2 * MINUTE)),
        Entry(Speaker.Fonso, Says.Written(written("Only if the text gets smaller. I’d keep one.")), NOW - MINUTE, emptyList(), null),
    )

    @Test
    fun question() = looks("question", Display.all) {
        Shown(page(Answering.Plain(options.map { it.copy(isChosen = it == options[0]) }, field())))
    }

    @Test
    fun `further down`() = looks("question-further", before = { to("Dismiss this question") }) {
        Shown(page().copy(thread = talk, backPhotos = Photos(emptyList(), CanAdd.More(4), true)))
    }

    @Test
    fun `where there is nothing to choose, it asks to type`() = screen({ Shown(page(Answering.Plain(emptyList(), field()))) }) {
        to("Type an answer first.")
        onNodeWithText("Choose an answer first.").assertDoesNotExist()
    }

    @Test
    fun `where an answer is chosen, the button for the own words doesn't ask to choose one`() =
        screen({ Shown(page(Answering.Plain(options.map { it.copy(isChosen = it == options[0]) }, field()))) }) {
            to("Type an answer first.")
            onNodeWithText("Choose an answer first.").assertDoesNotExist()
        }

    @Test
    fun `everything that can stand above the answer`() = looks("question-marks") {
        val attachments = listOf(
            Attachment("Map of the walk", AttachmentKind.Artifact, null, null, null, Opens.Artifact("m"), null), Attachment("ramp.jpg", AttachmentKind.File, "image/jpeg", 90_000, 800L to 600L, Opens.Inline(1), null),
            Attachment("The printer’s prices", AttachmentKind.Link, null, null, null, Opens.Web("https://harbour-print.example"), null), Attachment(null, AttachmentKind.Other("tape"), null, null, null, null, null),
        )
        val about = about().copy(stops = true, damage = true, hardToUndo = true, urgency = "urgent", why = written("The printer closes at five."), scope = written("Only the first page."), defaultDecision = "I print the map.", attachments = attachments)
        Shown(page().copy(about = about, silence = Silence.AheadAt(NOW + 3 * HOUR)))
    }

    @Test
    fun `an answer that is armed, with its photos`() = looks("question-armed", before = { to("Tap again to send") }) {
        val photos = listOf(PhotoRow("1", "ramp.jpg", "p1", null), PhotoRow("2", "sign.jpg", "p2", PhotoProblem.TooLarge))
        Shown(
            page(Answering.Plain(options.mapIndexed { at, it -> it.copy(isRecommended = at == 1, tradeoff = "The printer needs a day more.") }, field("The map, and the ramp as a small picture."))).copy(
                armed = Armed.Answer, can = canAll, answerPhotos = Photos(photos, CanAdd.More(2), true),
            ),
            listOf(Coming(3, PhotosOf.Answer, null), Coming(4, PhotosOf.Answer, Sentence(R.string.photo_not_added, null, emptyList()))),
        )
    }

    @Test
    fun `the answer is on its way`() = looks("question-sending", before = { to("Sending photo 1 of 2…") }) {
        val photos = Photos(listOf(PhotoRow("1", "ramp.jpg", "p1", null), PhotoRow("2", "sign.jpg", "p2", null)), CanAdd.No(NoPhoto.OnItsWay), false)
        val busy = Allowed.No(NotYet.Busy)
        Shown(
            page(Answering.Plain(options, field("The map.", locked = true))).copy(
                state = State.Sending, sending = Sending(What.Answer, false, HowFar(1, 2, 40), canBeTakenBack = true), answerPhotos = photos, can = can.copy(busy, busy, busy, busy, busy),
            ),
        )
    }

    private val rounds = Round(
        1,
        listOf(
            RecordedItem("Which paper?", RecordedAnswer.Options(listOf("Matte"), "and a little thicker"), ChosenBy.Person), RecordedItem("How many?", RecordedAnswer.Number("200", "sheets"), ChosenBy.Recommended),
            RecordedItem("Anything else?", null, null),
        ),
    )

    @Test
    fun form() = looks("question-form", Display.all) {
        val rows = listOf(
            FormRow("paper", "Which paper?", "For the first page", FormField.Options(listOf(FormOption("m", "Matte", "Easy to read in the sun.", true), FormOption("g", "Glossy", null, false)), false, false, field()), null),
            FormRow("signs", "Which languages?", null, FormField.Options(listOf(FormOption("en", "English", null, true), FormOption("ar", "Arabic", null, true)), true, true, field("")), Problem.OwnEmpty),
            FormRow("many", "How many?", null, FormField.Number(field("205"), "sheets", canGoUp = true, canGoDown = false), Problem.OffStep(10.0, 0.0)),
            FormRow("title", "What should stand on top?", null, FormField.Text(field("The upper path"), 200), null),
            FormRow("new", "Which color?", null, FormField.Recommended("Blue"), null),
        )
        Shown(page(Answering.Form(rows, listOf(rounds))).copy(about = about("The first page of the handout"), silence = Silence.AheadAnyTime, can = can.copy(send = Allowed.No(NotYet.HasProblems))))
    }

    @Test
    fun `the rest of a form`() = looks("question-form-end", before = { to("Send answers") }) {
        val rows = listOf(
            FormRow("signs", "Which languages?", null, FormField.Options(listOf(FormOption("en", "English", null, true), FormOption("ar", "Arabic", null, true)), true, true, field("")), Problem.OwnEmpty),
            FormRow("many", "How many?", null, FormField.Number(field("205"), "sheets", canGoUp = true, canGoDown = false), Problem.OffStep(10.0, 0.0)),
            FormRow("title", "What should stand on top?", null, FormField.Text(field("The upper path"), 200), null),
            FormRow("new", "Which color?", null, FormField.Recommended("Blue"), null),
        )
        Shown(page(Answering.Form(rows, emptyList())).copy(can = can.copy(send = Allowed.No(NotYet.HasProblems))))
    }

    private fun over(settled: Settled) = page(null).copy(state = State.Settled(settled), back = null, note = null, silence = null)

    @Test
    fun answered() = looks("question-answered") {
        Shown(over(Settled.Answered(AnsweredBy.Here, RecordedWhole.Words("The map with the upper path"), isDelivered = true)).copy(notice = Notice.AnswerSent, thread = talk))
    }

    @Test
    fun `answered elsewhere while somebody was writing`() = looks("question-elsewhere") {
        Shown(
            over(Settled.Answered(AnsweredBy.Elsewhere, RecordedWhole.Rounds(listOf(rounds)), isDelivered = false)).copy(
                notice = Notice.AlreadyAnswered,
                ownWords = listOf(OwnWords(OwnWordsFor.Answer, "The map, but please turn it so that the harbour is at the bottom."), OwnWords(OwnWordsFor.Back, "Who prints it?")),
            ),
        )
    }

    @Test
    fun `ended without an answer`() = looks("question-canceled") { Shown(over(Settled.Canceled(Canceled.WorkEnded))) }

    @Test
    fun dismissed() = looks("question-dismissed") { Shown(over(Settled.Dismissed("Too late for this year."))) }

    @Test
    fun `went ahead`() = looks("question-ahead") { Shown(over(Settled.WentAhead(null)).copy(about = about().copy(defaultDecision = "I print the map."))) }

    @Test
    fun `the answer was refused, and its words are still there`() = looks("question-refused", before = { to("Your answer didn’t reach the computer, so it wasn’t recorded. Try again.") }) {
        Shown(page(Answering.Plain(options, field("The map, please."))).copy(can = canAll, notice = Notice.NotDone(What.Answer, Why.Unreachable)))
    }

    @Test
    fun `the Fonso is moving`() = looks("question-moving", before = { to("Juniper is moving to another computer. This goes out by itself once the move is done.") }) {
        val moving = Allowed.No(NotYet.Moving)
        Shown(page(Answering.Plain(emptyList(), field("The map, please.", locked = true))).copy(moving = true, sending = Sending(What.Answer, true, null, true), state = State.Sending, can = can.copy(moving, moving, moving, moving, moving)))
    }

    @Test
    fun `nobody knows whether it has arrived`() = looks("question-unsure") {
        val checking = Allowed.No(NotYet.Checking)
        Shown(page().copy(state = State.Unsure, can = can.copy(checking, checking, checking, checking)))
    }

    @Test
    fun `its computer is away`() = looks("question-away") {
        val away = Allowed.No(NotYet.Unreachable)
        Shown(page().copy(state = State.Away(ComputerName("home-pc", null)), can = can.copy(away, away, away, away)))
    }

    private val nothing = page(null).copy(who = null, computer = null, about = null, back = null, note = null, silence = null)

    @Test
    fun `not read yet, and its computer is away`() = looks("question-away-unread") { Shown(nothing.copy(state = State.Away(ComputerName("studio", null)))) }

    @Test
    fun gone() = looks("question-gone") { Shown(nothing.copy(state = State.Gone(null))) }

    @Test
    fun `being looked for`() = looks("question-looking") { Shown(nothing.copy(state = State.Looking)) }

    @Test
    fun `newer than this app`() = looks("question-newer") {
        Shown(page(Answering.Cannot(CannotAnswer.OtherPurpose("vote"))).copy(about = about(null).copy(context = null), kept = Kept(NOW - 48 * HOUR, "After the printer has called."), note = null))
    }

    @Test
    fun `with notes on a document`() = looks("question-notes") {
        val two = Count(2, 0, 0)
        val document = ReviewedDocument(ReviewId("r"), two, 1, 1, Along.NotSent(two, null))
        Shown(page(Answering.Plain(emptyList(), field())).copy(document = document, can = canAll))
    }

    @Test
    fun parking() = looks("question-parking", listOf(Display.Light, Display.Side, Display.SideKeyboard), before = { to("Park for later"); press("Park for later") }) { Shown(page()) }

    // ---- What is pressed ----

    private fun AndroidComposeUiTest<*>.to(words: String) {
        onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words) or hasContentDescription(words))
        waitForIdle()
    }

    private fun AndroidComposeUiTest<*>.press(words: String) {
        onNodeWithText(words).performTouchInput { click() }
        waitForIdle()
    }

    private fun taps(page: Page, does: AndroidComposeUiTest<*>.() -> Unit): List<Any> {
        val heard = ArrayList<Any>()
        screen({ Shown(page, does = { heard += it }, goes = { heard += it }) }) { does() }
        return heard
    }

    private val earlierReply = "Juniper answered your notes on the earlier version"
    private val otherReply = "Juniper answered your notes"

    private fun news(text: String) = io.cortexkit.alfonso.bridge.sentences.Sentence(
        io.cortexkit.alfonso.bridge.sentences.Language.English,
        listOf(io.cortexkit.alfonso.bridge.sentences.Piece.Words(text)),
    )

    private fun withReviewUpdates(): Page {
        val map = Attachment(
            "Map of the walk", AttachmentKind.Artifact, "text/markdown", null, null, Opens.Artifact("new"),
            reviewNews = AttachmentNews(sentence = news(earlierReply), opens = "old"),
        )
        return page().copy(
            about = about().copy(attachments = listOf(map)),
            reviewNews = QuestionReviewNews(sentence = news(otherReply), review = ReviewId("other")),
        )
    }

    @Test
    fun reviewUpdates() = looks("question-review-updates", Display.all, before = { to(earlierReply) }) { Shown(withReviewUpdates()) }

    @Test
    fun reviewDestinations() {
        val shown = withReviewUpdates()
        val title = "Map of the walk"
        val current = shown.about!!.attachments.single()
        assertEquals(listOf<Any>(ToQuestion.Opens(shown.question, current)), taps(shown) { to(title); press(title) })
        assertEquals(listOf<Any>(ToQuestion.Artifact("old")), taps(shown) { to(earlierReply); press(earlierReply) })
        assertEquals(listOf<Any>(ToQuestion.Review(ReviewId("other"))), taps(shown) { to(otherReply); press(otherReply) })
    }

    /** Each text of the page can have something long in it, and the core finds it only by the text in which it stands. */
    @Test
    fun `a long table and a long piece of code open as a whole`() {
        val words = Written(listOf(
            Numbered(4, Block.Paragraph(StyledText("The walking times:", emptyList()))),
            Numbered(5, Block.Table(listOf(Align.Unset), listOf(StyledText("Path", emptyList())), listOf(TableRow(listOf(StyledText("Upper path", emptyList())))), of = 450)),
        ), null)
        val code = Written(listOf(Numbered(2, Block.Code("text", StyledText("low tide at 14:06", emptyList()), of = 120))), null)
        fun of(text: QuestionText, block: Long) = ToQuestion.Whole(version = 7, text, block, emptyList())
        for ((text, about) in listOf(
            QuestionText.Question to about().copy(question = words), QuestionText.Context to about().copy(context = words), QuestionText.Why to about().copy(why = words),
            QuestionText.Scope to about().copy(scope = words),
        )) assertEquals(listOf<Any>(of(text, 5)), opensAll(page().copy(about = about)))
        val talk = listOf(Entry(Speaker.Person, Says.Typed("When is low tide?"), NOW, emptyList(), Way.Sent), Entry(Speaker.Fonso, Says.Written(code), NOW, emptyList(), null))
        assertEquals("the second entry of the talk", listOf<Any>(of(QuestionText.Thread(1), 2)), opensAll(page().copy(thread = talk)))
    }

    /** What is heard after everything on the page that says "Show all" was opened. */
    private fun opensAll(page: Page): List<Any> {
        val heard = ArrayList<Any>()
        screen({ Shown(page, goes = { heard += it }) }, Display.Long) {
            fun all(node: SemanticsNode): List<CustomAccessibilityAction> = node.config.getOrNull(SemanticsActions.CustomActions).orEmpty() + node.children.flatMap(::all)
            val found = all(onRoot(useUnmergedTree = true).fetchSemanticsNode()).filter { it.label.startsWith("Show all") }
            runOnUiThread { found.forEach { it.action() } }
            waitForIdle()
        }
        return heard
    }

    @Test
    fun `an option arms with the first tap and sends with the second`() {
        assertEquals(listOf<Any>(OnQuestion.Chose(null, options[1].label)), taps(page()) { press(options[1].label) })
        val armed = page(Answering.Plain(options.map { it.copy(isChosen = it == options[1]) }, field())).copy(armed = Armed.Answer, can = canAll)
        assertEquals(listOf<Any>(OnQuestion.Send(7)), taps(armed) { press(options[1].label) })
        assertEquals("another one arms anew", listOf<Any>(OnQuestion.Chose(null, options[0].label)), taps(armed) { press(options[0].label) })
    }

    @Test
    fun `each button gives its order with the page that was seen`() {
        val photos = Photos(listOf(PhotoRow("1", "ramp.jpg", "p1", null)), CanAdd.More(3), true)
        val page = page().copy(can = canAll, answerPhotos = photos, thread = talk)
        assertEquals(
            listOf(OnQuestion.SendWords(7), ToQuestion.PickPhotos(PhotosOf.Answer, 3), ToQuestion.RemovePhoto(PhotosOf.Answer, "1"), OnQuestion.AskBack(7), OnQuestion.Dismiss(7), ToQuestion.Back),
            taps(page) {
                to("Send answer")
                press("Send answer")
                onNodeWithContentDescription("Add photos").performTouchInput { click() }
                onNodeWithContentDescription("Remove photo").performTouchInput { click() }
                to("Send question")
                press("Send question")
                to("Dismiss this question")
                press("Dismiss this question")
                onNodeWithContentDescription("Close").performTouchInput { click() }
            },
        )
        val sending = page.copy(sending = Sending(What.Answer, false, null, true), state = State.Sending)
        assertEquals(listOf<Any>(OnQuestion.Recall), taps(sending) { to("Stop"); press("Stop") })
        val left = over(Settled.Dismissed(null)).copy(ownWords = listOf(OwnWords(OwnWordsFor.Answer, "The map.")))
        assertEquals(listOf(ToQuestion.Copy("The map."), OnQuestion.DeleteWords(7)), taps(left) { to("Delete"); press("Copy"); press("Delete") })
        assertEquals(listOf<Any>(OnQuestion.TryNow), taps(nothing.copy(state = State.Gone(null))) { press("Try now") })
        assertEquals(listOf<Any>(OnQuestion.TakeBack), taps(page().copy(kept = Kept(null, null))) { press("Unpark") })
        assertEquals(listOf<Any>(OnQuestion.Keep), taps(page()) { to("Park for later"); press("Park for later"); onNode(hasText("Park for later") and androidx.compose.ui.test.hasClickAction()).performTouchInput { click() } })
    }

    @Test
    fun `a form says what was chosen`() {
        fun one(field: FormField) = page(Answering.Form(listOf(FormRow("q", "Which?", null, field, null)), emptyList()))
        val two = listOf(FormOption("m", "Matte", null, true), FormOption("g", "Glossy", null, false))
        assertEquals(listOf<Any>(OnQuestion.Chose("q", "g"), OnQuestion.OwnWords("q", true)), taps(one(FormField.Options(two, false, false, field()))) { to("Write my own"); press("Glossy"); press("Write my own") })
        assertEquals(listOf<Any>(OnQuestion.Ticked("q", "m", false), OnQuestion.OwnWords("q", false)), taps(one(FormField.Options(two, true, true, field()))) {
            to("Matte"); press("Matte"); onNode(hasText("Write my own") and !hasSetTextAction()).performTouchInput { click() }
        })
        assertEquals(listOf<Any>(OnQuestion.Stepped("q", true)), taps(one(FormField.Number(field("2"), null, true, false))) {
            to("Increase"); onNodeWithContentDescription("Increase").performTouchInput { click() }; onNodeWithContentDescription("Decrease").performTouchInput { click() }
        })
    }

    // ---- No word is lost ----

    @Test
    fun `every letter goes to the core, and a new page takes none of them away`() {
        var page by mutableStateOf(page(Answering.Plain(emptyList(), field())))
        val heard = ArrayList<OnQuestion>()
        screen({ Shown(page, does = { heard += it }) }) {
            to("Send answer")
            val field = onNode(hasSetTextAction() and hasContentDescription("Your answer"))
            field.performTextInput("The map")
            waitForIdle()
            assertEquals(OnQuestion.Typed(Field.Words, 1, "The map"), heard.last())
            // The question has changed meanwhile, and the core has only heard of the first letters.
            page = page(Answering.Plain(options, field("The"))).copy(number = 8, about = about("Another question?"), notice = Notice.Updated)
            waitForIdle()
            onNode(hasScrollToNodeAction()).performScrollToNode(hasText("Send answer"))
            assertEquals("The map", onNode(hasSetTextAction() and hasContentDescription("Or answer in your own words")).fetchSemanticsNode().config[SemanticsProperties.EditableText].text)
        }
    }

    /** The core has one page at a time. While the bell lies over a question, it's the bell's, and afterwards the question is opened once more. */
    @Test
    fun `what was half written is still there when the question was opened again below the bell`() {
        var opening by mutableStateOf(1L)
        var page by mutableStateOf(page(Answering.Plain(emptyList(), field())))
        val heard = ArrayList<OnQuestion>()
        screen({ Shown(page, does = { heard += it }, opening = opening) }) {
            to("Send answer")
            onNode(hasSetTextAction() and hasContentDescription("Your answer")).performTextInput("The map, because")
            waitForIdle()
            heard.clear()
            // The last letters were typed while the core had no page to put them on.
            page = page(Answering.Plain(emptyList(), field("The map")))
            opening = 2
            waitForIdle()
            assertEquals("The map, because", onNode(hasSetTextAction() and hasContentDescription("Your answer")).fetchSemanticsNode().config[SemanticsProperties.EditableText].text)
            assertEquals(listOf(OnQuestion.Typed(Field.Words, 1, "The map, because")), heard)
        }
    }

    @Test
    fun `words that couldn't be sent stand in their field again`() {
        val locked = page(Answering.Plain(emptyList(), field("The map, please.", locked = true))).copy(state = State.Sending, sending = Sending(What.Answer, false, null, false))
        var page by mutableStateOf(locked)
        screen({ Shown(page) }) {
            page = page(Answering.Plain(emptyList(), field("The map, please."))).copy(can = canAll, notice = Notice.NotDone(What.Answer, Why.Unreachable))
            waitForIdle()
            to("Send answer")
            onNode(hasSetTextAction() and hasText("The map, please.")).assertExists()
            onNodeWithText("Send answer").assertExists()
        }
    }

    @Test
    fun `a tap counts for the page that the finger went down on`() {
        assertEquals(OnQuestion.Send(3), OnQuestion.Send(9).seenOn(3))
        assertEquals(OnQuestion.SendWords(3), OnQuestion.SendWords(9).seenOn(3))
        assertEquals(OnQuestion.Approve(3), OnQuestion.Approve(9).seenOn(3))
        assertEquals(OnQuestion.Typed(Field.Back, 2, "a"), OnQuestion.Typed(Field.Back, 2, "a").seenOn(3))
        assertEquals(QuestionId("a"), page().question)
    }
}
