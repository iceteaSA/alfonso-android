package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnSearch
import io.cortexkit.alfonso.bridge.SearchGapWords
import io.cortexkit.alfonso.bridge.causes.Quoted
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.AllOf
import io.cortexkit.alfonso.bridge.chat.Call
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.Edge
import io.cortexkit.alfonso.bridge.chat.Facts
import io.cortexkit.alfonso.bridge.chat.Finding
import io.cortexkit.alfonso.bridge.chat.Hit
import io.cortexkit.alfonso.bridge.chat.Level
import io.cortexkit.alfonso.bridge.chat.Note
import io.cortexkit.alfonso.bridge.chat.Opens
import io.cortexkit.alfonso.bridge.chat.Place
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Shows
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.Speaker
import io.cortexkit.alfonso.bridge.chat.Stretch
import io.cortexkit.alfonso.bridge.chat.Tone
import io.cortexkit.alfonso.bridge.chat.Whose
import io.cortexkit.alfonso.bridge.chat.Why
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.display.Below
import io.cortexkit.alfonso.bridge.display.Form
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import kotlin.coroutines.EmptyCoroutineContext
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** How the chat looks. */
@OptIn(ExperimentalTestApi::class)
class ChatTest : ScreenTest() {
    @Before
    fun beginsAnew() = LastChat.forget()

    @After
    fun countsNothing() {
        Counts.now = null
    }

    private fun looks(name: String, rows: List<Row>, facts: Facts = io.cortexkit.alfonso.chat.facts, on: List<Display> = listOf(Display.Light), typed: String = "") =
        looks(name, on) { Chat(Shown(rows, facts), typed = typed) }

    @Test
    fun `a conversation`() = looks("04-conversation", conversation, on = Display.all)

    @Test
    fun `the same, while it works`() = looks("05-works", conversation.dropLast(1) + now("Editing handout.md"), facts.copy(works = true))

    @Test
    fun `words come in, over the full width`() = looks(
        "07-words", listOf(put, said("m5", "The upper path stays dry at every tide, so I’d make it the main route", bubble = false, flow = growing(59)), now()), facts.copy(works = true),
        on = listOf(Display.Light, Display.Dark),
    )

    @Test
    fun `Arabic beside English`() = looks(
        "04-arabic",
        listOf(
            me("a1", "ما هو أفضل طريق لعربة أطفال؟"), said("a2", written(paragraph("**الطريق العلوي** هو الأفضل. طوله 1.9 km ويبقى جافًا دائمًا."), bullets("المنحدر عند lookout: 8 m", "المدة: 35 minutes"))),
            me("a3", "Can you say that in English, too?"), said("a4", "The upper path (الطريق العلوي) is the best one.", bubble = false),
        ),
        on = listOf(Display.Light, Display.Small),
    )

    @Test
    fun `writing`() = looks("08-writing", conversation.takeLast(2), on = listOf(Display.Keyboard), typed = "And the stop at the café?")

    @Test
    fun `nothing is known yet`() = looks("04-reading", emptyList(), facts.copy(shows = Shows.Nothing, above = Edge.Unknown, below = Edge.Unknown))

    @Test
    fun `there is no message`() = looks("04-empty", emptyList(), facts.copy(shows = Shows.NoMessages))

    @Test
    fun `nobody may read it`() = looks("04-closed", emptyList(), facts.copy(shows = Shows.Closed(Why.Private)))

    @Test
    fun `the empty chat says why it cannot be read`() {
        val reason = Sentence(Language.English, listOf(Piece.Words("This chat doesn’t allow the app to read its messages.")))
        val cause = Trouble(reason, null, null, null, null, null, null, emptyList(), null, false, null, null, null)
        looks("chat-read-cause", emptyList(), facts.copy(shows = Shows.Closed(Why.Private), trouble = cause))
    }

    @Test
    fun `nothing new comes`() = looks("04-trouble", conversation, facts.copy(shows = Shows.Trouble(Why.Unreachable)))

    @Test
    fun `the computer doesn't know this phone any more`() = looks("chat-refuses-phone", conversation, facts.copy(shows = Shows.Closed(Why.RefusesPhone)))

    @Test
    fun `the program of the chat is off`() = looks("04-program-off", conversation, facts.copy(shows = Shows.Trouble(Why.ProgramIsOff("Model Runner"))))

    @Test
    fun `a kept transcript stays readable when a backup doesn't hold the chat`() =
        looks("chat-not-backed-up", conversation, facts.copy(shows = Shows.Closed(Why.NotBackedUp)), on = Display.all + Display.LargeDark)

    @Test
    fun `the restoration notice uses the computer's words`() =
        looks("chat-restoring", conversation, facts.copy(shows = Shows.Trouble(Why.Restoring("This chat is being brought back from the backup."))), on = Display.all + Display.LargeDark)

    private val work = Whose.Work("Check the harbour trail")

    @Composable
    private fun Transcript(rows: List<Row>, shows: Shows = Shows.Chat, goes: (ToChat) -> Unit = {}, onBack: () -> Unit = {}) =
        CompositionLocalProvider(LocalMeasuring provides EmptyCoroutineContext) {
            TranscriptScreen(Shown(rows, facts.copy(whose = work, shows = shows)), work.title, around.copy(computer = studioName.copy(name = "Studio")), SamplePictures, {}, goes, onBack)
        }

    @Test
    fun `a work transcript shares the chat rows but has no message controls`() {
        val call = Call(Sign.Terminal, "Check the map", "", false, false, CallState.Over, false, false, false, null, "1 s", 0, Form(Below.Nothing), null, "c1")
        val rows = listOf(done, row("c1", Says.Call(call)))
        looks("work-transcript", Display.all + Display.LargeDark) { Transcript(rows) }
        val heard = mutableListOf<ToChat>()
        var wentBack = false
        screen({ Transcript(rows, goes = { heard += it }, onBack = { wentBack = true }) }) {
            onNodeWithText(work.title).assertExists()
            onNodeWithText("Studio").assertExists()
            for (missing in listOf("Message Juniper", "Stop", "Search", "More for Juniper")) {
                onNodeWithText(missing).assertDoesNotExist()
                onNodeWithContentDescription(missing).assertDoesNotExist()
            }
            onNodeWithContentDescription("Chat detail").assertExists()
            onNodeWithText("Check the map").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf(ToChat.Step("c1")), heard)
            assertEquals(true, wentBack)
        }
    }

    @Test
    fun `a transcript on an unpaired computer does not show old rows`() {
        val closed = Shows.Closed(Why.NotPaired)
        looks("work-transcript-not-paired", Display.all + Display.LargeDark) { Transcript(listOf(done), closed) }
        screen({ Transcript(listOf(done), closed) }) {
            onNodeWithText("This transcript can’t be opened from this phone.").assertExists()
            onNodeWithText("Done. The first page", substring = true).assertDoesNotExist()
        }
    }

    @Test
    fun `show all in a transcript opens the whole block`() {
        val heard = mutableListOf<ToChat>()
        val code = said("c1", written(Block.Code("text", styled("west: ready"), of = 28)), bubble = false)
        screen({ Transcript(listOf(code), goes = { heard += it }) }) {
            val label = "Show all 28 lines"
            val whole = onNode(SemanticsMatcher(label) { node -> node.config.getOrNull(SemanticsActions.CustomActions)?.any { it.label == label } == true })
            val action = whole.fetchSemanticsNode().config[SemanticsActions.CustomActions].single { it.label == label }
            runOnUiThread { action.action() }
            assertEquals(listOf(ToChat.Whole("c1", AllOf.Block(1, emptyList()))), heard)
        }
    }

    /** Work that goes on over midnight is parted, and a line of the app without a moment belongs to the day above it. */
    @Test
    fun `each day has its line`() {
        fun at(time: String) = java.time.Instant.parse("2026-12-${time}:00Z").toEpochMilli()
        fun call(key: String, title: String, above: Above) =
            row(key, Says.Call(Call(Sign.Terminal, title, "", code = false, cutMiddle = false, CallState.Over, failed = false, unanswered = false, dropped = false, null, "1.2 s", 0, Form(Below.Nothing), null, key)), above, "s1")
        looks(
            "04-days",
            listOf(
                me("d1", "Which of the two paths has fewer steps?", "17:18") at at("21T17:18"), said("d2", "The upper one has none at all.") at at("21T17:19"),
                row("n1", Says.Note(Note(null, "The chat was shortened here.", Tone.Quiet, null, null, ""))), me("d3", "Then the upper path it is. Can you check the times once more?", "23:57") at at("22T23:57"),
                row("s1", Says.Stretch(Stretch(listOf("Ran 2 commands"), 0, "6m", null, null, open = true))) at at("22T23:58"),
                call("c1", "Read the tide table", Above.UnderLine) at at("22T23:58"), call("c2", "Check the times", Above.SameBlock) at at("23T00:03"),
                said("d4", "Both times are right.") at at("23T00:04"),
            ),
            on = Display.all,
        )
    }

    // ---- The levels, the search, and where it leads ----

    @Test
    fun `how much the chat shows`() {
        val heard = ArrayList<OnChatPage>()
        looks("04-levels", listOf(Display.Light, Display.Dark, Display.Small, Display.Large), before = {
            onNodeWithContentDescription("Chat detail").performTouchInput { click() }
        }) { Chat(Shown(conversation)) }
        screen({ Chat(Shown(conversation), does = { heard += it }) }) {
            assertEquals("a chat that opens chooses nothing", emptyList<OnChatPage>(), heard.filter { it is OnChatPage.Chat && it.what is OnChat.Shows })
            onNodeWithContentDescription("Chat detail").performTouchInput { click() }
            waitForIdle()
            heard.clear()
            onNodeWithText("Activity").performTouchInput { click() }
            // The one that is shown already can be chosen, too. The core keeps it then, whatever the Fonso's own setting becomes.
            onNodeWithText("Conversation").performTouchInput { click() }
            waitForIdle()
        }
        assertEquals(listOf(Level.Activity, Level.Conversation).map { OnChatPage.Chat(OnChat.Shows(it)) }, heard.toList())
    }

    private val minute = 60_000L
    private val hits = listOf(
        Hit("h1", Speaker.Fonso, now - 22 * minute, "The lookout has a ramp of 8 m with a rail, so a pram gets up there.", listOf(18L to 22L), isCut = false),
        Hit("h2", Speaker.You, now - 1246 * minute, "Is the ramp steep? My mother comes with her walker.", listOf(7L to 11L), isCut = false),
        Hit("h3", Speaker.Fonso, now - 1245 * minute, "4 %. That’s flatter than the ramp at the station.", listOf(29L to 33L), isCut = false),
    )

    private fun search(name: String, page: SearchShown?, text: String = "ramp", on: List<Display> = listOf(Display.Light)) = looks(name, on) { SearchScreen(page, "Juniper", studioName, text, {}, {}, {}) }

    @Test
    fun `what was found`() = search("53-search", SearchShown(Finding.Found, hits, hasMore = true), on = listOf(Display.Keyboard, Display.Dark, Display.Large, Display.Small))

    @Test
    fun `each state of the search`() {
        search("53-begins", SearchShown(Finding.Nothing, emptyList(), hasMore = false), "")
        search("53-looks", SearchShown(Finding.Looking, emptyList(), hasMore = false))
        search("53-more", SearchShown(Finding.Looking, hits, hasMore = true))
        search("53-none", SearchShown(Finding.Found, emptyList(), hasMore = false), "lighthouse")
        search("53-failed", SearchShown(Finding.Failed, emptyList(), hasMore = false))
        search("53-failed-later", SearchShown(Finding.Failed, hits, hasMore = true))
        search("53-not-there", SearchShown(Finding.NotAvailable, emptyList(), hasMore = false))
    }

    private val gapMessage = "Some older messages in this chat can't be searched because their saved copy can't be read."
    private val searchGap = SearchGapWords.Quoted(Quoted(gapMessage, null))

    @Test
    fun `search pictures with a gap`() {
        search("53-gap-hits", SearchShown(Finding.Found, hits.take(1), hasMore = false, gap = searchGap), on = Display.all)
        search("53-gap-empty", SearchShown(Finding.Found, emptyList(), hasMore = false, gap = searchGap), "lighthouse", on = Display.all)
    }

    @Test
    fun `search reads one gap after the paging control and then after the final hit`() {
        val page = mutableStateOf(SearchShown(Finding.Found, hits.take(1), hasMore = true, gap = searchGap))
        screen({ SearchScreen(page.value, "Juniper", studioName, "ramp", {}, {}, {}) }) {
            fun gapTop(): Float {
                onAllNodesWithText(gapMessage, substring = true).assertCountEquals(1)
                return onNodeWithText(gapMessage, substring = true).fetchSemanticsNode().boundsInRoot.top
            }
            fun bottom(text: String) = onNodeWithText(text, substring = true).fetchSemanticsNode().boundsInRoot.bottom
            assertTrue(gapTop() >= bottom("More results"))
            runOnIdle { page.value = page.value.copy(state = Finding.Looking) }
            assertTrue(gapTop() >= bottom("The lookout has a ramp"))
            runOnIdle { page.value = page.value.copy(state = Finding.Found, hits = hits, hasMore = false) }
            assertTrue(gapTop() >= bottom("4 %. That’s flatter"))
            onNodeWithText("More results").assertDoesNotExist()
            onNodeWithText("Try again").assertDoesNotExist()
        }
    }

    @Test
    fun `search shows the retry state instead of the gap when the computer is unreachable`() {
        val heard = ArrayList<OnSearch>()
        screen({ SearchScreen(SearchShown(Finding.Failed, hits, hasMore = true, gap = searchGap), "Juniper", studioName, "ramp", { heard += it }, {}, {}) }) {
            onNodeWithText(gapMessage, substring = true).assertDoesNotExist()
            onNodeWithText("can’t be reached right now, so older messages aren’t searched.", substring = true).assertExists()
            onNodeWithText("Try again").performTouchInput { click() }
        }
        assertEquals(listOf<OnSearch>(OnSearch.Again), heard)
    }

    @Test
    fun `search without hits or a usable cause still says it was incomplete`() {
        val page = SearchShown(Finding.Found, emptyList(), hasMore = false, gap = SearchGapWords.Unexplained)
        screen({ SearchScreen(page, "Juniper", studioName, "lighthouse", {}, {}, {}) }) {
            onNodeWithText("Some older messages in this chat weren’t searched.").assertExists()
            onNodeWithText("No results").assertDoesNotExist()
            onNodeWithText("Try again").assertDoesNotExist()
        }
    }

    @Test
    fun `a tap in the search`() {
        val heard = ArrayList<Any>()
        screen({ SearchScreen(SearchShown(Finding.Found, hits, hasMore = true), "Juniper", studioName, "ramp", { heard += it }, { heard += it.message }, { heard += "back" }) }) {
            onNodeWithText("Is the ramp steep", substring = true).performTouchInput { click() }
            onNodeWithText("More results").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            waitForIdle()
        }
        assertEquals(listOf("h2", OnSearch.More, "back"), heard.toList())
        heard.clear()
        screen({ SearchScreen(SearchShown(Finding.Failed, emptyList(), hasMore = false), "Juniper", studioName, "ramp", { heard += it }, {}, {}) }) { onNodeWithText("Try again").performTouchInput { click() } }
        assertEquals(listOf<Any>(OnSearch.Again), heard.toList())
    }

    private val yesterday = listOf(
        me("y1", "Which of the two paths has fewer steps?", "17:18"), said("y2", "The upper one has none at all."), me("y3", "Is the ramp steep? My mother comes with her walker.", "17:20"),
        said("y4", "4 %. That’s flatter than the ramp at the station, and there’s a rail on the side of the water."), me("y5", "Then the upper path it is.", "17:22"),
    )

    @Test
    fun `where it was said`() {
        val page = Shown(yesterday, facts.copy(below = Edge.More), opens = Opens(Place.Row("y3", 0), hasNewsBelow = false))
        for (display in listOf(Display.Light, Display.Dark)) {
            LastChat.forget()
            // Its color goes after a moment, so the picture is taken in that moment.
            looks("54-found", listOf(display)) { AtFound(page) }
        }
    }

    @Test
    fun `the ways out of a message that was found`() {
        val heard = ArrayList<Any>()
        screen({ AtFound(Shown(yesterday, facts.copy(below = Edge.More))) { heard += it } }) {
            onNodeWithText("Back to newest messages").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            waitForIdle()
        }
        assertEquals(listOf<Any>("newest", "back"), heard.toList())
    }

    @Composable
    private fun AtFound(page: ChatShown, hears: (String) -> Unit = {}) = CompositionLocalProvider(LocalMeasuring provides EmptyCoroutineContext) {
        ChatAtMessage(page, around.copy(looksFor = "y3"), offered, SamplePictures, {}, {}, { hears("back") }, { hears("newest") })
    }
}
