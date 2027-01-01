package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.host.NetworkState
import io.cortexkit.alfonso.host.Answer as PhoneAnswer
import io.cortexkit.alfonso.host.Question as PhoneQuestion
import io.cortexkit.alfonso.host.Signal as PhoneSignal

// The core's questions to Android, its answers and its signals, as `host/` knows them. Nothing is decided here.

/** The question for `host/`. Null for one that needs a screen, see [Sheet], and for the one about photos. */
internal fun Ask.forPhone(): PhoneQuestion? = when (this) {
    is Ask.UnwrapKeys -> PhoneQuestion.UnwrapKey(wrapped.array)
    is Ask.WrapKey -> PhoneQuestion.WrapKey(key.array)
    is Ask.NewProofKey -> PhoneQuestion.MakeReleaseKey(key, challenge.array)
    is Ask.Sign -> PhoneQuestion.SignReleaseProof(key, challenge.array)
    is Ask.DeleteKey -> PhoneQuestion.DeleteKey(key)
    is Ask.LookAtApprovalKey -> PhoneQuestion.LookAtApprovalKey(key)
    is Ask.ApprovalKey -> PhoneQuestion.MakeApprovalKey(key, challenge.array)
    is Ask.TapKey -> PhoneQuestion.MakeTapKey(key, challenge.array)
    is Ask.SignByTap -> PhoneQuestion.SignByTap(key, message.array)
    is Ask.Check, is Ask.CheckFor, is Ask.CheckAdding, is Ask.CheckToRun, is Ask.SignIn, is Ask.SignApproval, is Ask.MakeSmaller,
    is Ask.ForAFeature,
    -> null
}

/**
 * What the core hears for this question. A few answers have a meaning only for the key that signs after a check of the person, and the key
 * that signs after a tap has nothing to do with a check. For that one they're failures.
 */
internal fun PhoneAnswer.forCore(ask: Ask): Answer = when (ask) {
    is Ask.TapKey -> if (this is PhoneAnswer.ApprovalKey) forCore() else Answer.Failed
    is Ask.SignByTap -> if (this is PhoneAnswer.ApprovalSigned || this == PhoneAnswer.KeyGone) forCore() else Answer.Failed
    else -> forCore()
}

internal fun PhoneAnswer.forCore(): Answer = when (this) {
    is PhoneAnswer.KeyWrapped -> Answer.Key(Bytes(wrapped))
    is PhoneAnswer.KeyUnwrapped -> Answer.Key(Bytes(key))
    is PhoneAnswer.ReleaseKeyMade -> Answer.Proof(ProofAnswer.Chain(chain.map(::Bytes)))
    is PhoneAnswer.ReleaseProofSigned -> Answer.Proof(ProofAnswer.Signature(Bytes(signature)))
    PhoneAnswer.KeyDeleted -> Answer.Deleted
    is PhoneAnswer.ApprovalKey -> Answer.ApprovalKey(ApprovalKeyIs.There(Bytes(publicKey), chain.map(::Bytes)))
    PhoneAnswer.NoApprovalKey -> Answer.ApprovalKey(ApprovalKeyIs.Missing)
    PhoneAnswer.NoScreenLock -> Answer.ApprovalKey(ApprovalKeyIs.NoScreenLock)
    PhoneAnswer.NoFinger -> Answer.ApprovalKey(ApprovalKeyIs.NoFinger)
    PhoneAnswer.NoSensor -> Answer.ApprovalKey(ApprovalKeyIs.NoSensor)
    is PhoneAnswer.ApprovalSigned -> Answer.Signed(Bytes(signature))
    PhoneAnswer.KeyGone -> Answer.Gone
    // Core itself asks for the state of the phone and for the beginning of a signature, and nobody for the names of all keys. What comes
    // of a check, `forCheck` says.
    is PhoneAnswer.Failed, is PhoneAnswer.OpeningState, is PhoneAnswer.SignatureBegun, is PhoneAnswer.ReleaseKeys,
    is PhoneAnswer.PersonVerified, PhoneAnswer.CantCheckNow,
    -> Answer.Failed
}

/** What the core has to hear about it, in this order. */
internal fun PhoneSignal.forCore(): List<Signal> = when (this) {
    // Core says it, because it has to find out first what is on the screen.
    PhoneSignal.Front -> emptyList()
    PhoneSignal.Back -> listOf(Signal.Back)
    // What a new network costs has to be known before anything is read there.
    is PhoneSignal.Network -> listOfNotNull(state.isMetered?.let { Signal.Metered(it) }, Signal.Network(state.forCore()))
    is PhoneSignal.LocalNetwork -> listOf(Signal.LocalNetwork(isAllowed))
    PhoneSignal.Locked -> listOf(Signal.Locked)
    PhoneSignal.Unlocked -> listOf(Signal.Unlocked)
    PhoneSignal.TimeChanged -> listOf(Signal.TimeChanged)
    PhoneSignal.LowMemory -> listOf(Signal.LowMemory)
}

/** Whether a demo has to hear it. What the phone's networks and its lock are doing is no matter of invented computers. */
internal val PhoneSignal.isForDemo: Boolean
    get() = when (this) {
        PhoneSignal.Front, PhoneSignal.Back, PhoneSignal.TimeChanged, PhoneSignal.LowMemory -> true
        is PhoneSignal.Network, is PhoneSignal.LocalNetwork, PhoneSignal.Locked, PhoneSignal.Unlocked -> false
    }

/** Null without a network. */
internal val NetworkState.isMetered: Boolean?
    get() = when (this) {
        NetworkState.None -> null
        is NetworkState.Connected -> isMetered
    }

internal fun NetworkState.forCore(): PhoneNetwork? = when (this) {
    NetworkState.None -> null
    is NetworkState.Connected -> PhoneNetwork(
        connections,
        addresses.map { PhoneAddress(Bytes(it.address.address), it.prefixLength.toLong()) },
        proxy?.let { PhoneProxy(it.host, it.port.toLong(), it.exceptions) },
    )
}

/** Nothing of a key stays in memory once the core has its answer. */
internal fun Ask.wipe() = when (this) {
    is Ask.UnwrapKeys -> wrapped.wipe()
    is Ask.WrapKey -> key.wipe()
    is Ask.ForAFeature -> (what as? AskAndroid.SaveFile)?.bytes?.wipe() ?: Unit
    is Ask.NewProofKey, is Ask.Sign, is Ask.DeleteKey, is Ask.Check, is Ask.CheckFor, is Ask.CheckAdding, is Ask.CheckToRun, is Ask.SignIn,
    is Ask.LookAtApprovalKey, is Ask.ApprovalKey, is Ask.TapKey, is Ask.SignByTap, is Ask.SignApproval, is Ask.MakeSmaller,
    -> {}
}

internal fun Answer.wipe() {
    if (this is Answer.Key) key.wipe()
    if (this is Answer.ForAFeature) end.wipe()
}

private fun AndroidEnd.wipe() {
    if (this is AndroidEnd.Opened) bytes.wipe()
    if (this is AndroidEnd.Passkey) (gave as? PasskeyGave.Value)?.bytes?.wipe()
}
