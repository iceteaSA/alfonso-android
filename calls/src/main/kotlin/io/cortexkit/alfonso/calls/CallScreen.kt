package io.cortexkit.alfonso.calls

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.call.CameraTrouble
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.bridge.call.Why
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.CallIsOver
import io.cortexkit.alfonso.ui.CallKey
import io.cortexkit.alfonso.ui.CallKeyNote
import io.cortexkit.alfonso.ui.CallKeys
import io.cortexkit.alfonso.ui.CallStands
import io.cortexkit.alfonso.ui.EndCallKey
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Menu
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.OwnPicture
import io.cortexkit.alfonso.ui.PageOfCall
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.SaidOnCall
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberMenuPlace
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.TroubleLook
import io.cortexkit.alfonso.ui.things.troubleStep
import io.cortexkit.alfonso.words.CallWords
import io.cortexkit.alfonso.words.R

/**
 * One place where the sound of a call can come out, as Android names it. The module `call/` has the same type. This page doesn't take that one,
 * because WebRTC would come along with it.
 */
@Immutable
data class SoundWay(val id: String, val kind: Kind, val name: String) {
    enum class Kind { Earpiece, Speaker, Headset, Bluetooth, Other }
}

/** All of them, and the one where it comes out now. Without a call there are none. */
@Immutable
data class SoundWays(val ways: List<SoundWay>, val present: SoundWay?) {
    companion object {
        val None = SoundWays(emptyList(), null)
    }
}

/**
 * What the page of a call needs beside the core's page.
 *
 * @property face the Fonso's, from its row on the home page. It's smaller than the one on the core's page, and it's there already.
 * @property computer the name of the computer that the call goes over. Some of the sentences that say why a call is over name it.
 * @property sound where the sound can come out. Android says it, and the core has no part in it.
 * @property isSpeaking the voice speaks just now, and the creature moves with it. `call/` hears that by itself.
 * @property hasHungUp the person has pressed "End call". Everything of the call on this phone has ended with that, whether or not the core has
 *   heard of it yet, so the page doesn't wait for the core to say so.
 * @property isLocked the phone is locked, and whoever holds it may be somebody else. Then nothing of the talk is on the page.
 */
@Immutable
data class AroundCall(
    val face: FaceOf, val computer: ComputerName? = null, val sound: SoundWays = SoundWays.None, val isSpeaking: Boolean = false, val hasHungUp: Boolean = false,
    val isLocked: Boolean = false,
    val troubleActions: TroubleActions? = null,
)

/** Where the page of a call leads, and what it wants from Android. */
sealed interface ToCall {
    /** To the page below, while the call goes on. With a locked phone Android wants it unlocked first. */
    data object Below : ToCall

    /** The settings of the app, where the microphone and the camera are allowed. */
    data object Settings : ToCall

    /** The card that lifts the spending limit at which the call has ended. It's over then, and its page makes way. */
    data class Card(val card: ApprovalKey) : ToCall

    /** The list of headphones opens, and Android only names them if it's allowed. */
    data object NamesHeadphones : ToCall
    data class Sound(val way: SoundWay) : ToCall
}

/**
 * The page of a call with a Fonso: while it's being made, while it runs, and why it's over.
 *
 * @param does what the person wants of the call. [OnCall.Begin] is "Try again".
 * @param camera draws what the phone's camera sees. It's only there while the camera is on or starts.
 */
@Composable
fun CallScreen(page: CallPage, around: AroundCall, does: (OnCall) -> Unit, goes: (ToCall) -> Unit, camera: @Composable () -> Unit) {
    val state = page.state
    val trouble = CallWords.cause(page).takeUnless { around.isLocked }
    val isOver = around.hasHungUp || state is State.Over
    val showsCamera = !isOver && !around.isLocked && (page.camera is CameraPage.On || page.camera is CameraPage.Starting)
    val large = page.face.shown()
    PageOfCall(
        name = say(CallWords.title(page)),
        time = if (isOver) say(R.string.call_voice_call_label) else timed(isSteady = true) { now -> CallWords.durationLine(page, now) },
        // The core draws the large one when a call begins. Until then its page has a smaller one, or none.
        face = if (large.file == null) around.face else FaceOf(large.file, around.face.color ?: large.color),
        whose = page.fonso.text,
        start = { RoundButton(Sign.Down, say(R.string.page_back), { goes(ToCall.Below) }) },
        foot = { if (isOver) AfterCall(page, around, does, goes) else Keys(page, around, does, goes) },
        isSpeaking = around.isSpeaking && !isOver,
        // One that goes away by itself has no buttons, and its last words stand where the others stood.
        isOver = isOver && !around.hasHungUp && !page.closesByItself,
        picture = if (showsCamera) ({ Picture(page.camera, does, camera) }) else null,
        meanwhile = around.face,
    ) {
        val color = around.face.color
        when {
            around.hasHungUp -> CallIsOver(say(R.string.call_ended))
            state is State.Over -> if (trouble != null) {
                TroubleLines(trouble, around.troubleActions, look = TroubleLook.Call)
            } else CallIsOver(say(CallWords.why(state.why, state.wasRunning, page.name, around.computer)))
            else -> {
                val said = CallWords.said(page)
                val who = CallWords.speakerLabel(page)
                if (said != null && who != null && !around.isLocked) SaidOnCall(say(who), say(said))
                // "Looking it up" and "Passed to Juniper" say what the talk is about, so a locked phone shows only how the call itself stands.
                val stands = if (around.isLocked) CallWords.status(page.copy(doing = null)) else CallWords.status(page)
                if (stands != null) CallStands(say(stands), color)
                CallWords.mutedNote(page.isMuted)?.let { CallStands(say(it), sign = Sign.MicrophoneOff) }
                if (page.isOnHold) Button44(say(CallWords.resumeLabel()), { does(OnCall.Resume) }, look = ButtonLook.Dark)
            }
        }
    }
}

@Composable
private fun Picture(camera: CameraPage, does: (OnCall) -> Unit, picture: @Composable () -> Unit) {
    val lens = when (camera) {
        is CameraPage.On -> camera.lens
        is CameraPage.Starting -> camera.lens
        CameraPage.NotOffered, is CameraPage.Off -> return
    }
    OwnPicture(camera is CameraPage.Starting, say(CallWords.turnCamera(lens)), { does(OnCall.TurnCamera) }, picture)
}

@Composable
private fun Keys(page: CallPage, around: AroundCall, does: (OnCall) -> Unit, goes: (ToCall) -> Unit) = Column(horizontalAlignment = Alignment.CenterHorizontally) {
    val color = around.face.color
    val camera = page.camera
    if (!around.isLocked) CameraNote(camera, goes)
    CallKeys {
        CallKey(
            if (page.isMuted) Sign.MicrophoneOff else Sign.Microphone, say(CallWords.muteButton(page.isMuted)), { does(OnCall.Mute(!page.isMuted)) }, isOn = page.isMuted, color,
            says = CallWords.mutedNote(page.isMuted)?.let { say(it) },
        )
        Speaker(around.sound, color, goes)
        // The camera is off as long as the phone is locked, and can't be switched on there.
        val name = CallWords.cameraButton(camera)
        if (name != null && !around.isLocked) {
            val isOff = camera is CameraPage.Off
            CallKey(Sign.Film, say(name), { does(OnCall.Camera(isOff)) }, camera is CameraPage.On, color, isSwitch = true, isStarting = camera is CameraPage.Starting)
        }
        EndCallKey(say(CallWords.endLabel()), { does(OnCall.HangUp) })
    }
}

/** Why there's no picture although the camera was tapped. */
@Composable
private fun CameraNote(camera: CameraPage, goes: (ToCall) -> Unit) {
    val note = CallWords.cameraNote(camera) ?: return
    CallKeyNote(say(note))
    if (camera is CameraPage.Off && camera.why == CameraTrouble.Denied) TextLink(say(R.string.open_settings), { goes(ToCall.Settings) })
}

/**
 * With only the two that every phone has, the button changes from the one to the other. With headphones or a car it opens the list of all.
 */
@Composable
private fun Speaker(sound: SoundWays, color: Int?, goes: (ToCall) -> Unit) {
    val present = sound.present
    val isLoud = present?.kind == SoundWay.Kind.Speaker
    val other = sound.ways.singleOrNull { it.id != present?.id }
    val hasList = sound.ways.any { it.kind != SoundWay.Kind.Speaker && it.kind != SoundWay.Kind.Earpiece } || other == null && sound.ways.size > 2
    var isOpen by remember { mutableStateOf(false) }
    val at = rememberMenuPlace()
    CallKey(
        Sign.Loud, say(CallWords.speakerLabelButton()),
        {
            if (hasList) {
                goes(ToCall.NamesHeadphones)
                isOpen = true
            } else if (other != null) goes(ToCall.Sound(other))
        },
        isLoud, color, isSwitch = !hasList, says = if (hasList && present != null) nameOf(present) else null, at = at,
    )
    if (isOpen) Menu(
        sound.ways.map { way -> MenuItem(nameOf(way), signOf(way.kind), isOn = way.id == present?.id) { goes(ToCall.Sound(way)) } }, at, { isOpen = false },
    )
}

/** The phone's own two have our names. Android gives the model of the phone or another language there. */
@Composable
private fun nameOf(way: SoundWay) = when (way.kind) {
    SoundWay.Kind.Earpiece -> say(CallWords.phoneLabel())
    SoundWay.Kind.Speaker -> say(CallWords.speakerLabelButton())
    SoundWay.Kind.Headset, SoundWay.Kind.Bluetooth, SoundWay.Kind.Other -> own(way.name)
}

private fun signOf(way: SoundWay.Kind) = when (way) {
    SoundWay.Kind.Earpiece -> Sign.Phone
    SoundWay.Kind.Speaker -> Sign.Loud
    SoundWay.Kind.Headset, SoundWay.Kind.Bluetooth -> Sign.Headphones
    SoundWay.Kind.Other -> Sign.Devices
}

/** What can be done about a call that is over. One that goes away by itself has nothing. */
@Composable
private fun AfterCall(page: CallPage, around: AroundCall, does: (OnCall) -> Unit, goes: (ToCall) -> Unit) = Column {
    if (around.hasHungUp || page.closesByItself) return@Column
    val card = page.card
    val step = if (card == null && !around.isLocked) troubleStep(CallWords.cause(page), around.troubleActions) else null
    val isMicrophone = (page.state as? State.Over)?.why == Why.MicrophoneDenied
    if (card != null) MainButton(say(R.string.open_card), { goes(ToCall.Card(card)) })
    else step?.let { (label, open) -> MainButton(label, open) }
    // As long as nobody has answered the card, another call ends at the same limit, so that one comes second.
    if (page.canTryAgain) MainButton(say(CallWords.tryAgainLabel()), { does(OnCall.Begin(page.fonso)) }, look = if (card == null && step == null) ButtonLook.Dark else ButtonLook.Plain)
    else if (isMicrophone) MainButton(say(R.string.open_settings), { goes(ToCall.Settings) })
    MainButton(say(CallWords.closeLabel()), { does(OnCall.Close) }, look = ButtonLook.Plain)
}
