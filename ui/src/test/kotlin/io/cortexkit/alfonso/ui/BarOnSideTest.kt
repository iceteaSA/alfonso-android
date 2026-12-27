@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasSetTextAction
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import org.junit.Assert.assertTrue
import org.junit.Test

/** Writing on a phone that lies on its side, where the keyboard leaves little room. */
class BarOnSideTest : ScreenTest() {
    private val does = object : OnBarField {
        override fun writes(isWriting: Boolean) {}
        override fun returns() = false
        override fun list(key: ListKey) = false
    }

    @Test
    fun `the field keeps the height of a line above the keyboard`() {
        val display = Display.KeyboardOnSide
        val text = TextFieldState("Is the soup ready")
        screen({
            WithBar(bar = {
                Bar(isWriting = true, { FaceButton(FaceOf("juniper.png"), own("Juniper"), {}) }) {
                    BarBox { BarField(text, own("Message Juniper"), does, { emptyList() }, { Sentence(R.string.page_back, null, emptyList()) }, own("Remove")) }
                }
            }) {}
        }, display) {
            val field = onNode(hasSetTextAction()).fetchSemanticsNode().boundsInRoot
            assertTrue("only ${field.height / Display.PIXELS} dp are left for the words", field.height >= 40 * Display.PIXELS)
            assertTrue("the keyboard covers the words", field.bottom <= (display.height - display.keyboard) * Display.PIXELS)
        }
    }
}
