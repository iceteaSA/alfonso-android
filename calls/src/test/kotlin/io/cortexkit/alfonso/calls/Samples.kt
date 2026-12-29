package io.cortexkit.alfonso.calls

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.call.Said
import io.cortexkit.alfonso.bridge.call.Side
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.bridge.call.Why
import io.cortexkit.alfonso.ui.FaceOf

// Values that the tests have written down, with the invented words of the approved pictures.

/** The steady clock in every picture. */
internal const val STEADY = 86_400_000L
internal val juniper = FonsoId("juniper")
internal val face = FaceOf("juniper.png", 0xff4f9c8a.toInt())

internal fun running(minutes: Int, seconds: Int) = State.Running(STEADY - (minutes * 60 + seconds) * 1_000L)

internal val connecting = CallPage(
    CallNumber(1, 2), juniper, "Juniper", ComputerKey("home-pc"), card = null, trouble = null, State.Connecting, Face(null, null), isMuted = false, isOnHold = false, CameraPage.Off(null), said = null, doing = null,
    isConnectingAgain = false, closesByItself = false, canTryAgain = false,
)
internal val speaks = connecting.copy(
    state = running(1, 24),
    said = Said(Side.Fonso, "The upper path takes about thirty-five minutes with a pram. There are two benches, one at the ramp and one at the lookout."),
)
internal val asks = connecting.copy(state = running(2, 7), said = Said(Side.Person, "Can you check whether the ramp is open on Sundays?"))

internal fun over(why: Why, wasRunning: Boolean = false, canTryAgain: Boolean = true, closesByItself: Boolean = false) =
    connecting.copy(state = State.Over(why, wasRunning), canTryAgain = canTryAgain, closesByItself = closesByItself)

internal val ear = SoundWay("1", SoundWay.Kind.Earpiece, "Earpiece")
internal val loud = SoundWay("2", SoundWay.Kind.Speaker, "Speaker")
internal val buds = SoundWay("3", SoundWay.Kind.Bluetooth, "Mila’s earbuds")
internal val atEar = SoundWays(listOf(ear, loud), ear)
internal val aloud = SoundWays(listOf(ear, loud), loud)
internal val inBuds = SoundWays(listOf(ear, loud, buds), buds)
internal val around = AroundCall(face, ComputerName("home-pc", null), atEar)

/** In place of what the camera sees: the fork of the approved picture, in a few shapes. */
@Composable
internal fun Scene() = Canvas(Modifier.fillMaxSize()) {
    drawRect(Color(0xffc9d6d8))
    drawRect(Color(0xff8fa79a), Offset(0f, size.height * 0.5f), Size(size.width, size.height * 0.5f))
    drawRect(Color(0xff7a8c6c), Offset(0f, size.height * 0.72f), Size(size.width, size.height * 0.28f))
    drawRect(Color(0xff6b5a48), Offset(size.width * 0.67f, size.height * 0.45f), Size(size.width * 0.02f, size.height * 0.2f))
    drawRect(Color(0xff8a7560), Offset(size.width * 0.61f, size.height * 0.41f), Size(size.width * 0.13f, size.height * 0.07f))
}
