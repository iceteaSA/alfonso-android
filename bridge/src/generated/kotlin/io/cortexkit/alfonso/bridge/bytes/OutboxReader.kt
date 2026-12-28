// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.InOutboxAddress as FlatInOutboxAddress
import io.cortexkit.alfonso.bridge.flat.InOutboxAwaits as FlatInOutboxAwaits
import io.cortexkit.alfonso.bridge.flat.InOutboxFileTrouble as FlatInOutboxFileTrouble
import io.cortexkit.alfonso.bridge.flat.InOutboxFileTroubleVariant as FlatInOutboxFileTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxForNow as FlatInOutboxForNow
import io.cortexkit.alfonso.bridge.flat.InOutboxForNowVariant as FlatInOutboxForNowVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxMessage as FlatInOutboxMessage
import io.cortexkit.alfonso.bridge.flat.InOutboxOffers as FlatInOutboxOffers
import io.cortexkit.alfonso.bridge.flat.InOutboxPausedBy as FlatInOutboxPausedBy
import io.cortexkit.alfonso.bridge.flat.InOutboxPausedByVariant as FlatInOutboxPausedByVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxRequestTooLong as FlatInOutboxRequestTooLong
import io.cortexkit.alfonso.bridge.flat.InOutboxRoom as FlatInOutboxRoom
import io.cortexkit.alfonso.bridge.flat.InOutboxState as FlatInOutboxState
import io.cortexkit.alfonso.bridge.flat.InOutboxStateVariant as FlatInOutboxStateVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxTo as FlatInOutboxTo
import io.cortexkit.alfonso.bridge.flat.InOutboxToVariant as FlatInOutboxToVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxWaitsFor as FlatInOutboxWaitsFor
import io.cortexkit.alfonso.bridge.flat.InOutboxWaitsForVariant as FlatInOutboxWaitsForVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxWhy as FlatInOutboxWhy
import io.cortexkit.alfonso.bridge.flat.InOutboxWhyVariant as FlatInOutboxWhyVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxWithoutEnd as FlatInOutboxWithoutEnd
import io.cortexkit.alfonso.bridge.flat.InOutboxWithoutEndVariant as FlatInOutboxWithoutEndVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.outbox.Address as AddressOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Awaits as AwaitsOfOutbox
import io.cortexkit.alfonso.bridge.outbox.FileId as FileIdOfOutbox
import io.cortexkit.alfonso.bridge.outbox.FileTrouble as FileTroubleOfOutbox
import io.cortexkit.alfonso.bridge.outbox.ForNow as ForNowOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Message as MessageOfOutbox
import io.cortexkit.alfonso.bridge.outbox.MessageId as MessageIdOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Mode as ModeOfOutbox
import io.cortexkit.alfonso.bridge.outbox.ModelEnd as ModelEndOfOutbox
import io.cortexkit.alfonso.bridge.outbox.ModelList as ModelListOfOutbox
import io.cortexkit.alfonso.bridge.outbox.NotBack as NotBackOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Offers as OffersOfOutbox
import io.cortexkit.alfonso.bridge.outbox.PausedBy as PausedByOfOutbox
import io.cortexkit.alfonso.bridge.outbox.RequestTooLong as RequestTooLongOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Room as RoomOfOutbox
import io.cortexkit.alfonso.bridge.outbox.State as StateOfOutbox
import io.cortexkit.alfonso.bridge.outbox.TakingBack as TakingBackOfOutbox
import io.cortexkit.alfonso.bridge.outbox.To as ToOfOutbox
import io.cortexkit.alfonso.bridge.outbox.WaitsFor as WaitsForOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Why as WhyOfOutbox
import io.cortexkit.alfonso.bridge.outbox.WithoutEnd as WithoutEndOfOutbox

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class OutboxReader(private val all: DownReader) {
    private val inOutboxAwaitsWithoutEnd = FlatInOutboxWithoutEnd()
    private val inOutboxForNowReplyPausedBy = FlatInOutboxPausedBy()
    private val inOutboxMessageOffers = FlatInOutboxOffers()
    private val inOutboxMessageRefusedBy = FlatInOutboxAddress()
    private val inOutboxMessageState = FlatInOutboxState()
    private val inOutboxMessageTo = FlatInOutboxTo()
    private val inOutboxMessageWentTo = FlatInOutboxAddress()
    private val inOutboxStateStoppedWhy = FlatInOutboxWhy()
    private val inOutboxStateTakenAwaits = FlatInOutboxAwaits()
    private val inOutboxStateWaitingWhat = FlatInOutboxWaitsFor()
    private val inOutboxToChatChat = FlatInOutboxAddress()
    private val inOutboxToRoomRoom = FlatInOutboxRoom()
    private val inOutboxWaitsForRefusalBy = FlatInOutboxForNow()
    private val inOutboxWhyFileWhy = FlatInOutboxFileTrouble()
    private val inOutboxWhyNoProgramHarness = FlatInProgramsProgram()
    private val inOutboxWhyProgramSwitchedOffHarness = FlatInProgramsProgram()
    private val inOutboxWhyRefusedBy = FlatInOutboxForNow()
    private val inOutboxWhyRequestTooLongSize = FlatInOutboxRequestTooLong()
    private val inOutboxWithoutEndRefusalBy = FlatInOutboxForNow()

    fun inOutboxFileTrouble(from: FlatInOutboxFileTrouble): FileTroubleOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxFileTroubleVariant.TooLarge -> FileTroubleOfOutbox.TooLarge(limit = if (from.hasLimit()) from.limit() else null)
        FlatInOutboxFileTroubleVariant.NoSpace -> FileTroubleOfOutbox.NoSpace
        FlatInOutboxFileTroubleVariant.NotTaken -> FileTroubleOfOutbox.NotTaken
        FlatInOutboxFileTroubleVariant.Damaged -> FileTroubleOfOutbox.Damaged
        FlatInOutboxFileTroubleVariant.Lost -> FileTroubleOfOutbox.Lost
        FlatInOutboxFileTroubleVariant.NotPermitted -> FileTroubleOfOutbox.NotPermitted
        FlatInOutboxFileTroubleVariant.FolderChanged -> FileTroubleOfOutbox.FolderChanged
        FlatInOutboxFileTroubleVariant.FolderUnsafe -> FileTroubleOfOutbox.FolderUnsafe
        FlatInOutboxFileTroubleVariant.NotOnThisDevice -> FileTroubleOfOutbox.NotOnThisDevice
        FlatInOutboxFileTroubleVariant.TooMany -> FileTroubleOfOutbox.TooMany
        FlatInOutboxFileTroubleVariant.TooLargeTogether -> FileTroubleOfOutbox.TooLargeTogether(limit = if (from.hasLimit()) from.limit() else null)
        else -> throw BadBytes("FileTroubleOfOutbox $variant")
    }

    fun inOutboxRequestTooLong(from: FlatInOutboxRequestTooLong): RequestTooLongOfOutbox = RequestTooLongOfOutbox(
        bytes = from.bytes(),
        maxBytes = from.maxBytes(),
    )

    fun inOutboxMessage(from: FlatInOutboxMessage): MessageOfOutbox = MessageOfOutbox(
        id = MessageIdOfOutbox(from.id()),
        firstId = MessageIdOfOutbox(from.firstId()),
        to = inOutboxTo(from.to(inOutboxMessageTo)),
        wentTo = from.wentTo(inOutboxMessageWentTo)?.let { inOutboxAddress(it) },
        refusedBy = from.refusedBy(inOutboxMessageRefusedBy)?.let { inOutboxAddress(it) },
        text = from.text(),
        files = list(from.filesLength()) { FileIdOfOutbox(from.files(it)) },
        written = from.written(),
        state = inOutboxState(from.state(inOutboxMessageState)),
        takingBack = if (from.hasTakingBack()) inOutboxTakingBack(from.takingBack()) else null,
        offers = inOutboxOffers(from.offers(inOutboxMessageOffers)),
    )

    fun inOutboxTo(from: FlatInOutboxTo): ToOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxToVariant.Fonso -> ToOfOutbox.Fonso(
            fonso = FonsoId(from.fonso()),
            mode = if (from.hasMode()) inOutboxMode(from.mode()) else null,
        )
        FlatInOutboxToVariant.Chat -> ToOfOutbox.Chat(
            chat = inOutboxAddress(from.chat(inOutboxToChatChat)),
            mode = if (from.hasMode()) inOutboxMode(from.mode()) else null,
        )
        FlatInOutboxToVariant.Room -> ToOfOutbox.Room(
            room = inOutboxRoom(from.room(inOutboxToRoomRoom)),
            urgent = from.urgent(),
            answers = if (from.hasAnswers()) from.answers() else null,
        )
        else -> throw BadBytes("ToOfOutbox $variant")
    }

    fun inOutboxMode(number: Int): ModeOfOutbox = ModeOfOutbox.entries[number]

    fun inOutboxAddress(from: FlatInOutboxAddress): AddressOfOutbox = AddressOfOutbox(
        computer = ComputerKey(from.computer()),
        harness = from.harness(),
        session = from.session(),
    )

    fun inOutboxRoom(from: FlatInOutboxRoom): RoomOfOutbox = RoomOfOutbox(
        computer = ComputerKey(from.computer()),
        room = from.room(),
    )

    fun inOutboxState(from: FlatInOutboxState): StateOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxStateVariant.OnItsWay -> StateOfOutbox.OnItsWay
        FlatInOutboxStateVariant.Waiting -> StateOfOutbox.Waiting(
            what = inOutboxWaitsFor(from.what(inOutboxStateWaitingWhat)),
            since = from.since(),
            mayHaveArrived = from.mayHaveArrived(),
        )
        FlatInOutboxStateVariant.Taken -> StateOfOutbox.Taken(
            awaits = from.awaits(inOutboxStateTakenAwaits)?.let { inOutboxAwaits(it) },
        )
        FlatInOutboxStateVariant.Stopped -> StateOfOutbox.Stopped(
            why = inOutboxWhy(from.why(inOutboxStateStoppedWhy)),
            code = from.code(),
            since = from.since(),
        )
        else -> throw BadBytes("StateOfOutbox $variant")
    }

    fun inOutboxWaitsFor(from: FlatInOutboxWaitsFor): WaitsForOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxWaitsForVariant.Computer -> WaitsForOfOutbox.Computer(computer = ComputerKey(from.computer()))
        FlatInOutboxWaitsForVariant.Service -> WaitsForOfOutbox.Service(computer = ComputerKey(from.computer()))
        FlatInOutboxWaitsForVariant.Restore -> WaitsForOfOutbox.Restore(computer = ComputerKey(from.computer()))
        FlatInOutboxWaitsForVariant.Answer -> WaitsForOfOutbox.Answer(computer = ComputerKey(from.computer()))
        FlatInOutboxWaitsForVariant.Place -> WaitsForOfOutbox.Place
        FlatInOutboxWaitsForVariant.Move -> WaitsForOfOutbox.Move
        FlatInOutboxWaitsForVariant.Agreement -> WaitsForOfOutbox.Agreement(computer = ComputerKey(from.computer()))
        FlatInOutboxWaitsForVariant.Refusal -> WaitsForOfOutbox.Refusal(
            by = inOutboxForNow(from.by(inOutboxWaitsForRefusalBy)),
            next = if (from.hasNext()) from.next() else null,
            until = if (from.hasUntil()) from.until() else null,
        )
        FlatInOutboxWaitsForVariant.Files -> WaitsForOfOutbox.Files
        FlatInOutboxWaitsForVariant.Storage -> WaitsForOfOutbox.Storage
        else -> throw BadBytes("WaitsForOfOutbox $variant")
    }

    fun inOutboxForNow(from: FlatInOutboxForNow): ForNowOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxForNowVariant.AccountLimit -> ForNowOfOutbox.AccountLimit
        FlatInOutboxForNowVariant.NoAccountNow -> ForNowOfOutbox.NoAccountNow
        FlatInOutboxForNowVariant.AccountBusy -> ForNowOfOutbox.AccountBusy
        FlatInOutboxForNowVariant.SpendCheck -> ForNowOfOutbox.SpendCheck
        FlatInOutboxForNowVariant.ModelList -> ForNowOfOutbox.ModelList(modelList = inOutboxModelList(from.modelList()))
        FlatInOutboxForNowVariant.VaultNotOpen -> ForNowOfOutbox.VaultNotOpen
        FlatInOutboxForNowVariant.Restoring -> ForNowOfOutbox.Restoring(reason = inOutboxNotBack(from.reason()), path = from.path())
        FlatInOutboxForNowVariant.ReplyPaused -> ForNowOfOutbox.ReplyPaused(by = inOutboxPausedBy(from.by(inOutboxForNowReplyPausedBy)))
        FlatInOutboxForNowVariant.Busy -> ForNowOfOutbox.Busy
        else -> throw BadBytes("ForNowOfOutbox $variant")
    }

    fun inOutboxModelList(number: Int): ModelListOfOutbox = ModelListOfOutbox.entries[number]

    fun inOutboxNotBack(number: Int): NotBackOfOutbox = NotBackOfOutbox.entries[number]

    fun inOutboxPausedBy(from: FlatInOutboxPausedBy): PausedByOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxPausedByVariant.SignIn -> PausedByOfOutbox.SignIn
        FlatInOutboxPausedByVariant.AccountLimit -> PausedByOfOutbox.AccountLimit
        FlatInOutboxPausedByVariant.SpendLimit -> PausedByOfOutbox.SpendLimit
        FlatInOutboxPausedByVariant.SpendCheck -> PausedByOfOutbox.SpendCheck
        FlatInOutboxPausedByVariant.HeldTool -> PausedByOfOutbox.HeldTool
        FlatInOutboxPausedByVariant.Restart -> PausedByOfOutbox.Restart
        FlatInOutboxPausedByVariant.Other -> PausedByOfOutbox.Other(word = from.word())
        else -> throw BadBytes("PausedByOfOutbox $variant")
    }

    fun inOutboxAwaits(from: FlatInOutboxAwaits): AwaitsOfOutbox = AwaitsOfOutbox(
        party = from.party(),
        reason = from.reason(),
        since = if (from.hasSince()) from.since() else null,
        deadline = if (from.hasDeadline()) from.deadline() else null,
        next = if (from.hasNext()) from.next() else null,
        withoutEnd = from.withoutEnd(inOutboxAwaitsWithoutEnd)?.let { inOutboxWithoutEnd(it) },
    )

    fun inOutboxWithoutEnd(from: FlatInOutboxWithoutEnd): WithoutEndOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxWithoutEndVariant.Asleep -> WithoutEndOfOutbox.Asleep
        FlatInOutboxWithoutEndVariant.Refusal -> WithoutEndOfOutbox.Refusal(by = inOutboxForNow(from.by(inOutboxWithoutEndRefusalBy)))
        else -> throw BadBytes("WithoutEndOfOutbox $variant")
    }

    fun inOutboxWhy(from: FlatInOutboxWhy): WhyOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxWhyVariant.MayHaveArrived -> WhyOfOutbox.MayHaveArrived
        FlatInOutboxWhyVariant.Refused -> WhyOfOutbox.Refused(
            by = inOutboxForNow(from.by(inOutboxWhyRefusedBy)),
            until = if (from.hasUntil()) from.until() else null,
        )
        FlatInOutboxWhyVariant.TakenBack -> WhyOfOutbox.TakenBack
        FlatInOutboxWhyVariant.TooLong -> WhyOfOutbox.TooLong
        FlatInOutboxWhyVariant.Moved -> WhyOfOutbox.Moved
        FlatInOutboxWhyVariant.NotPaired -> WhyOfOutbox.NotPaired
        FlatInOutboxWhyVariant.ChatNotRunning -> WhyOfOutbox.ChatNotRunning
        FlatInOutboxWhyVariant.Paused -> WhyOfOutbox.Paused
        FlatInOutboxWhyVariant.NoAccount -> WhyOfOutbox.NoAccount
        FlatInOutboxWhyVariant.SpendingPlacementChanged -> WhyOfOutbox.SpendingPlacementChanged
        FlatInOutboxWhyVariant.SpendCheckUnavailable -> WhyOfOutbox.SpendCheckUnavailable
        FlatInOutboxWhyVariant.NoProgram -> WhyOfOutbox.NoProgram(
            harness = from.harness(inOutboxWhyNoProgramHarness)?.let { all.programs.inProgramsProgram(it) },
            isBroken = from.isBroken(),
        )
        FlatInOutboxWhyVariant.ProgramSwitchedOff -> WhyOfOutbox.ProgramSwitchedOff(
            harness = from.harness(inOutboxWhyProgramSwitchedOffHarness)?.let { all.programs.inProgramsProgram(it) },
        )
        FlatInOutboxWhyVariant.NoFolder -> WhyOfOutbox.NoFolder(path = from.path())
        FlatInOutboxWhyVariant.NotRestored -> WhyOfOutbox.NotRestored(reason = inOutboxNotBack(from.reason()), path = from.path())
        FlatInOutboxWhyVariant.NotBackedUp -> WhyOfOutbox.NotBackedUp
        FlatInOutboxWhyVariant.WasMoving -> WhyOfOutbox.WasMoving
        FlatInOutboxWhyVariant.ModelGone -> WhyOfOutbox.ModelGone(
            end = inOutboxModelEnd(from.end()),
            provider = from.provider(),
            model = from.model(),
        )
        FlatInOutboxWhyVariant.NotDelivered -> WhyOfOutbox.NotDelivered(reason = from.notDeliveredReason())
        FlatInOutboxWhyVariant.HostRefused -> WhyOfOutbox.HostRefused(cause = from.cause())
        FlatInOutboxWhyVariant.Archived -> WhyOfOutbox.Archived
        FlatInOutboxWhyVariant.Released -> WhyOfOutbox.Released(deletedAt = if (from.hasDeletedAt()) from.deletedAt() else null)
        FlatInOutboxWhyVariant.NotAllowed -> WhyOfOutbox.NotAllowed
        FlatInOutboxWhyVariant.RunnerRefused -> WhyOfOutbox.RunnerRefused
        FlatInOutboxWhyVariant.NotChecked -> WhyOfOutbox.NotChecked
        FlatInOutboxWhyVariant.Invalid -> WhyOfOutbox.Invalid
        FlatInOutboxWhyVariant.TooLarge -> WhyOfOutbox.TooLarge
        FlatInOutboxWhyVariant.RequestTooLong -> WhyOfOutbox.RequestTooLong(
            size = inOutboxRequestTooLong(from.size(inOutboxWhyRequestTooLongSize)),
        )
        FlatInOutboxWhyVariant.IdConflict -> WhyOfOutbox.IdConflict
        FlatInOutboxWhyVariant.Files -> WhyOfOutbox.Files
        FlatInOutboxWhyVariant.File -> WhyOfOutbox.File(why = inOutboxFileTrouble(from.why(inOutboxWhyFileWhy)))
        FlatInOutboxWhyVariant.RoomEnded -> WhyOfOutbox.RoomEnded
        FlatInOutboxWhyVariant.NotInRoom -> WhyOfOutbox.NotInRoom
        FlatInOutboxWhyVariant.Unknown -> WhyOfOutbox.Unknown
        else -> throw BadBytes("WhyOfOutbox $variant")
    }

    fun inOutboxModelEnd(number: Int): ModelEndOfOutbox = ModelEndOfOutbox.entries[number]

    fun inOutboxTakingBack(number: Int): TakingBackOfOutbox = TakingBackOfOutbox.entries[number]

    fun inOutboxOffers(from: FlatInOutboxOffers): OffersOfOutbox = OffersOfOutbox(
        tryNow = from.tryNow(),
        sendAgain = from.sendAgain(),
        edit = from.edit(),
        delete = from.delete(),
        agree = from.agree(),
    )
}
