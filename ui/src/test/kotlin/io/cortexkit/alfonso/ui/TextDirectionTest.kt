@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertTrue
import org.junit.Test

/** The words of the app are English on every phone, and a Fonso writes in any language. */
class TextDirectionTest : ScreenTest() {
    /** The pixels of a text as they're drawn. What the semantics say of its layout can be another one. */
    private fun drawn(text: String, page: LayoutDirection): IntArray {
        var pixels = IntArray(0)
        screen({ CompositionLocalProvider(LocalLayoutDirection provides page) { Box(Modifier.padding(40.dp)) { Paragraph(own(text), Letters.Body, Tone.Ink) } } }) {
            val place = onNodeWithText(text).fetchSemanticsNode().boundsInRoot
            val all = runOnUiThread {
                val view = checkNotNull(activity).window.decorView
                Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }
            }
            val width = place.width.toInt()
            val height = place.height.toInt()
            pixels = IntArray(width * height).also { all.getPixels(it, 0, width, place.left.toInt(), place.top.toInt(), width, height) }
        }
        assertTrue("nothing is drawn of $text", pixels.distinct().size > 1)
        return pixels
    }

    private fun looksTheSame(text: String) =
        assertTrue("the page turns $text around", drawn(text, LayoutDirection.Ltr).contentEquals(drawn(text, LayoutDirection.Rtl)))

    @Test
    fun `English reads the same on a page from right to left`() {
        looksTheSame("6.3 MB")
        looksTheSame("The soups are sorted.")
    }

    @Test
    fun `Hebrew reads the same on a page from left to right`() = looksTheSame("\u05e9\u05dc\u05d5\u05dd.")
}
