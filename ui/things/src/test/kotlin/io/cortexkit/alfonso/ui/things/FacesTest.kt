package io.cortexkit.alfonso.ui.things

import android.os.Looper
import androidx.compose.ui.graphics.asAndroidBitmap
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

class FacesTest : ScreenTest() {
    @get:Rule
    val folder = TemporaryFolder()

    private val gone = ArrayList<String>()
    private val faces by lazy { facesOf(RuntimeEnvironment.getApplication().resources, folder::getRoot, Runnable::run, gone::add) }

    /** The picture after it was read. */
    private fun seen(file: String) = faces.picture(file).also { shadowOf(Looper.getMainLooper()).idle() }.value

    /**
     * The bytes are those of `rust/phone-core/src/pictures/folder.rs`: a mark, the length of an edge, and red, green, blue and alpha.
     *
     * It's green, because the graphics of these tests have red and blue the other way round in memory. A phone has them as the core writes them.
     */
    @Test
    fun `a face is there in the form in which the core writes it`() {
        val green = byteArrayOf(0, -1, 0, -1)
        folder.newFile("juniper").writeBytes("FACE".toByteArray() + byteArrayOf(2, 0, 0, 0) + green + green + green + green)
        val picture = seen("juniper")!!.asAndroidBitmap()
        assertEquals(listOf(2, 2, 0xFF00FF00.toInt()), listOf(picture.width, picture.height, picture.getPixel(1, 1)))
        assertEquals(emptyList<String>(), gone)
    }

    @Test
    fun `the core hears of a face that can't be read`() {
        folder.newFile("torn").writeBytes("FACE".toByteArray())
        assertNull(seen("torn"))
        assertNull(seen("missing"))
        assertEquals(listOf("torn", "missing"), gone)
    }

    @Test
    fun `a face that was seen doesn't stay when the phone leaves its account`() {
        folder.newFile("juniper").writeBytes("FACE".toByteArray() + byteArrayOf(1, 0, 0, 0) + byteArrayOf(0, -1, 0, -1))
        val before = faces.picture("juniper")
        assertNotNull(seen("juniper"))
        faces.forget()
        assertNotSame(before, faces.picture("juniper"))
    }
}
