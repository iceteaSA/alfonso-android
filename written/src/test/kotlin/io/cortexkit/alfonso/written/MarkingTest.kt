package io.cortexkit.alfonso.written

import android.content.ClipboardManager
import android.view.MotionEvent
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.Named
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Written
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.PostCard
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

class MarkingTest : ScreenTest() {
    private fun laid(words: Written) = Laid.of(words, Room(984), Letters.of(RuntimeEnvironment.getApplication()))
    private fun marking(words: Written) = Marking().apply { follows(laid(words)) }

    // Which letters

    @Test
    fun `a long press marks a word, in every script`() {
        for ((text, letter, word) in listOf(
            Triple("The upper path.", 6, "upper"), Triple("The upper path.", 3, "The"), Triple("The upper path.", 14, "."), Triple("  dry", 0, "dry"),
            Triple("เส้นทางด้านบนแห้งตลอดเวลา", 2, "เส้น"), Triple("上の道はいつでも乾いていて", 2, "道"), Triple("المسار الأعلى جاف", 9, "الأعلى"),
        )) {
            val marking = marking(written(said(text)))
            assertTrue(text, marking.begin(Spot(1, 0, letter)))
            assertEquals(text, word, marking.words())
        }
        assertFalse(marking(written(said("   "))).begin(Spot(1, 0, 1)))
    }

    @Test
    fun `the finger takes whole words, and the handles letters, over all blocks`() {
        val marking = marking(written(said("The upper path is dry."), Block.List(null, listOf()), said("It has a ramp 👨‍👩‍👧 here.")))
        marking.begin(Spot(1, 0, 6))
        marking.reaches(Spot(3, 0, 10))
        assertEquals("upper path is dry.\n\nIt has a ramp", marking.words())
        marking.reaches(Spot(1, 0, 1))
        assertEquals("back over the first word", "The upper", marking.words())
        marking.moves(isEnd = true, Spot(3, 0, 4))
        assertEquals("The upper path is dry.\n\nIt h", marking.words())
        marking.moves(isEnd = true, Spot(3, 0, 17))
        assertTrue("never half of a family", marking.words().endsWith("ramp 👨‍👩‍👧"))
        marking.moves(isEnd = false, Spot(3, 0, 40))
        assertEquals("an end doesn't pass the other one", "The upper path is dry.\n\nIt has a ramp 👨‍👩‍👧", marking.words())
    }

    @Test
    fun `a name is only marked as a whole`() {
        val marking = marking(written(Block.Paragraph(styled("Ask @Juniper now", 4..11 to Style.Mention(Named.Fonso("a"))))))
        marking.begin(Spot(1, 0, 1))
        marking.moves(isEnd = true, Spot(1, 0, 7))
        assertEquals("Ask @Juniper", marking.words())
    }

    @Test
    fun `it stays when the text grows, and goes with its block`() {
        val words = written(said("The upper path"), said("is dry"))
        val laid = laid(words)
        val marking = Marking().apply { follows(laid) }
        marking.begin(Spot(2, 0, 4))
        val grown = laid.after(Written(listOf(words.blocks[0], Numbered(2, said("is dry at every tide"))), null))
        marking.follows(grown)
        assertEquals("dry", marking.words())
        marking.follows(grown.after(Written(listOf(words.blocks[0], Numbered(3, said("is dry"))), null)))
        assertNull(marking.from)
    }

    @Test
    fun `all of it is copied with every sign`() {
        for (name in listOf("192-table-and-badges", "inside-of-each-other", "194-diagram-and-card")) {
            val marking = marking(Replies[name].words)
            marking.all()
            assertEquals(Replies[name].plain, marking.words())
        }
    }

    // On the screen

    private fun copied() = RuntimeEnvironment.getApplication().getSystemService(ClipboardManager::class.java).primaryClip?.getItemAt(0)?.text.toString()

    private val first = "The upper path. It’s level apart from one short ramp, and it stays dry at every tide."

    @Test
    fun `marked words, as in the picture`() = looks("marked", before = {
        onNodeWithText(first).performTouchInput { longPressAndGo(Offset(150.dp.toPx(), 12.dp.toPx()), Offset(200.dp.toPx(), 35.dp.toPx())) }
    }) { OnPage(Replies["195-marked-words"].words) }

    /** On a card with a menu of its own, such as a post in a room, a long press means that menu, and TalkBack offers its lines instead of the marking. */
    @Test
    fun `a long press on a card with a menu opens it and marks nothing`() {
        val held = listOf(MenuItem(own("Answer it")) {})
        val words = written(said("Dry until five"))
        screen({ Column { PostCard(isOwn = false, held) { WrittenWords(words, opens = OpensWhat.WebOnly) {} } } }) {
            val post = onNodeWithText("Dry until five")
            assertEquals(listOf("Answer it"), post.fetchSemanticsNode().config[SemanticsActions.CustomActions].map { it.label })
            post.performTouchInput { longPressAndGo(Offset(15.dp.toPx(), 12.dp.toPx()), Offset(15.dp.toPx(), 12.dp.toPx())) }
            onNodeWithText("Answer it").assertExists()
            assertNull(MarkingOnScreen.now)
        }
    }

    private fun androidx.compose.ui.test.TouchInjectionScope.longPressAndGo(from: Offset, to: Offset) {
        down(from)
        advanceEventTime(viewConfiguration.longPressTimeoutMillis + 100)
        move()
        moveTo(to)
        up()
    }

    @Test
    fun `a long press marks, a handle goes on over the next blocks, and the bar copies`() {
        val quoted = ArrayList<String>()
        screen({ Column(Modifier.padding(16.dp)) { WrittenWords(Replies["195-marked-words"].words, opens = OpensWhat.WebOnly, bar = MarkBar({ quoted += it })) {} } }) {
            onNodeWithText(first).performTouchInput { longPressAndGo(Offset(50.dp.toPx(), 12.dp.toPx()), Offset(51.dp.toPx(), 12.dp.toPx())) }
            waitForIdle()
            val hands = checkNotNull(MarkingOnScreen.now)
            assertEquals("upper", hands.marking.words())
            val menu = checkNotNull(hands.menu)
            assertEquals(listOf("Copy", "Quote", "Share", "Select all"), List(menu.size()) { menu.getItem(it).title.toString() })
            val from = checkNotNull(hands.caretOf(isEnd = false))
            val to = checkNotNull(hands.caretOf(isEnd = true))
            assertTrue("both handles hang below the word", from.isSeen && to.isSeen && from.x < to.x && from.bottom == to.bottom)
            runOnUiThread {
                // The handle is held at its middle, a line below the words that it means.
                val handle = checkNotNull(hands.handle(isEnd = true))
                handle.holds(MotionEvent.ACTION_DOWN, to.x, to.bottom + 40f)
                handle.holds(MotionEvent.ACTION_MOVE, to.x + 60, to.bottom + 40f + 240)
                handle.holds(MotionEvent.ACTION_UP, to.x + 60, to.bottom + 40f + 240)
            }
            waitForIdle()
            assertTrue(hands.marking.words(), hands.marking.words().startsWith("upper path. It’s level") && hands.marking.words().contains("Length: 1.9"))
            val words = hands.marking.words()
            runOnUiThread { checkNotNull(hands.menu).performIdentifierAction(android.R.id.copy, 0) }
            assertEquals(words, copied())
            assertFalse(hands.marking.isThere)
            assertNull(MarkingOnScreen.now)
        }
    }

    @Test
    fun `what a page adds stands before everything else and behind it, and each hears the marked words`() {
        val heard = ArrayList<String>()
        fun own(name: Sentence) = MarkBar.Own(name) { _, _, words -> heard += "${name.resource} $words" }
        val front = Sentence(R.string.done, null, emptyList())
        val end = Sentence(R.string.report_open, null, emptyList())
        for ((title, wanted) in listOf("Done" to front, "Report…" to end)) {
            screen({ Column { WrittenWords(written(said("Dry until five")), opens = OpensWhat.WebOnly, bar = MarkBar({}, listOf(own(front)), listOf(own(end)))) {} } }) {
                onNodeWithText("Dry until five").performTouchInput { longPressAndGo(Offset(15.dp.toPx(), 12.dp.toPx()), Offset(15.dp.toPx(), 12.dp.toPx())) }
                val menu = checkNotNull(MarkingOnScreen.now?.menu)
                val titles = List(menu.size()) { menu.getItem(it).title.toString() }
                assertEquals(listOf("Done", "Copy", "Quote", "Share", "Select all", "Report…"), titles)
                heard.clear()
                runOnUiThread { menu.performIdentifierAction(menu.getItem(titles.indexOf(title)).itemId, 0) }
                assertEquals(listOf("${wanted.resource} Dry"), heard)
                assertNull("the marking ends", MarkingOnScreen.now)
            }
        }
    }

    @Test
    fun `a tap ends the marking and opens nothing, and all is marked from the bar`() {
        val heard = ArrayList<OnWords>()
        screen({ OnPage(Replies["192-table-and-badges"].words) { heard += it } }) {
            val words = onNodeWithText("The numbers come from the harbour survey. @Juniper has checked the tide times.")
            words.performTouchInput { longPressAndGo(Offset(15.dp.toPx(), 12.dp.toPx()), Offset(15.dp.toPx(), 12.dp.toPx())) }
            val hands = checkNotNull(MarkingOnScreen.now)
            runOnUiThread { checkNotNull(hands.menu).performIdentifierAction(android.R.id.selectAll, 0) }
            assertEquals(Replies["192-table-and-badges"].plain, hands.marking.words())
            assertNotNull("the bar stays", hands.menu)
            words.performTouchInput { click(Offset(260.dp.toPx(), 12.dp.toPx())) }
            waitForIdle()
            assertFalse(hands.marking.isThere)
            assertEquals(0, heard.size)
            words.performTouchInput { click(Offset(260.dp.toPx(), 12.dp.toPx())) }
            assertEquals(1, heard.size)
        }
    }

    @Test
    fun `TalkBack marks by an action`() {
        screen({ OnPage(Written(listOf(Numbered(1, Block.Paragraph(StyledText("Dry at every tide", emptyList())))), null)) }) {
            val action = onNodeWithText("Dry at every tide").fetchSemanticsNode().config[SemanticsActions.CustomActions].single { it.label == "Mark words" }
            runOnUiThread { assertTrue(action.action()) }
            assertEquals("Dry", MarkingOnScreen.now?.marking?.words())
        }
    }
}
