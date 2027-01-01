// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InJoinAgainPage as FlatInJoinAgainPage
import io.cortexkit.alfonso.bridge.flat.InJoinAgainPageVariant as FlatInJoinAgainPageVariant
import io.cortexkit.alfonso.bridge.flat.InJoinAsk as FlatInJoinAsk
import io.cortexkit.alfonso.bridge.flat.InJoinAskVariant as FlatInJoinAskVariant
import io.cortexkit.alfonso.bridge.flat.InJoinConfirmPhase as FlatInJoinConfirmPhase
import io.cortexkit.alfonso.bridge.flat.InJoinConfirmPhaseVariant as FlatInJoinConfirmPhaseVariant
import io.cortexkit.alfonso.bridge.flat.InJoinLeftOut as FlatInJoinLeftOut
import io.cortexkit.alfonso.bridge.flat.InJoinOfferRow as FlatInJoinOfferRow
import io.cortexkit.alfonso.bridge.flat.InJoinOfferSheet as FlatInJoinOfferSheet
import io.cortexkit.alfonso.bridge.flat.InJoinOfferState as FlatInJoinOfferState
import io.cortexkit.alfonso.bridge.flat.InJoinOfferStateVariant as FlatInJoinOfferStateVariant
import io.cortexkit.alfonso.bridge.flat.InJoinOfferStep as FlatInJoinOfferStep
import io.cortexkit.alfonso.bridge.flat.InJoinOfferStepVariant as FlatInJoinOfferStepVariant
import io.cortexkit.alfonso.bridge.flat.InJoinPage as FlatInJoinPage
import io.cortexkit.alfonso.bridge.flat.InJoinPageVariant as FlatInJoinPageVariant
import io.cortexkit.alfonso.bridge.flat.InJoinPairingEnd as FlatInJoinPairingEnd
import io.cortexkit.alfonso.bridge.flat.InJoinPairingEndVariant as FlatInJoinPairingEndVariant
import io.cortexkit.alfonso.bridge.flat.InJoinPhase as FlatInJoinPhase
import io.cortexkit.alfonso.bridge.flat.InJoinPhaseVariant as FlatInJoinPhaseVariant
import io.cortexkit.alfonso.bridge.flat.InJoinProof as FlatInJoinProof
import io.cortexkit.alfonso.bridge.flat.InJoinProofVariant as FlatInJoinProofVariant
import io.cortexkit.alfonso.bridge.flat.InJoinRefusal as FlatInJoinRefusal
import io.cortexkit.alfonso.bridge.flat.InJoinRefusalVariant as FlatInJoinRefusalVariant
import io.cortexkit.alfonso.bridge.flat.InJoinTrouble as FlatInJoinTrouble
import io.cortexkit.alfonso.bridge.flat.InJoinTroubleVariant as FlatInJoinTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InJoinUnfinished as FlatInJoinUnfinished
import io.cortexkit.alfonso.bridge.flat.InJoinWhyNotPaired as FlatInJoinWhyNotPaired
import io.cortexkit.alfonso.bridge.flat.InJoinWhyNotPairedVariant as FlatInJoinWhyNotPairedVariant
import io.cortexkit.alfonso.bridge.join.AgainPage as AgainPageOfJoin
import io.cortexkit.alfonso.bridge.join.Ask as AskOfJoin
import io.cortexkit.alfonso.bridge.join.ConfirmPhase as ConfirmPhaseOfJoin
import io.cortexkit.alfonso.bridge.join.LeftOut as LeftOutOfJoin
import io.cortexkit.alfonso.bridge.join.OfferRow as OfferRowOfJoin
import io.cortexkit.alfonso.bridge.join.OfferSheet as OfferSheetOfJoin
import io.cortexkit.alfonso.bridge.join.OfferState as OfferStateOfJoin
import io.cortexkit.alfonso.bridge.join.OfferStep as OfferStepOfJoin
import io.cortexkit.alfonso.bridge.join.Page as PageOfJoin
import io.cortexkit.alfonso.bridge.join.PairingEnd as PairingEndOfJoin
import io.cortexkit.alfonso.bridge.join.Phase as PhaseOfJoin
import io.cortexkit.alfonso.bridge.join.Proof as ProofOfJoin
import io.cortexkit.alfonso.bridge.join.Refusal as RefusalOfJoin
import io.cortexkit.alfonso.bridge.join.Trouble as TroubleOfJoin
import io.cortexkit.alfonso.bridge.join.Unfinished as UnfinishedOfJoin
import io.cortexkit.alfonso.bridge.join.WhyNotPaired as WhyNotPairedOfJoin

/** Each function puts one value into the buffer and returns its place there. */
internal class JoinDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inJoinAsk(from: AskOfJoin): Int = when (from) {
        is AskOfJoin.Passkey -> {
            val options = text(from.options.text)
            FlatInJoinAsk.startInJoinAsk(to)
            FlatInJoinAsk.addVariant(to, FlatInJoinAskVariant.Passkey)
            FlatInJoinAsk.addOptions(to, options)
            FlatInJoinAsk.endInJoinAsk(to)
        }
        is AskOfJoin.Google -> {
            val nonce = text(from.nonce.text)
            FlatInJoinAsk.startInJoinAsk(to)
            FlatInJoinAsk.addVariant(to, FlatInJoinAskVariant.Google)
            FlatInJoinAsk.addNonce(to, nonce)
            FlatInJoinAsk.endInJoinAsk(to)
        }
        is AskOfJoin.OpenBrowser -> {
            val url = text(from.url.text)
            FlatInJoinAsk.startInJoinAsk(to)
            FlatInJoinAsk.addVariant(to, FlatInJoinAskVariant.OpenBrowser)
            FlatInJoinAsk.addUrl(to, url)
            FlatInJoinAsk.endInJoinAsk(to)
        }
    }

    fun inJoinProof(from: ProofOfJoin): Int = when (from) {
        ProofOfJoin.NotKnownYet -> {
            FlatInJoinProof.startInJoinProof(to)
            FlatInJoinProof.addVariant(to, FlatInJoinProofVariant.NotKnownYet)
            FlatInJoinProof.endInJoinProof(to)
        }
        ProofOfJoin.Accepted -> {
            FlatInJoinProof.startInJoinProof(to)
            FlatInJoinProof.addVariant(to, FlatInJoinProofVariant.Accepted)
            FlatInJoinProof.endInJoinProof(to)
        }
        is ProofOfJoin.NotAccepted -> {
            FlatInJoinProof.startInJoinProof(to)
            FlatInJoinProof.addVariant(to, FlatInJoinProofVariant.NotAccepted)
            FlatInJoinProof.addWhy(to, from.why.ordinal)
            FlatInJoinProof.endInJoinProof(to)
        }
    }

    fun inJoinPage(from: PageOfJoin): Int = when (from) {
        is PageOfJoin.SignIn -> {
            val address = from.address?.let { text(it.text) } ?: 0
            val trouble = from.trouble?.let { inJoinTrouble(it) } ?: 0
            val phoneName = text(from.phoneName)
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.SignIn)
            from.underWay?.let { present { FlatInJoinPage.addUnderWay(to, it.ordinal) } }
            FlatInJoinPage.addAddress(to, address)
            FlatInJoinPage.addTrouble(to, trouble)
            FlatInJoinPage.addPhoneName(to, phoneName)
            FlatInJoinPage.addNameIsEmpty(to, from.nameIsEmpty)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.EmailCode -> {
            val emailCodeAddress = text(from.address.text)
            val trouble = from.trouble?.let { inJoinTrouble(it) } ?: 0
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.EmailCode)
            FlatInJoinPage.addEmailCodeAddress(to, emailCodeAddress)
            FlatInJoinPage.addSendAgainAt(to, from.sendAgainAt)
            FlatInJoinPage.addSending(to, from.sending)
            FlatInJoinPage.addChecking(to, from.checking)
            FlatInJoinPage.addTrouble(to, trouble)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.Joining -> {
            val trouble = from.trouble?.let { inJoinTrouble(it) } ?: 0
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.Joining)
            FlatInJoinPage.addTrouble(to, trouble)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.WaitingForApproval -> {
            val code = text(from.code)
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.WaitingForApproval)
            FlatInJoinPage.addCode(to, code)
            FlatInJoinPage.addSince(to, from.since)
            FlatInJoinPage.addStopping(to, from.stopping.ordinal)
            FlatInJoinPage.addAccountKeyUnproven(to, from.accountKeyUnproven)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.NoComputer -> {
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.NoComputer)
            FlatInJoinPage.addAfterAll(to, from.afterAll)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.Pairing -> {
            val name = from.name?.let { text(it) } ?: 0
            val phase = inJoinPhase(from.phase)
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.Pairing)
            FlatInJoinPage.addName(to, name)
            FlatInJoinPage.addProvesAgain(to, from.provesAgain)
            FlatInJoinPage.addPhase(to, phase)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.Paired -> {
            val pairedName = text(from.name)
            val proof = inJoinProof(from.proof)
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.Paired)
            FlatInJoinPage.addPairedName(to, pairedName)
            FlatInJoinPage.addProof(to, proof)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.PairingEnded -> {
            val name = from.name?.let { text(it) } ?: 0
            val why = inJoinPairingEnd(from.why)
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.PairingEnded)
            FlatInJoinPage.addName(to, name)
            FlatInJoinPage.addWhy(to, why)
            FlatInJoinPage.addAgain(to, from.again.ordinal)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.Confirming -> {
            val computer = text(from.computer.text)
            val confirmingName = text(from.name)
            val confirmingPhase = inJoinConfirmPhase(from.phase)
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.Confirming)
            FlatInJoinPage.addComputer(to, computer)
            FlatInJoinPage.addConfirmingName(to, confirmingName)
            FlatInJoinPage.addConfirmingPhase(to, confirmingPhase)
            FlatInJoinPage.endInJoinPage(to)
        }
        is PageOfJoin.ConfirmingEnded -> {
            val computer = text(from.computer.text)
            val confirmingEndedName = text(from.name)
            val confirmer = from.confirmer?.let { text(it) } ?: 0
            val confirmingEndedTrouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.ConfirmingEnded)
            FlatInJoinPage.addComputer(to, computer)
            FlatInJoinPage.addConfirmingEndedName(to, confirmingEndedName)
            FlatInJoinPage.addConfirmer(to, confirmer)
            FlatInJoinPage.addConfirmingEndedWhy(to, from.why.ordinal)
            FlatInJoinPage.addConfirmingEndedAgain(to, from.again.ordinal)
            FlatInJoinPage.addIsChecking(to, from.isChecking)
            FlatInJoinPage.addConfirmingEndedTrouble(to, confirmingEndedTrouble)
            FlatInJoinPage.endInJoinPage(to)
        }
        PageOfJoin.Done -> {
            FlatInJoinPage.startInJoinPage(to)
            FlatInJoinPage.addVariant(to, FlatInJoinPageVariant.Done)
            FlatInJoinPage.endInJoinPage(to)
        }
    }

    fun inJoinTrouble(from: TroubleOfJoin): Int = when (from) {
        TroubleOfJoin.WrongCode -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.WrongCode)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.TooManyTries -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.TooManyTries)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.Expired -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.Expired)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        is TroubleOfJoin.TooManyRequests -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.TooManyRequests)
            FlatInJoinTrouble.addMinutes(to, from.minutes)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.NoSuchPasskey -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.NoSuchPasskey)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        is TroubleOfJoin.WayNotThere -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.WayNotThere)
            FlatInJoinTrouble.addWay(to, from.way.ordinal)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.DidntWork -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.DidntWork)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.NoConnection -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.NoConnection)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.AccountKeyUnproven -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.AccountKeyUnproven)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        is TroubleOfJoin.Proxy -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.Proxy)
            FlatInJoinTrouble.addWhy(to, from.why.ordinal)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.MaybeAccepted -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.MaybeAccepted)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.Interrupted -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.Interrupted)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.NoMailReachesIt -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.NoMailReachesIt)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        is TroubleOfJoin.AddressHasAccount -> {
            val ways = ordinals(from.ways.list) { it.ordinal }
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.AddressHasAccount)
            FlatInJoinTrouble.addWays(to, ways)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        is TroubleOfJoin.Refused -> {
            val refusedWhy = inJoinRefusal(from.why)
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.Refused)
            FlatInJoinTrouble.addRefusedWhy(to, refusedWhy)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
        TroubleOfJoin.AppTooOld -> {
            FlatInJoinTrouble.startInJoinTrouble(to)
            FlatInJoinTrouble.addVariant(to, FlatInJoinTroubleVariant.AppTooOld)
            FlatInJoinTrouble.endInJoinTrouble(to)
        }
    }

    fun inJoinRefusal(from: RefusalOfJoin): Int = when (from) {
        RefusalOfJoin.Declined -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.Declined)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.AccountNotActive -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.AccountNotActive)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.AccountDeleted -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.AccountDeleted)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.AccountDeletionPending -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.AccountDeletionPending)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.RequestNotFound -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.RequestNotFound)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.Unconfirmed -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.Unconfirmed)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.DeviceRemoved -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.DeviceRemoved)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.InAnotherAccount -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.InAnotherAccount)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.AccountFull -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.AccountFull)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        is RefusalOfJoin.AskedBefore -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.AskedBefore)
            from.until?.let { present { FlatInJoinRefusal.addUntil(to, it) } }
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.TooManyWaiting -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.TooManyWaiting)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        is RefusalOfJoin.TooManyTries -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.TooManyTries)
            from.until?.let { present { FlatInJoinRefusal.addUntil(to, it) } }
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
        RefusalOfJoin.Refused -> {
            FlatInJoinRefusal.startInJoinRefusal(to)
            FlatInJoinRefusal.addVariant(to, FlatInJoinRefusalVariant.Refused)
            FlatInJoinRefusal.endInJoinRefusal(to)
        }
    }

    fun inJoinPhase(from: PhaseOfJoin): Int = when (from) {
        PhaseOfJoin.LookingAtTheCode -> {
            FlatInJoinPhase.startInJoinPhase(to)
            FlatInJoinPhase.addVariant(to, FlatInJoinPhaseVariant.LookingAtTheCode)
            FlatInJoinPhase.endInJoinPhase(to)
        }
        PhaseOfJoin.Connecting -> {
            FlatInJoinPhase.startInJoinPhase(to)
            FlatInJoinPhase.addVariant(to, FlatInJoinPhaseVariant.Connecting)
            FlatInJoinPhase.endInJoinPhase(to)
        }
        PhaseOfJoin.GettingReady -> {
            FlatInJoinPhase.startInJoinPhase(to)
            FlatInJoinPhase.addVariant(to, FlatInJoinPhaseVariant.GettingReady)
            FlatInJoinPhase.endInJoinPhase(to)
        }
        is PhaseOfJoin.Words -> {
            val words = places(from.words) { text(it) }
            FlatInJoinPhase.startInJoinPhase(to)
            FlatInJoinPhase.addVariant(to, FlatInJoinPhaseVariant.Words)
            FlatInJoinPhase.addWords(to, words)
            FlatInJoinPhase.endInJoinPhase(to)
        }
        PhaseOfJoin.DidItAccept -> {
            FlatInJoinPhase.startInJoinPhase(to)
            FlatInJoinPhase.addVariant(to, FlatInJoinPhaseVariant.DidItAccept)
            FlatInJoinPhase.endInJoinPhase(to)
        }
        PhaseOfJoin.ConnectingAgain -> {
            FlatInJoinPhase.startInJoinPhase(to)
            FlatInJoinPhase.addVariant(to, FlatInJoinPhaseVariant.ConnectingAgain)
            FlatInJoinPhase.endInJoinPhase(to)
        }
    }

    fun inJoinPairingEnd(from: PairingEndOfJoin): Int = when (from) {
        PairingEndOfJoin.NotConfirmed -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.NotConfirmed)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.NotInAccount -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.NotInAccount)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.NotReady -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.NotReady)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.Declined -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.Declined)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        is PairingEndOfJoin.ExpiredBeforeWords -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.ExpiredBeforeWords)
            FlatInJoinPairingEnd.addClock(to, from.clock.ordinal)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.ExpiredAfterWords -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.ExpiredAfterWords)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.DidntFinish -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.DidntFinish)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.StillSaving -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.StillSaving)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.TookTooLong -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.TookTooLong)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.ComputerOffline -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.ComputerOffline)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.NoNetworkPath -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.NoNetworkPath)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.LocalNetworkNotAllowed -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.LocalNetworkNotAllowed)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.NotAPairingCode -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.NotAPairingCode)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.NewerVersion -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.NewerVersion)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.AlreadyUsed -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.AlreadyUsed)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
        PairingEndOfJoin.SameName -> {
            FlatInJoinPairingEnd.startInJoinPairingEnd(to)
            FlatInJoinPairingEnd.addVariant(to, FlatInJoinPairingEndVariant.SameName)
            FlatInJoinPairingEnd.endInJoinPairingEnd(to)
        }
    }

    fun inJoinConfirmPhase(from: ConfirmPhaseOfJoin): Int = when (from) {
        ConfirmPhaseOfJoin.Connecting -> {
            FlatInJoinConfirmPhase.startInJoinConfirmPhase(to)
            FlatInJoinConfirmPhase.addVariant(to, FlatInJoinConfirmPhaseVariant.Connecting)
            FlatInJoinConfirmPhase.endInJoinConfirmPhase(to)
        }
        ConfirmPhaseOfJoin.GettingReady -> {
            FlatInJoinConfirmPhase.startInJoinConfirmPhase(to)
            FlatInJoinConfirmPhase.addVariant(to, FlatInJoinConfirmPhaseVariant.GettingReady)
            FlatInJoinConfirmPhase.endInJoinConfirmPhase(to)
        }
        is ConfirmPhaseOfJoin.Compare -> {
            val code = text(from.code)
            val confirmer = text(from.confirmer)
            FlatInJoinConfirmPhase.startInJoinConfirmPhase(to)
            FlatInJoinConfirmPhase.addVariant(to, FlatInJoinConfirmPhaseVariant.Compare)
            FlatInJoinConfirmPhase.addCode(to, code)
            FlatInJoinConfirmPhase.addConfirmer(to, confirmer)
            FlatInJoinConfirmPhase.endInJoinConfirmPhase(to)
        }
        is ConfirmPhaseOfJoin.Waiting -> {
            val confirmer = text(from.confirmer)
            FlatInJoinConfirmPhase.startInJoinConfirmPhase(to)
            FlatInJoinConfirmPhase.addVariant(to, FlatInJoinConfirmPhaseVariant.Waiting)
            FlatInJoinConfirmPhase.addConfirmer(to, confirmer)
            FlatInJoinConfirmPhase.endInJoinConfirmPhase(to)
        }
    }

    fun inJoinUnfinished(from: UnfinishedOfJoin): Int {
        val computer = text(from.computer.text)
        val name = text(from.name)
        FlatInJoinUnfinished.startInJoinUnfinished(to)
        FlatInJoinUnfinished.addComputer(to, computer)
        FlatInJoinUnfinished.addName(to, name)
        return FlatInJoinUnfinished.endInJoinUnfinished(to)
    }

    fun inJoinOfferSheet(from: OfferSheetOfJoin): Int {
        val itsFrom = text(from.from)
        val step = inJoinOfferStep(from.step)
        val computers = places(from.computers) { inJoinOfferRow(it) }
        val leftOut = places(from.leftOut) { inJoinLeftOut(it) }
        FlatInJoinOfferSheet.startInJoinOfferSheet(to)
        FlatInJoinOfferSheet.addId(to, from.id.number)
        FlatInJoinOfferSheet.addFrom(to, itsFrom)
        FlatInJoinOfferSheet.addStep(to, step)
        FlatInJoinOfferSheet.addComputers(to, computers)
        FlatInJoinOfferSheet.addLeftOut(to, leftOut)
        return FlatInJoinOfferSheet.endInJoinOfferSheet(to)
    }

    fun inJoinOfferStep(from: OfferStepOfJoin): Int = when (from) {
        OfferStepOfJoin.Asks -> {
            FlatInJoinOfferStep.startInJoinOfferStep(to)
            FlatInJoinOfferStep.addVariant(to, FlatInJoinOfferStepVariant.Asks)
            FlatInJoinOfferStep.endInJoinOfferStep(to)
        }
        OfferStepOfJoin.Pairs -> {
            FlatInJoinOfferStep.startInJoinOfferStep(to)
            FlatInJoinOfferStep.addVariant(to, FlatInJoinOfferStepVariant.Pairs)
            FlatInJoinOfferStep.endInJoinOfferStep(to)
        }
        is OfferStepOfJoin.Over -> {
            FlatInJoinOfferStep.startInJoinOfferStep(to)
            FlatInJoinOfferStep.addVariant(to, FlatInJoinOfferStepVariant.Over)
            FlatInJoinOfferStep.addPaired(to, from.paired)
            FlatInJoinOfferStep.endInJoinOfferStep(to)
        }
        OfferStepOfJoin.Ended -> {
            FlatInJoinOfferStep.startInJoinOfferStep(to)
            FlatInJoinOfferStep.addVariant(to, FlatInJoinOfferStepVariant.Ended)
            FlatInJoinOfferStep.endInJoinOfferStep(to)
        }
        OfferStepOfJoin.NothingToPair -> {
            FlatInJoinOfferStep.startInJoinOfferStep(to)
            FlatInJoinOfferStep.addVariant(to, FlatInJoinOfferStepVariant.NothingToPair)
            FlatInJoinOfferStep.endInJoinOfferStep(to)
        }
    }

    fun inJoinOfferRow(from: OfferRowOfJoin): Int {
        val computer = text(from.computer.text)
        val name = text(from.name)
        val state = inJoinOfferState(from.state)
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInJoinOfferRow.startInJoinOfferRow(to)
        FlatInJoinOfferRow.addComputer(to, computer)
        FlatInJoinOfferRow.addName(to, name)
        FlatInJoinOfferRow.addState(to, state)
        FlatInJoinOfferRow.addTrouble(to, trouble)
        return FlatInJoinOfferRow.endInJoinOfferRow(to)
    }

    fun inJoinOfferState(from: OfferStateOfJoin): Int = when (from) {
        OfferStateOfJoin.Waiting -> {
            FlatInJoinOfferState.startInJoinOfferState(to)
            FlatInJoinOfferState.addVariant(to, FlatInJoinOfferStateVariant.Waiting)
            FlatInJoinOfferState.endInJoinOfferState(to)
        }
        OfferStateOfJoin.Pairing -> {
            FlatInJoinOfferState.startInJoinOfferState(to)
            FlatInJoinOfferState.addVariant(to, FlatInJoinOfferStateVariant.Pairing)
            FlatInJoinOfferState.endInJoinOfferState(to)
        }
        OfferStateOfJoin.Paired -> {
            FlatInJoinOfferState.startInJoinOfferState(to)
            FlatInJoinOfferState.addVariant(to, FlatInJoinOfferStateVariant.Paired)
            FlatInJoinOfferState.endInJoinOfferState(to)
        }
        is OfferStateOfJoin.NotPaired -> {
            val why = inJoinWhyNotPaired(from.why)
            FlatInJoinOfferState.startInJoinOfferState(to)
            FlatInJoinOfferState.addVariant(to, FlatInJoinOfferStateVariant.NotPaired)
            FlatInJoinOfferState.addWhy(to, why)
            FlatInJoinOfferState.endInJoinOfferState(to)
        }
        OfferStateOfJoin.NoAnswer -> {
            FlatInJoinOfferState.startInJoinOfferState(to)
            FlatInJoinOfferState.addVariant(to, FlatInJoinOfferStateVariant.NoAnswer)
            FlatInJoinOfferState.endInJoinOfferState(to)
        }
    }

    fun inJoinWhyNotPaired(from: WhyNotPairedOfJoin): Int = when (from) {
        WhyNotPairedOfJoin.Intercepted -> {
            FlatInJoinWhyNotPaired.startInJoinWhyNotPaired(to)
            FlatInJoinWhyNotPaired.addVariant(to, FlatInJoinWhyNotPairedVariant.Intercepted)
            FlatInJoinWhyNotPaired.endInJoinWhyNotPaired(to)
        }
        WhyNotPairedOfJoin.NotAllowed -> {
            FlatInJoinWhyNotPaired.startInJoinWhyNotPaired(to)
            FlatInJoinWhyNotPaired.addVariant(to, FlatInJoinWhyNotPairedVariant.NotAllowed)
            FlatInJoinWhyNotPaired.endInJoinWhyNotPaired(to)
        }
        WhyNotPairedOfJoin.PhonesNotAccepted -> {
            FlatInJoinWhyNotPaired.startInJoinWhyNotPaired(to)
            FlatInJoinWhyNotPaired.addVariant(to, FlatInJoinWhyNotPairedVariant.PhonesNotAccepted)
            FlatInJoinWhyNotPaired.endInJoinWhyNotPaired(to)
        }
        WhyNotPairedOfJoin.NotReached -> {
            FlatInJoinWhyNotPaired.startInJoinWhyNotPaired(to)
            FlatInJoinWhyNotPaired.addVariant(to, FlatInJoinWhyNotPairedVariant.NotReached)
            FlatInJoinWhyNotPaired.endInJoinWhyNotPaired(to)
        }
        WhyNotPairedOfJoin.RanOutOfTime -> {
            FlatInJoinWhyNotPaired.startInJoinWhyNotPaired(to)
            FlatInJoinWhyNotPaired.addVariant(to, FlatInJoinWhyNotPairedVariant.RanOutOfTime)
            FlatInJoinWhyNotPaired.endInJoinWhyNotPaired(to)
        }
        WhyNotPairedOfJoin.NotInAccount -> {
            FlatInJoinWhyNotPaired.startInJoinWhyNotPaired(to)
            FlatInJoinWhyNotPaired.addVariant(to, FlatInJoinWhyNotPairedVariant.NotInAccount)
            FlatInJoinWhyNotPaired.endInJoinWhyNotPaired(to)
        }
        WhyNotPairedOfJoin.PairedAlready -> {
            FlatInJoinWhyNotPaired.startInJoinWhyNotPaired(to)
            FlatInJoinWhyNotPaired.addVariant(to, FlatInJoinWhyNotPairedVariant.PairedAlready)
            FlatInJoinWhyNotPaired.endInJoinWhyNotPaired(to)
        }
        WhyNotPairedOfJoin.Failed -> {
            FlatInJoinWhyNotPaired.startInJoinWhyNotPaired(to)
            FlatInJoinWhyNotPaired.addVariant(to, FlatInJoinWhyNotPairedVariant.Failed)
            FlatInJoinWhyNotPaired.endInJoinWhyNotPaired(to)
        }
    }

    fun inJoinLeftOut(from: LeftOutOfJoin): Int {
        val claimed = from.claimed?.let { text(it) } ?: 0
        val fingerprint = text(from.fingerprint)
        FlatInJoinLeftOut.startInJoinLeftOut(to)
        FlatInJoinLeftOut.addClaimed(to, claimed)
        FlatInJoinLeftOut.addFingerprint(to, fingerprint)
        return FlatInJoinLeftOut.endInJoinLeftOut(to)
    }

    fun inJoinAgainPage(from: AgainPageOfJoin): Int = when (from) {
        is AgainPageOfJoin.SignIn -> {
            val address = from.address?.let { text(it.text) } ?: 0
            val trouble = from.trouble?.let { inJoinTrouble(it) } ?: 0
            FlatInJoinAgainPage.startInJoinAgainPage(to)
            FlatInJoinAgainPage.addVariant(to, FlatInJoinAgainPageVariant.SignIn)
            from.underWay?.let { present { FlatInJoinAgainPage.addUnderWay(to, it.ordinal) } }
            FlatInJoinAgainPage.addAddress(to, address)
            FlatInJoinAgainPage.addTrouble(to, trouble)
            FlatInJoinAgainPage.endInJoinAgainPage(to)
        }
        is AgainPageOfJoin.EmailCode -> {
            val emailCodeAddress = text(from.address.text)
            val trouble = from.trouble?.let { inJoinTrouble(it) } ?: 0
            FlatInJoinAgainPage.startInJoinAgainPage(to)
            FlatInJoinAgainPage.addVariant(to, FlatInJoinAgainPageVariant.EmailCode)
            FlatInJoinAgainPage.addEmailCodeAddress(to, emailCodeAddress)
            FlatInJoinAgainPage.addSendAgainAt(to, from.sendAgainAt)
            FlatInJoinAgainPage.addSending(to, from.sending)
            FlatInJoinAgainPage.addChecking(to, from.checking)
            FlatInJoinAgainPage.addTrouble(to, trouble)
            FlatInJoinAgainPage.endInJoinAgainPage(to)
        }
    }
}
