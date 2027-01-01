@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.documents

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.performScrollToNode
import io.cortexkit.alfonso.bridge.documents.Piece
import io.cortexkit.alfonso.bridge.documents.Spot
import io.cortexkit.alfonso.written.MarkBar
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.activity.ComponentActivity
import io.cortexkit.alfonso.bridge.NoteRow
import io.cortexkit.alfonso.bridge.OnNotes
import io.cortexkit.alfonso.bridge.OpenVersion
import io.cortexkit.alfonso.bridge.Selected
import io.cortexkit.alfonso.bridge.VersionIs
import io.cortexkit.alfonso.bridge.VersionShows
import io.cortexkit.alfonso.bridge.notes.AnswerRow
import io.cortexkit.alfonso.bridge.notes.Author
import io.cortexkit.alfonso.bridge.notes.Before
import io.cortexkit.alfonso.bridge.notes.CannotShow
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.notes.Draft
import io.cortexkit.alfonso.bridge.notes.DraftId
import io.cortexkit.alfonso.bridge.notes.Earlier
import io.cortexkit.alfonso.bridge.notes.Field
import io.cortexkit.alfonso.bridge.notes.Kept
import io.cortexkit.alfonso.bridge.notes.Kind
import io.cortexkit.alfonso.bridge.notes.LineRow
import io.cortexkit.alfonso.bridge.notes.Marks
import io.cortexkit.alfonso.bridge.notes.NotSent
import io.cortexkit.alfonso.bridge.notes.OwnMark
import io.cortexkit.alfonso.bridge.notes.Problem
import io.cortexkit.alfonso.bridge.notes.RowIs
import io.cortexkit.alfonso.bridge.notes.RowWindow
import io.cortexkit.alfonso.bridge.notes.SetNumber
import io.cortexkit.alfonso.bridge.notes.Stands
import io.cortexkit.alfonso.bridge.notes.State
import io.cortexkit.alfonso.bridge.notes.VersionNote
import io.cortexkit.alfonso.bridge.notes.Way
import io.cortexkit.alfonso.bridge.notes.WayOut
import io.cortexkit.alfonso.bridge.notes.Where
import io.cortexkit.alfonso.bridge.notes.Writes
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

private typealias Screen = AndroidComposeUiTest<ComponentActivity>

/** The notes on a document and its earlier versions, each state with its picture. */
class NotesTest : ScreenTest() {
    private val suggestion = NoteRow(
        note("five", Kind.Change, "People asked which side to hold.", "A ramp of 8 m with a rail leads down to the landing stage", Stands.Draft, wording = "An 8 m ramp with a handrail on each side leads down to the landing stage"),
        emptyList(),
    )
    private val answered = goneNote.row.copy(
        ownMark = OwnMark(State.Done, Stands.Draft, null), before = Before(2, "v1", kept, 26L to 26L),
        answers = listOf(
            answer("The arch is closed for bicycles now, so I took the sentence out.", AT + 660_000),
            AnswerRow(DraftId("mine"), Author.Person, Stands.Draft, "Good, that’s clearer.", 0, null, null, false),
        ),
    )

    @Composable
    private fun Shown(notes: Notes, heard: MutableList<Any> = ArrayList(), paper: Paper = markdown(), speaks: SpokenFields<Field>? = null) =
        DocumentScreen(paper, notes, around, SampleFiles(), { heard += (it as? OnPaper.Notes)?.what ?: it }, { heard += it }, speaks)

    private fun Screen.opensList() {
        comes(TITLE)
        onNodeWithContentDescription("Notes").performTouchInput { click() }
        waitForIdle()
    }

    /** Opens the note with these words from the list of all. */
    private fun Screen.opens(words: String) {
        opensList()
        onAllNodes(hasScrollToNodeAction()).onLast().performScrollToNode(hasText(words, substring = true))
        onNodeWithText(words, substring = true).performTouchInput { click(topCenter + Offset(0f, 8f)) }
        waitForIdle()
    }

    /** A sheet that isn't higher than its room doesn't scroll. */
    private fun Screen.reached(what: SemanticsMatcher): SemanticsNodeInteraction = onNode(what).also { node ->
        if (generateSequence(node.fetchSemanticsNode()) { it.parent }.any { SemanticsActions.ScrollBy in it.config }) node.performScrollTo()
    }

    private fun Screen.taps(words: String) {
        reached(hasText(words)).performTouchInput { click() }
        waitForIdle()
    }

    // ---- How they look ----

    @Test
    fun writing() {
        looks("66-writing", Display.all + Display.Keyboard, { opens("Say that") }) { Shown(notes()) }
        looks("67-suggesting", Display.all + Display.Keyboard + Display.Side + Display.SideKeyboard, { opens("People asked") }) { Shown(notes(listOf(suggestion, railNote, stoneNote))) }
        looks("writing-empty", before = { opens("The rail is on") }) { Shown(notes(listOf(NoteRow(note("one", Kind.Question, "", RAIL, Stands.Draft), emptyList())))) }
        looks("writing-too-long", before = { opens("Say that") }) {
            Shown(notes(listOf(NoteRow(upperNote.row.copy(problem = Problem.TooLong(io.cortexkit.alfonso.bridge.notes.TooLong.Words, 65_536)), emptyList())), about = about.copy(kept = Kept.Failed)))
        }
    }

    @Test
    fun reading() {
        looks("68-answered", Display.all + Display.Keyboard, { opens("Is the rail") }) { Shown(notes()) }
        looks("75-before-sending", Display.all, { opens("Visitors asked") }) { Shown(notes(listOf(railNote, stoneNote, NoteRow(answered, emptyList())), versions = versions)) }
        val done = railNote.row.copy(mark = railNote.row.mark.copy(state = State.WontFix, reason = "The rail can’t be moved before spring."), canMark = false, canAnswer = false)
        looks("answered-wont-fix", before = { opens("Is the rail") }) { Shown(notes(listOf(NoteRow(done, railNote.tint)))) }
    }

    @Test
    fun speaking() {
        val displays = listOf(Display.Light, Display.Dark, Display.Large, Display.Keyboard)
        looks("note-voice", displays, { opens("Say that") }) { Shown(notes(), speaks = Microphones()) }
        looks("note-voice-change", displays, { opens("People asked") }) { Shown(notes(listOf(suggestion, railNote, stoneNote)), speaks = Microphones()) }
        looks("note-voice-answer", listOf(Display.Light, Display.Dark, Display.Small), { opens("Is the rail") }) { Shown(notes(), speaks = Microphones()) }
    }

    @Test
    fun list() = looks("69-all-notes", Display.all, { opensList() }) { Shown(notes(listOf(upperNote, NoteRow(railNote.row.copy(isNew = true, answers = listOf(answer("Yes.", isNew = true))), railNote.tint), stoneNote, goneNote))) }

    @Test
    fun bar() {
        fun with(name: String, change: (io.cortexkit.alfonso.bridge.notes.Bar) -> io.cortexkit.alfonso.bridge.notes.Bar) =
            looks("bar-$name", before = { comes(TITLE) }) { Shown(notes(bar = change(bar(listOf(upperNote, railNote, stoneNote, goneNote))))) }
        with("sending") { it.copy(toSend = none, onTheirWay = Count(1, 0, 0), way = Way.Sending) }
        with("waits") { it.copy(toSend = none, onTheirWay = Count(1, 0, 0), way = Way.Waits(SetNumber("s"), WayOut.TakeBack, Count(1, 0, 0), isMoving = false)) }
        with("may-have-arrived") { it.copy(toSend = none, onTheirWay = Count(1, 0, 0), way = Way.Waits(SetNumber("s"), WayOut.Delete, Count(1, 0, 0), isMoving = true)) }
        with("several-may-have-arrived") { it.copy(toSend = none, onTheirWay = Count(2, 1, 0), way = Way.Waits(SetNumber("s"), WayOut.Delete, Count(2, 1, 0), isMoving = false)) }
        with("refused") { it.copy(notSent = NotSent(Problem.NotStored, isMarked = false)) }
        with("sent") { it.copy(toSend = none, isSent = true) }
        looks("bar-not-checked", before = { comes(TITLE) }) { Shown(notes(emptyList(), about = about.copy(earlier = Earlier.Failed))) }
    }

    private fun line(number: Long, text: String) = LineRow(RowIs.Line(number), text, 0, false, emptyList())
    private fun same(old: Long, new: Long, text: String) = LineRow(RowIs.Same(old, new), text, 0, false, emptyList())
    private val changes = listOf(
        same(5, 5, "## Two ways round"), same(6, 6, ""), same(7, 7, "- The lower quay path runs beside the water."),
        LineRow(RowIs.Gone(8), "- The upper path follows the cliff garden above the harbour.", 0, false, emptyList()),
        LineRow(RowIs.New(8), "- The upper path has no steps. It follows the cliff garden above the harbour.", 0, false, emptyList()),
        same(9, 9, ""), same(10, 10, "## Ramp and rail"), LineRow(RowIs.Folded(11, 14), "", 0, false, emptyList()), same(25, 25, "## Tickets"),
        LineRow(RowIs.Gone(26), BICYCLES, 0, false, emptyList()), LineRow(RowIs.New(26), "Entry is free. No tickets are needed.", 0, false, emptyList()),
    )
    private val was = listOf(
        line(23, "from 9:00 to 16:30 in winter."), line(24, ""), line(25, "## Tickets"), LineRow(RowIs.Line(26), BICYCLES, 0, true, listOf(1)), line(27, "Entry is free."),
    )
    private val onIt = listOf(VersionNote(key("four"), Where.Lines(26, 26)))

    private fun rows(rows: List<LineRow>, notes: List<VersionNote> = emptyList()) = VersionIs.Rows(rows.size.toLong(), RowWindow(0, rows), notes)
    private fun version(shows: VersionShows, state: VersionIs) = notes(listOf(railNote, stoneNote, goneNote), versions = versions, open = OpenVersion(versions[0], shows, state))

    private fun Screen.opensVersion(shows: VersionShows) {
        comes(TITLE)
        onNodeWithText("1:20", substring = true).performTouchInput { click() }
        waitForIdle()
        if (shows == VersionShows.Changes) onNodeWithText("Changes since").performTouchInput { click() }
        waitForIdle()
    }

    @Test
    fun versions() {
        looks("73-changed", Display.all, { comes(TITLE) }) { Shown(notes(listOf(railNote, stoneNote, goneNote), versions = versions), paper = markdown(handout("The upper path has no steps. It follows the cliff garden above the harbour."))) }
        looks("74-changes", Display.all, { opensVersion(VersionShows.Changes) }) { Shown(version(VersionShows.Changes, rows(changes))) }
        looks("version-as-it-was", listOf(Display.Light, Display.Large), { opensVersion(VersionShows.AsItWas) }) { Shown(version(VersionShows.AsItWas, rows(was, onIt))) }
        looks("version-coming", before = { opensVersion(VersionShows.AsItWas) }) { Shown(version(VersionShows.AsItWas, VersionIs.Coming)) }
        looks("version-same", before = { opensVersion(VersionShows.Changes) }) { Shown(version(VersionShows.Changes, VersionIs.Unchanged)) }
        looks("version-too-long", before = { opensVersion(VersionShows.AsItWas) }) { Shown(version(VersionShows.AsItWas, VersionIs.TooLong(onIt))) }
        looks("version-away", before = { opensVersion(VersionShows.AsItWas) }) { Shown(version(VersionShows.AsItWas, VersionIs.Cannot(CannotShow.NotReachable, canPass = true))) }
    }

    // ---- What comes out ----

    /** The core says so with each reason, and the same reason can have the one or the other answer. */
    @Test
    fun `a version is tried again exactly when the core says that it can pass`() {
        for (canPass in listOf(true, false)) screen({ Shown(version(VersionShows.AsItWas, VersionIs.Cannot(CannotShow.NotReachable, canPass))) }) {
            opensVersion(VersionShows.AsItWas)
            onAllNodesWithText("Try again").assertCountEquals(if (canPass) 1 else 0)
        }
    }

    @Test
    fun `a note on the whole document opens the row that the core has begun for it`() {
        val heard = ArrayList<Any>()
        var now by mutableStateOf(notes(listOf(railNote)))
        screen({ Shown(now, heard) }) {
            comes(TITLE)
            taps("Note on the whole document")
            val begins = heard.single() as OnNotes.Begin
            assertEquals(listOf(Writes.Comment, Selected.Whole, "v2"), listOf(begins.kind, begins.on, begins.version))
            assertTrue("${begins.id}", begins.id.text.length == 32)
            val row = NoteRow(note("begun", Kind.Comment, "", null, Stands.Draft, place = io.cortexkit.alfonso.bridge.notes.Spot.Whole), emptyList())
            now = notes(listOf(railNote, row), about = about.copy(begun = begins.id to key("begun")))
            waitForIdle()
            onNode(hasSetTextAction()).performTextInput("Good")
            waitForIdle()
            assertEquals(OnNotes.Typed(Field.Words(key("begun")), 0, "Good"), heard.last())
            taps("Ask")
            assertEquals(OnNotes.Kind(key("begun"), Writes.Question), heard.last())
            taps("Discard")
            assertEquals(listOf<Any>(OnNotes.Discard(Draft.Note(key("begun"))), OnNotes.SheetClosed), heard.takeLast(2))
        }
    }

    @Test
    fun `the bar over marked words begins a note on them, our entries first`() {
        val heard = ArrayList<Any>()
        lateinit var bar: MarkBar
        screen({
            val noting = rememberNoting(notes()) { heard += (it as OnPaper.Notes).what }
            bar = rememberMarkBar(noting, canBegin = true)
        }) {
            val from = io.cortexkit.alfonso.written.Spot(3, 1, 0)
            for (own in bar.inFront) runOnUiThread { own.does(from, from.copy(letter = 9), "The upper") }
            val between = Selected.Between(Spot(Piece(3, 1), 0), Spot(Piece(3, 1), 9))
            assertEquals(listOf(Writes.Comment, Writes.Question, Writes.Change).map { it to between }, heard.map { (it as OnNotes.Begin).kind to it.on })
        }
    }

    @Test
    fun `the bar sends, and what waits can be taken back`() {
        val heard = ArrayList<Any>()
        screen({ Shown(notes(), heard) }) {
            onNodeWithText("Send to Juniper").performTouchInput { click() }
            assertEquals(listOf<Any>(OnNotes.Send), heard)
        }
        heard.clear()
        val waits = bar(listOf(railNote)).copy(way = Way.Waits(SetNumber("s"), WayOut.TakeBack, Count(1, 0, 0), false), onTheirWay = Count(1, 0, 0))
        screen({ Shown(notes(listOf(railNote), waits), heard) }) {
            onNodeWithText("Edit").performTouchInput { click() }
            assertEquals(listOf<Any>(OnNotes.TakeBack(SetNumber("s"))), heard)
        }
    }

    @Test
    fun `a note that was answered is marked, answered and seen`() {
        val heard = ArrayList<Any>()
        val new = NoteRow(railNote.row.copy(isNew = true), railNote.tint)
        screen({ Shown(notes(listOf(new)), heard) }) {
            opens("Is the rail")
            assertEquals(listOf<Any>(OnNotes.Saw(key("two"))), heard)
            taps("Mark done")
            assertEquals(OnNotes.Mark(key("two"), Marks.Done), heard.last())
            reached(hasSetTextAction()).performTextInput("Thanks")
            waitForIdle()
            val answer = heard[heard.size - 2] as OnNotes.Answer
            assertEquals(key("two"), answer.note)
            assertEquals(OnNotes.Typed(Field.Answer(answer.id), 0, "Thanks"), heard.last())
        }
    }

    /** The core says only of a field that is there whether somebody can speak into it, and what is said goes only into such a one. */
    @Test
    fun `an answer that can be spoken has its draft before the first word, and nothing is written into it`() {
        val heard = ArrayList<Any>()
        val fields = Microphones<Field>()
        var now by mutableStateOf(notes(listOf(railNote)))
        fun has(text: String, edition: Long) = with(railNote) {
            val draft = (heard.first() as OnNotes.Answer).id
            notes(listOf(copy(row = row.copy(answers = row.answers + AnswerRow(draft, Author.Person, Stands.Draft, text, edition, null, null, false)))))
        }
        screen({ Shown(now, heard, speaks = fields) }) {
            opens("Is the rail")
            val answer = heard.single() as OnNotes.Answer
            assertEquals(key("two") to setOf<Field>(Field.Answer(answer.id)), answer.note to fields.asked)
            now = has("", 0)
            waitForIdle()
            onAllNodesWithText("Edit").assertCountEquals(0)
            now = has("Thanks", 1)
            waitForIdle()
            reached(hasSetTextAction() and hasText("Thanks")).performTextInput("!")
            waitForIdle()
            assertEquals("the spoken words are written on in the same draft", OnNotes.Typed(Field.Answer(answer.id), 1, "Thanks!"), heard.last())
            assertEquals("and not one word was told before", 1, heard.count { it is OnNotes.Typed })
            assertEquals("the first typed letter must not start a second draft", 1, heard.count { it is OnNotes.Answer })
            onNodeWithText("Close").performTouchInput { click() }
            waitForIdle()
            assertEquals(OnNotes.SheetClosed, heard.last())
        }
    }

    @Test
    fun `an answer whose spoken words are still to come is found again in the field`() {
        val fields = Microphones<Field>()
        val waits = railNote.copy(row = railNote.row.copy(answers = listOf(AnswerRow(DraftId("waits"), Author.Person, Stands.Draft, "", 0, null, null, false))))
        val heard = ArrayList<Any>()
        screen({ Shown(notes(listOf(waits)), heard, speaks = fields) }) {
            opens("Is the rail")
            assertEquals(setOf<Field>(Field.Answer(DraftId("waits"))), fields.asked)
            assertEquals("it's there already", emptyList<Any>(), heard)
        }
    }

    @Test
    fun `what isn't sent can be taken back, changed and deleted, and the place where it was is a tap away`() {
        val heard = ArrayList<Any>()
        screen({ Shown(notes(listOf(railNote, NoteRow(answered, emptyList())), versions = versions), heard) }) {
            opens("Visitors asked")
            taps("Undo")
            assertEquals(OnNotes.Discard(Draft.Mark(key("four"))), heard.last())
            taps("Delete")
            assertEquals(OnNotes.Discard(Draft.Answer(DraftId("mine"))), heard.last())
            taps("Edit")
            onNode(hasSetTextAction() and hasText("Good, that’s clearer.")).assertExists()
            taps("Reopen")
            assertEquals(OnNotes.Mark(key("four"), Marks.Open), heard.last())
            taps("Show where this was")
            assertEquals(OnNotes.OpenVersion(2, VersionShows.AsItWas, 26), heard.last())
        }
    }

    @Test
    fun `a version asks for the rows that somebody will see soon, and closes`() {
        val heard = ArrayList<Any>()
        val long = VersionIs.Rows(5_000, RowWindow(0, List(30) { line(it + 1L, "Line ${it + 1}") }), emptyList())
        screen({ Shown(version(VersionShows.AsItWas, long), heard) }) {
            opensVersion(VersionShows.AsItWas)
            assertEquals(listOf<Any>(OnNotes.OpenVersion(2, VersionShows.AsItWas, null), OnNotes.VersionRows(30)), heard.distinct())
            assertEquals("asked for once", 1, heard.count { it is OnNotes.VersionRows })
            onNodeWithText("Close").performTouchInput { click() }
            assertEquals(OnNotes.CloseVersion, heard.last())
        }
    }
}
