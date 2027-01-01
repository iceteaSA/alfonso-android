// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.AllTold
import io.cortexkit.alfonso.bridge.AskAndroid
import io.cortexkit.alfonso.bridge.CauseOn
import io.cortexkit.alfonso.bridge.CheckFor
import io.cortexkit.alfonso.bridge.ComputerId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Fonso
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.GoTo
import io.cortexkit.alfonso.bridge.NextModel
import io.cortexkit.alfonso.bridge.PersonaDetails
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Sentence
import io.cortexkit.alfonso.bridge.StandIn
import io.cortexkit.alfonso.bridge.Technical
import io.cortexkit.alfonso.bridge.WipedBytes
import io.cortexkit.alfonso.bridge.flat.AllTold as FlatAllTold
import io.cortexkit.alfonso.bridge.flat.AskAndroid as FlatAskAndroid
import io.cortexkit.alfonso.bridge.flat.AskAndroidVariant as FlatAskAndroidVariant
import io.cortexkit.alfonso.bridge.flat.CauseOn as FlatCauseOn
import io.cortexkit.alfonso.bridge.flat.ChatOf as FlatChatOf
import io.cortexkit.alfonso.bridge.flat.CheckFor as FlatCheckFor
import io.cortexkit.alfonso.bridge.flat.CheckForVariant as FlatCheckForVariant
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.Face as FlatFace
import io.cortexkit.alfonso.bridge.flat.FleetRow as FlatFleetRow
import io.cortexkit.alfonso.bridge.flat.Fonso as FlatFonso
import io.cortexkit.alfonso.bridge.flat.GoTo as FlatGoTo
import io.cortexkit.alfonso.bridge.flat.GoToVariant as FlatGoToVariant
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
import io.cortexkit.alfonso.bridge.flat.InRecoveryAskPasskey as FlatInRecoveryAskPasskey
import io.cortexkit.alfonso.bridge.flat.NextModel as FlatNextModel
import io.cortexkit.alfonso.bridge.flat.PauseWords as FlatPauseWords
import io.cortexkit.alfonso.bridge.flat.PersonaDetails as FlatPersonaDetails
import io.cortexkit.alfonso.bridge.flat.PersonaIdentity as FlatPersonaIdentity
import io.cortexkit.alfonso.bridge.flat.StandIn as FlatStandIn
import io.cortexkit.alfonso.bridge.flat.WhereNow as FlatWhereNow

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class FeatureReader(private val all: DownReader) {
    private val allToldPersonas = FlatPersonaDetails()
    private val askAndroidPasskeyAsk = FlatInRecoveryAskPasskey()
    private val causeOnComputer = FlatComputerName()
    private val causeOnTrouble = FlatInCausesTrouble()
    private val checkForDeleteHistoryComputerName = FlatComputerName()
    private val fonsoChat = FlatChatOf()
    private val fonsoFace = FlatFace()
    private val fonsoNextModel = FlatNextModel()
    private val fonsoNow = FlatWhereNow()
    private val fonsoPause = FlatPauseWords()
    private val fonsoRow = FlatFleetRow()
    private val nextModelStandsIn = FlatStandIn()
    private val personaDetailsActive = FlatPersonaIdentity()
    private val personaDetailsPending = FlatPersonaIdentity()

    fun checkFor(from: FlatCheckFor): CheckFor = when (val variant = from.variant()) {
        FlatCheckForVariant.DeleteHistory -> CheckFor.DeleteHistory(
            computerName = all.views.computerName(from.computerName(checkForDeleteHistoryComputerName)),
        )
        else -> throw BadBytes("CheckFor $variant")
    }

    fun askAndroid(from: FlatAskAndroid): AskAndroid = when (val variant = from.variant()) {
        FlatAskAndroidVariant.Passkey -> AskAndroid.Passkey(
            ask = all.recovery.inRecoveryAskPasskey(from.ask(askAndroidPasskeyAsk)),
        )
        FlatAskAndroidVariant.SaveFile -> AskAndroid.SaveFile(
            name = from.name(),
            bytes = WipedBytes(bytes(from.bytesAsByteBuffer())),
        )
        FlatAskAndroidVariant.OpenFile -> AskAndroid.OpenFile(most = from.most())
        else -> throw BadBytes("AskAndroid $variant")
    }

    fun sentence(number: Int): Sentence = Sentence.entries[number]

    fun allTold(from: FlatAllTold): AllTold = AllTold(
        technical = if (from.hasTechnical()) technical(from.technical()) else null,
        asks = list(from.asksLength()) { ComputerKey(from.asks(it)) },
        personas = list(from.personasLength()) { personaDetails(from.personas(allToldPersonas, it)) },
    )

    fun technical(number: Int): Technical = Technical.entries[number]

    fun personaDetails(from: FlatPersonaDetails): PersonaDetails = PersonaDetails(
        fonso = FonsoId(from.fonso()),
        computer = ComputerKey(from.computer()),
        active = from.active(personaDetailsActive)?.let { all.wire.personaIdentity(it) },
        pending = from.pending(personaDetailsPending)?.let { all.wire.personaIdentity(it) },
    )

    fun goTo(from: FlatGoTo): GoTo = when (val variant = from.variant()) {
        FlatGoToVariant.Fonso -> GoTo.Fonso(fonso = FonsoId(from.fonso()))
        FlatGoToVariant.Chat -> GoTo.Chat(fonso = FonsoId(from.fonso()))
        FlatGoToVariant.Question -> GoTo.Question(question = QuestionId(from.question()))
        FlatGoToVariant.Approval -> GoTo.Approval(computer = ComputerKey(from.computer()), card = from.card())
        FlatGoToVariant.Removal -> GoTo.Removal(
            computer = ComputerKey(from.computer()),
            module = from.module(),
            id = from.id(),
        )
        FlatGoToVariant.SignIn -> GoTo.SignIn(computer = ComputerKey(from.computer()), id = from.id())
        FlatGoToVariant.Connection -> GoTo.Connection(
            computer = ComputerKey(from.computer()),
            id = from.id(),
            seen = bytes(from.seenAsByteBuffer()),
        )
        FlatGoToVariant.Web -> GoTo.Web(address = from.address())
        else -> throw BadBytes("GoTo $variant")
    }

    fun causeOn(from: FlatCauseOn): CauseOn = CauseOn(
        computer = all.views.computerName(from.computer(causeOnComputer)),
        trouble = all.causes.inCausesTrouble(from.trouble(causeOnTrouble)),
    )

    fun fonso(from: FlatFonso): Fonso = Fonso(
        id = FonsoId(from.id()),
        name = from.name(),
        nameAtHome = from.nameAtHome(),
        face = all.views.face(from.face(fonsoFace)),
        on = if (from.hasOn()) ComputerId(from.on()) else null,
        now = all.views.whereNow(from.now(fonsoNow)),
        chat = all.views.chatOf(from.chat(fonsoChat)),
        project = from.project(),
        projectId = from.projectId(),
        leads = from.leads(),
        row = from.row(fonsoRow)?.let { all.wire.fleetRow(it) },
        pause = from.pause(fonsoPause)?.let { all.views.pauseWords(it) },
        nextModel = from.nextModel(fonsoNextModel)?.let { nextModel(it) },
    )

    fun nextModel(from: FlatNextModel): NextModel = NextModel(
        provider = from.provider(),
        model = from.model(),
        variant = from.variantIt(),
        defaultVariant = from.defaultVariant(),
        serviceTier = from.serviceTier(),
        standsIn = from.standsIn(nextModelStandsIn)?.let { standIn(it) },
    )

    fun standIn(from: FlatStandIn): StandIn = StandIn(
        requested = from.requested(),
        answered = from.answered(),
    )
}
