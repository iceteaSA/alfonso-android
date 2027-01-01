@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.style.ResolvedTextDirection
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.fonsoName
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The app speaks English, whatever the phone does. So its pages begin at the left, and only the words of others go their own way. */
class DirectionTest : ScreenTest() {
    @Composable
    private fun Behind() = Page(say(R.string.room_members), {}, say(R.string.page_back), actions = { RoundButton(Sign.More, say(R.string.new_room_search), {}) }) {
        item("a value") { RowsCard { Row(say(R.string.room_reading), own("7.2 MB"), end = End.Arrow, onTap = {}) } }
        item("a name") { RowsCard { Row(own(NAME), say(R.string.room_reading), end = End.Tick(true), onTap = {}) } }
        item("a question") { AskCard(own(QUESTION), {}, age = own("5m")) }
        item("a field") { Field(say(R.string.member_add), "", {}, say(R.string.room_reading)) }
    }

    @Test
    fun `a page looks on a phone in Hebrew as on one in English`() = looksTheSameInHebrew("page") { Behind() }

    @Test
    fun `so does a sheet with two buttons`() = looksTheSameInHebrew("sheet") {
        Behind()
        Sheet({}, say(R.string.room_members), say(R.string.room_reading), foot = {
            MainButton(say(R.string.member_add), {})
            MainButton(say(R.string.cancel), {}, look = ButtonLook.Plain)
        }) { Card { Paragraph(say(R.string.room_reading)) } }
    }

    @Test
    fun `so does a menu`() = looksTheSameInHebrew("menu") {
        val at = rememberMenuPlace()
        Page(say(R.string.room_members), {}, say(R.string.page_back), actions = { RoundButton(Sign.More, say(R.string.new_room_search), {}, at = at) }) {}
        Menu(listOf(MenuItem(say(R.string.member_add), Sign.PersonPlus) {}, MenuItem(say(R.string.cancel), Sign.Close) {}), at, {})
    }

    @Test
    fun `so does what lies over another app`() = looksTheSameInHebrew("share") {
        AlfonsoOver(Moments({ now }, { steady }), LocalFaces.current, isOpen = true, onGone = {}) { Sheet({}, say(R.string.room_members), foot = { MainButton(say(R.string.cancel), {}) }) {} }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.laid(matcher: SemanticsMatcher): TextLayoutResult {
        val node = onNode(matcher and SemanticsMatcher.keyIsDefined(SemanticsActions.GetTextLayoutResult), useUnmergedTree = true).fetchSemanticsNode()
        val all = ArrayList<TextLayoutResult>()
        runOnUiThread { node.config[SemanticsActions.GetTextLayoutResult].action!!(all) }
        return all.single()
    }

    private fun assertBeginsAtRight(text: TextLayoutResult) {
        assertEquals(ResolvedTextDirection.Rtl, text.getParagraphDirection(0))
        assertTrue("it begins at ${text.getBoundingBox(0)} of ${text.size.width}", text.size.width - text.getBoundingBox(0).right < 2 * Display.PIXELS)
    }

    @Test
    fun `somebody's words from the right begin at the right on an English page`() = screen({
        Page(say(R.string.room_members), {}, say(R.string.page_back)) {
            item("name") { RowsCard { Row(own(NAME)) } }
            item("name in a sentence of its own") { Paragraph(say(fonsoName(OTHER_NAME))) }
            item("question") { AskCard(own(QUESTION), {}) }
            item("message") { Card { Paragraph(own(MESSAGE), Letters.Voice) } }
            item("field") { Field(say(R.string.member_add), TYPED, {}) }
            item("ours") { Paragraph(say(R.string.room_reading)) }
        }
    }) {
        for (words in listOf(NAME, OTHER_NAME, QUESTION, MESSAGE)) assertBeginsAtRight(laid(hasText(words)))
        assertBeginsAtRight(laid(hasSetTextAction()))
        // A short question and a short message have the whole width of their card, so that they stand at its right edge.
        for (words in listOf(QUESTION, MESSAGE)) assertTrue(laid(hasText(words)).size.width > 280 * Display.PIXELS)
        assertEquals(ResolvedTextDirection.Ltr, laid(hasText("Reading the room…")).getParagraphDirection(0))
    }

    @Test
    fun `a number behind a path from the right stays behind it`() {
        val words = dotted(listOf(exact("אב/גד"), own("20 lines")))
        screen({ Page(say(R.string.room_members), {}, say(R.string.page_back)) { item("path") { Paragraph(words) } } }) {
            assertEquals("אב/גד · 20 lines", text(words))
            val layout = laid(hasText(words.shown))
            fun left(letter: Char) = layout.getBoundingBox(words.shown.indexOf(letter)).left
            assertTrue(listOf('א', 'ג', '·', '2', '0', 'l').map(::left).zipWithNext().all { (one, next) -> one < next })
        }
    }

    @Test
    fun exactValuesKeepTheirPartsInOrderWithoutChangingWhatIsCopied() {
        val values = listOf("אב/גד", "אב\\גד", "אב@גד.הו:22", "--אב=גד", "א\u05B8ב/גד", "اب/جد")
        screen({
            Page(say(R.string.room_members), {}, say(R.string.page_back)) {
                for (value in values) item(value) { Paragraph(exact(value), Letters.Code) }
            }
        }, Display.Long) {
            for (value in values) {
                val words = exact(value)
                assertEquals(value, text(words))
                val layout = laid(hasText(words.shown))
                assertEquals(1, layout.lineCount)
                val first = words.shown.indexOf(value.first())
                val second = words.shown.indexOf(if ('ג' in value) 'ג' else 'ج')
                val letter = words.shown.indexOf(if ('א' in value) 'א' else 'ا')
                assertEquals(ResolvedTextDirection.Ltr, layout.getParagraphDirection(first))
                assertEquals(ResolvedTextDirection.Rtl, layout.getBidiRunDirection(letter))
                assertTrue(value, layout.getBoundingBox(letter).left < layout.getBoundingBox(second).left)
            }
        }
    }

    @Test
    fun `small words behind a name from the right keep their order`() = assertEquals("\u20685 min ago\u2069", own("5 min ago").behind(own(NAME)))

    @Test
    fun `how they look`() = looks("from-the-right", listOf(Display.Light)) { Behind() }

    private companion object {
        const val NAME = "נועה"
        const val OTHER_NAME = "איתי"
        const val QUESTION = "איזה שלט להזמין?"
        const val MESSAGE = "המרק מוכן."
        const val TYPED = "אחרי הצהריים"
    }
}
