@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** A creature that is drawn large has a smaller picture of itself on the phone long before the large one. */
class LargerPictureTest : ScreenTest() {
    private fun picture(size: Int, color: Int) = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888).apply { eraseColor(color) }.asImageBitmap()

    private class Two(val small: State<ImageBitmap?>, val large: State<ImageBitmap?>) : Faces {
        override fun picture(file: String) = if (file == "large") large else small
        override fun drawing(resource: Int): State<ImageBitmap?> = error("nobody asks for it")
        override fun mark(provider: String): State<MarkOfProvider> = error("nobody asks for it")
        override fun icons(): State<Icons?> = error("nobody asks for it")
    }

    /** The colors at a corner of the place and in its middle. */
    private fun AndroidComposeUiTest<ComponentActivity>.seen(): List<Int> = runOnUiThread {
        val view = activity!!.window.decorView
        val all = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
        view.draw(Canvas(all))
        val side = (100 * view.resources.displayMetrics.density).toInt()
        listOf(all.getPixel(2, 2), all.getPixel(side / 2, side / 2), all.getPixel(side - 3, side - 3))
    }

    @Test
    fun `the smaller picture fills the place until the large one is there, and the large one takes exactly its place`() {
        val large = mutableStateOf<ImageBitmap?>(null)
        val faces = Two(mutableStateOf(picture(9, Color.RED)), large)
        screen({
            AlfonsoLook(moments(), faces) { FaceIn(FaceOf("large"), Modifier.size(100.dp), "juniper", meanwhile = FaceOf("small")) }
        }) {
            assertEquals(List(3) { Color.RED }, seen())
            large.value = picture(25, Color.BLUE)
            waitForIdle()
            assertEquals(List(3) { Color.BLUE }, seen())
        }
    }

    /** Also when it never comes, because its file can't be read. */
    @Test
    fun `a creature that isn't there yet has a quiet circle in its place`() {
        val picture = mutableStateOf<ImageBitmap?>(null)
        var quiet = 0
        screen({
            AlfonsoLook(moments(), Two(picture, picture)) {
                quiet = colors.chosen.toArgb()
                FaceIn(FaceOf("small"), Modifier.size(100.dp), "juniper")
            }
        }) {
            assertEquals("in the middle", quiet, seen()[1])
            picture.value = picture(9, Color.RED)
            waitForIdle()
            assertEquals(List(3) { Color.RED }, seen())
        }
    }

    private fun moments() = Moments({ now }, { steady })
}
