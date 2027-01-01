// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.AllTold
import io.cortexkit.alfonso.bridge.AskAndroid
import io.cortexkit.alfonso.bridge.CauseOn
import io.cortexkit.alfonso.bridge.CheckFor
import io.cortexkit.alfonso.bridge.Fonso
import io.cortexkit.alfonso.bridge.GoTo
import io.cortexkit.alfonso.bridge.NextModel
import io.cortexkit.alfonso.bridge.PersonaDetails
import io.cortexkit.alfonso.bridge.StandIn
import io.cortexkit.alfonso.bridge.flat.AllTold as FlatAllTold
import io.cortexkit.alfonso.bridge.flat.AskAndroid as FlatAskAndroid
import io.cortexkit.alfonso.bridge.flat.AskAndroidVariant as FlatAskAndroidVariant
import io.cortexkit.alfonso.bridge.flat.CauseOn as FlatCauseOn
import io.cortexkit.alfonso.bridge.flat.CheckFor as FlatCheckFor
import io.cortexkit.alfonso.bridge.flat.CheckForVariant as FlatCheckForVariant
import io.cortexkit.alfonso.bridge.flat.Fonso as FlatFonso
import io.cortexkit.alfonso.bridge.flat.GoTo as FlatGoTo
import io.cortexkit.alfonso.bridge.flat.GoToVariant as FlatGoToVariant
import io.cortexkit.alfonso.bridge.flat.NextModel as FlatNextModel
import io.cortexkit.alfonso.bridge.flat.PersonaDetails as FlatPersonaDetails
import io.cortexkit.alfonso.bridge.flat.StandIn as FlatStandIn

/** Each function puts one value into the buffer and returns its place there. */
internal class FeatureDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun checkFor(from: CheckFor): Int = when (from) {
        is CheckFor.DeleteHistory -> {
            val computerName = all.views.computerName(from.computerName)
            FlatCheckFor.startCheckFor(to)
            FlatCheckFor.addVariant(to, FlatCheckForVariant.DeleteHistory)
            FlatCheckFor.addComputerName(to, computerName)
            FlatCheckFor.endCheckFor(to)
        }
    }

    fun askAndroid(from: AskAndroid): Int = when (from) {
        is AskAndroid.Passkey -> {
            val ask = all.recovery.inRecoveryAskPasskey(from.ask)
            FlatAskAndroid.startAskAndroid(to)
            FlatAskAndroid.addVariant(to, FlatAskAndroidVariant.Passkey)
            FlatAskAndroid.addAsk(to, ask)
            FlatAskAndroid.endAskAndroid(to)
        }
        is AskAndroid.SaveFile -> {
            val name = text(from.name)
            val bytes = bytes(from.bytes.bytes)
            FlatAskAndroid.startAskAndroid(to)
            FlatAskAndroid.addVariant(to, FlatAskAndroidVariant.SaveFile)
            FlatAskAndroid.addName(to, name)
            FlatAskAndroid.addBytes(to, bytes)
            FlatAskAndroid.endAskAndroid(to)
        }
        is AskAndroid.OpenFile -> {
            FlatAskAndroid.startAskAndroid(to)
            FlatAskAndroid.addVariant(to, FlatAskAndroidVariant.OpenFile)
            FlatAskAndroid.addMost(to, from.most)
            FlatAskAndroid.endAskAndroid(to)
        }
    }

    fun allTold(from: AllTold): Int {
        val asks = places(from.asks) { text(it.text) }
        val personas = places(from.personas) { personaDetails(it) }
        FlatAllTold.startAllTold(to)
        from.technical?.let { present { FlatAllTold.addTechnical(to, it.ordinal) } }
        FlatAllTold.addAsks(to, asks)
        FlatAllTold.addPersonas(to, personas)
        return FlatAllTold.endAllTold(to)
    }

    fun personaDetails(from: PersonaDetails): Int {
        val fonso = text(from.fonso.text)
        val computer = text(from.computer.text)
        val active = from.active?.let { all.wire.personaIdentity(it) } ?: 0
        val pending = from.pending?.let { all.wire.personaIdentity(it) } ?: 0
        FlatPersonaDetails.startPersonaDetails(to)
        FlatPersonaDetails.addFonso(to, fonso)
        FlatPersonaDetails.addComputer(to, computer)
        FlatPersonaDetails.addActive(to, active)
        FlatPersonaDetails.addPending(to, pending)
        return FlatPersonaDetails.endPersonaDetails(to)
    }

    fun goTo(from: GoTo): Int = when (from) {
        is GoTo.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatGoTo.startGoTo(to)
            FlatGoTo.addVariant(to, FlatGoToVariant.Fonso)
            FlatGoTo.addFonso(to, fonso)
            FlatGoTo.endGoTo(to)
        }
        is GoTo.Chat -> {
            val fonso = text(from.fonso.text)
            FlatGoTo.startGoTo(to)
            FlatGoTo.addVariant(to, FlatGoToVariant.Chat)
            FlatGoTo.addFonso(to, fonso)
            FlatGoTo.endGoTo(to)
        }
        is GoTo.Question -> {
            val question = text(from.question.text)
            FlatGoTo.startGoTo(to)
            FlatGoTo.addVariant(to, FlatGoToVariant.Question)
            FlatGoTo.addQuestion(to, question)
            FlatGoTo.endGoTo(to)
        }
        is GoTo.Approval -> {
            val computer = text(from.computer.text)
            val card = text(from.card)
            FlatGoTo.startGoTo(to)
            FlatGoTo.addVariant(to, FlatGoToVariant.Approval)
            FlatGoTo.addComputer(to, computer)
            FlatGoTo.addCard(to, card)
            FlatGoTo.endGoTo(to)
        }
        is GoTo.Removal -> {
            val computer = text(from.computer.text)
            val module = text(from.module)
            val id = text(from.id)
            FlatGoTo.startGoTo(to)
            FlatGoTo.addVariant(to, FlatGoToVariant.Removal)
            FlatGoTo.addComputer(to, computer)
            FlatGoTo.addModule(to, module)
            FlatGoTo.addId(to, id)
            FlatGoTo.endGoTo(to)
        }
        is GoTo.SignIn -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatGoTo.startGoTo(to)
            FlatGoTo.addVariant(to, FlatGoToVariant.SignIn)
            FlatGoTo.addComputer(to, computer)
            FlatGoTo.addId(to, id)
            FlatGoTo.endGoTo(to)
        }
        is GoTo.Connection -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            val seen = bytes(from.seen)
            FlatGoTo.startGoTo(to)
            FlatGoTo.addVariant(to, FlatGoToVariant.Connection)
            FlatGoTo.addComputer(to, computer)
            FlatGoTo.addId(to, id)
            FlatGoTo.addSeen(to, seen)
            FlatGoTo.endGoTo(to)
        }
        is GoTo.Web -> {
            val address = text(from.address)
            FlatGoTo.startGoTo(to)
            FlatGoTo.addVariant(to, FlatGoToVariant.Web)
            FlatGoTo.addAddress(to, address)
            FlatGoTo.endGoTo(to)
        }
    }

    fun causeOn(from: CauseOn): Int {
        val computer = all.views.computerName(from.computer)
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatCauseOn.startCauseOn(to)
        FlatCauseOn.addComputer(to, computer)
        FlatCauseOn.addTrouble(to, trouble)
        return FlatCauseOn.endCauseOn(to)
    }

    fun fonso(from: Fonso): Int {
        val id = text(from.id.text)
        val name = from.name?.let { text(it) } ?: 0
        val nameAtHome = from.nameAtHome?.let { text(it) } ?: 0
        val face = all.views.face(from.face)
        val now = all.views.whereNow(from.now)
        val chat = all.views.chatOf(from.chat)
        val project = from.project?.let { text(it) } ?: 0
        val projectId = from.projectId?.let { text(it) } ?: 0
        val row = from.row?.let { all.wire.fleetRow(it) } ?: 0
        val pause = from.pause?.let { all.views.pauseWords(it) } ?: 0
        val nextModel = from.nextModel?.let { nextModel(it) } ?: 0
        FlatFonso.startFonso(to)
        FlatFonso.addId(to, id)
        FlatFonso.addName(to, name)
        FlatFonso.addNameAtHome(to, nameAtHome)
        FlatFonso.addFace(to, face)
        from.on?.let { present { FlatFonso.addOn(to, it.number) } }
        FlatFonso.addNow(to, now)
        FlatFonso.addChat(to, chat)
        FlatFonso.addProject(to, project)
        FlatFonso.addProjectId(to, projectId)
        FlatFonso.addLeads(to, from.leads)
        FlatFonso.addRow(to, row)
        FlatFonso.addPause(to, pause)
        FlatFonso.addNextModel(to, nextModel)
        return FlatFonso.endFonso(to)
    }

    fun nextModel(from: NextModel): Int {
        val provider = text(from.provider)
        val model = text(from.model)
        val variantIt = from.variant?.let { text(it) } ?: 0
        val defaultVariant = from.defaultVariant?.let { text(it) } ?: 0
        val serviceTier = from.serviceTier?.let { text(it) } ?: 0
        val standsIn = from.standsIn?.let { standIn(it) } ?: 0
        FlatNextModel.startNextModel(to)
        FlatNextModel.addProvider(to, provider)
        FlatNextModel.addModel(to, model)
        FlatNextModel.addVariantIt(to, variantIt)
        FlatNextModel.addDefaultVariant(to, defaultVariant)
        FlatNextModel.addServiceTier(to, serviceTier)
        FlatNextModel.addStandsIn(to, standsIn)
        return FlatNextModel.endNextModel(to)
    }

    fun standIn(from: StandIn): Int {
        val requested = text(from.requested)
        val answered = text(from.answered)
        FlatStandIn.startStandIn(to)
        FlatStandIn.addRequested(to, requested)
        FlatStandIn.addAnswered(to, answered)
        return FlatStandIn.endStandIn(to)
    }
}
