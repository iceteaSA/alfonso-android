// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.call.CameraPage as CameraPageOfCall
import io.cortexkit.alfonso.bridge.call.CameraTrouble as CameraTroubleOfCall
import io.cortexkit.alfonso.bridge.call.Doing as DoingOfCall
import io.cortexkit.alfonso.bridge.call.Kind as KindOfCall
import io.cortexkit.alfonso.bridge.call.Lens as LensOfCall
import io.cortexkit.alfonso.bridge.call.Said as SaidOfCall
import io.cortexkit.alfonso.bridge.call.Side as SideOfCall
import io.cortexkit.alfonso.bridge.call.State as StateOfCall
import io.cortexkit.alfonso.bridge.call.Why as WhyOfCall
import io.cortexkit.alfonso.bridge.flat.InCallCameraPage as FlatInCallCameraPage
import io.cortexkit.alfonso.bridge.flat.InCallCameraPageVariant as FlatInCallCameraPageVariant
import io.cortexkit.alfonso.bridge.flat.InCallSaid as FlatInCallSaid
import io.cortexkit.alfonso.bridge.flat.InCallState as FlatInCallState
import io.cortexkit.alfonso.bridge.flat.InCallStateVariant as FlatInCallStateVariant
import io.cortexkit.alfonso.bridge.flat.InCallWhy as FlatInCallWhy
import io.cortexkit.alfonso.bridge.flat.InCallWhyVariant as FlatInCallWhyVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CallReader(private val all: DownReader) {
    private val inCallStateOverWhy = FlatInCallWhy()

    fun inCallState(from: FlatInCallState): StateOfCall = when (val variant = from.variant()) {
        FlatInCallStateVariant.Connecting -> StateOfCall.Connecting
        FlatInCallStateVariant.Running -> StateOfCall.Running(since = from.since())
        FlatInCallStateVariant.Over -> StateOfCall.Over(
            why = inCallWhy(from.why(inCallStateOverWhy)),
            wasRunning = from.wasRunning(),
        )
        else -> throw BadBytes("StateOfCall $variant")
    }

    fun inCallWhy(from: FlatInCallWhy): WhyOfCall = when (val variant = from.variant()) {
        FlatInCallWhyVariant.HungUp -> WhyOfCall.HungUp
        FlatInCallWhyVariant.ComputerEnded -> WhyOfCall.ComputerEnded
        FlatInCallWhyVariant.ComputerForgot -> WhyOfCall.ComputerForgot
        FlatInCallWhyVariant.ProviderLost -> WhyOfCall.ProviderLost
        FlatInCallWhyVariant.SoundFailed -> WhyOfCall.SoundFailed
        FlatInCallWhyVariant.Silence -> WhyOfCall.Silence
        FlatInCallWhyVariant.OnHoldTooLong -> WhyOfCall.OnHoldTooLong
        FlatInCallWhyVariant.TooLong -> WhyOfCall.TooLong
        FlatInCallWhyVariant.PermissionOver -> WhyOfCall.PermissionOver
        FlatInCallWhyVariant.Unpaired -> WhyOfCall.Unpaired
        FlatInCallWhyVariant.SpendLimit -> WhyOfCall.SpendLimit(card = from.card())
        FlatInCallWhyVariant.SpendingNotChecked -> WhyOfCall.SpendingNotChecked(unsettled = from.unsettled())
        FlatInCallWhyVariant.ModelsWithdrawn -> WhyOfCall.ModelsWithdrawn
        FlatInCallWhyVariant.ModelsUnchecked -> WhyOfCall.ModelsUnchecked
        FlatInCallWhyVariant.VoiceStaysHome -> WhyOfCall.VoiceStaysHome
        FlatInCallWhyVariant.MicrophoneDenied -> WhyOfCall.MicrophoneDenied
        FlatInCallWhyVariant.AndroidRefused -> WhyOfCall.AndroidRefused
        FlatInCallWhyVariant.NoConnection -> WhyOfCall.NoConnection
        FlatInCallWhyVariant.ComputerTooOld -> WhyOfCall.ComputerTooOld
        FlatInCallWhyVariant.CannotYet -> WhyOfCall.CannotYet
        FlatInCallWhyVariant.NotNow -> WhyOfCall.NotNow
        FlatInCallWhyVariant.NotThisMoment -> WhyOfCall.NotThisMoment
        FlatInCallWhyVariant.Moving -> WhyOfCall.Moving
        FlatInCallWhyVariant.NotStored -> WhyOfCall.NotStored
        FlatInCallWhyVariant.CouldNotStart -> WhyOfCall.CouldNotStart
        else -> throw BadBytes("WhyOfCall $variant")
    }

    fun inCallCameraPage(from: FlatInCallCameraPage): CameraPageOfCall = when (val variant = from.variant()) {
        FlatInCallCameraPageVariant.NotOffered -> CameraPageOfCall.NotOffered
        FlatInCallCameraPageVariant.Off -> CameraPageOfCall.Off(why = if (from.hasWhy()) inCallCameraTrouble(from.why()) else null)
        FlatInCallCameraPageVariant.Starting -> CameraPageOfCall.Starting(lens = inCallLens(from.lens()))
        FlatInCallCameraPageVariant.On -> CameraPageOfCall.On(lens = inCallLens(from.lens()))
        else -> throw BadBytes("CameraPageOfCall $variant")
    }

    fun inCallCameraTrouble(number: Int): CameraTroubleOfCall = CameraTroubleOfCall.entries[number]

    fun inCallLens(number: Int): LensOfCall = LensOfCall.entries[number]

    fun inCallSaid(from: FlatInCallSaid): SaidOfCall = SaidOfCall(
        side = inCallSide(from.side()),
        text = from.text(),
    )

    fun inCallSide(number: Int): SideOfCall = SideOfCall.entries[number]

    fun inCallDoing(number: Int): DoingOfCall = DoingOfCall.entries[number]

    fun inCallKind(number: Int): KindOfCall = KindOfCall.entries[number]
}
