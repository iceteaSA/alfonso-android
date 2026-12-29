// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.call.CameraPage as CameraPageOfCall
import io.cortexkit.alfonso.bridge.call.Said as SaidOfCall
import io.cortexkit.alfonso.bridge.call.State as StateOfCall
import io.cortexkit.alfonso.bridge.call.Why as WhyOfCall
import io.cortexkit.alfonso.bridge.flat.InCallCameraPage as FlatInCallCameraPage
import io.cortexkit.alfonso.bridge.flat.InCallCameraPageVariant as FlatInCallCameraPageVariant
import io.cortexkit.alfonso.bridge.flat.InCallSaid as FlatInCallSaid
import io.cortexkit.alfonso.bridge.flat.InCallState as FlatInCallState
import io.cortexkit.alfonso.bridge.flat.InCallStateVariant as FlatInCallStateVariant
import io.cortexkit.alfonso.bridge.flat.InCallWhy as FlatInCallWhy
import io.cortexkit.alfonso.bridge.flat.InCallWhyVariant as FlatInCallWhyVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class CallDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inCallState(from: StateOfCall): Int = when (from) {
        StateOfCall.Connecting -> {
            FlatInCallState.startInCallState(to)
            FlatInCallState.addVariant(to, FlatInCallStateVariant.Connecting)
            FlatInCallState.endInCallState(to)
        }
        is StateOfCall.Running -> {
            FlatInCallState.startInCallState(to)
            FlatInCallState.addVariant(to, FlatInCallStateVariant.Running)
            FlatInCallState.addSince(to, from.since)
            FlatInCallState.endInCallState(to)
        }
        is StateOfCall.Over -> {
            val why = inCallWhy(from.why)
            FlatInCallState.startInCallState(to)
            FlatInCallState.addVariant(to, FlatInCallStateVariant.Over)
            FlatInCallState.addWhy(to, why)
            FlatInCallState.addWasRunning(to, from.wasRunning)
            FlatInCallState.endInCallState(to)
        }
    }

    fun inCallWhy(from: WhyOfCall): Int = when (from) {
        WhyOfCall.HungUp -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.HungUp)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.ComputerEnded -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.ComputerEnded)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.ComputerForgot -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.ComputerForgot)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.ProviderLost -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.ProviderLost)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.SoundFailed -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.SoundFailed)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.Silence -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.Silence)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.OnHoldTooLong -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.OnHoldTooLong)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.TooLong -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.TooLong)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.PermissionOver -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.PermissionOver)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.Unpaired -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.Unpaired)
            FlatInCallWhy.endInCallWhy(to)
        }
        is WhyOfCall.SpendLimit -> {
            val card = from.card?.let { text(it) } ?: 0
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.SpendLimit)
            FlatInCallWhy.addCard(to, card)
            FlatInCallWhy.endInCallWhy(to)
        }
        is WhyOfCall.SpendingNotChecked -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.SpendingNotChecked)
            FlatInCallWhy.addUnsettled(to, from.unsettled)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.ModelsWithdrawn -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.ModelsWithdrawn)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.ModelsUnchecked -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.ModelsUnchecked)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.VoiceStaysHome -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.VoiceStaysHome)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.MicrophoneDenied -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.MicrophoneDenied)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.AndroidRefused -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.AndroidRefused)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.NoConnection -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.NoConnection)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.ComputerTooOld -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.ComputerTooOld)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.CannotYet -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.CannotYet)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.NotNow -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.NotNow)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.NotThisMoment -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.NotThisMoment)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.Moving -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.Moving)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.NotStored -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.NotStored)
            FlatInCallWhy.endInCallWhy(to)
        }
        WhyOfCall.CouldNotStart -> {
            FlatInCallWhy.startInCallWhy(to)
            FlatInCallWhy.addVariant(to, FlatInCallWhyVariant.CouldNotStart)
            FlatInCallWhy.endInCallWhy(to)
        }
    }

    fun inCallCameraPage(from: CameraPageOfCall): Int = when (from) {
        CameraPageOfCall.NotOffered -> {
            FlatInCallCameraPage.startInCallCameraPage(to)
            FlatInCallCameraPage.addVariant(to, FlatInCallCameraPageVariant.NotOffered)
            FlatInCallCameraPage.endInCallCameraPage(to)
        }
        is CameraPageOfCall.Off -> {
            FlatInCallCameraPage.startInCallCameraPage(to)
            FlatInCallCameraPage.addVariant(to, FlatInCallCameraPageVariant.Off)
            from.why?.let { present { FlatInCallCameraPage.addWhy(to, it.ordinal) } }
            FlatInCallCameraPage.endInCallCameraPage(to)
        }
        is CameraPageOfCall.Starting -> {
            FlatInCallCameraPage.startInCallCameraPage(to)
            FlatInCallCameraPage.addVariant(to, FlatInCallCameraPageVariant.Starting)
            FlatInCallCameraPage.addLens(to, from.lens.ordinal)
            FlatInCallCameraPage.endInCallCameraPage(to)
        }
        is CameraPageOfCall.On -> {
            FlatInCallCameraPage.startInCallCameraPage(to)
            FlatInCallCameraPage.addVariant(to, FlatInCallCameraPageVariant.On)
            FlatInCallCameraPage.addLens(to, from.lens.ordinal)
            FlatInCallCameraPage.endInCallCameraPage(to)
        }
    }

    fun inCallSaid(from: SaidOfCall): Int {
        val text = text(from.text)
        FlatInCallSaid.startInCallSaid(to)
        FlatInCallSaid.addSide(to, from.side.ordinal)
        FlatInCallSaid.addText(to, text)
        return FlatInCallSaid.endInCallSaid(to)
    }
}
