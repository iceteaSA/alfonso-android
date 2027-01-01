@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.writing

import android.graphics.Insets
import android.view.ViewGroup
import android.view.WindowInsets
import androidx.activity.ComponentActivity
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.outbox.FileTrouble
import io.cortexkit.alfonso.bridge.rooms.Addresses
import io.cortexkit.alfonso.bridge.rooms.Answered
import io.cortexkit.alfonso.bridge.voice.Failure
import io.cortexkit.alfonso.bridge.voice.NotBegun
import io.cortexkit.alfonso.bridge.voice.Offers
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.bridge.voice.Stopped
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.bridge.voice.Why
import io.cortexkit.alfonso.exchange.NotThere
import io.cortexkit.alfonso.files.Trouble
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.ui.ListKey
import io.cortexkit.alfonso.ui.NameIn
import io.cortexkit.alfonso.ui.Touches
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The bar itself: the field, its button, files and what is spoken. */
class MessageBarTest : ScreenTest() {
    private val rest = BarPage(toJuniper, hasButton = true)
    private val writing = rest.copy(isWriting = true)
    private val id = RecordingId("one")
    private fun text(words: String) = TextFieldState(words)
    private val long = "Please put the upper path on the first page, and the ramp for the wheelchairs below it. The ferry can go: nobody takes it in winter.\n\nAnd ask @Moss for the walking times."

    @Test
    fun field() {
        looks("bar-empty", Display.all) { Stand(rest) }
        looks("bar-words", Display.all) { Stand(writing, text(long)) }
        looks("bar-eight-lines") { Stand(writing, text((1..12).joinToString("\n") { "Line $it" })) }
        looks("bar-right-to-left") { Stand(writing, text("شكرا @Juniper، هذا جيد")) }
        looks("bar-stop", listOf(Display.Light, Display.Dark)) { Stand(rest.copy(canBeStopped = true)) }
        looks("bar-stopping") { Stand(rest.copy(canBeStopped = true, isStopping = true)) }
        looks("bar-thinks", listOf(Display.Light, Display.Dark)) { Stand(rest.copy(thinks = true)) }
        looks("bar-too-long") { Stand(writing.copy(above = listOf(Above.TooLong)), text(long)) }
        looks("bar-too-long-by", Display.all) { Stand(writing.copy(tooManyBytes = 13_000), text(long)) }
        looks("bar-refused") { Stand(rest.copy(above = listOf(Above.Said(Remark.Ended(End.Refused(Refused.StorageFull))))), text("Order it")) }
        looks("bar-without-a-name") { Stand(rest.copy(to = To.AFonso(null, face, null))) }
    }

    @Test
    fun files() {
        val some = listOf(file("one"), file("two"), file("plan", "harbour-walk-plan.pdf", "application/pdf", 1_240_000))
        looks("bar-files", Display.all) { Stand(writing.copy(files = some), text("The two signs, and the plan.")) }
        // The field is high now, and the cloud above the creature stands beside it.
        looks("bar-thinks-files", listOf(Display.Light, Display.Large)) { Stand(writing.copy(files = some, thinks = true), text("The two signs, and the plan.")) }
        looks("bar-files-coming") { Stand(rest.copy(files = some.take(1), coming = listOf(4))) }
        looks("bar-files-too-many") { Stand(rest.copy(files = some, above = listOf(Above.Files(End.Refused(Refused.Files(FileTrouble.TooMany)))))) }
        looks("bar-file-gone") { Stand(rest.copy(above = listOf(Above.NotAFile(1, NotThere.Phone(Trouble.Gone)), Above.NotAFile(2, NotThere.Phone(Trouble.SaysPlace))))) }
        looks("bar-only-first") { Stand(rest.copy(files = some.take(1), above = listOf(Above.Said(Remark.OnlyFirstPicture)))) }
        looks("bar-camera-off") { Stand(rest.copy(above = listOf(Above.Said(Remark.CameraOff)))) }
    }

    @Test
    fun rooms() {
        looks("room-empty", Display.all) { Stand(BarPage(toRoom, hasButton = true)) }
        looks("room-without-voice") { Stand(BarPage(To.ARoom("The walk around the whole harbour", home, canPost = true))) }
        val room = BarPage(toRoom, isWriting = true)
        val answers = room.copy(above = listOf(Above.Answers(answered)))
        looks("room-answers", Display.all) { Stand(answers, text("Then ")) }
        looks("room-answers-earlier") { Stand(room.copy(above = listOf(Above.Answers(Answered.NotHere))), text("Then ")) }
        looks("room-answers-gone") { Stand(room.copy(above = listOf(Above.Answers(Answered.Gone))), text("Then ")) }
        val names = NamesOf { inRoom }
        looks("room-calls", Display.all) { Stand(room.copy(above = listOf(Above.Urgent(false, Addresses.Members))), text("@Moss can you check the lamp?"), names = names) }
        looks("room-calls-everybody") { Stand(room.copy(above = listOf(Above.Urgent(false, Addresses.Everybody))), text("@all the exhibit is open."), names = names) }
        looks("room-urgent", Display.all) { Stand(room.copy(above = listOf(Above.Urgent(true, Addresses.Everybody))), text("@all the exhibit is open."), names = names) }
        looks("room-urgent-answers") { Stand(room.copy(above = listOf(Above.Urgent(true, Addresses.Members), Above.Answers(answered))), text("@Moss which lamp?"), names = names) }
        looks("room-too-long") { Stand(room.copy(above = listOf(Above.TooLong)), text(long)) }
        looks("room-answers-unfolded", before = { onNodeWithText("The ramp is 1.20", substring = true).performTouchInput { click() } }) { Stand(answers, text("Then ")) }
        looks("room-closed") { Stand(BarPage(toRoom.copy(canPost = false))) }
        looks("room-recording") { Stand(BarPage(toRoom, hasButton = true, strip = Strip.Recording(id, steady - 14_000), held = Held(letGoCancels = false, hasButtons = false))) }
    }

    private fun failed(why: Why, tryAgain: Boolean = true, card: String? = null) = rest.copy(strip = Strip.Failed(id, Failure(why, null)), offers = Offers(tryAgain, card))

    @Test
    fun voice() {
        val records = rest.copy(strip = Strip.Recording(id, steady - 14_000))
        looks("voice-recording", Display.all) { Stand(records.copy(held = Held(letGoCancels = false, hasButtons = false))) }
        looks("voice-release", listOf(Display.Light, Display.Dark, Display.Large)) { Stand(records.copy(held = Held(letGoCancels = true, hasButtons = false))) }
        looks("voice-without-a-finger", listOf(Display.Light, Display.Large)) { Stand(records.copy(held = Held(letGoCancels = false, hasButtons = true))) }
        looks("voice-working", Display.all) { Stand(rest.copy(strip = Strip.Working(id))) }
        looks("voice-stopped", Display.all) { Stand(rest.copy(strip = Strip.Stopped(id, Stopped.CutOff))) }
        looks("voice-nothing-said") { Stand(failed(Why.NothingSaid)) }
        looks("voice-limit", listOf(Display.Light, Display.Large)) { Stand(failed(Why.SpendingLimit("card"), card = "card")) }
        looks("voice-limit-not-checked", listOf(Display.Light, Display.Large)) { Stand(failed(Why.SpendingNotChecked(unsettled = false))) }
        looks("voice-limit-unsettled", listOf(Display.Light, Display.Large)) { Stand(failed(Why.SpendingNotChecked(unsettled = true))) }
        looks("voice-not-answering") { Stand(failed(Why.NotAnswering)) }
        looks("voice-language-not-supported", Display.all + Display.LargeDark) { Stand(failed(Why.LanguageNotSupported("zgh"))) }
        looks("voice-routing-not-ready", Display.all + Display.LargeDark) {
            Stand(rest.copy(strip = Strip.Failed(id, Failure(Why.Refused, "routing_not_ready")), offers = Offers(true, null)))
        }
        looks("voice-file-gone") { Stand(failed(Why.FileGone, tryAgain = false)) }
        looks("voice-microphone-off", listOf(Display.Light, Display.Large)) { Stand(rest.copy(isMicrophoneOff = true)) }
        looks("voice-other-field") { Stand(rest.copy(above = listOf(Above.NotSpoken(NotSpoken.Core(End.Refused(Refused.Voice(NotBegun.Records(id)))))))) }
        looks("voice-in-call") { Stand(rest.copy(above = listOf(Above.NotSpoken(NotSpoken.Phone(io.cortexkit.alfonso.voice.Why.Call))))) }
    }

    // ---- Quotes ----

    private val quoted = "> It’s level apart from one short ramp, and it stays dry at every tide.\n\nHow steep is that ramp?\n\n> I’d mention the lower loop as an option for clear weather.\n\nYes, please do."

    @Test
    fun quotes() {
        looks("quote", Display.all) { Stand(writing, text(quoted.substringBefore("\n\n> I’d"))) }
        looks("quotes", Display.all) { Stand(writing, text(quoted)) }
        looks("quote-short") { Stand(writing, text("> Yes\n\n")) }
        looks("quotes-beside-each-other") { Stand(writing, text("> One\n\n> Two\n\nBoth, @Juniper")) }
        looks("quote-right-to-left") { Stand(writing, text("> شكرا، هذا جيد\n\nنعم")) }
        looks("quote-in-a-room") { Stand(BarPage(toRoom, isWriting = true), text("> The lamp is broken.\n\nWhich one?")) }
    }

    /** @param at where the cursor stands first. Null for the end. */
    private fun writes(words: String, at: Int? = null, does: suspend androidx.compose.ui.test.AndroidComposeUiTest<androidx.activity.ComponentActivity>.(TextFieldState) -> Unit) {
        val text = text(words)
        if (at != null) text.edit { placeCursorBeforeCharAt(at) }
        screen({ Stand(writing, text) }) {
            onNode(hasSetTextAction()).performSemanticsAction(SemanticsActions.RequestFocus)
            waitForIdle()
            does(text)
        }
    }
    private suspend fun androidx.compose.ui.test.AndroidComposeUiTest<androidx.activity.ComponentActivity>.presses(key: Key) {
        onNode(hasSetTextAction()).performKeyInput { pressKey(key) }
        waitForIdle()
    }

    @Test
    fun `one deletion behind a card takes all of it, and undo brings it back`() = writes("Ah\n\n> one\n> two\n\nYes", at = 17) { text ->
        presses(Key.Backspace)
        assertEquals("Ah\n\nYes", text.text.toString())
        assertEquals(4, text.selection.end)
        text.undoState.undo()
        waitForIdle()
        assertEquals("Ah\n\n> one\n> two\n\nYes", text.text.toString())
    }

    @Test
    fun `the arrows jump over a card, and letters never get into it`() = writes("Ah\n\n> one\n\nYes", at = 11) { text ->
        presses(Key.DirectionLeft)
        assertEquals(2, text.selection.end)
        presses(Key.DirectionRight)
        assertEquals(11, text.selection.end)
        // A keyboard that puts something in at the card itself.
        text.edit { placeCursorBeforeCharAt(9) }
        onNode(hasSetTextAction()).performTextInput("x")
        waitForIdle()
        assertEquals("Ah\n\n> one\n\nx\n\nYes", text.text.toString())
        assertEquals(12, text.selection.end)
    }

    @Test
    fun `words before the first card leave it whole`() = writes("> one\n\nYes", at = 0) { text ->
        onNode(hasSetTextAction()).performTextInput("a")
        onNode(hasSetTextAction()).performTextInput("b")
        waitForIdle()
        assertEquals("ab\n\n> one\n\nYes", text.text.toString())
    }

    @Test
    fun `the cross in the middle of a text takes its card, and the cursor stays in its words`() = writes("Ah\n\n> one\n\nYes", at = 13) { text ->
        val card = onNodeWithContentDescription("Quote: “one”")
        card.performTouchInput { click(androidx.compose.ui.geometry.Offset(right - 20f, centerY)) }
        waitForIdle()
        assertEquals("Ah\n\nYes", text.text.toString())
        assertEquals("between Ye and s", 6, text.selection.end)
    }

    @Test
    fun `a tap on a card puts the cursor behind it, also when no line is there yet`() = writes("> one", at = 0) { text ->
        onNodeWithContentDescription("Quote: “one”").performTouchInput { click(androidx.compose.ui.geometry.Offset(60f, centerY)) }
        waitForIdle()
        assertEquals("> one\n\n", text.text.toString())
        assertEquals(7, text.selection.end)
    }

    @Test
    fun `a line that the person types with the sign is a card once they have left it`() = writes("") { text ->
        fun cards() = onAllNodes(androidx.compose.ui.test.hasContentDescription("Quote", substring = true)).fetchSemanticsNodes().size
        for (letter in "> one") onNode(hasSetTextAction()).performTextInput(letter.toString())
        waitForIdle()
        assertEquals("> one", text.text.toString())
        assertEquals(0, cards())
        onNode(hasSetTextAction()).performTextInput("\n")
        waitForIdle()
        assertEquals("> one\n", text.text.toString())
        assertEquals(1, cards())
    }

    @Test
    fun `what is copied has the words of the card`() = writes("Ah\n\n> one\n\nYes") { text ->
        text.edit { selection = androidx.compose.ui.text.TextRange(0, length) }
        waitForIdle()
        onNode(hasSetTextAction()).performSemanticsAction(SemanticsActions.CopyText)
        waitForIdle()
        val clipboard = org.robolectric.RuntimeEnvironment.getApplication().getSystemService(android.content.ClipboardManager::class.java)
        assertEquals("Ah\n\n> one\n\nYes", clipboard.primaryClip!!.getItemAt(0).text.toString())
    }

    /** Android's menu over it needs more of the clipboard than copying does. */
    @Test
    fun `a long press marks a word`() = writes("Hello there") { text ->
        onNode(hasSetTextAction()).performTouchInput { longClick(androidx.compose.ui.geometry.Offset(40f, centerY)) }
        waitForIdle()
        assertEquals("Hello", text.text.substring(text.selection.min, text.selection.max))
    }

    /** Gives the page a keyboard of this height, as Android says it. */
    private fun AndroidComposeUiTest<ComponentActivity>.keyboard(high: Int) {
        runOnUiThread {
            val content = activity!!.findViewById<ViewGroup>(android.R.id.content)
            val keyboard = WindowInsets.Type.ime()
            val insets = WindowInsets.Builder().setInsets(keyboard, Insets.of(0, 0, 0, high)).setVisible(keyboard, high > 0).build()
            content.setOnApplyWindowInsetsListener { _, _ -> insets }
            content.requestApplyInsets()
        }
        // Android's own turn first. The clock of the page stands still by itself, so that a test says how long the keyboard is away.
        waitForIdle()
        mainClock.advanceTimeBy(100)
    }

    /** Taps the field and gives [does] what was heard of the cursor, and how high the bar is without the keyboard. */
    private fun inField(does: AndroidComposeUiTest<ComponentActivity>.(heard: List<Boolean>, high: () -> Int) -> Unit) {
        var page by mutableStateOf(rest)
        var covered: Covered? = null
        val heard = ArrayList<Boolean>()
        val field = object : InTheField() {
            override fun writes(isWriting: Boolean) {
                heard += isWriting
                page = page.copy(isWriting = isWriting)
            }
        }
        screen({ Stand(page, field = field, seesCovered = { covered = it }) }) {
            mainClock.autoAdvance = false
            keyboard(0)
            does(heard) { covered!!.pixels }
        }
    }

    @Test
    fun `without the keyboard nobody writes any more, and the page stands where it stood`() = inField { heard, high ->
        val before = high()
        onNode(hasSetTextAction()).performTouchInput { click() }
        keyboard(900)
        assertEquals(listOf(false, true), heard)
        keyboard(0)
        assertEquals("the bar goes back at once", listOf(false, true, false), heard)
        assertEquals(before, high())
        onNode(hasSetTextAction()).assertIsFocused()
        mainClock.advanceTimeBy(1_500)
        onNode(hasSetTextAction()).assertIsNotFocused()
        onNode(hasSetTextAction()).performTouchInput { click() }
        keyboard(900)
        assertEquals("the next tap is like the first one", listOf(false, true, false, true), heard)
    }

    @Test
    fun `who changes the keyboard keeps the cursor, and so does a real keyboard`() = inField { heard, _ ->
        onNode(hasSetTextAction()).performTouchInput { click() }
        mainClock.advanceTimeBy(3_000)
        onNode(hasSetTextAction()).assertIsFocused()
        keyboard(900)
        keyboard(0)
        mainClock.advanceTimeBy(500)
        keyboard(700)
        mainClock.advanceTimeBy(3_000)
        onNode(hasSetTextAction()).assertIsFocused()
        assertEquals(true, heard.last())
    }

    @Test
    fun `the keyboard comes with a quote from elsewhere`() {
        var page by mutableStateOf(rest)
        val heard = ArrayList<Boolean>()
        screen({ Stand(page, field = object : InTheField() { override fun writes(isWriting: Boolean) { heard += isWriting } }) }) {
            assertEquals(false, heard.last())
            page = page.copy(asks = 1)
            waitForIdle()
            assertEquals(true, heard.last())
        }
    }

    // ---- What is pressed ----

    private fun taps(page: BarPage, name: String, expected: OnBar, words: String = "", isWords: Boolean = false) {
        val heard = ArrayList<OnBar>()
        screen({ Stand(page, text(words)) { heard += it } }) {
            (if (isWords) onNodeWithText(name) else onNodeWithContentDescription(name)).performTouchInput { click() }
            waitForIdle()
            assertEquals(name, listOf(expected), heard)
        }
    }

    @Test
    fun `each thing to press`() {
        val photo = file("one")
        taps(rest, "Send message", OnBar.Send, "Hello")
        taps(rest.copy(files = listOf(photo)), "Remove one.jpg", OnBar.TakesOut(photo))
        taps(rest.copy(files = listOf(photo)), "Send message", OnBar.Send)
        taps(rest.copy(files = listOf(photo)), "Photo, one.jpg", OnBar.Opens(photo))
        val said = Above.Said(Remark.NoApp)
        taps(rest.copy(above = listOf(said)), "Dismiss", OnBar.HasRead(said))
        val answers = Above.Answers(answered)
        taps(BarPage(toRoom, above = listOf(answers)), "Cancel", OnBar.HasRead(answers))
        taps(BarPage(toRoom, above = listOf(Above.Urgent(false, Addresses.Members))), "Urgent", OnBar.TurnsUrgent(true))
        taps(BarPage(toRoom, above = listOf(Above.Urgent(true, Addresses.Members))), "Urgent", OnBar.TurnsUrgent(false))
        taps(rest.copy(hasButton = false), "Juniper", OnBar.TapsFace)
        val records = rest.copy(strip = Strip.Recording(id, steady), held = Held(letGoCancels = false, hasButtons = true))
        taps(records, "Stop", OnBar.StopsSpeaking(id), isWords = true)
        taps(records, "Cancel", OnBar.CancelsSpeaking(id), isWords = true)
        taps(rest.copy(strip = Strip.Working(id)), "Cancel", OnBar.DiscardsRecording(id), isWords = true)
        taps(rest.copy(strip = Strip.Stopped(id, Stopped.AppEnded)), "Use it", OnBar.UsesRecording(id), isWords = true)
        taps(rest.copy(strip = Strip.Stopped(id, Stopped.AppEnded)), "Discard", OnBar.DiscardsRecording(id), isWords = true)
        taps(failed(Why.NothingSaid), "Try again", OnBar.UsesRecording(id), isWords = true)
        taps(failed(Why.SpendingLimit("card"), card = "card"), "Open approval", OnBar.OpensApproval("card"), isWords = true)
        taps(rest.copy(isMicrophoneOff = true), "Settings", OnBar.OpensSettings, isWords = true)
        taps(rest.copy(isMicrophoneOff = true), "OK", OnBar.LeavesMicrophoneOff, isWords = true)
    }

    @Test
    fun `nothing can be sent while a file is coming, and nothing of blanks`() {
        val heard = ArrayList<OnBar>()
        screen({ Stand(rest.copy(coming = listOf(1)), text("Hello")) { heard += it } }) {
            onNodeWithContentDescription("Send message").performTouchInput { click() }
            waitForIdle()
            assertEquals(emptyList<OnBar>(), heard)
        }
        screen({ Stand(rest, text("  \n ")) }) { onNodeWithContentDescription("Send message").assertDoesNotExist() }
    }

    @Test
    fun `words that are too many for the computer can't be sent, and TalkBack says why`() {
        val heard = ArrayList<OnBar>()
        screen({ Stand(rest.copy(tooManyBytes = 13_000), text("Hello")) { heard += it } }) {
            val send = onNodeWithContentDescription("Send message")
            send.performTouchInput { click() }
            waitForIdle()
            assertEquals(emptyList<OnBar>(), heard)
            assertEquals("Too long by 13 KB. Put the text into a file and attach it.", send.fetchSemanticsNode().config[SemanticsProperties.StateDescription])
        }
    }

    /** Where the Fonso's computer turns no speech into text, the creature is only the way to its panel. */
    @Test
    fun `without the button for speaking nothing can be held and nothing is offered`() {
        val touched = ArrayList<String>()
        val touches = object : Touches {
            override fun down(width: Int, height: Int, at: Long) = touched.plusAssign("down")
            override fun move(x: Float, y: Float, at: Long) = touched.plusAssign("move")
            override fun up(x: Float, y: Float, at: Long) = touched.plusAssign("up")
            override fun takenAway(at: Long) = touched.plusAssign("away")
        }
        for (can in listOf(true, false)) {
            touched.clear()
            screen({ Stand(rest.copy(hasButton = can), touches = touches) }) {
                val face = onNodeWithContentDescription("Juniper")
                face.performTouchInput { longClick() }
                waitForIdle()
                assertEquals("$can", can, touched.isNotEmpty())
                assertEquals("$can", can, face.fetchSemanticsNode().config.getOrNull(SemanticsActions.CustomActions).orEmpty().isNotEmpty())
            }
        }
    }

    @Test
    fun `stop needs the whole time, and letting go before does nothing`() {
        val heard = ArrayList<OnBar>()
        screen({ Stand(rest.copy(canBeStopped = true)) { heard += it } }) {
            val stop = onNodeWithContentDescription("Stop")
            stop.performTouchInput { down(center); advanceEventTime(1_000); up() }
            waitForIdle()
            assertEquals("let go too early", emptyList<OnBar>(), heard)
            stop.performTouchInput { down(center) }
            mainClock.advanceTimeBy(1_600)
            waitForIdle()
            assertEquals(listOf(OnBar.Stop), heard)
            stop.performTouchInput { up() }
            waitForIdle()
            assertEquals("once", 1, heard.size)
            stop.performSemanticsAction(SemanticsActions.OnClick)
            assertEquals("TalkBack", 2, heard.size)
        }
    }

    @Test
    fun `the button that is held gives its touches away and nothing else`() {
        val heard = ArrayList<String>()
        val touches = object : Touches {
            override fun down(width: Int, height: Int, at: Long) = heard.plusAssign("down $width")
            override fun move(x: Float, y: Float, at: Long) = heard.plusAssign("move")
            override fun up(x: Float, y: Float, at: Long) = heard.plusAssign("up")
            override fun takenAway(at: Long) = heard.plusAssign("away")
        }
        var page by mutableStateOf(rest)
        screen({ Stand(page, touches = touches) { heard += "$it" } }) {
            val button = onNodeWithContentDescription("Juniper")
            button.performTouchInput { down(center) }
            page = page.copy(strip = Strip.Recording(id, steady), held = Held(letGoCancels = false, hasButtons = false), hasButton = false)
            waitForIdle()
            button.performTouchInput { moveBy(androidx.compose.ui.geometry.Offset(0f, -300f)) }
            button.performTouchInput { up() }
            waitForIdle()
            assertEquals(listOf("down 132", "move", "up"), heard)
            heard.clear()
            button.performTouchInput { down(center) }
            button.performTouchInput { cancel() }
            waitForIdle()
            assertEquals(listOf("down 132", "away"), heard)
        }
    }

    // ---- The field ----

    @Test
    fun `one deletion behind a name takes all of it, and in the middle it takes one letter`() {
        val state = text("Ask @Moss")
        screen({ Stand(writing, state) }) {
            val field = onNode(hasSetTextAction())
            field.performTouchInput { click() }
            field.performKeyInput { pressKey(Key.MoveEnd); pressKey(Key.Backspace) }
            waitForIdle()
            assertEquals("Ask ", state.text.toString())
            field.performTextInput("@Moss")
            field.performKeyInput { pressKey(Key.DirectionLeft); pressKey(Key.Backspace) }
            waitForIdle()
            assertEquals("Ask @Mos", state.text.toString())
        }
    }

    @Test
    fun `the keys of a list and Return go to whoever asks for them`() {
        val heard = ArrayList<String>()
        var hasList = true
        val field = object : InTheField() {
            override fun returns() = true.also { heard += "returns" }
            override fun list(key: ListKey) = hasList.also { if (it) heard += "$key" }
        }
        val state = text("Hello")
        screen({ Stand(writing, state, field = field) }) {
            val node = onNode(hasSetTextAction())
            node.performTouchInput { click() }
            node.performKeyInput { pressKey(Key.DirectionUp); pressKey(Key.DirectionDown); pressKey(Key.Enter); pressKey(Key.Escape) }
            waitForIdle()
            assertEquals(listOf("Up", "Down", "Choose", "Close"), heard)
            hasList = false
            heard.clear()
            node.performKeyInput { pressKey(Key.Enter) }
            waitForIdle()
            assertEquals(listOf("returns"), heard)
            assertEquals("no new line", "Hello", state.text.toString())
            node.performKeyInput { pressKey(Key.Tab) }
            waitForIdle()
            assertEquals("no tab either", "Hello", state.text.toString())
        }
    }

    @Test
    fun `a letter in a long text looks for names a few times, and without an at never`() {
        var looks = 0
        val names = NamesOf { people }
        val state = text("word ".repeat(4_000))
        screen({ Stand(writing, state, names = { looks++; names.of(it) }) }) {
            onNode(hasSetTextAction()).performTextInput("a")
            draw()
            assertEquals(0, looks)
            onNode(hasSetTextAction()).performTextInput("@Moss ")
            draw()
            looks = 0
            onNode(hasSetTextAction()).performTextInput("b")
            draw()
            assertTrue("$looks times", looks in 1..4)
        }
        assertEquals(listOf(NameIn(0, 5, people[2].face)), names.of("@Moss"))
    }
}
