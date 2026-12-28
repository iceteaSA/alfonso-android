// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.outbox.Address as AddressOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Awaits as AwaitsOfOutbox
import io.cortexkit.alfonso.bridge.outbox.FileTrouble as FileTroubleOfOutbox
import io.cortexkit.alfonso.bridge.outbox.ForNow as ForNowOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Message as MessageOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Offers as OffersOfOutbox
import io.cortexkit.alfonso.bridge.outbox.PausedBy as PausedByOfOutbox
import io.cortexkit.alfonso.bridge.outbox.RequestTooLong as RequestTooLongOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Room as RoomOfOutbox
import io.cortexkit.alfonso.bridge.outbox.State as StateOfOutbox
import io.cortexkit.alfonso.bridge.outbox.To as ToOfOutbox
import io.cortexkit.alfonso.bridge.outbox.WaitsFor as WaitsForOfOutbox
import io.cortexkit.alfonso.bridge.outbox.Why as WhyOfOutbox
import io.cortexkit.alfonso.bridge.outbox.WithoutEnd as WithoutEndOfOutbox

/** Each function puts one value into the buffer and returns its place there. */
internal class OutboxDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inOutboxFileTrouble(from: FileTroubleOfOutbox): Int = when (from) {
        is FileTroubleOfOutbox.TooLarge -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.TooLarge)
            from.limit?.let { present { FlatInOutboxFileTrouble.addLimit(to, it) } }
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.NoSpace -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.NoSpace)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.NotTaken -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.NotTaken)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.Damaged -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.Damaged)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.Lost -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.Lost)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.NotPermitted -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.NotPermitted)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.FolderChanged -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.FolderChanged)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.FolderUnsafe -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.FolderUnsafe)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.NotOnThisDevice -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.NotOnThisDevice)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.TooMany -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.TooMany)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        is FileTroubleOfOutbox.TooLargeTogether -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.TooLargeTogether)
            from.limit?.let { present { FlatInOutboxFileTrouble.addLimit(to, it) } }
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
    }

    fun inOutboxRequestTooLong(from: RequestTooLongOfOutbox): Int {
        FlatInOutboxRequestTooLong.startInOutboxRequestTooLong(to)
        FlatInOutboxRequestTooLong.addBytes(to, from.bytes)
        FlatInOutboxRequestTooLong.addMaxBytes(to, from.maxBytes)
        return FlatInOutboxRequestTooLong.endInOutboxRequestTooLong(to)
    }

    fun inOutboxMessage(from: MessageOfOutbox): Int {
        val id = text(from.id.text)
        val firstId = text(from.firstId.text)
        val itsTo = inOutboxTo(from.to)
        val wentTo = from.wentTo?.let { inOutboxAddress(it) } ?: 0
        val refusedBy = from.refusedBy?.let { inOutboxAddress(it) } ?: 0
        val text = text(from.text)
        val files = places(from.files) { text(it.text) }
        val state = inOutboxState(from.state)
        val offers = inOutboxOffers(from.offers)
        FlatInOutboxMessage.startInOutboxMessage(to)
        FlatInOutboxMessage.addId(to, id)
        FlatInOutboxMessage.addFirstId(to, firstId)
        FlatInOutboxMessage.addTo(to, itsTo)
        FlatInOutboxMessage.addWentTo(to, wentTo)
        FlatInOutboxMessage.addRefusedBy(to, refusedBy)
        FlatInOutboxMessage.addText(to, text)
        FlatInOutboxMessage.addFiles(to, files)
        FlatInOutboxMessage.addWritten(to, from.written)
        FlatInOutboxMessage.addState(to, state)
        from.takingBack?.let { present { FlatInOutboxMessage.addTakingBack(to, it.ordinal) } }
        FlatInOutboxMessage.addOffers(to, offers)
        return FlatInOutboxMessage.endInOutboxMessage(to)
    }

    fun inOutboxTo(from: ToOfOutbox): Int = when (from) {
        is ToOfOutbox.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatInOutboxTo.startInOutboxTo(to)
            FlatInOutboxTo.addVariant(to, FlatInOutboxToVariant.Fonso)
            FlatInOutboxTo.addFonso(to, fonso)
            from.mode?.let { present { FlatInOutboxTo.addMode(to, it.ordinal) } }
            FlatInOutboxTo.endInOutboxTo(to)
        }
        is ToOfOutbox.Chat -> {
            val chat = inOutboxAddress(from.chat)
            FlatInOutboxTo.startInOutboxTo(to)
            FlatInOutboxTo.addVariant(to, FlatInOutboxToVariant.Chat)
            FlatInOutboxTo.addChat(to, chat)
            from.mode?.let { present { FlatInOutboxTo.addMode(to, it.ordinal) } }
            FlatInOutboxTo.endInOutboxTo(to)
        }
        is ToOfOutbox.Room -> {
            val room = inOutboxRoom(from.room)
            FlatInOutboxTo.startInOutboxTo(to)
            FlatInOutboxTo.addVariant(to, FlatInOutboxToVariant.Room)
            FlatInOutboxTo.addRoom(to, room)
            FlatInOutboxTo.addUrgent(to, from.urgent)
            from.answers?.let { present { FlatInOutboxTo.addAnswers(to, it) } }
            FlatInOutboxTo.endInOutboxTo(to)
        }
    }

    fun inOutboxAddress(from: AddressOfOutbox): Int {
        val computer = text(from.computer.text)
        val harness = text(from.harness)
        val session = text(from.session)
        FlatInOutboxAddress.startInOutboxAddress(to)
        FlatInOutboxAddress.addComputer(to, computer)
        FlatInOutboxAddress.addHarness(to, harness)
        FlatInOutboxAddress.addSession(to, session)
        return FlatInOutboxAddress.endInOutboxAddress(to)
    }

    fun inOutboxRoom(from: RoomOfOutbox): Int {
        val computer = text(from.computer.text)
        val room = text(from.room)
        FlatInOutboxRoom.startInOutboxRoom(to)
        FlatInOutboxRoom.addComputer(to, computer)
        FlatInOutboxRoom.addRoom(to, room)
        return FlatInOutboxRoom.endInOutboxRoom(to)
    }

    fun inOutboxState(from: StateOfOutbox): Int = when (from) {
        StateOfOutbox.OnItsWay -> {
            FlatInOutboxState.startInOutboxState(to)
            FlatInOutboxState.addVariant(to, FlatInOutboxStateVariant.OnItsWay)
            FlatInOutboxState.endInOutboxState(to)
        }
        is StateOfOutbox.Waiting -> {
            val what = inOutboxWaitsFor(from.what)
            FlatInOutboxState.startInOutboxState(to)
            FlatInOutboxState.addVariant(to, FlatInOutboxStateVariant.Waiting)
            FlatInOutboxState.addWhat(to, what)
            FlatInOutboxState.addSince(to, from.since)
            FlatInOutboxState.addMayHaveArrived(to, from.mayHaveArrived)
            FlatInOutboxState.endInOutboxState(to)
        }
        is StateOfOutbox.Taken -> {
            val awaits = from.awaits?.let { inOutboxAwaits(it) } ?: 0
            FlatInOutboxState.startInOutboxState(to)
            FlatInOutboxState.addVariant(to, FlatInOutboxStateVariant.Taken)
            FlatInOutboxState.addAwaits(to, awaits)
            FlatInOutboxState.endInOutboxState(to)
        }
        is StateOfOutbox.Stopped -> {
            val why = inOutboxWhy(from.why)
            val code = from.code?.let { text(it) } ?: 0
            FlatInOutboxState.startInOutboxState(to)
            FlatInOutboxState.addVariant(to, FlatInOutboxStateVariant.Stopped)
            FlatInOutboxState.addWhy(to, why)
            FlatInOutboxState.addCode(to, code)
            FlatInOutboxState.addSince(to, from.since)
            FlatInOutboxState.endInOutboxState(to)
        }
    }

    fun inOutboxWaitsFor(from: WaitsForOfOutbox): Int = when (from) {
        is WaitsForOfOutbox.Computer -> {
            val computer = text(from.computer.text)
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Computer)
            FlatInOutboxWaitsFor.addComputer(to, computer)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        is WaitsForOfOutbox.Service -> {
            val computer = text(from.computer.text)
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Service)
            FlatInOutboxWaitsFor.addComputer(to, computer)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        is WaitsForOfOutbox.Restore -> {
            val computer = text(from.computer.text)
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Restore)
            FlatInOutboxWaitsFor.addComputer(to, computer)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        is WaitsForOfOutbox.Answer -> {
            val computer = text(from.computer.text)
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Answer)
            FlatInOutboxWaitsFor.addComputer(to, computer)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        WaitsForOfOutbox.Place -> {
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Place)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        WaitsForOfOutbox.Move -> {
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Move)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        is WaitsForOfOutbox.Agreement -> {
            val computer = text(from.computer.text)
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Agreement)
            FlatInOutboxWaitsFor.addComputer(to, computer)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        is WaitsForOfOutbox.Refusal -> {
            val by = inOutboxForNow(from.by)
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Refusal)
            FlatInOutboxWaitsFor.addBy(to, by)
            from.next?.let { present { FlatInOutboxWaitsFor.addNext(to, it) } }
            from.until?.let { present { FlatInOutboxWaitsFor.addUntil(to, it) } }
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        WaitsForOfOutbox.Files -> {
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Files)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
        WaitsForOfOutbox.Storage -> {
            FlatInOutboxWaitsFor.startInOutboxWaitsFor(to)
            FlatInOutboxWaitsFor.addVariant(to, FlatInOutboxWaitsForVariant.Storage)
            FlatInOutboxWaitsFor.endInOutboxWaitsFor(to)
        }
    }

    fun inOutboxForNow(from: ForNowOfOutbox): Int = when (from) {
        ForNowOfOutbox.AccountLimit -> {
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.AccountLimit)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
        ForNowOfOutbox.NoAccountNow -> {
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.NoAccountNow)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
        ForNowOfOutbox.AccountBusy -> {
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.AccountBusy)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
        ForNowOfOutbox.SpendCheck -> {
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.SpendCheck)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
        is ForNowOfOutbox.ModelList -> {
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.ModelList)
            FlatInOutboxForNow.addModelList(to, from.modelList.ordinal)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
        ForNowOfOutbox.VaultNotOpen -> {
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.VaultNotOpen)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
        is ForNowOfOutbox.Restoring -> {
            val path = from.path?.let { text(it) } ?: 0
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.Restoring)
            FlatInOutboxForNow.addReason(to, from.reason.ordinal)
            FlatInOutboxForNow.addPath(to, path)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
        is ForNowOfOutbox.ReplyPaused -> {
            val by = inOutboxPausedBy(from.by)
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.ReplyPaused)
            FlatInOutboxForNow.addBy(to, by)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
        ForNowOfOutbox.Busy -> {
            FlatInOutboxForNow.startInOutboxForNow(to)
            FlatInOutboxForNow.addVariant(to, FlatInOutboxForNowVariant.Busy)
            FlatInOutboxForNow.endInOutboxForNow(to)
        }
    }

    fun inOutboxPausedBy(from: PausedByOfOutbox): Int = when (from) {
        PausedByOfOutbox.SignIn -> {
            FlatInOutboxPausedBy.startInOutboxPausedBy(to)
            FlatInOutboxPausedBy.addVariant(to, FlatInOutboxPausedByVariant.SignIn)
            FlatInOutboxPausedBy.endInOutboxPausedBy(to)
        }
        PausedByOfOutbox.AccountLimit -> {
            FlatInOutboxPausedBy.startInOutboxPausedBy(to)
            FlatInOutboxPausedBy.addVariant(to, FlatInOutboxPausedByVariant.AccountLimit)
            FlatInOutboxPausedBy.endInOutboxPausedBy(to)
        }
        PausedByOfOutbox.SpendLimit -> {
            FlatInOutboxPausedBy.startInOutboxPausedBy(to)
            FlatInOutboxPausedBy.addVariant(to, FlatInOutboxPausedByVariant.SpendLimit)
            FlatInOutboxPausedBy.endInOutboxPausedBy(to)
        }
        PausedByOfOutbox.SpendCheck -> {
            FlatInOutboxPausedBy.startInOutboxPausedBy(to)
            FlatInOutboxPausedBy.addVariant(to, FlatInOutboxPausedByVariant.SpendCheck)
            FlatInOutboxPausedBy.endInOutboxPausedBy(to)
        }
        PausedByOfOutbox.HeldTool -> {
            FlatInOutboxPausedBy.startInOutboxPausedBy(to)
            FlatInOutboxPausedBy.addVariant(to, FlatInOutboxPausedByVariant.HeldTool)
            FlatInOutboxPausedBy.endInOutboxPausedBy(to)
        }
        PausedByOfOutbox.Restart -> {
            FlatInOutboxPausedBy.startInOutboxPausedBy(to)
            FlatInOutboxPausedBy.addVariant(to, FlatInOutboxPausedByVariant.Restart)
            FlatInOutboxPausedBy.endInOutboxPausedBy(to)
        }
        is PausedByOfOutbox.Other -> {
            val word = from.word?.let { text(it) } ?: 0
            FlatInOutboxPausedBy.startInOutboxPausedBy(to)
            FlatInOutboxPausedBy.addVariant(to, FlatInOutboxPausedByVariant.Other)
            FlatInOutboxPausedBy.addWord(to, word)
            FlatInOutboxPausedBy.endInOutboxPausedBy(to)
        }
    }

    fun inOutboxAwaits(from: AwaitsOfOutbox): Int {
        val party = text(from.party)
        val reason = text(from.reason)
        val withoutEnd = from.withoutEnd?.let { inOutboxWithoutEnd(it) } ?: 0
        FlatInOutboxAwaits.startInOutboxAwaits(to)
        FlatInOutboxAwaits.addParty(to, party)
        FlatInOutboxAwaits.addReason(to, reason)
        from.since?.let { present { FlatInOutboxAwaits.addSince(to, it) } }
        from.deadline?.let { present { FlatInOutboxAwaits.addDeadline(to, it) } }
        from.next?.let { present { FlatInOutboxAwaits.addNext(to, it) } }
        FlatInOutboxAwaits.addWithoutEnd(to, withoutEnd)
        return FlatInOutboxAwaits.endInOutboxAwaits(to)
    }

    fun inOutboxWithoutEnd(from: WithoutEndOfOutbox): Int = when (from) {
        WithoutEndOfOutbox.Asleep -> {
            FlatInOutboxWithoutEnd.startInOutboxWithoutEnd(to)
            FlatInOutboxWithoutEnd.addVariant(to, FlatInOutboxWithoutEndVariant.Asleep)
            FlatInOutboxWithoutEnd.endInOutboxWithoutEnd(to)
        }
        is WithoutEndOfOutbox.Refusal -> {
            val by = inOutboxForNow(from.by)
            FlatInOutboxWithoutEnd.startInOutboxWithoutEnd(to)
            FlatInOutboxWithoutEnd.addVariant(to, FlatInOutboxWithoutEndVariant.Refusal)
            FlatInOutboxWithoutEnd.addBy(to, by)
            FlatInOutboxWithoutEnd.endInOutboxWithoutEnd(to)
        }
    }

    fun inOutboxWhy(from: WhyOfOutbox): Int = when (from) {
        WhyOfOutbox.MayHaveArrived -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.MayHaveArrived)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.Refused -> {
            val by = inOutboxForNow(from.by)
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.Refused)
            FlatInOutboxWhy.addBy(to, by)
            from.until?.let { present { FlatInOutboxWhy.addUntil(to, it) } }
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.TakenBack -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.TakenBack)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.TooLong -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.TooLong)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.Moved -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.Moved)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.NotPaired -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NotPaired)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.ChatNotRunning -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.ChatNotRunning)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.Paused -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.Paused)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.NoAccount -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NoAccount)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.SpendingPlacementChanged -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.SpendingPlacementChanged)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.SpendCheckUnavailable -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.SpendCheckUnavailable)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.NoProgram -> {
            val harness = from.harness?.let { all.programs.inProgramsProgram(it) } ?: 0
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NoProgram)
            FlatInOutboxWhy.addHarness(to, harness)
            FlatInOutboxWhy.addIsBroken(to, from.isBroken)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.ProgramSwitchedOff -> {
            val harness = from.harness?.let { all.programs.inProgramsProgram(it) } ?: 0
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.ProgramSwitchedOff)
            FlatInOutboxWhy.addHarness(to, harness)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.NoFolder -> {
            val path = from.path?.let { text(it) } ?: 0
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NoFolder)
            FlatInOutboxWhy.addPath(to, path)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.NotRestored -> {
            val path = from.path?.let { text(it) } ?: 0
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NotRestored)
            FlatInOutboxWhy.addReason(to, from.reason.ordinal)
            FlatInOutboxWhy.addPath(to, path)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.NotBackedUp -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NotBackedUp)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.WasMoving -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.WasMoving)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.ModelGone -> {
            val provider = from.provider?.let { text(it) } ?: 0
            val model = from.model?.let { text(it) } ?: 0
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.ModelGone)
            FlatInOutboxWhy.addEnd(to, from.end.ordinal)
            FlatInOutboxWhy.addProvider(to, provider)
            FlatInOutboxWhy.addModel(to, model)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.NotDelivered -> {
            val notDeliveredReason = from.reason?.let { text(it) } ?: 0
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NotDelivered)
            FlatInOutboxWhy.addNotDeliveredReason(to, notDeliveredReason)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.HostRefused -> {
            val cause = from.cause?.let { text(it) } ?: 0
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.HostRefused)
            FlatInOutboxWhy.addCause(to, cause)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.Archived -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.Archived)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.Released -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.Released)
            from.deletedAt?.let { present { FlatInOutboxWhy.addDeletedAt(to, it) } }
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.NotAllowed -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NotAllowed)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.RunnerRefused -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.RunnerRefused)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.NotChecked -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NotChecked)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.Invalid -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.Invalid)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.TooLarge -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.TooLarge)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.RequestTooLong -> {
            val size = inOutboxRequestTooLong(from.size)
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.RequestTooLong)
            FlatInOutboxWhy.addSize(to, size)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.IdConflict -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.IdConflict)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.Files -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.Files)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        is WhyOfOutbox.File -> {
            val why = inOutboxFileTrouble(from.why)
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.File)
            FlatInOutboxWhy.addWhy(to, why)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.RoomEnded -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.RoomEnded)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.NotInRoom -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.NotInRoom)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
        WhyOfOutbox.Unknown -> {
            FlatInOutboxWhy.startInOutboxWhy(to)
            FlatInOutboxWhy.addVariant(to, FlatInOutboxWhyVariant.Unknown)
            FlatInOutboxWhy.endInOutboxWhy(to)
        }
    }

    fun inOutboxOffers(from: OffersOfOutbox): Int {
        FlatInOutboxOffers.startInOutboxOffers(to)
        FlatInOutboxOffers.addTryNow(to, from.tryNow)
        FlatInOutboxOffers.addSendAgain(to, from.sendAgain)
        FlatInOutboxOffers.addEdit(to, from.edit)
        FlatInOutboxOffers.addDelete(to, from.delete)
        FlatInOutboxOffers.addAgree(to, from.agree)
        return FlatInOutboxOffers.endInOutboxOffers(to)
    }
}
