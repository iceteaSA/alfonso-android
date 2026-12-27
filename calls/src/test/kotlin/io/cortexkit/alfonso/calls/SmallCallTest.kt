package io.cortexkit.alfonso.calls

import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.Why
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class SmallCallTest : ScreenTest() {
    private val did = ArrayList<OnCall>()
    private var taps = 0

    @Composable
    private fun Small(page: CallPage) = SmallCall(page, face, ComputerName("home-pc", null), { did += it }) { taps++ }

    /** All of its states below each other. Each keeps the room for the status bar, which on a phone only one of them has to do. */
    @Test
    fun small() = looks("small", Display.all) {
        Column {
            Small(connecting)
            Small(speaks)
            Small(speaks.copy(isMuted = true))
            Small(speaks.copy(isOnHold = true))
            Small(speaks.copy(isConnectingAgain = true))
            Small(over(Why.SoundFailed, wasRunning = true))
        }
    }

    @Test
    fun `it leads back, and ends the call`() = screen({ Small(speaks) }) {
        onNodeWithText("Juniper · 1:24").performTouchInput { click() }
        assertEquals(1, taps)
        onNodeWithContentDescription("End call").performTouchInput { click() }
        assertEquals(listOf<OnCall>(OnCall.HangUp), did)
    }

    @Test
    fun `one that is over is closed`() = screen({ Small(over(Why.SoundFailed, wasRunning = true)) }) {
        onNodeWithContentDescription("Close").performTouchInput { click() }
        assertEquals(listOf<OnCall>(OnCall.Close), did)
    }

    @Test
    fun `a call that sends no sound shows the microphone off even when not muted`() {
        val page = mutableStateOf(speaks)
        screen({ Small(page.value) }) {
            val view = checkNotNull(activity).window.decorView
            fun picture() = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }
            fun pictureOf(call: CallPage): Bitmap {
                runOnUiThread { page.value = call }
                waitForIdle()
                return runOnUiThread { picture() }
            }
            for ((why, silent) in listOf("on hold" to speaks.copy(isOnHold = true), "connecting again" to speaks.copy(isConnectingAgain = true))) {
                val isSame = pictureOf(silent.copy(isMuted = true)).sameAs(pictureOf(silent.copy(isMuted = false)))
                assertTrue("a call that is $why must not show an open microphone", isSame)
            }
        }
    }
}
