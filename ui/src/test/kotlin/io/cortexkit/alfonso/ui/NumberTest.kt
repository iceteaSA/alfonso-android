package io.cortexkit.alfonso.ui

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.text.TextLayoutResult
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertFalse
import org.junit.Test

class NumberTest : ScreenTest() {
    /** The number at the bell. Its ground has to grow with it, or its lower edge is cut. */
    @Test
    fun `the number at a sign has room for the largest letters`() = screen({ Number(12) }, Display.Large) {
        val found = mutableListOf<TextLayoutResult>()
        onNodeWithText("12").fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult].action!!(found)
        assertFalse("the number is higher than its ground", found.single().didOverflowHeight)
    }
}
