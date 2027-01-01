package io.cortexkit.alfonso

import android.os.SystemClock
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.call.Doing
import io.cortexkit.alfonso.bridge.call.Lens
import io.cortexkit.alfonso.bridge.call.Said
import io.cortexkit.alfonso.bridge.call.Side
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.bridge.call.Why
import io.cortexkit.alfonso.bridge.chat.Conversation
import io.cortexkit.alfonso.bridge.chat.PassedOn
import io.cortexkit.alfonso.bridge.chat.SpokenLine
import io.cortexkit.alfonso.calls.SoundWay
import io.cortexkit.alfonso.calls.SoundWays
import io.cortexkit.alfonso.calls.AroundCall
import io.cortexkit.alfonso.calls.CallScreen
import io.cortexkit.alfonso.calls.ConversationScreen
import io.cortexkit.alfonso.calls.ToCall
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Named
import io.cortexkit.alfonso.words.fonsoName

/** The pages of a call with made-up values, because the demo has nobody who can be called. The buttons change the page as a core would. */
@Composable
internal fun MadeUpCall(isOver: Boolean, isFinished: Boolean, onClose: () -> Unit) {
    val face = FaceOf(null, 0xff4f9c8a.toInt())
    if (isFinished) return ConversationScreen(talk, Named.Fonso(fonsoName("Juniper"), face)) { onClose() }
    val ear = SoundWay("1", SoundWay.Kind.Earpiece, "Earpiece")
    val loud = SoundWay("2", SoundWay.Kind.Speaker, "Speaker")
    var sound by remember { mutableStateOf(ear) }
    var page by remember {
        val state = if (isOver) State.Over(Why.SpendLimit(card = "el_1"), wasRunning = false) else State.Running(SystemClock.elapsedRealtime())
        val said = Said(Side.Fonso, "I see the sign at the fork. The upper path is the one to the right.")
        val camera = CameraPage.On(Lens.Back)
        mutableStateOf(CallPage(CallNumber(1, 2), FonsoId("juniper"), "Juniper", null, card = null, trouble = null, state, Face(null, null), false, false, camera, said, Doing.LookingUp, false, false, isOver))
    }
    CallScreen(
        page, AroundCall(face, ComputerName("home-pc", null), SoundWays(listOf(ear, loud), sound)),
        does = {
            when (it) {
                is OnCall.Mute -> page = page.copy(isMuted = it.on)
                is OnCall.Camera -> page = page.copy(camera = if (it.on) CameraPage.On(Lens.Back) else CameraPage.Off(null))
                OnCall.TurnCamera -> page = page.copy(camera = CameraPage.On(if ((page.camera as? CameraPage.On)?.lens == Lens.Back) Lens.Front else Lens.Back))
                is OnCall.Begin, is OnCall.Agree, is OnCall.Decline, OnCall.NotNow, OnCall.HangUp, OnCall.Resume, OnCall.Close -> onClose()
            }
        },
        goes = {
            when (it) {
                is ToCall.Sound -> sound = it.way
                ToCall.Below, is ToCall.Card -> onClose()
                ToCall.Settings, ToCall.NamesHeadphones -> Unit
            }
        },
    ) { Box(Modifier.background(Color(0xff8fa79a))) }
}

private val talk = Conversation(
    "Call with Juniper", "Today, 14:00 · 6 min", "The start of this call isn’t here. Only the last part of a long call is kept.",
    listOf(SpokenLine(true, "Who orders the signs?"), SpokenLine(false, "Wren does, as soon as you’ve picked the wood."), SpokenLine(true, "The bench at the ramp needs paint.")),
    "Passed on to Juniper", listOf(PassedOn("m1", "The bench at the ramp needs paint.")),
)
