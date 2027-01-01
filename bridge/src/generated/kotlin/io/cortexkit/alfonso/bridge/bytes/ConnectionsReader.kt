// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.connections.Access as AccessOfConnections
import io.cortexkit.alfonso.bridge.connections.ActionChoice as ActionChoiceOfConnections
import io.cortexkit.alfonso.bridge.connections.Approve as ApproveOfConnections
import io.cortexkit.alfonso.bridge.connections.ByRule as ByRuleOfConnections
import io.cortexkit.alfonso.bridge.connections.ChangeKind as ChangeKindOfConnections
import io.cortexkit.alfonso.bridge.connections.ChangeShown as ChangeShownOfConnections
import io.cortexkit.alfonso.bridge.connections.ChangeState as ChangeStateOfConnections
import io.cortexkit.alfonso.bridge.connections.ComputerName as ComputerNameOfConnections
import io.cortexkit.alfonso.bridge.connections.ConnectionKey as ConnectionKeyOfConnections
import io.cortexkit.alfonso.bridge.connections.ConnectionPage as ConnectionPageOfConnections
import io.cortexkit.alfonso.bridge.connections.DraftPage as DraftPageOfConnections
import io.cortexkit.alfonso.bridge.connections.Effect as EffectOfConnections
import io.cortexkit.alfonso.bridge.connections.Ending as EndingOfConnections
import io.cortexkit.alfonso.bridge.connections.Facts as FactsOfConnections
import io.cortexkit.alfonso.bridge.connections.HistoryItem as HistoryItemOfConnections
import io.cortexkit.alfonso.bridge.connections.HistoryPage as HistoryPageOfConnections
import io.cortexkit.alfonso.bridge.connections.LacksAccess as LacksAccessOfConnections
import io.cortexkit.alfonso.bridge.connections.LinkedService as LinkedServiceOfConnections
import io.cortexkit.alfonso.bridge.connections.LinkedStatus as LinkedStatusOfConnections
import io.cortexkit.alfonso.bridge.connections.ListPage as ListPageOfConnections
import io.cortexkit.alfonso.bridge.connections.ListRow as ListRowOfConnections
import io.cortexkit.alfonso.bridge.connections.Listing as ListingOfConnections
import io.cortexkit.alfonso.bridge.connections.Missing as MissingOfConnections
import io.cortexkit.alfonso.bridge.connections.MoreState as MoreStateOfConnections
import io.cortexkit.alfonso.bridge.connections.NeedsAccess as NeedsAccessOfConnections
import io.cortexkit.alfonso.bridge.connections.NotOffered as NotOfferedOfConnections
import io.cortexkit.alfonso.bridge.connections.NotStarted as NotStartedOfConnections
import io.cortexkit.alfonso.bridge.connections.Note as NoteOfConnections
import io.cortexkit.alfonso.bridge.connections.OnlyHere as OnlyHereOfConnections
import io.cortexkit.alfonso.bridge.connections.PartOfPolicies as PartOfPoliciesOfConnections
import io.cortexkit.alfonso.bridge.connections.PartOfSandbox as PartOfSandboxOfConnections
import io.cortexkit.alfonso.bridge.connections.PartOfTools as PartOfToolsOfConnections
import io.cortexkit.alfonso.bridge.connections.Policies as PoliciesOfConnections
import io.cortexkit.alfonso.bridge.connections.Reach as ReachOfConnections
import io.cortexkit.alfonso.bridge.connections.Reached as ReachedOfConnections
import io.cortexkit.alfonso.bridge.connections.Refused as RefusedOfConnections
import io.cortexkit.alfonso.bridge.connections.RefusedBecause as RefusedBecauseOfConnections
import io.cortexkit.alfonso.bridge.connections.Removal as RemovalOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleAction as RuleActionOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleEffect as RuleEffectOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleRow as RuleRowOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleSentence as RuleSentenceOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleSharing as RuleSharingOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleSheet as RuleSheetOfConnections
import io.cortexkit.alfonso.bridge.connections.Sandbox as SandboxOfConnections
import io.cortexkit.alfonso.bridge.connections.Seen as SeenOfConnections
import io.cortexkit.alfonso.bridge.connections.ServerState as ServerStateOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingChoice as SettingChoiceOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingFrom as SettingFromOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingName as SettingNameOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingNow as SettingNowOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingRow as SettingRowOfConnections
import io.cortexkit.alfonso.bridge.connections.Stamp as StampOfConnections
import io.cortexkit.alfonso.bridge.connections.Standing as StandingOfConnections
import io.cortexkit.alfonso.bridge.connections.StartError as StartErrorOfConnections
import io.cortexkit.alfonso.bridge.connections.State as StateOfConnections
import io.cortexkit.alfonso.bridge.connections.StoppedBy as StoppedByOfConnections
import io.cortexkit.alfonso.bridge.connections.TargetKind as TargetKindOfConnections
import io.cortexkit.alfonso.bridge.connections.TheirWords as TheirWordsOfConnections
import io.cortexkit.alfonso.bridge.connections.Title as TitleOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolCounts as ToolCountsOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolKey as ToolKeyOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolLabel as ToolLabelOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolRow as ToolRowOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolStanding as ToolStandingOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolSwitch as ToolSwitchOfConnections
import io.cortexkit.alfonso.bridge.connections.Tools as ToolsOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolsPage as ToolsPageOfConnections
import io.cortexkit.alfonso.bridge.connections.UseId as UseIdOfConnections
import io.cortexkit.alfonso.bridge.connections.UsePage as UsePageOfConnections
import io.cortexkit.alfonso.bridge.connections.UseRow as UseRowOfConnections
import io.cortexkit.alfonso.bridge.connections.UseTarget as UseTargetOfConnections
import io.cortexkit.alfonso.bridge.connections.UsesState as UsesStateOfConnections
import io.cortexkit.alfonso.bridge.connections.Verdict as VerdictOfConnections
import io.cortexkit.alfonso.bridge.connections.WaitsBecause as WaitsBecauseOfConnections
import io.cortexkit.alfonso.bridge.connections.Who as WhoOfConnections
import io.cortexkit.alfonso.bridge.flat.InConnectionsAccess as FlatInConnectionsAccess
import io.cortexkit.alfonso.bridge.flat.InConnectionsAccessVariant as FlatInConnectionsAccessVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsActionChoice as FlatInConnectionsActionChoice
import io.cortexkit.alfonso.bridge.flat.InConnectionsApprove as FlatInConnectionsApprove
import io.cortexkit.alfonso.bridge.flat.InConnectionsByRule as FlatInConnectionsByRule
import io.cortexkit.alfonso.bridge.flat.InConnectionsChangeKind as FlatInConnectionsChangeKind
import io.cortexkit.alfonso.bridge.flat.InConnectionsChangeKindVariant as FlatInConnectionsChangeKindVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsChangeShown as FlatInConnectionsChangeShown
import io.cortexkit.alfonso.bridge.flat.InConnectionsChangeState as FlatInConnectionsChangeState
import io.cortexkit.alfonso.bridge.flat.InConnectionsChangeStateVariant as FlatInConnectionsChangeStateVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsComputerName as FlatInConnectionsComputerName
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionKey as FlatInConnectionsConnectionKey
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionPage as FlatInConnectionsConnectionPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsDraftPage as FlatInConnectionsDraftPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsFacts as FlatInConnectionsFacts
import io.cortexkit.alfonso.bridge.flat.InConnectionsHistoryItem as FlatInConnectionsHistoryItem
import io.cortexkit.alfonso.bridge.flat.InConnectionsHistoryItemVariant as FlatInConnectionsHistoryItemVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsHistoryPage as FlatInConnectionsHistoryPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsLacksAccess as FlatInConnectionsLacksAccess
import io.cortexkit.alfonso.bridge.flat.InConnectionsLinkedService as FlatInConnectionsLinkedService
import io.cortexkit.alfonso.bridge.flat.InConnectionsListPage as FlatInConnectionsListPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsListRow as FlatInConnectionsListRow
import io.cortexkit.alfonso.bridge.flat.InConnectionsNeedsAccess as FlatInConnectionsNeedsAccess
import io.cortexkit.alfonso.bridge.flat.InConnectionsNote as FlatInConnectionsNote
import io.cortexkit.alfonso.bridge.flat.InConnectionsNoteVariant as FlatInConnectionsNoteVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsOnlyHere as FlatInConnectionsOnlyHere
import io.cortexkit.alfonso.bridge.flat.InConnectionsPartOfPolicies as FlatInConnectionsPartOfPolicies
import io.cortexkit.alfonso.bridge.flat.InConnectionsPartOfPoliciesVariant as FlatInConnectionsPartOfPoliciesVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsPartOfSandbox as FlatInConnectionsPartOfSandbox
import io.cortexkit.alfonso.bridge.flat.InConnectionsPartOfSandboxVariant as FlatInConnectionsPartOfSandboxVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsPartOfTools as FlatInConnectionsPartOfTools
import io.cortexkit.alfonso.bridge.flat.InConnectionsPartOfToolsVariant as FlatInConnectionsPartOfToolsVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsPolicies as FlatInConnectionsPolicies
import io.cortexkit.alfonso.bridge.flat.InConnectionsReach as FlatInConnectionsReach
import io.cortexkit.alfonso.bridge.flat.InConnectionsReachVariant as FlatInConnectionsReachVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsReached as FlatInConnectionsReached
import io.cortexkit.alfonso.bridge.flat.InConnectionsReachedVariant as FlatInConnectionsReachedVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsRefused as FlatInConnectionsRefused
import io.cortexkit.alfonso.bridge.flat.InConnectionsRefusedVariant as FlatInConnectionsRefusedVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsRemoval as FlatInConnectionsRemoval
import io.cortexkit.alfonso.bridge.flat.InConnectionsRemovalVariant as FlatInConnectionsRemovalVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleAction as FlatInConnectionsRuleAction
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleActionVariant as FlatInConnectionsRuleActionVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleRow as FlatInConnectionsRuleRow
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleSentence as FlatInConnectionsRuleSentence
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleSharing as FlatInConnectionsRuleSharing
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleSharingVariant as FlatInConnectionsRuleSharingVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleSheet as FlatInConnectionsRuleSheet
import io.cortexkit.alfonso.bridge.flat.InConnectionsSandbox as FlatInConnectionsSandbox
import io.cortexkit.alfonso.bridge.flat.InConnectionsServerState as FlatInConnectionsServerState
import io.cortexkit.alfonso.bridge.flat.InConnectionsServerStateVariant as FlatInConnectionsServerStateVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsSettingChoice as FlatInConnectionsSettingChoice
import io.cortexkit.alfonso.bridge.flat.InConnectionsSettingName as FlatInConnectionsSettingName
import io.cortexkit.alfonso.bridge.flat.InConnectionsSettingNameVariant as FlatInConnectionsSettingNameVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsSettingNow as FlatInConnectionsSettingNow
import io.cortexkit.alfonso.bridge.flat.InConnectionsSettingNowVariant as FlatInConnectionsSettingNowVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsSettingRow as FlatInConnectionsSettingRow
import io.cortexkit.alfonso.bridge.flat.InConnectionsStartError as FlatInConnectionsStartError
import io.cortexkit.alfonso.bridge.flat.InConnectionsStartErrorVariant as FlatInConnectionsStartErrorVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsStoppedBy as FlatInConnectionsStoppedBy
import io.cortexkit.alfonso.bridge.flat.InConnectionsTitle as FlatInConnectionsTitle
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolCounts as FlatInConnectionsToolCounts
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolKey as FlatInConnectionsToolKey
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolLabel as FlatInConnectionsToolLabel
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolLabelVariant as FlatInConnectionsToolLabelVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolRow as FlatInConnectionsToolRow
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolStanding as FlatInConnectionsToolStanding
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolStandingVariant as FlatInConnectionsToolStandingVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsTools as FlatInConnectionsTools
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolsPage as FlatInConnectionsToolsPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsUsePage as FlatInConnectionsUsePage
import io.cortexkit.alfonso.bridge.flat.InConnectionsUseRow as FlatInConnectionsUseRow
import io.cortexkit.alfonso.bridge.flat.InConnectionsUseTarget as FlatInConnectionsUseTarget
import io.cortexkit.alfonso.bridge.flat.InConnectionsUsesState as FlatInConnectionsUsesState
import io.cortexkit.alfonso.bridge.flat.InConnectionsWho as FlatInConnectionsWho
import io.cortexkit.alfonso.bridge.flat.InConnectionsWhoVariant as FlatInConnectionsWhoVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheet as FlatInPermissionsSheet
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ConnectionsReader(private val all: DownReader) {
    private val inConnectionsActionChoiceAction = FlatInConnectionsRuleAction()
    private val inConnectionsChangeShownKind = FlatInConnectionsChangeKind()
    private val inConnectionsChangeShownState = FlatInConnectionsChangeState()
    private val inConnectionsChangeStateRefusedRefused = FlatInConnectionsRefused()
    private val inConnectionsConnectionPageChange = FlatInConnectionsChangeShown()
    private val inConnectionsConnectionPageComputer = FlatInConnectionsComputerName()
    private val inConnectionsConnectionPageFacts = FlatInConnectionsFacts()
    private val inConnectionsConnectionPageKey = FlatInConnectionsConnectionKey()
    private val inConnectionsConnectionPagePolicies = FlatInConnectionsPartOfPolicies()
    private val inConnectionsConnectionPageSandbox = FlatInConnectionsPartOfSandbox()
    private val inConnectionsConnectionPageUses = FlatInConnectionsUseRow()
    private val inConnectionsConnectionPageUsesState = FlatInConnectionsUsesState()
    private val inConnectionsDraftPageAction = FlatInConnectionsActionChoice()
    private val inConnectionsDraftPageActionChoices = FlatInConnectionsActionChoice()
    private val inConnectionsDraftPageRule = FlatInConnectionsRuleSentence()
    private val inConnectionsDraftPageState = FlatInConnectionsChangeState()
    private val inConnectionsDraftPageTitle = FlatInConnectionsTitle()
    private val inConnectionsDraftPageWho = FlatInConnectionsWho()
    private val inConnectionsDraftPageWhoChoices = FlatInConnectionsWho()
    private val inConnectionsFactsLacksAccess = FlatInConnectionsLacksAccess()
    private val inConnectionsFactsNeedsAccess = FlatInConnectionsNeedsAccess()
    private val inConnectionsFactsStartError = FlatInConnectionsStartError()
    private val inConnectionsFactsTitle = FlatInConnectionsTitle()
    private val inConnectionsFactsTools = FlatInConnectionsToolCounts()
    private val inConnectionsHistoryItemUseUseRow = FlatInConnectionsUseRow()
    private val inConnectionsHistoryPageItems = FlatInConnectionsHistoryItem()
    private val inConnectionsHistoryPageState = FlatInConnectionsUsesState()
    private val inConnectionsLinkedServiceComputer = FlatInConnectionsComputerName()
    private val inConnectionsLinkedServiceKey = FlatInConnectionsConnectionKey()
    private val inConnectionsListPageNotes = FlatInConnectionsNote()
    private val inConnectionsListPageRows = FlatInConnectionsListRow()
    private val inConnectionsListRowComputer = FlatInConnectionsComputerName()
    private val inConnectionsListRowKey = FlatInConnectionsConnectionKey()
    private val inConnectionsListRowStartError = FlatInConnectionsStartError()
    private val inConnectionsListRowTitle = FlatInConnectionsTitle()
    private val inConnectionsNoteCantReadCantReadComputer = FlatInConnectionsComputerName()
    private val inConnectionsNoteGithubEndedComputer = FlatInConnectionsComputerName()
    private val inConnectionsNoteGithubEndedExplanation = FlatInSentencesSentence()
    private val inConnectionsNoteNotAnsweringNotAnsweringComputer = FlatInConnectionsComputerName()
    private val inConnectionsPartOfPoliciesIsValue = FlatInConnectionsPolicies()
    private val inConnectionsPartOfSandboxIsValue = FlatInConnectionsSandbox()
    private val inConnectionsPartOfToolsIsValue = FlatInConnectionsTools()
    private val inConnectionsPoliciesSettings = FlatInConnectionsSettingRow()
    private val inConnectionsRuleRowAction = FlatInConnectionsRuleAction()
    private val inConnectionsRuleRowReach = FlatInConnectionsReach()
    private val inConnectionsRuleRowRemoval = FlatInConnectionsRemoval()
    private val inConnectionsRuleRowWho = FlatInConnectionsWho()
    private val inConnectionsRuleSentenceAction = FlatInConnectionsRuleAction()
    private val inConnectionsRuleSentenceReach = FlatInConnectionsReach()
    private val inConnectionsRuleSentenceWho = FlatInConnectionsWho()
    private val inConnectionsRuleSheetSheet = FlatInPermissionsSheet()
    private val inConnectionsSandboxAccess = FlatInConnectionsAccess()
    private val inConnectionsSandboxServer = FlatInConnectionsServerState()
    private val inConnectionsSettingRowChoices = FlatInConnectionsSettingChoice()
    private val inConnectionsSettingRowName = FlatInConnectionsSettingName()
    private val inConnectionsSettingRowNow = FlatInConnectionsSettingNow()
    private val inConnectionsToolRowKey = FlatInConnectionsToolKey()
    private val inConnectionsToolRowLabel = FlatInConnectionsToolLabel()
    private val inConnectionsToolRowStanding = FlatInConnectionsToolStanding()
    private val inConnectionsToolsApprove = FlatInConnectionsApprove()
    private val inConnectionsToolsOthers = FlatInConnectionsToolRow()
    private val inConnectionsToolsPageChange = FlatInConnectionsChangeShown()
    private val inConnectionsToolsPageTools = FlatInConnectionsPartOfTools()
    private val inConnectionsToolsWaiting = FlatInConnectionsToolRow()
    private val inConnectionsUsePageByRule = FlatInConnectionsByRule()
    private val inConnectionsUsePageRow = FlatInConnectionsUseRow()
    private val inConnectionsUsePageTargets = FlatInConnectionsUseTarget()
    private val inConnectionsUseRowReached = FlatInConnectionsReached()
    private val inConnectionsUseRowWho = FlatInConnectionsWho()
    private val inConnectionsUseTargetByRule = FlatInConnectionsByRule()

    fun inConnectionsLinkedService(from: FlatInConnectionsLinkedService): LinkedServiceOfConnections = LinkedServiceOfConnections(
        key = inConnectionsConnectionKey(from.key(inConnectionsLinkedServiceKey)),
        seen = SeenOfConnections(bytes(from.seenAsByteBuffer())),
        name = TheirWordsOfConnections(from.name()),
        computer = inConnectionsComputerName(from.computer(inConnectionsLinkedServiceComputer)),
        account = from.account()?.let { TheirWordsOfConnections(it) },
        state = inConnectionsState(from.state()),
    )

    fun inConnectionsConnectionKey(from: FlatInConnectionsConnectionKey): ConnectionKeyOfConnections = ConnectionKeyOfConnections(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inConnectionsComputerName(from: FlatInConnectionsComputerName): ComputerNameOfConnections = ComputerNameOfConnections(
        key = ComputerKey(from.key()),
        name = from.name(),
        mark = from.mark(),
    )

    fun inConnectionsState(number: Int): StateOfConnections = StateOfConnections.entries[number]

    fun inConnectionsLinkedStatus(number: Int): LinkedStatusOfConnections = LinkedStatusOfConnections.entries[number]

    fun inConnectionsListPage(from: FlatInConnectionsListPage): ListPageOfConnections = ListPageOfConnections(
        rows = list(from.rowsLength()) { inConnectionsListRow(from.rows(inConnectionsListPageRows, it)) },
        notes = list(from.notesLength()) { inConnectionsNote(from.notes(inConnectionsListPageNotes, it)) },
        nothing = from.nothing(),
        reading = from.reading(),
    )

    fun inConnectionsListRow(from: FlatInConnectionsListRow): ListRowOfConnections = ListRowOfConnections(
        key = inConnectionsConnectionKey(from.key(inConnectionsListRowKey)),
        seen = SeenOfConnections(bytes(from.seenAsByteBuffer())),
        title = inConnectionsTitle(from.title(inConnectionsListRowTitle)),
        computer = from.computer(inConnectionsListRowComputer)?.let { inConnectionsComputerName(it) },
        app = from.app(),
        site = from.site(),
        state = inConnectionsState(from.state()),
        startError = from.startError(inConnectionsListRowStartError)?.let { inConnectionsStartError(it) },
        waitingTools = from.waitingTools(),
        needsAccess = from.needsAccess(),
    )

    fun inConnectionsTitle(from: FlatInConnectionsTitle): TitleOfConnections = TitleOfConnections(
        name = from.name()?.let { TheirWordsOfConnections(it) },
        purpose = from.purpose()?.let { TheirWordsOfConnections(it) },
        account = from.account()?.let { TheirWordsOfConnections(it) },
        address = from.address()?.let { TheirWordsOfConnections(it) },
    )

    fun inConnectionsStartError(from: FlatInConnectionsStartError): StartErrorOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsStartErrorVariant.Credential -> StartErrorOfConnections.Credential(variable = from.variable()?.let { TheirWordsOfConnections(it) })
        FlatInConnectionsStartErrorVariant.StartFailed -> StartErrorOfConnections.StartFailed
        FlatInConnectionsStartErrorVariant.SwitchedOff -> StartErrorOfConnections.SwitchedOff
        FlatInConnectionsStartErrorVariant.NotConfigured -> StartErrorOfConnections.NotConfigured
        FlatInConnectionsStartErrorVariant.Changed -> StartErrorOfConnections.Changed
        FlatInConnectionsStartErrorVariant.Other -> StartErrorOfConnections.Other
        else -> throw BadBytes("StartErrorOfConnections $variant")
    }

    fun inConnectionsNote(from: FlatInConnectionsNote): NoteOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsNoteVariant.GithubEnded -> NoteOfConnections.GithubEnded(
            computer = from.computer(inConnectionsNoteGithubEndedComputer)?.let { inConnectionsComputerName(it) },
            explanation = all.sentences.inSentencesSentence(from.explanation(inConnectionsNoteGithubEndedExplanation)),
        )
        FlatInConnectionsNoteVariant.NotAnswering -> NoteOfConnections.NotAnswering(
            computer = inConnectionsComputerName(from.notAnsweringComputer(inConnectionsNoteNotAnsweringNotAnsweringComputer)),
        )
        FlatInConnectionsNoteVariant.CantRead -> NoteOfConnections.CantRead(
            computer = inConnectionsComputerName(from.cantReadComputer(inConnectionsNoteCantReadCantReadComputer)),
        )
        else -> throw BadBytes("NoteOfConnections $variant")
    }

    fun inConnectionsConnectionPage(from: FlatInConnectionsConnectionPage): ConnectionPageOfConnections = ConnectionPageOfConnections(
        key = inConnectionsConnectionKey(from.key(inConnectionsConnectionPageKey)),
        standing = inConnectionsStanding(from.standing()),
        reading = from.reading(),
        computer = from.computer(inConnectionsConnectionPageComputer)?.let { inConnectionsComputerName(it) },
        namesComputer = from.namesComputer(),
        facts = from.facts(inConnectionsConnectionPageFacts)?.let { inConnectionsFacts(it) },
        canChange = from.canChange(),
        change = from.change(inConnectionsConnectionPageChange)?.let { inConnectionsChangeShown(it) },
        policies = inConnectionsPartOfPolicies(from.policies(inConnectionsConnectionPagePolicies)),
        sandbox = from.sandbox(inConnectionsConnectionPageSandbox)?.let { inConnectionsPartOfSandbox(it) },
        uses = list(from.usesLength()) { inConnectionsUseRow(from.uses(inConnectionsConnectionPageUses, it)) },
        usesState = inConnectionsUsesState(from.usesState(inConnectionsConnectionPageUsesState)),
    )

    fun inConnectionsStanding(number: Int): StandingOfConnections = StandingOfConnections.entries[number]

    fun inConnectionsFacts(from: FlatInConnectionsFacts): FactsOfConnections = FactsOfConnections(
        title = inConnectionsTitle(from.title(inConnectionsFactsTitle)),
        state = inConnectionsState(from.state()),
        startError = from.startError(inConnectionsFactsStartError)?.let { inConnectionsStartError(it) },
        problem = from.problem()?.let { TheirWordsOfConnections(it) },
        app = from.app(),
        site = from.site(),
        tools = from.tools(inConnectionsFactsTools)?.let { inConnectionsToolCounts(it) },
        askForAccess = if (from.hasAskForAccess()) from.askForAccess() else null,
        needsAccess = from.needsAccess(inConnectionsFactsNeedsAccess)?.let { inConnectionsNeedsAccess(it) },
        lacksAccess = from.lacksAccess(inConnectionsFactsLacksAccess)?.let { inConnectionsLacksAccess(it) },
        enabledFor = if (from.hasEnabledFor()) from.enabledFor() else null,
    )

    fun inConnectionsToolCounts(from: FlatInConnectionsToolCounts): ToolCountsOfConnections = ToolCountsOfConnections(
        usable = from.usable(),
        waiting = from.waiting(),
    )

    fun inConnectionsNeedsAccess(from: FlatInConnectionsNeedsAccess): NeedsAccessOfConnections = NeedsAccessOfConnections(
        what = list(from.whatLength()) { TheirWordsOfConnections(from.what(it)) },
        askedAt = if (from.hasAskedAt()) from.askedAt() else null,
        card = from.card(),
    )

    fun inConnectionsLacksAccess(from: FlatInConnectionsLacksAccess): LacksAccessOfConnections = LacksAccessOfConnections(
        names = list(from.namesLength()) { TheirWordsOfConnections(from.names(it)) },
        andMore = from.andMore(),
    )

    fun inConnectionsChangeShown(from: FlatInConnectionsChangeShown): ChangeShownOfConnections = ChangeShownOfConnections(
        kind = inConnectionsChangeKind(from.kind(inConnectionsChangeShownKind)),
        state = inConnectionsChangeState(from.state(inConnectionsChangeShownState)),
    )

    fun inConnectionsChangeKind(from: FlatInConnectionsChangeKind): ChangeKindOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsChangeKindVariant.Set -> ChangeKindOfConnections.Set(action = from.action(), effect = inConnectionsEffect(from.effect()))
        FlatInConnectionsChangeKindVariant.AddRule -> ChangeKindOfConnections.AddRule(effect = inConnectionsRuleEffect(from.addRuleEffect()))
        FlatInConnectionsChangeKindVariant.ApproveTools -> ChangeKindOfConnections.ApproveTools(count = from.count())
        FlatInConnectionsChangeKindVariant.SwitchTool -> ChangeKindOfConnections.SwitchTool(tool = from.tool(), on = from.on())
        FlatInConnectionsChangeKindVariant.AskForAccess -> ChangeKindOfConnections.AskForAccess(on = from.on())
        else -> throw BadBytes("ChangeKindOfConnections $variant")
    }

    fun inConnectionsEffect(number: Int): EffectOfConnections = EffectOfConnections.entries[number]

    fun inConnectionsRuleEffect(number: Int): RuleEffectOfConnections = RuleEffectOfConnections.entries[number]

    fun inConnectionsChangeState(from: FlatInConnectionsChangeState): ChangeStateOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsChangeStateVariant.Saving -> ChangeStateOfConnections.Saving(asksThePerson = from.asksThePerson())
        FlatInConnectionsChangeStateVariant.Checking -> ChangeStateOfConnections.Checking
        FlatInConnectionsChangeStateVariant.Saved -> ChangeStateOfConnections.Saved
        FlatInConnectionsChangeStateVariant.SavedNotShown -> ChangeStateOfConnections.SavedNotShown
        FlatInConnectionsChangeStateVariant.WasThere -> ChangeStateOfConnections.WasThere
        FlatInConnectionsChangeStateVariant.NotVerified -> ChangeStateOfConnections.NotVerified
        FlatInConnectionsChangeStateVariant.NotSent -> ChangeStateOfConnections.NotSent
        FlatInConnectionsChangeStateVariant.Refused -> ChangeStateOfConnections.Refused(
            refused = inConnectionsRefused(from.refused(inConnectionsChangeStateRefusedRefused)),
        )
        FlatInConnectionsChangeStateVariant.NotKnown -> ChangeStateOfConnections.NotKnown
        else -> throw BadBytes("ChangeStateOfConnections $variant")
    }

    fun inConnectionsRefused(from: FlatInConnectionsRefused): RefusedOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsRefusedVariant.NotAllowedHere -> RefusedOfConnections.NotAllowedHere
        FlatInConnectionsRefusedVariant.ActionGone -> RefusedOfConnections.ActionGone
        FlatInConnectionsRefusedVariant.ActionOff -> RefusedOfConnections.ActionOff
        FlatInConnectionsRefusedVariant.NeedsMailRule -> RefusedOfConnections.NeedsMailRule
        FlatInConnectionsRefusedVariant.PublicMailDomain -> RefusedOfConnections.PublicMailDomain
        FlatInConnectionsRefusedVariant.BadTarget -> RefusedOfConnections.BadTarget
        FlatInConnectionsRefusedVariant.WrongTargetKind -> RefusedOfConnections.WrongTargetKind
        FlatInConnectionsRefusedVariant.StoppedByRule -> RefusedOfConnections.StoppedByRule(
            message = from.message()?.let { TheirWordsOfConnections(it) },
            rule = from.rule(),
        )
        FlatInConnectionsRefusedVariant.ToolChanged -> RefusedOfConnections.ToolChanged(tool = from.tool()?.let { TheirWordsOfConnections(it) })
        FlatInConnectionsRefusedVariant.ToolGone -> RefusedOfConnections.ToolGone
        FlatInConnectionsRefusedVariant.ToolNotApprovable -> RefusedOfConnections.ToolNotApprovable
        FlatInConnectionsRefusedVariant.OnlyOnTheComputer -> RefusedOfConnections.OnlyOnTheComputer
        FlatInConnectionsRefusedVariant.Other -> RefusedOfConnections.Other(code = from.code())
        else -> throw BadBytes("RefusedOfConnections $variant")
    }

    fun inConnectionsPolicies(from: FlatInConnectionsPolicies): PoliciesOfConnections = PoliciesOfConnections(
        settings = list(from.settingsLength()) { inConnectionsSettingRow(from.settings(inConnectionsPoliciesSettings, it)) },
        rules = list(from.rulesLength()) { inConnectionsRuleRow(from.rules(FlatInConnectionsRuleRow(), it)) },
        noRules = from.noRules(),
        unreadableRules = from.unreadableRules(),
        omittedRules = from.omittedRules(),
        mailIsApart = from.mailIsApart(),
        canAddRule = from.canAddRule(),
    )

    fun inConnectionsSettingRow(from: FlatInConnectionsSettingRow): SettingRowOfConnections = SettingRowOfConnections(
        action = from.action(),
        stamp = StampOfConnections(from.stamp()),
        name = inConnectionsSettingName(from.name(inConnectionsSettingRowName)),
        now = inConnectionsSettingNow(from.now(inConnectionsSettingRowNow)),
        from = if (from.hasFrom()) inConnectionsSettingFrom(from.from()) else null,
        hasMailRules = from.hasMailRules(),
        choices = list(from.choicesLength()) { inConnectionsSettingChoice(from.choices(inConnectionsSettingRowChoices, it)) },
        changing = from.changing(),
    )

    fun inConnectionsSettingName(from: FlatInConnectionsSettingName): SettingNameOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsSettingNameVariant.Action -> SettingNameOfConnections.Action(title = TheirWordsOfConnections(from.title()))
        FlatInConnectionsSettingNameVariant.OtherActions -> SettingNameOfConnections.OtherActions
        FlatInConnectionsSettingNameVariant.Unnamed -> SettingNameOfConnections.Unnamed
        else -> throw BadBytes("SettingNameOfConnections $variant")
    }

    fun inConnectionsSettingNow(from: FlatInConnectionsSettingNow): SettingNowOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsSettingNowVariant.Is -> SettingNowOfConnections.Is(effect = inConnectionsEffect(from.effect()))
        FlatInConnectionsSettingNowVariant.Default -> SettingNowOfConnections.Default
        FlatInConnectionsSettingNowVariant.Unavailable -> SettingNowOfConnections.Unavailable(
            saved = if (from.hasSaved()) inConnectionsEffect(from.saved()) else null,
        )
        FlatInConnectionsSettingNowVariant.Unknown -> SettingNowOfConnections.Unknown
        else -> throw BadBytes("SettingNowOfConnections $variant")
    }

    fun inConnectionsSettingFrom(number: Int): SettingFromOfConnections = SettingFromOfConnections.entries[number]

    fun inConnectionsSettingChoice(from: FlatInConnectionsSettingChoice): SettingChoiceOfConnections = SettingChoiceOfConnections(
        effect = inConnectionsEffect(from.effect()),
        isSet = from.isSet(),
        asksThePerson = from.asksThePerson(),
    )

    fun inConnectionsRuleRow(from: FlatInConnectionsRuleRow): RuleRowOfConnections = RuleRowOfConnections(
        id = from.id(),
        stamp = StampOfConnections(from.stamp()),
        who = inConnectionsWho(from.who(inConnectionsRuleRowWho)),
        action = inConnectionsRuleAction(from.action(inConnectionsRuleRowAction)),
        reach = inConnectionsReach(from.reach(inConnectionsRuleRowReach)),
        effect = if (from.hasEffect()) inConnectionsRuleEffect(from.effect()) else null,
        stoppedBy = from.stoppedBy(FlatInConnectionsStoppedBy())?.let { inConnectionsStoppedBy(it) },
        unavailable = from.unavailable(),
        fromACard = from.fromACard(),
        removal = inConnectionsRemoval(from.removal(inConnectionsRuleRowRemoval)),
    )

    fun inConnectionsWho(from: FlatInConnectionsWho): WhoOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsWhoVariant.Fonso -> WhoOfConnections.Fonso(id = FonsoId(from.id()), name = from.name())
        FlatInConnectionsWhoVariant.AnyFonso -> WhoOfConnections.AnyFonso
        FlatInConnectionsWhoVariant.Module -> WhoOfConnections.Module
        FlatInConnectionsWhoVariant.OtherComputer -> WhoOfConnections.OtherComputer(name = from.name()?.let { TheirWordsOfConnections(it) })
        FlatInConnectionsWhoVariant.Unknown -> WhoOfConnections.Unknown
        else -> throw BadBytes("WhoOfConnections $variant")
    }

    fun inConnectionsRuleAction(from: FlatInConnectionsRuleAction): RuleActionOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsRuleActionVariant.One -> RuleActionOfConnections.One(title = TheirWordsOfConnections(from.title()))
        FlatInConnectionsRuleActionVariant.Every -> RuleActionOfConnections.Every(exceptMail = from.exceptMail())
        else -> throw BadBytes("RuleActionOfConnections $variant")
    }

    fun inConnectionsReach(from: FlatInConnectionsReach): ReachOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsReachVariant.Everything -> ReachOfConnections.Everything
        FlatInConnectionsReachVariant.Address -> ReachOfConnections.Address(address = TheirWordsOfConnections(from.address()))
        FlatInConnectionsReachVariant.AnyoneAt -> ReachOfConnections.AnyoneAt(domain = TheirWordsOfConnections(from.domain()))
        FlatInConnectionsReachVariant.Site -> ReachOfConnections.Site(site = TheirWordsOfConnections(from.site()))
        FlatInConnectionsReachVariant.SiteAndBelow -> ReachOfConnections.SiteAndBelow(site = TheirWordsOfConnections(from.site()))
        FlatInConnectionsReachVariant.Unknown -> ReachOfConnections.Unknown
        else -> throw BadBytes("ReachOfConnections $variant")
    }

    fun inConnectionsStoppedBy(from: FlatInConnectionsStoppedBy): StoppedByOfConnections = StoppedByOfConnections(
        rule = from.rule(FlatInConnectionsRuleRow())?.let { inConnectionsRuleRow(it) },
    )

    fun inConnectionsRemoval(from: FlatInConnectionsRemoval): RemovalOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsRemovalVariant.NotOffered -> RemovalOfConnections.NotOffered
        FlatInConnectionsRemovalVariant.Offered -> RemovalOfConnections.Offered(asksThePerson = from.asksThePerson())
        FlatInConnectionsRemovalVariant.Underway -> RemovalOfConnections.Underway
        FlatInConnectionsRemovalVariant.Pending -> RemovalOfConnections.Pending
        FlatInConnectionsRemovalVariant.Removed -> RemovalOfConnections.Removed
        else -> throw BadBytes("RemovalOfConnections $variant")
    }

    fun inConnectionsPartOfPolicies(from: FlatInConnectionsPartOfPolicies): PartOfPoliciesOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsPartOfPoliciesVariant.Reading -> PartOfPoliciesOfConnections.Reading
        FlatInConnectionsPartOfPoliciesVariant.CantRead -> PartOfPoliciesOfConnections.CantRead
        FlatInConnectionsPartOfPoliciesVariant.Is -> PartOfPoliciesOfConnections.Is(
            value = inConnectionsPolicies(from.value(inConnectionsPartOfPoliciesIsValue)),
        )
        else -> throw BadBytes("PartOfPoliciesOfConnections $variant")
    }

    fun inConnectionsSandbox(from: FlatInConnectionsSandbox): SandboxOfConnections = SandboxOfConnections(
        access = inConnectionsAccess(from.access(inConnectionsSandboxAccess)),
        folders = list(from.foldersLength()) { TheirWordsOfConnections(from.folders(it)) },
        workingFolder = from.workingFolder()?.let { TheirWordsOfConnections(it) },
        server = inConnectionsServerState(from.server(inConnectionsSandboxServer)),
    )

    fun inConnectionsAccess(from: FlatInConnectionsAccess): AccessOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsAccessVariant.Folders -> AccessOfConnections.Folders(internet = from.internet())
        FlatInConnectionsAccessVariant.Full -> AccessOfConnections.Full(byTheSystem = if (from.hasByTheSystem()) from.byTheSystem() else null)
        else -> throw BadBytes("AccessOfConnections $variant")
    }

    fun inConnectionsServerState(from: FlatInConnectionsServerState): ServerStateOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsServerStateVariant.Running -> ServerStateOfConnections.Running
        FlatInConnectionsServerStateVariant.Starting -> ServerStateOfConnections.Starting
        FlatInConnectionsServerStateVariant.Ready -> ServerStateOfConnections.Ready
        FlatInConnectionsServerStateVariant.SwitchedOff -> ServerStateOfConnections.SwitchedOff
        FlatInConnectionsServerStateVariant.Refused -> ServerStateOfConnections.Refused(why = inConnectionsNotStarted(from.why()))
        FlatInConnectionsServerStateVariant.Failed -> ServerStateOfConnections.Failed(why = inConnectionsNotStarted(from.why()))
        FlatInConnectionsServerStateVariant.Unknown -> ServerStateOfConnections.Unknown
        else -> throw BadBytes("ServerStateOfConnections $variant")
    }

    fun inConnectionsNotStarted(number: Int): NotStartedOfConnections = NotStartedOfConnections.entries[number]

    fun inConnectionsPartOfSandbox(from: FlatInConnectionsPartOfSandbox): PartOfSandboxOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsPartOfSandboxVariant.Reading -> PartOfSandboxOfConnections.Reading
        FlatInConnectionsPartOfSandboxVariant.CantRead -> PartOfSandboxOfConnections.CantRead
        FlatInConnectionsPartOfSandboxVariant.Is -> PartOfSandboxOfConnections.Is(
            value = inConnectionsSandbox(from.value(inConnectionsPartOfSandboxIsValue)),
        )
        else -> throw BadBytes("PartOfSandboxOfConnections $variant")
    }

    fun inConnectionsUseRow(from: FlatInConnectionsUseRow): UseRowOfConnections = UseRowOfConnections(
        id = UseIdOfConnections(from.id()),
        action = TheirWordsOfConnections(from.action()),
        reached = inConnectionsReached(from.reached(inConnectionsUseRowReached)),
        who = inConnectionsWho(from.who(inConnectionsUseRowWho)),
        at = from.at(),
        verdict = inConnectionsVerdict(from.verdict()),
        because = if (from.hasBecause()) inConnectionsRefusedBecause(from.because()) else null,
        reason = from.reason()?.let { TheirWordsOfConnections(it) },
    )

    fun inConnectionsReached(from: FlatInConnectionsReached): ReachedOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsReachedVariant.Nothing -> ReachedOfConnections.Nothing
        FlatInConnectionsReachedVariant.One -> ReachedOfConnections.One(name = from.name()?.let { TheirWordsOfConnections(it) })
        FlatInConnectionsReachedVariant.Addresses -> ReachedOfConnections.Addresses(count = from.count())
        FlatInConnectionsReachedVariant.Sites -> ReachedOfConnections.Sites(count = from.count())
        FlatInConnectionsReachedVariant.Several -> ReachedOfConnections.Several(count = from.count())
        else -> throw BadBytes("ReachedOfConnections $variant")
    }

    fun inConnectionsVerdict(number: Int): VerdictOfConnections = VerdictOfConnections.entries[number]

    fun inConnectionsRefusedBecause(number: Int): RefusedBecauseOfConnections = RefusedBecauseOfConnections.entries[number]

    fun inConnectionsUsesState(from: FlatInConnectionsUsesState): UsesStateOfConnections = UsesStateOfConnections(
        reading = from.reading(),
        cantRead = from.cantRead(),
        someUnreadable = from.someUnreadable(),
        nothing = from.nothing(),
    )

    fun inConnectionsToolsPage(from: FlatInConnectionsToolsPage): ToolsPageOfConnections = ToolsPageOfConnections(
        tools = inConnectionsPartOfTools(from.tools(inConnectionsToolsPageTools)),
        canChange = from.canChange(),
        change = from.change(inConnectionsToolsPageChange)?.let { inConnectionsChangeShown(it) },
    )

    fun inConnectionsTools(from: FlatInConnectionsTools): ToolsOfConnections = ToolsOfConnections(
        listing = inConnectionsListing(from.listing()),
        waiting = list(from.waitingLength()) { inConnectionsToolRow(from.waiting(inConnectionsToolsWaiting, it)) },
        others = list(from.othersLength()) { inConnectionsToolRow(from.others(inConnectionsToolsOthers, it)) },
        unreadable = from.unreadable(),
        approve = inConnectionsApprove(from.approve(inConnectionsToolsApprove)),
    )

    fun inConnectionsListing(number: Int): ListingOfConnections = ListingOfConnections.entries[number]

    fun inConnectionsToolRow(from: FlatInConnectionsToolRow): ToolRowOfConnections = ToolRowOfConnections(
        key = from.key(inConnectionsToolRowKey)?.let { inConnectionsToolKey(it) },
        title = TheirWordsOfConnections(from.title()),
        description = from.description()?.let { TheirWordsOfConnections(it) },
        label = inConnectionsToolLabel(from.label(inConnectionsToolRowLabel)),
        standing = inConnectionsToolStanding(from.standing(inConnectionsToolRowStanding)),
        notOffered = if (from.hasNotOffered()) inConnectionsNotOffered(from.notOffered()) else null,
        switch = if (from.hasSwitchIt()) inConnectionsToolSwitch(from.switchIt()) else null,
        changing = from.changing(),
    )

    fun inConnectionsToolKey(from: FlatInConnectionsToolKey): ToolKeyOfConnections = ToolKeyOfConnections(
        name = from.name(),
        revision = from.revision(),
    )

    fun inConnectionsToolLabel(from: FlatInConnectionsToolLabel): ToolLabelOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsToolLabelVariant.Reads -> ToolLabelOfConnections.Reads
        FlatInConnectionsToolLabelVariant.Changes -> ToolLabelOfConnections.Changes(destroys = from.destroys())
        else -> throw BadBytes("ToolLabelOfConnections $variant")
    }

    fun inConnectionsToolStanding(from: FlatInConnectionsToolStanding): ToolStandingOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsToolStandingVariant.Usable -> ToolStandingOfConnections.Usable
        FlatInConnectionsToolStandingVariant.SwitchedOff -> ToolStandingOfConnections.SwitchedOff
        FlatInConnectionsToolStandingVariant.Waits -> ToolStandingOfConnections.Waits(
            because = inConnectionsWaitsBecause(from.because()),
            canBeApproved = from.canBeApproved(),
            chosen = from.chosen(),
            isNewHere = from.isNewHere(),
        )
        FlatInConnectionsToolStandingVariant.Unknown -> ToolStandingOfConnections.Unknown
        else -> throw BadBytes("ToolStandingOfConnections $variant")
    }

    fun inConnectionsWaitsBecause(number: Int): WaitsBecauseOfConnections = WaitsBecauseOfConnections.entries[number]

    fun inConnectionsNotOffered(number: Int): NotOfferedOfConnections = NotOfferedOfConnections.entries[number]

    fun inConnectionsToolSwitch(number: Int): ToolSwitchOfConnections = ToolSwitchOfConnections.entries[number]

    fun inConnectionsApprove(from: FlatInConnectionsApprove): ApproveOfConnections = ApproveOfConnections(
        stamp = StampOfConnections(from.stamp()),
        chosen = from.chosen(),
        goes = from.goes(),
        onlyOnTheComputer = from.onlyOnTheComputer(),
    )

    fun inConnectionsPartOfTools(from: FlatInConnectionsPartOfTools): PartOfToolsOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsPartOfToolsVariant.Reading -> PartOfToolsOfConnections.Reading
        FlatInConnectionsPartOfToolsVariant.CantRead -> PartOfToolsOfConnections.CantRead
        FlatInConnectionsPartOfToolsVariant.Is -> PartOfToolsOfConnections.Is(
            value = inConnectionsTools(from.value(inConnectionsPartOfToolsIsValue)),
        )
        else -> throw BadBytes("PartOfToolsOfConnections $variant")
    }

    fun inConnectionsHistoryPage(from: FlatInConnectionsHistoryPage): HistoryPageOfConnections = HistoryPageOfConnections(
        items = list(from.itemsLength()) { inConnectionsHistoryItem(from.items(inConnectionsHistoryPageItems, it)) },
        state = inConnectionsUsesState(from.state(inConnectionsHistoryPageState)),
    )

    fun inConnectionsHistoryItem(from: FlatInConnectionsHistoryItem): HistoryItemOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsHistoryItemVariant.Use -> HistoryItemOfConnections.Use(
            useRow = inConnectionsUseRow(from.useRow(inConnectionsHistoryItemUseUseRow)),
        )
        FlatInConnectionsHistoryItemVariant.More -> HistoryItemOfConnections.More(
            after = if (from.hasAfter()) UseIdOfConnections(from.after()) else null,
            state = inConnectionsMoreState(from.state()),
        )
        else -> throw BadBytes("HistoryItemOfConnections $variant")
    }

    fun inConnectionsMoreState(number: Int): MoreStateOfConnections = MoreStateOfConnections.entries[number]

    fun inConnectionsDraftPage(from: FlatInConnectionsDraftPage): DraftPageOfConnections = DraftPageOfConnections(
        stamp = StampOfConnections(from.stamp()),
        title = inConnectionsTitle(from.title(inConnectionsDraftPageTitle)),
        effect = inConnectionsRuleEffect(from.effect()),
        who = from.who(inConnectionsDraftPageWho)?.let { inConnectionsWho(it) },
        whoChoices = list(from.whoChoicesLength()) { inConnectionsWho(from.whoChoices(inConnectionsDraftPageWhoChoices, it)) },
        action = from.action(inConnectionsDraftPageAction)?.let { inConnectionsActionChoice(it) },
        actionChoices = list(from.actionChoicesLength()) { inConnectionsActionChoice(from.actionChoices(inConnectionsDraftPageActionChoices, it)) },
        kind = if (from.hasKind()) inConnectionsTargetKind(from.kind()) else null,
        kindChoices = list(from.kindChoicesLength()) { inConnectionsTargetKind(from.kindChoices(it)) },
        text = from.text(),
        wholeDomain = from.wholeDomain(),
        canBeWholeDomain = from.canBeWholeDomain(),
        clearFirst = if (from.hasClearFirst()) inConnectionsTargetKind(from.clearFirst()) else null,
        missing = if (from.hasMissing()) inConnectionsMissing(from.missing()) else null,
        rule = from.rule(inConnectionsDraftPageRule)?.let { inConnectionsRuleSentence(it) },
        asksThePerson = from.asksThePerson(),
        canAdd = from.canAdd(),
        state = from.state(inConnectionsDraftPageState)?.let { inConnectionsChangeState(it) },
    )

    fun inConnectionsActionChoice(from: FlatInConnectionsActionChoice): ActionChoiceOfConnections = ActionChoiceOfConnections(
        id = from.id(),
        action = inConnectionsRuleAction(from.action(inConnectionsActionChoiceAction)),
    )

    fun inConnectionsTargetKind(number: Int): TargetKindOfConnections = TargetKindOfConnections.entries[number]

    fun inConnectionsMissing(number: Int): MissingOfConnections = MissingOfConnections.entries[number]

    fun inConnectionsRuleSentence(from: FlatInConnectionsRuleSentence): RuleSentenceOfConnections = RuleSentenceOfConnections(
        who = inConnectionsWho(from.who(inConnectionsRuleSentenceWho)),
        effect = inConnectionsRuleEffect(from.effect()),
        action = inConnectionsRuleAction(from.action(inConnectionsRuleSentenceAction)),
        to = from.to()?.let { TheirWordsOfConnections(it) },
        reach = inConnectionsReach(from.reach(inConnectionsRuleSentenceReach)),
    )

    fun inConnectionsOnlyHere(from: FlatInConnectionsOnlyHere): OnlyHereOfConnections = OnlyHereOfConnections(
        fromMs = if (from.hasFromMs()) from.fromMs() else null,
        wasShared = from.wasShared(),
    )

    fun inConnectionsRuleSheet(from: FlatInConnectionsRuleSheet): RuleSheetOfConnections = RuleSheetOfConnections(
        sheet = all.permissions.inPermissionsSheet(from.sheet(inConnectionsRuleSheetSheet)),
        hasChanged = from.hasChanged(),
        takesATap = from.takesATap(),
    )

    fun inConnectionsRuleSharing(from: FlatInConnectionsRuleSharing): RuleSharingOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsRuleSharingVariant.Outdated -> RuleSharingOfConnections.Outdated
        FlatInConnectionsRuleSharingVariant.CantConfirm -> RuleSharingOfConnections.CantConfirm
        FlatInConnectionsRuleSharingVariant.Adding -> RuleSharingOfConnections.Adding
        FlatInConnectionsRuleSharingVariant.AddNotKnown -> RuleSharingOfConnections.AddNotKnown
        FlatInConnectionsRuleSharingVariant.Publishing -> RuleSharingOfConnections.Publishing
        FlatInConnectionsRuleSharingVariant.Published -> RuleSharingOfConnections.Published
        FlatInConnectionsRuleSharingVariant.NotPublished -> RuleSharingOfConnections.NotPublished(code = from.code())
        FlatInConnectionsRuleSharingVariant.PublishNotSent -> RuleSharingOfConnections.PublishNotSent
        FlatInConnectionsRuleSharingVariant.PublishNotKnown -> RuleSharingOfConnections.PublishNotKnown
        else -> throw BadBytes("RuleSharingOfConnections $variant")
    }

    fun inConnectionsUsePage(from: FlatInConnectionsUsePage): UsePageOfConnections = UsePageOfConnections(
        row = inConnectionsUseRow(from.row(inConnectionsUsePageRow)),
        targets = list(from.targetsLength()) { inConnectionsUseTarget(from.targets(inConnectionsUsePageTargets, it)) },
        byRule = from.byRule(inConnectionsUsePageByRule)?.let { inConnectionsByRule(it) },
        ending = inConnectionsEnding(from.ending()),
        code = from.code()?.let { TheirWordsOfConnections(it) },
    )

    fun inConnectionsUseTarget(from: FlatInConnectionsUseTarget): UseTargetOfConnections = UseTargetOfConnections(
        kind = if (from.hasKind()) inConnectionsTargetKind(from.kind()) else null,
        value = from.value()?.let { TheirWordsOfConnections(it) },
        byRule = from.byRule(inConnectionsUseTargetByRule)?.let { inConnectionsByRule(it) },
    )

    fun inConnectionsByRule(from: FlatInConnectionsByRule): ByRuleOfConnections = ByRuleOfConnections(
        id = from.id(),
        now = from.now(FlatInConnectionsRuleRow())?.let { inConnectionsRuleRow(it) },
    )

    fun inConnectionsEnding(number: Int): EndingOfConnections = EndingOfConnections.entries[number]
}
