// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.devices.About as AboutOfDevices
import io.cortexkit.alfonso.bridge.devices.AdditionRow as AdditionRowOfDevices
import io.cortexkit.alfonso.bridge.devices.Approvals as ApprovalsOfDevices
import io.cortexkit.alfonso.bridge.devices.Arrival as ArrivalOfDevices
import io.cortexkit.alfonso.bridge.devices.Cancelled as CancelledOfDevices
import io.cortexkit.alfonso.bridge.devices.CardId as CardIdOfDevices
import io.cortexkit.alfonso.bridge.devices.CardRow as CardRowOfDevices
import io.cortexkit.alfonso.bridge.devices.Check as CheckOfDevices
import io.cortexkit.alfonso.bridge.devices.Deletion as DeletionOfDevices
import io.cortexkit.alfonso.bridge.devices.DeletionStands as DeletionStandsOfDevices
import io.cortexkit.alfonso.bridge.devices.Digits as DigitsOfDevices
import io.cortexkit.alfonso.bridge.devices.Dismissal as DismissalOfDevices
import io.cortexkit.alfonso.bridge.devices.DisplayedActions as DisplayedActionsOfDevices
import io.cortexkit.alfonso.bridge.devices.Doubt as DoubtOfDevices
import io.cortexkit.alfonso.bridge.devices.EffectiveAction as EffectiveActionOfDevices
import io.cortexkit.alfonso.bridge.devices.Ended as EndedOfDevices
import io.cortexkit.alfonso.bridge.devices.Entry as EntryOfDevices
import io.cortexkit.alfonso.bridge.devices.Hold as HoldOfDevices
import io.cortexkit.alfonso.bridge.devices.How as HowOfDevices
import io.cortexkit.alfonso.bridge.devices.Key as KeyOfDevices
import io.cortexkit.alfonso.bridge.devices.Kind as KindOfDevices
import io.cortexkit.alfonso.bridge.devices.Line as LineOfDevices
import io.cortexkit.alfonso.bridge.devices.LossFactsStatus as LossFactsStatusOfDevices
import io.cortexkit.alfonso.bridge.devices.OtherConnection as OtherConnectionOfDevices
import io.cortexkit.alfonso.bridge.devices.Page as PageOfDevices
import io.cortexkit.alfonso.bridge.devices.Place as PlaceOfDevices
import io.cortexkit.alfonso.bridge.devices.PromptFor as PromptForOfDevices
import io.cortexkit.alfonso.bridge.devices.RemovalPage as RemovalPageOfDevices
import io.cortexkit.alfonso.bridge.devices.RemovalSheet as RemovalSheetOfDevices
import io.cortexkit.alfonso.bridge.devices.Replaced as ReplacedOfDevices
import io.cortexkit.alfonso.bridge.devices.Row as RowOfDevices
import io.cortexkit.alfonso.bridge.devices.Section as SectionOfDevices
import io.cortexkit.alfonso.bridge.devices.SetUpLine as SetUpLineOfDevices
import io.cortexkit.alfonso.bridge.devices.Sheet as SheetOfDevices
import io.cortexkit.alfonso.bridge.devices.SignIn as SignInOfDevices
import io.cortexkit.alfonso.bridge.devices.Silence as SilenceOfDevices
import io.cortexkit.alfonso.bridge.devices.Start as StartOfDevices
import io.cortexkit.alfonso.bridge.devices.State as StateOfDevices
import io.cortexkit.alfonso.bridge.devices.Step as StepOfDevices
import io.cortexkit.alfonso.bridge.devices.System as SystemOfDevices
import io.cortexkit.alfonso.bridge.devices.Then as ThenOfDevices
import io.cortexkit.alfonso.bridge.devices.Version as VersionOfDevices
import io.cortexkit.alfonso.bridge.devices.Who as WhoOfDevices
import io.cortexkit.alfonso.bridge.devices.Yes as YesOfDevices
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
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerPage as FlatInRemovecomputerPage
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DevicesReader(private val all: DownReader) {
    private val inDevicesAdditionRowName = FlatInSentencesSentence()
    private val inDevicesAdditionRowText = FlatInSentencesSentence()
    private val inDevicesAdditionRowTitle = FlatInSentencesSentence()
    private val inDevicesApprovalsLine = FlatInDevicesSetUpLine()
    private val inDevicesCardRowId = FlatInDevicesCardId()
    private val inDevicesCardRowSilence = FlatInDevicesSilence()
    private val inDevicesDeletionId = FlatInDevicesCardId()
    private val inDevicesDeletionStands = FlatInDevicesDeletionStands()
    private val inDevicesDeletionStarts = FlatInDevicesStart()
    private val inDevicesDisplayedActionsSheet = FlatInDevicesSheet()
    private val inDevicesPageApprovals = FlatInDevicesApprovals()
    private val inDevicesPageId = FlatInDevicesCardId()
    private val inDevicesPageReplaces = FlatInDevicesReplaced()
    private val inDevicesPageSilence = FlatInDevicesSilence()
    private val inDevicesPageState = FlatInDevicesState()
    private val inDevicesPlacePageCard = FlatInDevicesCardId()
    private val inDevicesPlaceSetupRequestCard = FlatInDevicesCardId()
    private val inDevicesRemovalPageOthers = FlatInDevicesOtherConnection()
    private val inDevicesRemovalPagePage = FlatInRemovecomputerPage()
    private val inDevicesRemovalSheetActions = FlatInDevicesDisplayedActions()
    private val inDevicesRemovalSheetRendered = FlatInDevicesRemovalPage()
    private val inDevicesRowAdditionAdditionRow = FlatInDevicesAdditionRow()
    private val inDevicesRowCardRow = FlatInDevicesCardRow()
    private val inDevicesSectionRows = FlatInDevicesRow()
    private val inDevicesStateEndedEnded = FlatInDevicesEnded()
    private val inDevicesStateTypingEntry = FlatInDevicesEntry()

    fun inDevicesPromptFor(number: Int): PromptForOfDevices = PromptForOfDevices.entries[number]

    fun inDevicesRemovalSheet(from: FlatInDevicesRemovalSheet): RemovalSheetOfDevices = RemovalSheetOfDevices(
        actions = inDevicesDisplayedActions(from.actions(inDevicesRemovalSheetActions)),
        rendered = inDevicesRemovalPage(from.rendered(inDevicesRemovalSheetRendered)),
        primary = inDevicesEffectiveAction(from.primary()),
        dismissal = inDevicesDismissal(from.dismissal()),
        lossFacts = inDevicesLossFactsStatus(from.lossFacts()),
        openChecklist = from.openChecklist(),
    )

    fun inDevicesDisplayedActions(from: FlatInDevicesDisplayedActions): DisplayedActionsOfDevices = DisplayedActionsOfDevices(
        sheet = inDevicesSheet(from.sheet(inDevicesDisplayedActionsSheet)),
        revision = from.revision(),
    )

    fun inDevicesSheet(from: FlatInDevicesSheet): SheetOfDevices = SheetOfDevices(
        account = from.account(),
        id = from.id(),
    )

    fun inDevicesRemovalPage(from: FlatInDevicesRemovalPage): RemovalPageOfDevices = RemovalPageOfDevices(
        page = all.removecomputer.inRemovecomputerPage(from.page(inDevicesRemovalPagePage)),
        others = list(from.othersLength()) { inDevicesOtherConnection(from.others(inDevicesRemovalPageOthers, it)) },
    )

    fun inDevicesOtherConnection(from: FlatInDevicesOtherConnection): OtherConnectionOfDevices = OtherConnectionOfDevices(
        name = from.name(),
        platform = inDevicesSystem(from.platform()),
        lastSeenMs = from.lastSeenMs(),
        keyMark = from.keyMark(),
        handle = from.handle(),
    )

    fun inDevicesSystem(number: Int): SystemOfDevices = SystemOfDevices.entries[number]

    fun inDevicesEffectiveAction(number: Int): EffectiveActionOfDevices = EffectiveActionOfDevices.entries[number]

    fun inDevicesDismissal(number: Int): DismissalOfDevices = DismissalOfDevices.entries[number]

    fun inDevicesLossFactsStatus(number: Int): LossFactsStatusOfDevices = LossFactsStatusOfDevices.entries[number]

    fun inDevicesSection(from: FlatInDevicesSection): SectionOfDevices = SectionOfDevices(
        rows = list(from.rowsLength()) { inDevicesRow(from.rows(inDevicesSectionRows, it)) },
        count = from.count(),
        check = inDevicesCheck(from.check()),
        nothingWaits = from.nothingWaits(),
    )

    fun inDevicesRow(from: FlatInDevicesRow): RowOfDevices = when (val variant = from.variant()) {
        FlatInDevicesRowVariant.Deletion -> RowOfDevices.Deletion
        FlatInDevicesRowVariant.Card -> RowOfDevices.Card(row = inDevicesCardRow(from.row(inDevicesRowCardRow)))
        FlatInDevicesRowVariant.Unreadable -> RowOfDevices.Unreadable(kind = inDevicesKind(from.kind()), id = from.id())
        FlatInDevicesRowVariant.Addition -> RowOfDevices.Addition(
            additionRow = inDevicesAdditionRow(from.additionRow(inDevicesRowAdditionAdditionRow)),
        )
        else -> throw BadBytes("RowOfDevices $variant")
    }

    fun inDevicesCardRow(from: FlatInDevicesCardRow): CardRowOfDevices = CardRowOfDevices(
        id = inDevicesCardId(from.id(inDevicesCardRowId)),
        about = inDevicesAbout(from.about()),
        who = inDevicesWho(from.who()),
        name = from.name(),
        silence = inDevicesSilence(from.silence(inDevicesCardRowSilence)),
    )

    fun inDevicesCardId(from: FlatInDevicesCardId): CardIdOfDevices = CardIdOfDevices(
        kind = inDevicesKind(from.kind()),
        id = from.id(),
    )

    fun inDevicesKind(number: Int): KindOfDevices = KindOfDevices.entries[number]

    fun inDevicesAbout(number: Int): AboutOfDevices = AboutOfDevices.entries[number]

    fun inDevicesWho(number: Int): WhoOfDevices = WhoOfDevices.entries[number]

    fun inDevicesSilence(from: FlatInDevicesSilence): SilenceOfDevices = SilenceOfDevices(
        then = inDevicesThen(from.then()),
        at = from.at(),
        isEarliest = from.isEarliest(),
        isDue = from.isDue(),
    )

    fun inDevicesThen(number: Int): ThenOfDevices = ThenOfDevices.entries[number]

    fun inDevicesAdditionRow(from: FlatInDevicesAdditionRow): AdditionRowOfDevices = AdditionRowOfDevices(
        life = from.life(),
        title = all.sentences.inSentencesSentence(from.title(inDevicesAdditionRowTitle)),
        text = all.sentences.inSentencesSentence(from.text(inDevicesAdditionRowText)),
        name = all.sentences.inSentencesSentence(from.name(inDevicesAdditionRowName)),
    )

    fun inDevicesCheck(number: Int): CheckOfDevices = CheckOfDevices.entries[number]

    fun inDevicesPage(from: FlatInDevicesPage): PageOfDevices = PageOfDevices(
        id = inDevicesCardId(from.id(inDevicesPageId)),
        version = VersionOfDevices(from.version()),
        about = inDevicesAbout(from.about()),
        who = inDevicesWho(from.who()),
        name = from.name(),
        signIn = inDevicesSignIn(from.signIn()),
        system = if (from.hasSystem()) inDevicesSystem(from.system()) else null,
        asked = from.asked(),
        joinsAsWholeComputer = from.joinsAsWholeComputer(),
        replaces = from.replaces(inDevicesPageReplaces)?.let { inDevicesReplaced(it) },
        silence = from.silence(inDevicesPageSilence)?.let { inDevicesSilence(it) },
        code = from.code()?.let { DigitsOfDevices(it) },
        state = inDevicesState(from.state(inDevicesPageState)),
        no = from.no(),
        yes = inDevicesYes(from.yes()),
        line = if (from.hasLine()) inDevicesLine(from.line()) else null,
        check = inDevicesCheck(from.check()),
        approvals = inDevicesApprovals(from.approvals(inDevicesPageApprovals)),
    )

    fun inDevicesSignIn(number: Int): SignInOfDevices = SignInOfDevices.entries[number]

    fun inDevicesReplaced(from: FlatInDevicesReplaced): ReplacedOfDevices = ReplacedOfDevices(
        name = from.name(),
        isComputer = from.isComputer(),
    )

    fun inDevicesState(from: FlatInDevicesState): StateOfDevices = when (val variant = from.variant()) {
        FlatInDevicesStateVariant.Waiting -> StateOfDevices.Waiting
        FlatInDevicesStateVariant.Typing -> StateOfDevices.Typing(entry = inDevicesEntry(from.entry(inDevicesStateTypingEntry)))
        FlatInDevicesStateVariant.Answering -> StateOfDevices.Answering(isYes = from.isYes(), step = inDevicesStep(from.step()))
        FlatInDevicesStateVariant.Unsure -> StateOfDevices.Unsure(doubt = inDevicesDoubt(from.doubt()))
        FlatInDevicesStateVariant.Ended -> StateOfDevices.Ended(ended = inDevicesEnded(from.ended(inDevicesStateEndedEnded)))
        FlatInDevicesStateVariant.Unreadable -> StateOfDevices.Unreadable
        else -> throw BadBytes("StateOfDevices $variant")
    }

    fun inDevicesEntry(from: FlatInDevicesEntry): EntryOfDevices = when (val variant = from.variant()) {
        FlatInDevicesEntryVariant.Incomplete -> EntryOfDevices.Incomplete(missing = from.missing())
        FlatInDevicesEntryVariant.TooMany -> EntryOfDevices.TooMany
        FlatInDevicesEntryVariant.Wrong -> EntryOfDevices.Wrong
        FlatInDevicesEntryVariant.Right -> EntryOfDevices.Right
        else -> throw BadBytes("EntryOfDevices $variant")
    }

    fun inDevicesStep(number: Int): StepOfDevices = StepOfDevices.entries[number]

    fun inDevicesDoubt(number: Int): DoubtOfDevices = DoubtOfDevices.entries[number]

    fun inDevicesEnded(from: FlatInDevicesEnded): EndedOfDevices = when (val variant = from.variant()) {
        FlatInDevicesEndedVariant.ByThisPhone -> EndedOfDevices.ByThisPhone(how = inDevicesHow(from.how()))
        FlatInDevicesEndedVariant.Elsewhere -> EndedOfDevices.Elsewhere(
            how = if (from.hasElsewhereHow()) inDevicesHow(from.elsewhereHow()) else null,
        )
        FlatInDevicesEndedVariant.Before -> EndedOfDevices.Before(
            how = if (from.hasBeforeHow()) inDevicesHow(from.beforeHow()) else null,
        )
        FlatInDevicesEndedVariant.Over -> EndedOfDevices.Over(how = if (from.hasOverHow()) inDevicesHow(from.overHow()) else null)
        else -> throw BadBytes("EndedOfDevices $variant")
    }

    fun inDevicesHow(number: Int): HowOfDevices = HowOfDevices.entries[number]

    fun inDevicesYes(number: Int): YesOfDevices = YesOfDevices.entries[number]

    fun inDevicesLine(number: Int): LineOfDevices = LineOfDevices.entries[number]

    fun inDevicesApprovals(from: FlatInDevicesApprovals): ApprovalsOfDevices = ApprovalsOfDevices(
        key = inDevicesKey(from.key()),
        isSettingUp = from.isSettingUp(),
        line = from.line(inDevicesApprovalsLine)?.let { inDevicesSetUpLine(it) },
    )

    fun inDevicesKey(number: Int): KeyOfDevices = KeyOfDevices.entries[number]

    fun inDevicesSetUpLine(from: FlatInDevicesSetUpLine): SetUpLineOfDevices = when (val variant = from.variant()) {
        FlatInDevicesSetUpLineVariant.NoKey -> SetUpLineOfDevices.NoKey
        FlatInDevicesSetUpLineVariant.MayNotHaveFinished -> SetUpLineOfDevices.MayNotHaveFinished
        FlatInDevicesSetUpLineVariant.Mismatch -> SetUpLineOfDevices.Mismatch
        FlatInDevicesSetUpLineVariant.Same -> SetUpLineOfDevices.Same(line = inDevicesLine(from.line()))
        else -> throw BadBytes("SetUpLineOfDevices $variant")
    }

    fun inDevicesDeletion(from: FlatInDevicesDeletion): DeletionOfDevices = DeletionOfDevices(
        id = inDevicesCardId(from.id(inDevicesDeletionId)),
        asked = from.asked(),
        signIn = inDevicesSignIn(from.signIn()),
        starts = from.starts(inDevicesDeletionStarts)?.let { inDevicesStart(it) },
        stands = inDevicesDeletionStands(from.stands(inDevicesDeletionStands)),
        line = if (from.hasLine()) inDevicesLine(from.line()) else null,
    )

    fun inDevicesStart(from: FlatInDevicesStart): StartOfDevices = StartOfDevices(
        at = from.at(),
        hold = if (from.hasHold()) inDevicesHold(from.hold()) else null,
        isDue = from.isDue(),
    )

    fun inDevicesHold(number: Int): HoldOfDevices = HoldOfDevices.entries[number]

    fun inDevicesDeletionStands(from: FlatInDevicesDeletionStands): DeletionStandsOfDevices = when (val variant = from.variant()) {
        FlatInDevicesDeletionStandsVariant.Waits -> DeletionStandsOfDevices.Waits
        FlatInDevicesDeletionStandsVariant.BeingCancelled -> DeletionStandsOfDevices.BeingCancelled
        FlatInDevicesDeletionStandsVariant.Unsure -> DeletionStandsOfDevices.Unsure
        FlatInDevicesDeletionStandsVariant.Cancelled -> DeletionStandsOfDevices.Cancelled(by = inDevicesCancelled(from.by()))
        else -> throw BadBytes("DeletionStandsOfDevices $variant")
    }

    fun inDevicesCancelled(number: Int): CancelledOfDevices = CancelledOfDevices.entries[number]

    fun inDevicesArrival(number: Int): ArrivalOfDevices = ArrivalOfDevices.entries[number]

    fun inDevicesPlace(from: FlatInDevicesPlace): PlaceOfDevices = when (val variant = from.variant()) {
        FlatInDevicesPlaceVariant.Page -> PlaceOfDevices.Page(card = inDevicesCardId(from.card(inDevicesPlacePageCard)))
        FlatInDevicesPlaceVariant.Bell -> PlaceOfDevices.Bell
        FlatInDevicesPlaceVariant.SetupRequest -> PlaceOfDevices.SetupRequest(card = inDevicesCardId(from.card(inDevicesPlaceSetupRequestCard)))
        else -> throw BadBytes("PlaceOfDevices $variant")
    }
}
