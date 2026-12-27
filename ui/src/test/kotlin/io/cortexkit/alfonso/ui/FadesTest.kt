@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** What is scrolled fades at its edges, also where the keyboard leaves it no room at all. */
class FadesTest : ScreenTest() {
    @Test
    fun `nothing is drawn where there is no room`() = screen({
        Box(Modifier.padding(top = 100.dp).fillMaxWidth().height(0.dp).fades({ 1_000 }) { true })
    }) {
        val drawn = runOnUiThread {
            val view = checkNotNull(activity).window.decorView
            Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }
        }
        val along = drawn.width / 2
        assertEquals("black pixels from above to below", 0, (0 until drawn.height).count { drawn.getPixel(along, it) == android.graphics.Color.BLACK })
    }
}
