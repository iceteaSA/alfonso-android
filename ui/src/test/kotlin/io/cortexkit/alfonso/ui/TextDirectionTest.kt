@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.style.ResolvedTextDirection
import androidx.compose.ui.unit.LayoutDirection
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** The words of the app are English on every phone, and a Fonso writes in any language. */
class TextDirectionTest : ScreenTest() {
    private fun directionOf(text: String, page: LayoutDirection): ResolvedTextDirection {
        val laid = ArrayList<TextLayoutResult>()
        screen({ CompositionLocalProvider(LocalLayoutDirection provides page) { Paragraph(own(text), Letters.Body, Tone.Ink) } }) {
            val reads = onNodeWithText(text).fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult].action!!
            runOnUiThread { reads(laid) }
        }
        return laid.single().getParagraphDirection(0)
    }

    @Test
    fun `English reads from left to right on a page from right to left`() {
        assertEquals(ResolvedTextDirection.Ltr, directionOf("6.3 MB", LayoutDirection.Rtl))
        assertEquals(ResolvedTextDirection.Ltr, directionOf("The soups are sorted.", LayoutDirection.Rtl))
    }

    @Test
    fun `Hebrew reads from right to left on a page from left to right`() =
        assertEquals(ResolvedTextDirection.Rtl, directionOf("\u05e9\u05dc\u05d5\u05dd.", LayoutDirection.Ltr))
}
