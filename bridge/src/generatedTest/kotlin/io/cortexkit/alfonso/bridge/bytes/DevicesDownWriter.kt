// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.devices.AdditionRow as AdditionRowOfDevices
import io.cortexkit.alfonso.bridge.devices.Approvals as ApprovalsOfDevices
import io.cortexkit.alfonso.bridge.devices.CardId as CardIdOfDevices
import io.cortexkit.alfonso.bridge.devices.CardRow as CardRowOfDevices
import io.cortexkit.alfonso.bridge.devices.Deletion as DeletionOfDevices
import io.cortexkit.alfonso.bridge.devices.DeletionStands as DeletionStandsOfDevices
import io.cortexkit.alfonso.bridge.devices.DisplayedActions as DisplayedActionsOfDevices
import io.cortexkit.alfonso.bridge.devices.Ended as EndedOfDevices
import io.cortexkit.alfonso.bridge.devices.Entry as EntryOfDevices
import io.cortexkit.alfonso.bridge.devices.OtherConnection as OtherConnectionOfDevices
import io.cortexkit.alfonso.bridge.devices.Page as PageOfDevices
import io.cortexkit.alfonso.bridge.devices.Place as PlaceOfDevices
import io.cortexkit.alfonso.bridge.devices.RemovalPage as RemovalPageOfDevices
import io.cortexkit.alfonso.bridge.devices.RemovalSheet as RemovalSheetOfDevices
import io.cortexkit.alfonso.bridge.devices.Replaced as ReplacedOfDevices
import io.cortexkit.alfonso.bridge.devices.Row as RowOfDevices
import io.cortexkit.alfonso.bridge.devices.Section as SectionOfDevices
import io.cortexkit.alfonso.bridge.devices.SetUpLine as SetUpLineOfDevices
import io.cortexkit.alfonso.bridge.devices.Sheet as SheetOfDevices
import io.cortexkit.alfonso.bridge.devices.Silence as SilenceOfDevices
import io.cortexkit.alfonso.bridge.devices.Start as StartOfDevices
import io.cortexkit.alfonso.bridge.devices.State as StateOfDevices
import io.cortexkit.alfonso.bridge.flat.InDevicesAdditionRow as FlatInDevicesAdditionRow
import io.cortexkit.alfonso.bridge.flat.InDevicesApprovals as FlatInDevicesApprovals
import io.cortexkit.alfonso.bridge.flat.InDevicesCardId as FlatInDevicesCardId
import io.cortexkit.alfonso.bridge.flat.InDevicesCardRow as FlatInDevicesCardRow
import io.cortexkit.alfonso.bridge.flat.InDevicesDeletion as FlatInDevicesDeletion
import io.cortexkit.alfonso.bridge.flat.InDevicesDeletionStands as FlatInDevicesDeletionStands
import io.cortexkit.alfonso.bridge.flat.InDevicesDeletionStandsVariant as FlatInDevicesDeletionStandsVariant
import io.cortexkit.alfonso.bridge.flat.InDevicesDisplayedActions as FlatInDevicesDisplayedActions
import io.cortexkit.alfonso.bridge.flat.InDevicesEnded as FlatInDevicesEnded
import io.cortexkit.alfonso.bridge.flat.InDevicesEndedVariant as FlatInDevicesEndedVariant
import io.cortexkit.alfonso.bridge.flat.InDevicesEntry as FlatInDevicesEntry
import io.cortexkit.alfonso.bridge.flat.InDevicesEntryVariant as FlatInDevicesEntryVariant
import io.cortexkit.alfonso.bridge.flat.InDevicesOtherConnection as FlatInDevicesOtherConnection
import io.cortexkit.alfonso.bridge.flat.InDevicesPage as FlatInDevicesPage
import io.cortexkit.alfonso.bridge.flat.InDevicesPlace as FlatInDevicesPlace
import io.cortexkit.alfonso.bridge.flat.InDevicesPlaceVariant as FlatInDevicesPlaceVariant
import io.cortexkit.alfonso.bridge.flat.InDevicesRemovalPage as FlatInDevicesRemovalPage
import io.cortexkit.alfonso.bridge.flat.InDevicesRemovalSheet as FlatInDevicesRemovalSheet
import io.cortexkit.alfonso.bridge.flat.InDevicesReplaced as FlatInDevicesReplaced
import io.cortexkit.alfonso.bridge.flat.InDevicesRow as FlatInDevicesRow
import io.cortexkit.alfonso.bridge.flat.InDevicesRowVariant as FlatInDevicesRowVariant
import io.cortexkit.alfonso.bridge.flat.InDevicesSection as FlatInDevicesSection
import io.cortexkit.alfonso.bridge.flat.InDevicesSetUpLine as FlatInDevicesSetUpLine
import io.cortexkit.alfonso.bridge.flat.InDevicesSetUpLineVariant as FlatInDevicesSetUpLineVariant
import io.cortexkit.alfonso.bridge.flat.InDevicesSheet as FlatInDevicesSheet
import io.cortexkit.alfonso.bridge.flat.InDevicesSilence as FlatInDevicesSilence
import io.cortexkit.alfonso.bridge.flat.InDevicesStart as FlatInDevicesStart
import io.cortexkit.alfonso.bridge.flat.InDevicesState as FlatInDevicesState
import io.cortexkit.alfonso.bridge.flat.InDevicesStateVariant as FlatInDevicesStateVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class DevicesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inDevicesRemovalSheet(from: RemovalSheetOfDevices): Int {
        val actions = inDevicesDisplayedActions(from.actions)
        val rendered = inDevicesRemovalPage(from.rendered)
        FlatInDevicesRemovalSheet.startInDevicesRemovalSheet(to)
        FlatInDevicesRemovalSheet.addActions(to, actions)
        FlatInDevicesRemovalSheet.addRendered(to, rendered)
        FlatInDevicesRemovalSheet.addPrimary(to, from.primary.ordinal)
        FlatInDevicesRemovalSheet.addDismissal(to, from.dismissal.ordinal)
        FlatInDevicesRemovalSheet.addLossFacts(to, from.lossFacts.ordinal)
        FlatInDevicesRemovalSheet.addOpenChecklist(to, from.openChecklist)
        return FlatInDevicesRemovalSheet.endInDevicesRemovalSheet(to)
    }

    fun inDevicesDisplayedActions(from: DisplayedActionsOfDevices): Int {
        val sheet = inDevicesSheet(from.sheet)
        FlatInDevicesDisplayedActions.startInDevicesDisplayedActions(to)
        FlatInDevicesDisplayedActions.addSheet(to, sheet)
        FlatInDevicesDisplayedActions.addRevision(to, from.revision)
        return FlatInDevicesDisplayedActions.endInDevicesDisplayedActions(to)
    }

    fun inDevicesSheet(from: SheetOfDevices): Int {
        FlatInDevicesSheet.startInDevicesSheet(to)
        FlatInDevicesSheet.addAccount(to, from.account)
        FlatInDevicesSheet.addId(to, from.id)
        return FlatInDevicesSheet.endInDevicesSheet(to)
    }

    fun inDevicesRemovalPage(from: RemovalPageOfDevices): Int {
        val page = all.removecomputer.inRemovecomputerPage(from.page)
        val others = places(from.others) { inDevicesOtherConnection(it) }
        FlatInDevicesRemovalPage.startInDevicesRemovalPage(to)
        FlatInDevicesRemovalPage.addPage(to, page)
        FlatInDevicesRemovalPage.addOthers(to, others)
        return FlatInDevicesRemovalPage.endInDevicesRemovalPage(to)
    }

    fun inDevicesOtherConnection(from: OtherConnectionOfDevices): Int {
        val name = from.name?.let { text(it) } ?: 0
        val keyMark = from.keyMark?.let { text(it) } ?: 0
        FlatInDevicesOtherConnection.startInDevicesOtherConnection(to)
        FlatInDevicesOtherConnection.addName(to, name)
        FlatInDevicesOtherConnection.addPlatform(to, from.platform.ordinal)
        FlatInDevicesOtherConnection.addLastSeenMs(to, from.lastSeenMs)
        FlatInDevicesOtherConnection.addKeyMark(to, keyMark)
        FlatInDevicesOtherConnection.addHandle(to, from.handle)
        return FlatInDevicesOtherConnection.endInDevicesOtherConnection(to)
    }

    fun inDevicesSection(from: SectionOfDevices): Int {
        val rows = places(from.rows) { inDevicesRow(it) }
        FlatInDevicesSection.startInDevicesSection(to)
        FlatInDevicesSection.addRows(to, rows)
        FlatInDevicesSection.addCount(to, from.count)
        FlatInDevicesSection.addCheck(to, from.check.ordinal)
        FlatInDevicesSection.addNothingWaits(to, from.nothingWaits)
        return FlatInDevicesSection.endInDevicesSection(to)
    }

    fun inDevicesRow(from: RowOfDevices): Int = when (from) {
        RowOfDevices.Deletion -> {
            FlatInDevicesRow.startInDevicesRow(to)
            FlatInDevicesRow.addVariant(to, FlatInDevicesRowVariant.Deletion)
            FlatInDevicesRow.endInDevicesRow(to)
        }
        is RowOfDevices.Card -> {
            val row = inDevicesCardRow(from.row)
            FlatInDevicesRow.startInDevicesRow(to)
            FlatInDevicesRow.addVariant(to, FlatInDevicesRowVariant.Card)
            FlatInDevicesRow.addRow(to, row)
            FlatInDevicesRow.endInDevicesRow(to)
        }
        is RowOfDevices.Unreadable -> {
            val id = from.id?.let { text(it) } ?: 0
            FlatInDevicesRow.startInDevicesRow(to)
            FlatInDevicesRow.addVariant(to, FlatInDevicesRowVariant.Unreadable)
            FlatInDevicesRow.addKind(to, from.kind.ordinal)
            FlatInDevicesRow.addId(to, id)
            FlatInDevicesRow.endInDevicesRow(to)
        }
        is RowOfDevices.Addition -> {
            val additionRow = inDevicesAdditionRow(from.additionRow)
            FlatInDevicesRow.startInDevicesRow(to)
            FlatInDevicesRow.addVariant(to, FlatInDevicesRowVariant.Addition)
            FlatInDevicesRow.addAdditionRow(to, additionRow)
            FlatInDevicesRow.endInDevicesRow(to)
        }
    }

    fun inDevicesCardRow(from: CardRowOfDevices): Int {
        val id = inDevicesCardId(from.id)
        val name = from.name?.let { text(it) } ?: 0
        val silence = inDevicesSilence(from.silence)
        FlatInDevicesCardRow.startInDevicesCardRow(to)
        FlatInDevicesCardRow.addId(to, id)
        FlatInDevicesCardRow.addAbout(to, from.about.ordinal)
        FlatInDevicesCardRow.addWho(to, from.who.ordinal)
        FlatInDevicesCardRow.addName(to, name)
        FlatInDevicesCardRow.addSilence(to, silence)
        return FlatInDevicesCardRow.endInDevicesCardRow(to)
    }

    fun inDevicesCardId(from: CardIdOfDevices): Int {
        val id = text(from.id)
        FlatInDevicesCardId.startInDevicesCardId(to)
        FlatInDevicesCardId.addKind(to, from.kind.ordinal)
        FlatInDevicesCardId.addId(to, id)
        return FlatInDevicesCardId.endInDevicesCardId(to)
    }

    fun inDevicesSilence(from: SilenceOfDevices): Int {
        FlatInDevicesSilence.startInDevicesSilence(to)
        FlatInDevicesSilence.addThen(to, from.then.ordinal)
        FlatInDevicesSilence.addAt(to, from.at)
        FlatInDevicesSilence.addIsEarliest(to, from.isEarliest)
        FlatInDevicesSilence.addIsDue(to, from.isDue)
        return FlatInDevicesSilence.endInDevicesSilence(to)
    }

    fun inDevicesAdditionRow(from: AdditionRowOfDevices): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = all.sentences.inSentencesSentence(from.text)
        val name = all.sentences.inSentencesSentence(from.name)
        FlatInDevicesAdditionRow.startInDevicesAdditionRow(to)
        FlatInDevicesAdditionRow.addLife(to, from.life)
        FlatInDevicesAdditionRow.addTitle(to, title)
        FlatInDevicesAdditionRow.addText(to, text)
        FlatInDevicesAdditionRow.addName(to, name)
        return FlatInDevicesAdditionRow.endInDevicesAdditionRow(to)
    }

    fun inDevicesPage(from: PageOfDevices): Int {
        val id = inDevicesCardId(from.id)
        val name = from.name?.let { text(it) } ?: 0
        val replaces = from.replaces?.let { inDevicesReplaced(it) } ?: 0
        val silence = from.silence?.let { inDevicesSilence(it) } ?: 0
        val code = from.code?.let { text(it.text) } ?: 0
        val state = inDevicesState(from.state)
        val approvals = inDevicesApprovals(from.approvals)
        FlatInDevicesPage.startInDevicesPage(to)
        FlatInDevicesPage.addId(to, id)
        FlatInDevicesPage.addVersion(to, from.version.number)
        FlatInDevicesPage.addAbout(to, from.about.ordinal)
        FlatInDevicesPage.addWho(to, from.who.ordinal)
        FlatInDevicesPage.addName(to, name)
        FlatInDevicesPage.addSignIn(to, from.signIn.ordinal)
        from.system?.let { present { FlatInDevicesPage.addSystem(to, it.ordinal) } }
        FlatInDevicesPage.addAsked(to, from.asked)
        FlatInDevicesPage.addJoinsAsWholeComputer(to, from.joinsAsWholeComputer)
        FlatInDevicesPage.addReplaces(to, replaces)
        FlatInDevicesPage.addSilence(to, silence)
        FlatInDevicesPage.addCode(to, code)
        FlatInDevicesPage.addState(to, state)
        FlatInDevicesPage.addNo(to, from.no)
        FlatInDevicesPage.addYes(to, from.yes.ordinal)
        from.line?.let { present { FlatInDevicesPage.addLine(to, it.ordinal) } }
        FlatInDevicesPage.addCheck(to, from.check.ordinal)
        FlatInDevicesPage.addApprovals(to, approvals)
        return FlatInDevicesPage.endInDevicesPage(to)
    }

    fun inDevicesReplaced(from: ReplacedOfDevices): Int {
        val name = from.name?.let { text(it) } ?: 0
        FlatInDevicesReplaced.startInDevicesReplaced(to)
        FlatInDevicesReplaced.addName(to, name)
        FlatInDevicesReplaced.addIsComputer(to, from.isComputer)
        return FlatInDevicesReplaced.endInDevicesReplaced(to)
    }

    fun inDevicesState(from: StateOfDevices): Int = when (from) {
        StateOfDevices.Waiting -> {
            FlatInDevicesState.startInDevicesState(to)
            FlatInDevicesState.addVariant(to, FlatInDevicesStateVariant.Waiting)
            FlatInDevicesState.endInDevicesState(to)
        }
        is StateOfDevices.Typing -> {
            val entry = inDevicesEntry(from.entry)
            FlatInDevicesState.startInDevicesState(to)
            FlatInDevicesState.addVariant(to, FlatInDevicesStateVariant.Typing)
            FlatInDevicesState.addEntry(to, entry)
            FlatInDevicesState.endInDevicesState(to)
        }
        is StateOfDevices.Answering -> {
            FlatInDevicesState.startInDevicesState(to)
            FlatInDevicesState.addVariant(to, FlatInDevicesStateVariant.Answering)
            FlatInDevicesState.addIsYes(to, from.isYes)
            FlatInDevicesState.addStep(to, from.step.ordinal)
            FlatInDevicesState.endInDevicesState(to)
        }
        is StateOfDevices.Unsure -> {
            FlatInDevicesState.startInDevicesState(to)
            FlatInDevicesState.addVariant(to, FlatInDevicesStateVariant.Unsure)
            FlatInDevicesState.addDoubt(to, from.doubt.ordinal)
            FlatInDevicesState.endInDevicesState(to)
        }
        is StateOfDevices.Ended -> {
            val ended = inDevicesEnded(from.ended)
            FlatInDevicesState.startInDevicesState(to)
            FlatInDevicesState.addVariant(to, FlatInDevicesStateVariant.Ended)
            FlatInDevicesState.addEnded(to, ended)
            FlatInDevicesState.endInDevicesState(to)
        }
        StateOfDevices.Unreadable -> {
            FlatInDevicesState.startInDevicesState(to)
            FlatInDevicesState.addVariant(to, FlatInDevicesStateVariant.Unreadable)
            FlatInDevicesState.endInDevicesState(to)
        }
    }

    fun inDevicesEntry(from: EntryOfDevices): Int = when (from) {
        is EntryOfDevices.Incomplete -> {
            FlatInDevicesEntry.startInDevicesEntry(to)
            FlatInDevicesEntry.addVariant(to, FlatInDevicesEntryVariant.Incomplete)
            FlatInDevicesEntry.addMissing(to, from.missing)
            FlatInDevicesEntry.endInDevicesEntry(to)
        }
        EntryOfDevices.TooMany -> {
            FlatInDevicesEntry.startInDevicesEntry(to)
            FlatInDevicesEntry.addVariant(to, FlatInDevicesEntryVariant.TooMany)
            FlatInDevicesEntry.endInDevicesEntry(to)
        }
        EntryOfDevices.Wrong -> {
            FlatInDevicesEntry.startInDevicesEntry(to)
            FlatInDevicesEntry.addVariant(to, FlatInDevicesEntryVariant.Wrong)
            FlatInDevicesEntry.endInDevicesEntry(to)
        }
        EntryOfDevices.Right -> {
            FlatInDevicesEntry.startInDevicesEntry(to)
            FlatInDevicesEntry.addVariant(to, FlatInDevicesEntryVariant.Right)
            FlatInDevicesEntry.endInDevicesEntry(to)
        }
    }

    fun inDevicesEnded(from: EndedOfDevices): Int = when (from) {
        is EndedOfDevices.ByThisPhone -> {
            FlatInDevicesEnded.startInDevicesEnded(to)
            FlatInDevicesEnded.addVariant(to, FlatInDevicesEndedVariant.ByThisPhone)
            FlatInDevicesEnded.addHow(to, from.how.ordinal)
            FlatInDevicesEnded.endInDevicesEnded(to)
        }
        is EndedOfDevices.Elsewhere -> {
            FlatInDevicesEnded.startInDevicesEnded(to)
            FlatInDevicesEnded.addVariant(to, FlatInDevicesEndedVariant.Elsewhere)
            from.how?.let { present { FlatInDevicesEnded.addElsewhereHow(to, it.ordinal) } }
            FlatInDevicesEnded.endInDevicesEnded(to)
        }
        is EndedOfDevices.Before -> {
            FlatInDevicesEnded.startInDevicesEnded(to)
            FlatInDevicesEnded.addVariant(to, FlatInDevicesEndedVariant.Before)
            from.how?.let { present { FlatInDevicesEnded.addBeforeHow(to, it.ordinal) } }
            FlatInDevicesEnded.endInDevicesEnded(to)
        }
        is EndedOfDevices.Over -> {
            FlatInDevicesEnded.startInDevicesEnded(to)
            FlatInDevicesEnded.addVariant(to, FlatInDevicesEndedVariant.Over)
            from.how?.let { present { FlatInDevicesEnded.addOverHow(to, it.ordinal) } }
            FlatInDevicesEnded.endInDevicesEnded(to)
        }
    }

    fun inDevicesApprovals(from: ApprovalsOfDevices): Int {
        val line = from.line?.let { inDevicesSetUpLine(it) } ?: 0
        FlatInDevicesApprovals.startInDevicesApprovals(to)
        FlatInDevicesApprovals.addKey(to, from.key.ordinal)
        FlatInDevicesApprovals.addIsSettingUp(to, from.isSettingUp)
        FlatInDevicesApprovals.addLine(to, line)
        return FlatInDevicesApprovals.endInDevicesApprovals(to)
    }

    fun inDevicesSetUpLine(from: SetUpLineOfDevices): Int = when (from) {
        SetUpLineOfDevices.NoKey -> {
            FlatInDevicesSetUpLine.startInDevicesSetUpLine(to)
            FlatInDevicesSetUpLine.addVariant(to, FlatInDevicesSetUpLineVariant.NoKey)
            FlatInDevicesSetUpLine.endInDevicesSetUpLine(to)
        }
        SetUpLineOfDevices.MayNotHaveFinished -> {
            FlatInDevicesSetUpLine.startInDevicesSetUpLine(to)
            FlatInDevicesSetUpLine.addVariant(to, FlatInDevicesSetUpLineVariant.MayNotHaveFinished)
            FlatInDevicesSetUpLine.endInDevicesSetUpLine(to)
        }
        SetUpLineOfDevices.Mismatch -> {
            FlatInDevicesSetUpLine.startInDevicesSetUpLine(to)
            FlatInDevicesSetUpLine.addVariant(to, FlatInDevicesSetUpLineVariant.Mismatch)
            FlatInDevicesSetUpLine.endInDevicesSetUpLine(to)
        }
        is SetUpLineOfDevices.Same -> {
            FlatInDevicesSetUpLine.startInDevicesSetUpLine(to)
            FlatInDevicesSetUpLine.addVariant(to, FlatInDevicesSetUpLineVariant.Same)
            FlatInDevicesSetUpLine.addLine(to, from.line.ordinal)
            FlatInDevicesSetUpLine.endInDevicesSetUpLine(to)
        }
    }

    fun inDevicesDeletion(from: DeletionOfDevices): Int {
        val id = inDevicesCardId(from.id)
        val starts = from.starts?.let { inDevicesStart(it) } ?: 0
        val stands = inDevicesDeletionStands(from.stands)
        FlatInDevicesDeletion.startInDevicesDeletion(to)
        FlatInDevicesDeletion.addId(to, id)
        FlatInDevicesDeletion.addAsked(to, from.asked)
        FlatInDevicesDeletion.addSignIn(to, from.signIn.ordinal)
        FlatInDevicesDeletion.addStarts(to, starts)
        FlatInDevicesDeletion.addStands(to, stands)
        from.line?.let { present { FlatInDevicesDeletion.addLine(to, it.ordinal) } }
        return FlatInDevicesDeletion.endInDevicesDeletion(to)
    }

    fun inDevicesStart(from: StartOfDevices): Int {
        FlatInDevicesStart.startInDevicesStart(to)
        FlatInDevicesStart.addAt(to, from.at)
        from.hold?.let { present { FlatInDevicesStart.addHold(to, it.ordinal) } }
        FlatInDevicesStart.addIsDue(to, from.isDue)
        return FlatInDevicesStart.endInDevicesStart(to)
    }

    fun inDevicesDeletionStands(from: DeletionStandsOfDevices): Int = when (from) {
        DeletionStandsOfDevices.Waits -> {
            FlatInDevicesDeletionStands.startInDevicesDeletionStands(to)
            FlatInDevicesDeletionStands.addVariant(to, FlatInDevicesDeletionStandsVariant.Waits)
            FlatInDevicesDeletionStands.endInDevicesDeletionStands(to)
        }
        DeletionStandsOfDevices.BeingCancelled -> {
            FlatInDevicesDeletionStands.startInDevicesDeletionStands(to)
            FlatInDevicesDeletionStands.addVariant(to, FlatInDevicesDeletionStandsVariant.BeingCancelled)
            FlatInDevicesDeletionStands.endInDevicesDeletionStands(to)
        }
        DeletionStandsOfDevices.Unsure -> {
            FlatInDevicesDeletionStands.startInDevicesDeletionStands(to)
            FlatInDevicesDeletionStands.addVariant(to, FlatInDevicesDeletionStandsVariant.Unsure)
            FlatInDevicesDeletionStands.endInDevicesDeletionStands(to)
        }
        is DeletionStandsOfDevices.Cancelled -> {
            FlatInDevicesDeletionStands.startInDevicesDeletionStands(to)
            FlatInDevicesDeletionStands.addVariant(to, FlatInDevicesDeletionStandsVariant.Cancelled)
            FlatInDevicesDeletionStands.addBy(to, from.by.ordinal)
            FlatInDevicesDeletionStands.endInDevicesDeletionStands(to)
        }
    }

    fun inDevicesPlace(from: PlaceOfDevices): Int = when (from) {
        is PlaceOfDevices.Page -> {
            val card = inDevicesCardId(from.card)
            FlatInDevicesPlace.startInDevicesPlace(to)
            FlatInDevicesPlace.addVariant(to, FlatInDevicesPlaceVariant.Page)
            FlatInDevicesPlace.addCard(to, card)
            FlatInDevicesPlace.endInDevicesPlace(to)
        }
        PlaceOfDevices.Bell -> {
            FlatInDevicesPlace.startInDevicesPlace(to)
            FlatInDevicesPlace.addVariant(to, FlatInDevicesPlaceVariant.Bell)
            FlatInDevicesPlace.endInDevicesPlace(to)
        }
        is PlaceOfDevices.SetupRequest -> {
            val card = inDevicesCardId(from.card)
            FlatInDevicesPlace.startInDevicesPlace(to)
            FlatInDevicesPlace.addVariant(to, FlatInDevicesPlaceVariant.SetupRequest)
            FlatInDevicesPlace.addCard(to, card)
            FlatInDevicesPlace.endInDevicesPlace(to)
        }
    }
}
