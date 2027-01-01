// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.connections.Facts as FactsOfConnections
import io.cortexkit.alfonso.bridge.connections.HistoryItem as HistoryItemOfConnections
import io.cortexkit.alfonso.bridge.connections.HistoryPage as HistoryPageOfConnections
import io.cortexkit.alfonso.bridge.connections.LacksAccess as LacksAccessOfConnections
import io.cortexkit.alfonso.bridge.connections.LinkedService as LinkedServiceOfConnections
import io.cortexkit.alfonso.bridge.connections.ListPage as ListPageOfConnections
import io.cortexkit.alfonso.bridge.connections.ListRow as ListRowOfConnections
import io.cortexkit.alfonso.bridge.connections.NeedsAccess as NeedsAccessOfConnections
import io.cortexkit.alfonso.bridge.connections.Note as NoteOfConnections
import io.cortexkit.alfonso.bridge.connections.OnlyHere as OnlyHereOfConnections
import io.cortexkit.alfonso.bridge.connections.PartOfPolicies as PartOfPoliciesOfConnections
import io.cortexkit.alfonso.bridge.connections.PartOfSandbox as PartOfSandboxOfConnections
import io.cortexkit.alfonso.bridge.connections.PartOfTools as PartOfToolsOfConnections
import io.cortexkit.alfonso.bridge.connections.Policies as PoliciesOfConnections
import io.cortexkit.alfonso.bridge.connections.Reach as ReachOfConnections
import io.cortexkit.alfonso.bridge.connections.Reached as ReachedOfConnections
import io.cortexkit.alfonso.bridge.connections.Refused as RefusedOfConnections
import io.cortexkit.alfonso.bridge.connections.Removal as RemovalOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleAction as RuleActionOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleRow as RuleRowOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleSentence as RuleSentenceOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleSharing as RuleSharingOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleSheet as RuleSheetOfConnections
import io.cortexkit.alfonso.bridge.connections.Sandbox as SandboxOfConnections
import io.cortexkit.alfonso.bridge.connections.ServerState as ServerStateOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingChoice as SettingChoiceOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingName as SettingNameOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingNow as SettingNowOfConnections
import io.cortexkit.alfonso.bridge.connections.SettingRow as SettingRowOfConnections
import io.cortexkit.alfonso.bridge.connections.StartError as StartErrorOfConnections
import io.cortexkit.alfonso.bridge.connections.StoppedBy as StoppedByOfConnections
import io.cortexkit.alfonso.bridge.connections.Title as TitleOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolCounts as ToolCountsOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolKey as ToolKeyOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolLabel as ToolLabelOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolRow as ToolRowOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolStanding as ToolStandingOfConnections
import io.cortexkit.alfonso.bridge.connections.Tools as ToolsOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolsPage as ToolsPageOfConnections
import io.cortexkit.alfonso.bridge.connections.UsePage as UsePageOfConnections
import io.cortexkit.alfonso.bridge.connections.UseRow as UseRowOfConnections
import io.cortexkit.alfonso.bridge.connections.UseTarget as UseTargetOfConnections
import io.cortexkit.alfonso.bridge.connections.UsesState as UsesStateOfConnections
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

/** Each function puts one value into the buffer and returns its place there. */
internal class ConnectionsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inConnectionsLinkedService(from: LinkedServiceOfConnections): Int {
        val key = inConnectionsConnectionKey(from.key)
        val seen = bytes(from.seen.bytes)
        val name = text(from.name.text)
        val computer = inConnectionsComputerName(from.computer)
        val account = from.account?.let { text(it.text) } ?: 0
        FlatInConnectionsLinkedService.startInConnectionsLinkedService(to)
        FlatInConnectionsLinkedService.addKey(to, key)
        FlatInConnectionsLinkedService.addSeen(to, seen)
        FlatInConnectionsLinkedService.addName(to, name)
        FlatInConnectionsLinkedService.addComputer(to, computer)
        FlatInConnectionsLinkedService.addAccount(to, account)
        FlatInConnectionsLinkedService.addState(to, from.state.ordinal)
        return FlatInConnectionsLinkedService.endInConnectionsLinkedService(to)
    }

    fun inConnectionsConnectionKey(from: ConnectionKeyOfConnections): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInConnectionsConnectionKey.startInConnectionsConnectionKey(to)
        FlatInConnectionsConnectionKey.addComputer(to, computer)
        FlatInConnectionsConnectionKey.addId(to, id)
        return FlatInConnectionsConnectionKey.endInConnectionsConnectionKey(to)
    }

    fun inConnectionsComputerName(from: ComputerNameOfConnections): Int {
        val key = text(from.key.text)
        val name = text(from.name)
        val mark = from.mark?.let { text(it) } ?: 0
        FlatInConnectionsComputerName.startInConnectionsComputerName(to)
        FlatInConnectionsComputerName.addKey(to, key)
        FlatInConnectionsComputerName.addName(to, name)
        FlatInConnectionsComputerName.addMark(to, mark)
        return FlatInConnectionsComputerName.endInConnectionsComputerName(to)
    }

    fun inConnectionsListPage(from: ListPageOfConnections): Int {
        val rows = places(from.rows) { inConnectionsListRow(it) }
        val notes = places(from.notes) { inConnectionsNote(it) }
        FlatInConnectionsListPage.startInConnectionsListPage(to)
        FlatInConnectionsListPage.addRows(to, rows)
        FlatInConnectionsListPage.addNotes(to, notes)
        FlatInConnectionsListPage.addNothing(to, from.nothing)
        FlatInConnectionsListPage.addReading(to, from.reading)
        return FlatInConnectionsListPage.endInConnectionsListPage(to)
    }

    fun inConnectionsListRow(from: ListRowOfConnections): Int {
        val key = inConnectionsConnectionKey(from.key)
        val seen = bytes(from.seen.bytes)
        val title = inConnectionsTitle(from.title)
        val computer = from.computer?.let { inConnectionsComputerName(it) } ?: 0
        val app = text(from.app)
        val site = from.site?.let { text(it) } ?: 0
        val startError = from.startError?.let { inConnectionsStartError(it) } ?: 0
        FlatInConnectionsListRow.startInConnectionsListRow(to)
        FlatInConnectionsListRow.addKey(to, key)
        FlatInConnectionsListRow.addSeen(to, seen)
        FlatInConnectionsListRow.addTitle(to, title)
        FlatInConnectionsListRow.addComputer(to, computer)
        FlatInConnectionsListRow.addApp(to, app)
        FlatInConnectionsListRow.addSite(to, site)
        FlatInConnectionsListRow.addState(to, from.state.ordinal)
        FlatInConnectionsListRow.addStartError(to, startError)
        FlatInConnectionsListRow.addWaitingTools(to, from.waitingTools)
        FlatInConnectionsListRow.addNeedsAccess(to, from.needsAccess)
        return FlatInConnectionsListRow.endInConnectionsListRow(to)
    }

    fun inConnectionsTitle(from: TitleOfConnections): Int {
        val name = from.name?.let { text(it.text) } ?: 0
        val purpose = from.purpose?.let { text(it.text) } ?: 0
        val account = from.account?.let { text(it.text) } ?: 0
        val address = from.address?.let { text(it.text) } ?: 0
        FlatInConnectionsTitle.startInConnectionsTitle(to)
        FlatInConnectionsTitle.addName(to, name)
        FlatInConnectionsTitle.addPurpose(to, purpose)
        FlatInConnectionsTitle.addAccount(to, account)
        FlatInConnectionsTitle.addAddress(to, address)
        return FlatInConnectionsTitle.endInConnectionsTitle(to)
    }

    fun inConnectionsStartError(from: StartErrorOfConnections): Int = when (from) {
        is StartErrorOfConnections.Credential -> {
            val variable = from.variable?.let { text(it.text) } ?: 0
            FlatInConnectionsStartError.startInConnectionsStartError(to)
            FlatInConnectionsStartError.addVariant(to, FlatInConnectionsStartErrorVariant.Credential)
            FlatInConnectionsStartError.addVariable(to, variable)
            FlatInConnectionsStartError.endInConnectionsStartError(to)
        }
        StartErrorOfConnections.StartFailed -> {
            FlatInConnectionsStartError.startInConnectionsStartError(to)
            FlatInConnectionsStartError.addVariant(to, FlatInConnectionsStartErrorVariant.StartFailed)
            FlatInConnectionsStartError.endInConnectionsStartError(to)
        }
        StartErrorOfConnections.SwitchedOff -> {
            FlatInConnectionsStartError.startInConnectionsStartError(to)
            FlatInConnectionsStartError.addVariant(to, FlatInConnectionsStartErrorVariant.SwitchedOff)
            FlatInConnectionsStartError.endInConnectionsStartError(to)
        }
        StartErrorOfConnections.NotConfigured -> {
            FlatInConnectionsStartError.startInConnectionsStartError(to)
            FlatInConnectionsStartError.addVariant(to, FlatInConnectionsStartErrorVariant.NotConfigured)
            FlatInConnectionsStartError.endInConnectionsStartError(to)
        }
        StartErrorOfConnections.Changed -> {
            FlatInConnectionsStartError.startInConnectionsStartError(to)
            FlatInConnectionsStartError.addVariant(to, FlatInConnectionsStartErrorVariant.Changed)
            FlatInConnectionsStartError.endInConnectionsStartError(to)
        }
        StartErrorOfConnections.Other -> {
            FlatInConnectionsStartError.startInConnectionsStartError(to)
            FlatInConnectionsStartError.addVariant(to, FlatInConnectionsStartErrorVariant.Other)
            FlatInConnectionsStartError.endInConnectionsStartError(to)
        }
    }

    fun inConnectionsNote(from: NoteOfConnections): Int = when (from) {
        is NoteOfConnections.GithubEnded -> {
            val computer = from.computer?.let { inConnectionsComputerName(it) } ?: 0
            val explanation = all.sentences.inSentencesSentence(from.explanation)
            FlatInConnectionsNote.startInConnectionsNote(to)
            FlatInConnectionsNote.addVariant(to, FlatInConnectionsNoteVariant.GithubEnded)
            FlatInConnectionsNote.addComputer(to, computer)
            FlatInConnectionsNote.addExplanation(to, explanation)
            FlatInConnectionsNote.endInConnectionsNote(to)
        }
        is NoteOfConnections.NotAnswering -> {
            val notAnsweringComputer = inConnectionsComputerName(from.computer)
            FlatInConnectionsNote.startInConnectionsNote(to)
            FlatInConnectionsNote.addVariant(to, FlatInConnectionsNoteVariant.NotAnswering)
            FlatInConnectionsNote.addNotAnsweringComputer(to, notAnsweringComputer)
            FlatInConnectionsNote.endInConnectionsNote(to)
        }
        is NoteOfConnections.CantRead -> {
            val cantReadComputer = inConnectionsComputerName(from.computer)
            FlatInConnectionsNote.startInConnectionsNote(to)
            FlatInConnectionsNote.addVariant(to, FlatInConnectionsNoteVariant.CantRead)
            FlatInConnectionsNote.addCantReadComputer(to, cantReadComputer)
            FlatInConnectionsNote.endInConnectionsNote(to)
        }
    }

    fun inConnectionsConnectionPage(from: ConnectionPageOfConnections): Int {
        val key = inConnectionsConnectionKey(from.key)
        val computer = from.computer?.let { inConnectionsComputerName(it) } ?: 0
        val facts = from.facts?.let { inConnectionsFacts(it) } ?: 0
        val change = from.change?.let { inConnectionsChangeShown(it) } ?: 0
        val policies = inConnectionsPartOfPolicies(from.policies)
        val sandbox = from.sandbox?.let { inConnectionsPartOfSandbox(it) } ?: 0
        val uses = places(from.uses) { inConnectionsUseRow(it) }
        val usesState = inConnectionsUsesState(from.usesState)
        FlatInConnectionsConnectionPage.startInConnectionsConnectionPage(to)
        FlatInConnectionsConnectionPage.addKey(to, key)
        FlatInConnectionsConnectionPage.addStanding(to, from.standing.ordinal)
        FlatInConnectionsConnectionPage.addReading(to, from.reading)
        FlatInConnectionsConnectionPage.addComputer(to, computer)
        FlatInConnectionsConnectionPage.addNamesComputer(to, from.namesComputer)
        FlatInConnectionsConnectionPage.addFacts(to, facts)
        FlatInConnectionsConnectionPage.addCanChange(to, from.canChange)
        FlatInConnectionsConnectionPage.addChange(to, change)
        FlatInConnectionsConnectionPage.addPolicies(to, policies)
        FlatInConnectionsConnectionPage.addSandbox(to, sandbox)
        FlatInConnectionsConnectionPage.addUses(to, uses)
        FlatInConnectionsConnectionPage.addUsesState(to, usesState)
        return FlatInConnectionsConnectionPage.endInConnectionsConnectionPage(to)
    }

    fun inConnectionsFacts(from: FactsOfConnections): Int {
        val title = inConnectionsTitle(from.title)
        val startError = from.startError?.let { inConnectionsStartError(it) } ?: 0
        val problem = from.problem?.let { text(it.text) } ?: 0
        val app = text(from.app)
        val site = from.site?.let { text(it) } ?: 0
        val tools = from.tools?.let { inConnectionsToolCounts(it) } ?: 0
        val needsAccess = from.needsAccess?.let { inConnectionsNeedsAccess(it) } ?: 0
        val lacksAccess = from.lacksAccess?.let { inConnectionsLacksAccess(it) } ?: 0
        FlatInConnectionsFacts.startInConnectionsFacts(to)
        FlatInConnectionsFacts.addTitle(to, title)
        FlatInConnectionsFacts.addState(to, from.state.ordinal)
        FlatInConnectionsFacts.addStartError(to, startError)
        FlatInConnectionsFacts.addProblem(to, problem)
        FlatInConnectionsFacts.addApp(to, app)
        FlatInConnectionsFacts.addSite(to, site)
        FlatInConnectionsFacts.addTools(to, tools)
        from.askForAccess?.let { present { FlatInConnectionsFacts.addAskForAccess(to, it) } }
        FlatInConnectionsFacts.addNeedsAccess(to, needsAccess)
        FlatInConnectionsFacts.addLacksAccess(to, lacksAccess)
        from.enabledFor?.let { present { FlatInConnectionsFacts.addEnabledFor(to, it) } }
        return FlatInConnectionsFacts.endInConnectionsFacts(to)
    }

    fun inConnectionsToolCounts(from: ToolCountsOfConnections): Int {
        FlatInConnectionsToolCounts.startInConnectionsToolCounts(to)
        FlatInConnectionsToolCounts.addUsable(to, from.usable)
        FlatInConnectionsToolCounts.addWaiting(to, from.waiting)
        return FlatInConnectionsToolCounts.endInConnectionsToolCounts(to)
    }

    fun inConnectionsNeedsAccess(from: NeedsAccessOfConnections): Int {
        val what = places(from.what) { text(it.text) }
        val card = from.card?.let { text(it) } ?: 0
        FlatInConnectionsNeedsAccess.startInConnectionsNeedsAccess(to)
        FlatInConnectionsNeedsAccess.addWhat(to, what)
        from.askedAt?.let { present { FlatInConnectionsNeedsAccess.addAskedAt(to, it) } }
        FlatInConnectionsNeedsAccess.addCard(to, card)
        return FlatInConnectionsNeedsAccess.endInConnectionsNeedsAccess(to)
    }

    fun inConnectionsLacksAccess(from: LacksAccessOfConnections): Int {
        val names = places(from.names) { text(it.text) }
        FlatInConnectionsLacksAccess.startInConnectionsLacksAccess(to)
        FlatInConnectionsLacksAccess.addNames(to, names)
        FlatInConnectionsLacksAccess.addAndMore(to, from.andMore)
        return FlatInConnectionsLacksAccess.endInConnectionsLacksAccess(to)
    }

    fun inConnectionsChangeShown(from: ChangeShownOfConnections): Int {
        val kind = inConnectionsChangeKind(from.kind)
        val state = inConnectionsChangeState(from.state)
        FlatInConnectionsChangeShown.startInConnectionsChangeShown(to)
        FlatInConnectionsChangeShown.addKind(to, kind)
        FlatInConnectionsChangeShown.addState(to, state)
        return FlatInConnectionsChangeShown.endInConnectionsChangeShown(to)
    }

    fun inConnectionsChangeKind(from: ChangeKindOfConnections): Int = when (from) {
        is ChangeKindOfConnections.Set -> {
            val action = text(from.action)
            FlatInConnectionsChangeKind.startInConnectionsChangeKind(to)
            FlatInConnectionsChangeKind.addVariant(to, FlatInConnectionsChangeKindVariant.Set)
            FlatInConnectionsChangeKind.addAction(to, action)
            FlatInConnectionsChangeKind.addEffect(to, from.effect.ordinal)
            FlatInConnectionsChangeKind.endInConnectionsChangeKind(to)
        }
        is ChangeKindOfConnections.AddRule -> {
            FlatInConnectionsChangeKind.startInConnectionsChangeKind(to)
            FlatInConnectionsChangeKind.addVariant(to, FlatInConnectionsChangeKindVariant.AddRule)
            FlatInConnectionsChangeKind.addAddRuleEffect(to, from.effect.ordinal)
            FlatInConnectionsChangeKind.endInConnectionsChangeKind(to)
        }
        is ChangeKindOfConnections.ApproveTools -> {
            FlatInConnectionsChangeKind.startInConnectionsChangeKind(to)
            FlatInConnectionsChangeKind.addVariant(to, FlatInConnectionsChangeKindVariant.ApproveTools)
            FlatInConnectionsChangeKind.addCount(to, from.count)
            FlatInConnectionsChangeKind.endInConnectionsChangeKind(to)
        }
        is ChangeKindOfConnections.SwitchTool -> {
            val tool = text(from.tool)
            FlatInConnectionsChangeKind.startInConnectionsChangeKind(to)
            FlatInConnectionsChangeKind.addVariant(to, FlatInConnectionsChangeKindVariant.SwitchTool)
            FlatInConnectionsChangeKind.addTool(to, tool)
            FlatInConnectionsChangeKind.addOn(to, from.on)
            FlatInConnectionsChangeKind.endInConnectionsChangeKind(to)
        }
        is ChangeKindOfConnections.AskForAccess -> {
            FlatInConnectionsChangeKind.startInConnectionsChangeKind(to)
            FlatInConnectionsChangeKind.addVariant(to, FlatInConnectionsChangeKindVariant.AskForAccess)
            FlatInConnectionsChangeKind.addOn(to, from.on)
            FlatInConnectionsChangeKind.endInConnectionsChangeKind(to)
        }
    }

    fun inConnectionsChangeState(from: ChangeStateOfConnections): Int = when (from) {
        is ChangeStateOfConnections.Saving -> {
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.Saving)
            FlatInConnectionsChangeState.addAsksThePerson(to, from.asksThePerson)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
        ChangeStateOfConnections.Checking -> {
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.Checking)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
        ChangeStateOfConnections.Saved -> {
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.Saved)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
        ChangeStateOfConnections.SavedNotShown -> {
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.SavedNotShown)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
        ChangeStateOfConnections.WasThere -> {
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.WasThere)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
        ChangeStateOfConnections.NotVerified -> {
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.NotVerified)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
        ChangeStateOfConnections.NotSent -> {
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.NotSent)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
        is ChangeStateOfConnections.Refused -> {
            val refused = inConnectionsRefused(from.refused)
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.Refused)
            FlatInConnectionsChangeState.addRefused(to, refused)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
        ChangeStateOfConnections.NotKnown -> {
            FlatInConnectionsChangeState.startInConnectionsChangeState(to)
            FlatInConnectionsChangeState.addVariant(to, FlatInConnectionsChangeStateVariant.NotKnown)
            FlatInConnectionsChangeState.endInConnectionsChangeState(to)
        }
    }

    fun inConnectionsRefused(from: RefusedOfConnections): Int = when (from) {
        RefusedOfConnections.NotAllowedHere -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.NotAllowedHere)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.ActionGone -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.ActionGone)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.ActionOff -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.ActionOff)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.NeedsMailRule -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.NeedsMailRule)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.PublicMailDomain -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.PublicMailDomain)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.BadTarget -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.BadTarget)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.WrongTargetKind -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.WrongTargetKind)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        is RefusedOfConnections.StoppedByRule -> {
            val message = from.message?.let { text(it.text) } ?: 0
            val rule = from.rule?.let { text(it) } ?: 0
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.StoppedByRule)
            FlatInConnectionsRefused.addMessage(to, message)
            FlatInConnectionsRefused.addRule(to, rule)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        is RefusedOfConnections.ToolChanged -> {
            val tool = from.tool?.let { text(it.text) } ?: 0
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.ToolChanged)
            FlatInConnectionsRefused.addTool(to, tool)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.ToolGone -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.ToolGone)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.ToolNotApprovable -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.ToolNotApprovable)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        RefusedOfConnections.OnlyOnTheComputer -> {
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.OnlyOnTheComputer)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
        is RefusedOfConnections.Other -> {
            val code = from.code?.let { text(it) } ?: 0
            FlatInConnectionsRefused.startInConnectionsRefused(to)
            FlatInConnectionsRefused.addVariant(to, FlatInConnectionsRefusedVariant.Other)
            FlatInConnectionsRefused.addCode(to, code)
            FlatInConnectionsRefused.endInConnectionsRefused(to)
        }
    }

    fun inConnectionsPolicies(from: PoliciesOfConnections): Int {
        val settings = places(from.settings) { inConnectionsSettingRow(it) }
        val rules = places(from.rules) { inConnectionsRuleRow(it) }
        FlatInConnectionsPolicies.startInConnectionsPolicies(to)
        FlatInConnectionsPolicies.addSettings(to, settings)
        FlatInConnectionsPolicies.addRules(to, rules)
        FlatInConnectionsPolicies.addNoRules(to, from.noRules)
        FlatInConnectionsPolicies.addUnreadableRules(to, from.unreadableRules)
        FlatInConnectionsPolicies.addOmittedRules(to, from.omittedRules)
        FlatInConnectionsPolicies.addMailIsApart(to, from.mailIsApart)
        FlatInConnectionsPolicies.addCanAddRule(to, from.canAddRule)
        return FlatInConnectionsPolicies.endInConnectionsPolicies(to)
    }

    fun inConnectionsSettingRow(from: SettingRowOfConnections): Int {
        val action = from.action?.let { text(it) } ?: 0
        val name = inConnectionsSettingName(from.name)
        val now = inConnectionsSettingNow(from.now)
        val choices = places(from.choices) { inConnectionsSettingChoice(it) }
        FlatInConnectionsSettingRow.startInConnectionsSettingRow(to)
        FlatInConnectionsSettingRow.addAction(to, action)
        FlatInConnectionsSettingRow.addStamp(to, from.stamp.number)
        FlatInConnectionsSettingRow.addName(to, name)
        FlatInConnectionsSettingRow.addNow(to, now)
        from.from?.let { present { FlatInConnectionsSettingRow.addFrom(to, it.ordinal) } }
        FlatInConnectionsSettingRow.addHasMailRules(to, from.hasMailRules)
        FlatInConnectionsSettingRow.addChoices(to, choices)
        FlatInConnectionsSettingRow.addChanging(to, from.changing)
        return FlatInConnectionsSettingRow.endInConnectionsSettingRow(to)
    }

    fun inConnectionsSettingName(from: SettingNameOfConnections): Int = when (from) {
        is SettingNameOfConnections.Action -> {
            val title = text(from.title.text)
            FlatInConnectionsSettingName.startInConnectionsSettingName(to)
            FlatInConnectionsSettingName.addVariant(to, FlatInConnectionsSettingNameVariant.Action)
            FlatInConnectionsSettingName.addTitle(to, title)
            FlatInConnectionsSettingName.endInConnectionsSettingName(to)
        }
        SettingNameOfConnections.OtherActions -> {
            FlatInConnectionsSettingName.startInConnectionsSettingName(to)
            FlatInConnectionsSettingName.addVariant(to, FlatInConnectionsSettingNameVariant.OtherActions)
            FlatInConnectionsSettingName.endInConnectionsSettingName(to)
        }
        SettingNameOfConnections.Unnamed -> {
            FlatInConnectionsSettingName.startInConnectionsSettingName(to)
            FlatInConnectionsSettingName.addVariant(to, FlatInConnectionsSettingNameVariant.Unnamed)
            FlatInConnectionsSettingName.endInConnectionsSettingName(to)
        }
    }

    fun inConnectionsSettingNow(from: SettingNowOfConnections): Int = when (from) {
        is SettingNowOfConnections.Is -> {
            FlatInConnectionsSettingNow.startInConnectionsSettingNow(to)
            FlatInConnectionsSettingNow.addVariant(to, FlatInConnectionsSettingNowVariant.Is)
            FlatInConnectionsSettingNow.addEffect(to, from.effect.ordinal)
            FlatInConnectionsSettingNow.endInConnectionsSettingNow(to)
        }
        SettingNowOfConnections.Default -> {
            FlatInConnectionsSettingNow.startInConnectionsSettingNow(to)
            FlatInConnectionsSettingNow.addVariant(to, FlatInConnectionsSettingNowVariant.Default)
            FlatInConnectionsSettingNow.endInConnectionsSettingNow(to)
        }
        is SettingNowOfConnections.Unavailable -> {
            FlatInConnectionsSettingNow.startInConnectionsSettingNow(to)
            FlatInConnectionsSettingNow.addVariant(to, FlatInConnectionsSettingNowVariant.Unavailable)
            from.saved?.let { present { FlatInConnectionsSettingNow.addSaved(to, it.ordinal) } }
            FlatInConnectionsSettingNow.endInConnectionsSettingNow(to)
        }
        SettingNowOfConnections.Unknown -> {
            FlatInConnectionsSettingNow.startInConnectionsSettingNow(to)
            FlatInConnectionsSettingNow.addVariant(to, FlatInConnectionsSettingNowVariant.Unknown)
            FlatInConnectionsSettingNow.endInConnectionsSettingNow(to)
        }
    }

    fun inConnectionsSettingChoice(from: SettingChoiceOfConnections): Int {
        FlatInConnectionsSettingChoice.startInConnectionsSettingChoice(to)
        FlatInConnectionsSettingChoice.addEffect(to, from.effect.ordinal)
        FlatInConnectionsSettingChoice.addIsSet(to, from.isSet)
        FlatInConnectionsSettingChoice.addAsksThePerson(to, from.asksThePerson)
        return FlatInConnectionsSettingChoice.endInConnectionsSettingChoice(to)
    }

    fun inConnectionsRuleRow(from: RuleRowOfConnections): Int {
        val id = text(from.id)
        val who = inConnectionsWho(from.who)
        val action = inConnectionsRuleAction(from.action)
        val reach = inConnectionsReach(from.reach)
        val stoppedBy = from.stoppedBy?.let { inConnectionsStoppedBy(it) } ?: 0
        val removal = inConnectionsRemoval(from.removal)
        FlatInConnectionsRuleRow.startInConnectionsRuleRow(to)
        FlatInConnectionsRuleRow.addId(to, id)
        FlatInConnectionsRuleRow.addStamp(to, from.stamp.number)
        FlatInConnectionsRuleRow.addWho(to, who)
        FlatInConnectionsRuleRow.addAction(to, action)
        FlatInConnectionsRuleRow.addReach(to, reach)
        from.effect?.let { present { FlatInConnectionsRuleRow.addEffect(to, it.ordinal) } }
        FlatInConnectionsRuleRow.addStoppedBy(to, stoppedBy)
        FlatInConnectionsRuleRow.addUnavailable(to, from.unavailable)
        FlatInConnectionsRuleRow.addFromACard(to, from.fromACard)
        FlatInConnectionsRuleRow.addRemoval(to, removal)
        return FlatInConnectionsRuleRow.endInConnectionsRuleRow(to)
    }

    fun inConnectionsWho(from: WhoOfConnections): Int = when (from) {
        is WhoOfConnections.Fonso -> {
            val id = text(from.id.text)
            val name = from.name?.let { text(it) } ?: 0
            FlatInConnectionsWho.startInConnectionsWho(to)
            FlatInConnectionsWho.addVariant(to, FlatInConnectionsWhoVariant.Fonso)
            FlatInConnectionsWho.addId(to, id)
            FlatInConnectionsWho.addName(to, name)
            FlatInConnectionsWho.endInConnectionsWho(to)
        }
        WhoOfConnections.AnyFonso -> {
            FlatInConnectionsWho.startInConnectionsWho(to)
            FlatInConnectionsWho.addVariant(to, FlatInConnectionsWhoVariant.AnyFonso)
            FlatInConnectionsWho.endInConnectionsWho(to)
        }
        WhoOfConnections.Module -> {
            FlatInConnectionsWho.startInConnectionsWho(to)
            FlatInConnectionsWho.addVariant(to, FlatInConnectionsWhoVariant.Module)
            FlatInConnectionsWho.endInConnectionsWho(to)
        }
        is WhoOfConnections.OtherComputer -> {
            val name = from.name?.let { text(it.text) } ?: 0
            FlatInConnectionsWho.startInConnectionsWho(to)
            FlatInConnectionsWho.addVariant(to, FlatInConnectionsWhoVariant.OtherComputer)
            FlatInConnectionsWho.addName(to, name)
            FlatInConnectionsWho.endInConnectionsWho(to)
        }
        WhoOfConnections.Unknown -> {
            FlatInConnectionsWho.startInConnectionsWho(to)
            FlatInConnectionsWho.addVariant(to, FlatInConnectionsWhoVariant.Unknown)
            FlatInConnectionsWho.endInConnectionsWho(to)
        }
    }

    fun inConnectionsRuleAction(from: RuleActionOfConnections): Int = when (from) {
        is RuleActionOfConnections.One -> {
            val title = text(from.title.text)
            FlatInConnectionsRuleAction.startInConnectionsRuleAction(to)
            FlatInConnectionsRuleAction.addVariant(to, FlatInConnectionsRuleActionVariant.One)
            FlatInConnectionsRuleAction.addTitle(to, title)
            FlatInConnectionsRuleAction.endInConnectionsRuleAction(to)
        }
        is RuleActionOfConnections.Every -> {
            FlatInConnectionsRuleAction.startInConnectionsRuleAction(to)
            FlatInConnectionsRuleAction.addVariant(to, FlatInConnectionsRuleActionVariant.Every)
            FlatInConnectionsRuleAction.addExceptMail(to, from.exceptMail)
            FlatInConnectionsRuleAction.endInConnectionsRuleAction(to)
        }
    }

    fun inConnectionsReach(from: ReachOfConnections): Int = when (from) {
        ReachOfConnections.Everything -> {
            FlatInConnectionsReach.startInConnectionsReach(to)
            FlatInConnectionsReach.addVariant(to, FlatInConnectionsReachVariant.Everything)
            FlatInConnectionsReach.endInConnectionsReach(to)
        }
        is ReachOfConnections.Address -> {
            val address = text(from.address.text)
            FlatInConnectionsReach.startInConnectionsReach(to)
            FlatInConnectionsReach.addVariant(to, FlatInConnectionsReachVariant.Address)
            FlatInConnectionsReach.addAddress(to, address)
            FlatInConnectionsReach.endInConnectionsReach(to)
        }
        is ReachOfConnections.AnyoneAt -> {
            val domain = text(from.domain.text)
            FlatInConnectionsReach.startInConnectionsReach(to)
            FlatInConnectionsReach.addVariant(to, FlatInConnectionsReachVariant.AnyoneAt)
            FlatInConnectionsReach.addDomain(to, domain)
            FlatInConnectionsReach.endInConnectionsReach(to)
        }
        is ReachOfConnections.Site -> {
            val site = text(from.site.text)
            FlatInConnectionsReach.startInConnectionsReach(to)
            FlatInConnectionsReach.addVariant(to, FlatInConnectionsReachVariant.Site)
            FlatInConnectionsReach.addSite(to, site)
            FlatInConnectionsReach.endInConnectionsReach(to)
        }
        is ReachOfConnections.SiteAndBelow -> {
            val site = text(from.site.text)
            FlatInConnectionsReach.startInConnectionsReach(to)
            FlatInConnectionsReach.addVariant(to, FlatInConnectionsReachVariant.SiteAndBelow)
            FlatInConnectionsReach.addSite(to, site)
            FlatInConnectionsReach.endInConnectionsReach(to)
        }
        ReachOfConnections.Unknown -> {
            FlatInConnectionsReach.startInConnectionsReach(to)
            FlatInConnectionsReach.addVariant(to, FlatInConnectionsReachVariant.Unknown)
            FlatInConnectionsReach.endInConnectionsReach(to)
        }
    }

    fun inConnectionsStoppedBy(from: StoppedByOfConnections): Int {
        val rule = from.rule?.let { inConnectionsRuleRow(it) } ?: 0
        FlatInConnectionsStoppedBy.startInConnectionsStoppedBy(to)
        FlatInConnectionsStoppedBy.addRule(to, rule)
        return FlatInConnectionsStoppedBy.endInConnectionsStoppedBy(to)
    }

    fun inConnectionsRemoval(from: RemovalOfConnections): Int = when (from) {
        RemovalOfConnections.NotOffered -> {
            FlatInConnectionsRemoval.startInConnectionsRemoval(to)
            FlatInConnectionsRemoval.addVariant(to, FlatInConnectionsRemovalVariant.NotOffered)
            FlatInConnectionsRemoval.endInConnectionsRemoval(to)
        }
        is RemovalOfConnections.Offered -> {
            FlatInConnectionsRemoval.startInConnectionsRemoval(to)
            FlatInConnectionsRemoval.addVariant(to, FlatInConnectionsRemovalVariant.Offered)
            FlatInConnectionsRemoval.addAsksThePerson(to, from.asksThePerson)
            FlatInConnectionsRemoval.endInConnectionsRemoval(to)
        }
        RemovalOfConnections.Underway -> {
            FlatInConnectionsRemoval.startInConnectionsRemoval(to)
            FlatInConnectionsRemoval.addVariant(to, FlatInConnectionsRemovalVariant.Underway)
            FlatInConnectionsRemoval.endInConnectionsRemoval(to)
        }
        RemovalOfConnections.Pending -> {
            FlatInConnectionsRemoval.startInConnectionsRemoval(to)
            FlatInConnectionsRemoval.addVariant(to, FlatInConnectionsRemovalVariant.Pending)
            FlatInConnectionsRemoval.endInConnectionsRemoval(to)
        }
        RemovalOfConnections.Removed -> {
            FlatInConnectionsRemoval.startInConnectionsRemoval(to)
            FlatInConnectionsRemoval.addVariant(to, FlatInConnectionsRemovalVariant.Removed)
            FlatInConnectionsRemoval.endInConnectionsRemoval(to)
        }
    }

    fun inConnectionsPartOfPolicies(from: PartOfPoliciesOfConnections): Int = when (from) {
        PartOfPoliciesOfConnections.Reading -> {
            FlatInConnectionsPartOfPolicies.startInConnectionsPartOfPolicies(to)
            FlatInConnectionsPartOfPolicies.addVariant(to, FlatInConnectionsPartOfPoliciesVariant.Reading)
            FlatInConnectionsPartOfPolicies.endInConnectionsPartOfPolicies(to)
        }
        PartOfPoliciesOfConnections.CantRead -> {
            FlatInConnectionsPartOfPolicies.startInConnectionsPartOfPolicies(to)
            FlatInConnectionsPartOfPolicies.addVariant(to, FlatInConnectionsPartOfPoliciesVariant.CantRead)
            FlatInConnectionsPartOfPolicies.endInConnectionsPartOfPolicies(to)
        }
        is PartOfPoliciesOfConnections.Is -> {
            val value = inConnectionsPolicies(from.value)
            FlatInConnectionsPartOfPolicies.startInConnectionsPartOfPolicies(to)
            FlatInConnectionsPartOfPolicies.addVariant(to, FlatInConnectionsPartOfPoliciesVariant.Is)
            FlatInConnectionsPartOfPolicies.addValue(to, value)
            FlatInConnectionsPartOfPolicies.endInConnectionsPartOfPolicies(to)
        }
    }

    fun inConnectionsSandbox(from: SandboxOfConnections): Int {
        val access = inConnectionsAccess(from.access)
        val folders = places(from.folders) { text(it.text) }
        val workingFolder = from.workingFolder?.let { text(it.text) } ?: 0
        val server = inConnectionsServerState(from.server)
        FlatInConnectionsSandbox.startInConnectionsSandbox(to)
        FlatInConnectionsSandbox.addAccess(to, access)
        FlatInConnectionsSandbox.addFolders(to, folders)
        FlatInConnectionsSandbox.addWorkingFolder(to, workingFolder)
        FlatInConnectionsSandbox.addServer(to, server)
        return FlatInConnectionsSandbox.endInConnectionsSandbox(to)
    }

    fun inConnectionsAccess(from: AccessOfConnections): Int = when (from) {
        is AccessOfConnections.Folders -> {
            FlatInConnectionsAccess.startInConnectionsAccess(to)
            FlatInConnectionsAccess.addVariant(to, FlatInConnectionsAccessVariant.Folders)
            FlatInConnectionsAccess.addInternet(to, from.internet)
            FlatInConnectionsAccess.endInConnectionsAccess(to)
        }
        is AccessOfConnections.Full -> {
            FlatInConnectionsAccess.startInConnectionsAccess(to)
            FlatInConnectionsAccess.addVariant(to, FlatInConnectionsAccessVariant.Full)
            from.byTheSystem?.let { present { FlatInConnectionsAccess.addByTheSystem(to, it) } }
            FlatInConnectionsAccess.endInConnectionsAccess(to)
        }
    }

    fun inConnectionsServerState(from: ServerStateOfConnections): Int = when (from) {
        ServerStateOfConnections.Running -> {
            FlatInConnectionsServerState.startInConnectionsServerState(to)
            FlatInConnectionsServerState.addVariant(to, FlatInConnectionsServerStateVariant.Running)
            FlatInConnectionsServerState.endInConnectionsServerState(to)
        }
        ServerStateOfConnections.Starting -> {
            FlatInConnectionsServerState.startInConnectionsServerState(to)
            FlatInConnectionsServerState.addVariant(to, FlatInConnectionsServerStateVariant.Starting)
            FlatInConnectionsServerState.endInConnectionsServerState(to)
        }
        ServerStateOfConnections.Ready -> {
            FlatInConnectionsServerState.startInConnectionsServerState(to)
            FlatInConnectionsServerState.addVariant(to, FlatInConnectionsServerStateVariant.Ready)
            FlatInConnectionsServerState.endInConnectionsServerState(to)
        }
        ServerStateOfConnections.SwitchedOff -> {
            FlatInConnectionsServerState.startInConnectionsServerState(to)
            FlatInConnectionsServerState.addVariant(to, FlatInConnectionsServerStateVariant.SwitchedOff)
            FlatInConnectionsServerState.endInConnectionsServerState(to)
        }
        is ServerStateOfConnections.Refused -> {
            FlatInConnectionsServerState.startInConnectionsServerState(to)
            FlatInConnectionsServerState.addVariant(to, FlatInConnectionsServerStateVariant.Refused)
            FlatInConnectionsServerState.addWhy(to, from.why.ordinal)
            FlatInConnectionsServerState.endInConnectionsServerState(to)
        }
        is ServerStateOfConnections.Failed -> {
            FlatInConnectionsServerState.startInConnectionsServerState(to)
            FlatInConnectionsServerState.addVariant(to, FlatInConnectionsServerStateVariant.Failed)
            FlatInConnectionsServerState.addWhy(to, from.why.ordinal)
            FlatInConnectionsServerState.endInConnectionsServerState(to)
        }
        ServerStateOfConnections.Unknown -> {
            FlatInConnectionsServerState.startInConnectionsServerState(to)
            FlatInConnectionsServerState.addVariant(to, FlatInConnectionsServerStateVariant.Unknown)
            FlatInConnectionsServerState.endInConnectionsServerState(to)
        }
    }

    fun inConnectionsPartOfSandbox(from: PartOfSandboxOfConnections): Int = when (from) {
        PartOfSandboxOfConnections.Reading -> {
            FlatInConnectionsPartOfSandbox.startInConnectionsPartOfSandbox(to)
            FlatInConnectionsPartOfSandbox.addVariant(to, FlatInConnectionsPartOfSandboxVariant.Reading)
            FlatInConnectionsPartOfSandbox.endInConnectionsPartOfSandbox(to)
        }
        PartOfSandboxOfConnections.CantRead -> {
            FlatInConnectionsPartOfSandbox.startInConnectionsPartOfSandbox(to)
            FlatInConnectionsPartOfSandbox.addVariant(to, FlatInConnectionsPartOfSandboxVariant.CantRead)
            FlatInConnectionsPartOfSandbox.endInConnectionsPartOfSandbox(to)
        }
        is PartOfSandboxOfConnections.Is -> {
            val value = inConnectionsSandbox(from.value)
            FlatInConnectionsPartOfSandbox.startInConnectionsPartOfSandbox(to)
            FlatInConnectionsPartOfSandbox.addVariant(to, FlatInConnectionsPartOfSandboxVariant.Is)
            FlatInConnectionsPartOfSandbox.addValue(to, value)
            FlatInConnectionsPartOfSandbox.endInConnectionsPartOfSandbox(to)
        }
    }

    fun inConnectionsUseRow(from: UseRowOfConnections): Int {
        val action = text(from.action.text)
        val reached = inConnectionsReached(from.reached)
        val who = inConnectionsWho(from.who)
        val reason = from.reason?.let { text(it.text) } ?: 0
        FlatInConnectionsUseRow.startInConnectionsUseRow(to)
        FlatInConnectionsUseRow.addId(to, from.id.number)
        FlatInConnectionsUseRow.addAction(to, action)
        FlatInConnectionsUseRow.addReached(to, reached)
        FlatInConnectionsUseRow.addWho(to, who)
        FlatInConnectionsUseRow.addAt(to, from.at)
        FlatInConnectionsUseRow.addVerdict(to, from.verdict.ordinal)
        from.because?.let { present { FlatInConnectionsUseRow.addBecause(to, it.ordinal) } }
        FlatInConnectionsUseRow.addReason(to, reason)
        return FlatInConnectionsUseRow.endInConnectionsUseRow(to)
    }

    fun inConnectionsReached(from: ReachedOfConnections): Int = when (from) {
        ReachedOfConnections.Nothing -> {
            FlatInConnectionsReached.startInConnectionsReached(to)
            FlatInConnectionsReached.addVariant(to, FlatInConnectionsReachedVariant.Nothing)
            FlatInConnectionsReached.endInConnectionsReached(to)
        }
        is ReachedOfConnections.One -> {
            val name = from.name?.let { text(it.text) } ?: 0
            FlatInConnectionsReached.startInConnectionsReached(to)
            FlatInConnectionsReached.addVariant(to, FlatInConnectionsReachedVariant.One)
            FlatInConnectionsReached.addName(to, name)
            FlatInConnectionsReached.endInConnectionsReached(to)
        }
        is ReachedOfConnections.Addresses -> {
            FlatInConnectionsReached.startInConnectionsReached(to)
            FlatInConnectionsReached.addVariant(to, FlatInConnectionsReachedVariant.Addresses)
            FlatInConnectionsReached.addCount(to, from.count)
            FlatInConnectionsReached.endInConnectionsReached(to)
        }
        is ReachedOfConnections.Sites -> {
            FlatInConnectionsReached.startInConnectionsReached(to)
            FlatInConnectionsReached.addVariant(to, FlatInConnectionsReachedVariant.Sites)
            FlatInConnectionsReached.addCount(to, from.count)
            FlatInConnectionsReached.endInConnectionsReached(to)
        }
        is ReachedOfConnections.Several -> {
            FlatInConnectionsReached.startInConnectionsReached(to)
            FlatInConnectionsReached.addVariant(to, FlatInConnectionsReachedVariant.Several)
            FlatInConnectionsReached.addCount(to, from.count)
            FlatInConnectionsReached.endInConnectionsReached(to)
        }
    }

    fun inConnectionsUsesState(from: UsesStateOfConnections): Int {
        FlatInConnectionsUsesState.startInConnectionsUsesState(to)
        FlatInConnectionsUsesState.addReading(to, from.reading)
        FlatInConnectionsUsesState.addCantRead(to, from.cantRead)
        FlatInConnectionsUsesState.addSomeUnreadable(to, from.someUnreadable)
        FlatInConnectionsUsesState.addNothing(to, from.nothing)
        return FlatInConnectionsUsesState.endInConnectionsUsesState(to)
    }

    fun inConnectionsToolsPage(from: ToolsPageOfConnections): Int {
        val tools = inConnectionsPartOfTools(from.tools)
        val change = from.change?.let { inConnectionsChangeShown(it) } ?: 0
        FlatInConnectionsToolsPage.startInConnectionsToolsPage(to)
        FlatInConnectionsToolsPage.addTools(to, tools)
        FlatInConnectionsToolsPage.addCanChange(to, from.canChange)
        FlatInConnectionsToolsPage.addChange(to, change)
        return FlatInConnectionsToolsPage.endInConnectionsToolsPage(to)
    }

    fun inConnectionsTools(from: ToolsOfConnections): Int {
        val waiting = places(from.waiting) { inConnectionsToolRow(it) }
        val others = places(from.others) { inConnectionsToolRow(it) }
        val approve = inConnectionsApprove(from.approve)
        FlatInConnectionsTools.startInConnectionsTools(to)
        FlatInConnectionsTools.addListing(to, from.listing.ordinal)
        FlatInConnectionsTools.addWaiting(to, waiting)
        FlatInConnectionsTools.addOthers(to, others)
        FlatInConnectionsTools.addUnreadable(to, from.unreadable)
        FlatInConnectionsTools.addApprove(to, approve)
        return FlatInConnectionsTools.endInConnectionsTools(to)
    }

    fun inConnectionsToolRow(from: ToolRowOfConnections): Int {
        val key = from.key?.let { inConnectionsToolKey(it) } ?: 0
        val title = text(from.title.text)
        val description = from.description?.let { text(it.text) } ?: 0
        val label = inConnectionsToolLabel(from.label)
        val standing = inConnectionsToolStanding(from.standing)
        FlatInConnectionsToolRow.startInConnectionsToolRow(to)
        FlatInConnectionsToolRow.addKey(to, key)
        FlatInConnectionsToolRow.addTitle(to, title)
        FlatInConnectionsToolRow.addDescription(to, description)
        FlatInConnectionsToolRow.addLabel(to, label)
        FlatInConnectionsToolRow.addStanding(to, standing)
        from.notOffered?.let { present { FlatInConnectionsToolRow.addNotOffered(to, it.ordinal) } }
        from.switch?.let { present { FlatInConnectionsToolRow.addSwitchIt(to, it.ordinal) } }
        FlatInConnectionsToolRow.addChanging(to, from.changing)
        return FlatInConnectionsToolRow.endInConnectionsToolRow(to)
    }

    fun inConnectionsToolKey(from: ToolKeyOfConnections): Int {
        val name = text(from.name)
        val revision = text(from.revision)
        FlatInConnectionsToolKey.startInConnectionsToolKey(to)
        FlatInConnectionsToolKey.addName(to, name)
        FlatInConnectionsToolKey.addRevision(to, revision)
        return FlatInConnectionsToolKey.endInConnectionsToolKey(to)
    }

    fun inConnectionsToolLabel(from: ToolLabelOfConnections): Int = when (from) {
        ToolLabelOfConnections.Reads -> {
            FlatInConnectionsToolLabel.startInConnectionsToolLabel(to)
            FlatInConnectionsToolLabel.addVariant(to, FlatInConnectionsToolLabelVariant.Reads)
            FlatInConnectionsToolLabel.endInConnectionsToolLabel(to)
        }
        is ToolLabelOfConnections.Changes -> {
            FlatInConnectionsToolLabel.startInConnectionsToolLabel(to)
            FlatInConnectionsToolLabel.addVariant(to, FlatInConnectionsToolLabelVariant.Changes)
            FlatInConnectionsToolLabel.addDestroys(to, from.destroys)
            FlatInConnectionsToolLabel.endInConnectionsToolLabel(to)
        }
    }

    fun inConnectionsToolStanding(from: ToolStandingOfConnections): Int = when (from) {
        ToolStandingOfConnections.Usable -> {
            FlatInConnectionsToolStanding.startInConnectionsToolStanding(to)
            FlatInConnectionsToolStanding.addVariant(to, FlatInConnectionsToolStandingVariant.Usable)
            FlatInConnectionsToolStanding.endInConnectionsToolStanding(to)
        }
        ToolStandingOfConnections.SwitchedOff -> {
            FlatInConnectionsToolStanding.startInConnectionsToolStanding(to)
            FlatInConnectionsToolStanding.addVariant(to, FlatInConnectionsToolStandingVariant.SwitchedOff)
            FlatInConnectionsToolStanding.endInConnectionsToolStanding(to)
        }
        is ToolStandingOfConnections.Waits -> {
            FlatInConnectionsToolStanding.startInConnectionsToolStanding(to)
            FlatInConnectionsToolStanding.addVariant(to, FlatInConnectionsToolStandingVariant.Waits)
            FlatInConnectionsToolStanding.addBecause(to, from.because.ordinal)
            FlatInConnectionsToolStanding.addCanBeApproved(to, from.canBeApproved)
            FlatInConnectionsToolStanding.addChosen(to, from.chosen)
            FlatInConnectionsToolStanding.addIsNewHere(to, from.isNewHere)
            FlatInConnectionsToolStanding.endInConnectionsToolStanding(to)
        }
        ToolStandingOfConnections.Unknown -> {
            FlatInConnectionsToolStanding.startInConnectionsToolStanding(to)
            FlatInConnectionsToolStanding.addVariant(to, FlatInConnectionsToolStandingVariant.Unknown)
            FlatInConnectionsToolStanding.endInConnectionsToolStanding(to)
        }
    }

    fun inConnectionsApprove(from: ApproveOfConnections): Int {
        FlatInConnectionsApprove.startInConnectionsApprove(to)
        FlatInConnectionsApprove.addStamp(to, from.stamp.number)
        FlatInConnectionsApprove.addChosen(to, from.chosen)
        FlatInConnectionsApprove.addGoes(to, from.goes)
        FlatInConnectionsApprove.addOnlyOnTheComputer(to, from.onlyOnTheComputer)
        return FlatInConnectionsApprove.endInConnectionsApprove(to)
    }

    fun inConnectionsPartOfTools(from: PartOfToolsOfConnections): Int = when (from) {
        PartOfToolsOfConnections.Reading -> {
            FlatInConnectionsPartOfTools.startInConnectionsPartOfTools(to)
            FlatInConnectionsPartOfTools.addVariant(to, FlatInConnectionsPartOfToolsVariant.Reading)
            FlatInConnectionsPartOfTools.endInConnectionsPartOfTools(to)
        }
        PartOfToolsOfConnections.CantRead -> {
            FlatInConnectionsPartOfTools.startInConnectionsPartOfTools(to)
            FlatInConnectionsPartOfTools.addVariant(to, FlatInConnectionsPartOfToolsVariant.CantRead)
            FlatInConnectionsPartOfTools.endInConnectionsPartOfTools(to)
        }
        is PartOfToolsOfConnections.Is -> {
            val value = inConnectionsTools(from.value)
            FlatInConnectionsPartOfTools.startInConnectionsPartOfTools(to)
            FlatInConnectionsPartOfTools.addVariant(to, FlatInConnectionsPartOfToolsVariant.Is)
            FlatInConnectionsPartOfTools.addValue(to, value)
            FlatInConnectionsPartOfTools.endInConnectionsPartOfTools(to)
        }
    }

    fun inConnectionsHistoryPage(from: HistoryPageOfConnections): Int {
        val items = places(from.items) { inConnectionsHistoryItem(it) }
        val state = inConnectionsUsesState(from.state)
        FlatInConnectionsHistoryPage.startInConnectionsHistoryPage(to)
        FlatInConnectionsHistoryPage.addItems(to, items)
        FlatInConnectionsHistoryPage.addState(to, state)
        return FlatInConnectionsHistoryPage.endInConnectionsHistoryPage(to)
    }

    fun inConnectionsHistoryItem(from: HistoryItemOfConnections): Int = when (from) {
        is HistoryItemOfConnections.Use -> {
            val useRow = inConnectionsUseRow(from.useRow)
            FlatInConnectionsHistoryItem.startInConnectionsHistoryItem(to)
            FlatInConnectionsHistoryItem.addVariant(to, FlatInConnectionsHistoryItemVariant.Use)
            FlatInConnectionsHistoryItem.addUseRow(to, useRow)
            FlatInConnectionsHistoryItem.endInConnectionsHistoryItem(to)
        }
        is HistoryItemOfConnections.More -> {
            FlatInConnectionsHistoryItem.startInConnectionsHistoryItem(to)
            FlatInConnectionsHistoryItem.addVariant(to, FlatInConnectionsHistoryItemVariant.More)
            from.after?.let { present { FlatInConnectionsHistoryItem.addAfter(to, it.number) } }
            FlatInConnectionsHistoryItem.addState(to, from.state.ordinal)
            FlatInConnectionsHistoryItem.endInConnectionsHistoryItem(to)
        }
    }

    fun inConnectionsDraftPage(from: DraftPageOfConnections): Int {
        val title = inConnectionsTitle(from.title)
        val who = from.who?.let { inConnectionsWho(it) } ?: 0
        val whoChoices = places(from.whoChoices) { inConnectionsWho(it) }
        val action = from.action?.let { inConnectionsActionChoice(it) } ?: 0
        val actionChoices = places(from.actionChoices) { inConnectionsActionChoice(it) }
        val kindChoices = ordinals(from.kindChoices) { it.ordinal }
        val text = text(from.text)
        val rule = from.rule?.let { inConnectionsRuleSentence(it) } ?: 0
        val state = from.state?.let { inConnectionsChangeState(it) } ?: 0
        FlatInConnectionsDraftPage.startInConnectionsDraftPage(to)
        FlatInConnectionsDraftPage.addStamp(to, from.stamp.number)
        FlatInConnectionsDraftPage.addTitle(to, title)
        FlatInConnectionsDraftPage.addEffect(to, from.effect.ordinal)
        FlatInConnectionsDraftPage.addWho(to, who)
        FlatInConnectionsDraftPage.addWhoChoices(to, whoChoices)
        FlatInConnectionsDraftPage.addAction(to, action)
        FlatInConnectionsDraftPage.addActionChoices(to, actionChoices)
        from.kind?.let { present { FlatInConnectionsDraftPage.addKind(to, it.ordinal) } }
        FlatInConnectionsDraftPage.addKindChoices(to, kindChoices)
        FlatInConnectionsDraftPage.addText(to, text)
        FlatInConnectionsDraftPage.addWholeDomain(to, from.wholeDomain)
        FlatInConnectionsDraftPage.addCanBeWholeDomain(to, from.canBeWholeDomain)
        from.clearFirst?.let { present { FlatInConnectionsDraftPage.addClearFirst(to, it.ordinal) } }
        from.missing?.let { present { FlatInConnectionsDraftPage.addMissing(to, it.ordinal) } }
        FlatInConnectionsDraftPage.addRule(to, rule)
        FlatInConnectionsDraftPage.addAsksThePerson(to, from.asksThePerson)
        FlatInConnectionsDraftPage.addCanAdd(to, from.canAdd)
        FlatInConnectionsDraftPage.addState(to, state)
        return FlatInConnectionsDraftPage.endInConnectionsDraftPage(to)
    }

    fun inConnectionsActionChoice(from: ActionChoiceOfConnections): Int {
        val id = text(from.id)
        val action = inConnectionsRuleAction(from.action)
        FlatInConnectionsActionChoice.startInConnectionsActionChoice(to)
        FlatInConnectionsActionChoice.addId(to, id)
        FlatInConnectionsActionChoice.addAction(to, action)
        return FlatInConnectionsActionChoice.endInConnectionsActionChoice(to)
    }

    fun inConnectionsRuleSentence(from: RuleSentenceOfConnections): Int {
        val who = inConnectionsWho(from.who)
        val action = inConnectionsRuleAction(from.action)
        val itsTo = from.to?.let { text(it.text) } ?: 0
        val reach = inConnectionsReach(from.reach)
        FlatInConnectionsRuleSentence.startInConnectionsRuleSentence(to)
        FlatInConnectionsRuleSentence.addWho(to, who)
        FlatInConnectionsRuleSentence.addEffect(to, from.effect.ordinal)
        FlatInConnectionsRuleSentence.addAction(to, action)
        FlatInConnectionsRuleSentence.addTo(to, itsTo)
        FlatInConnectionsRuleSentence.addReach(to, reach)
        return FlatInConnectionsRuleSentence.endInConnectionsRuleSentence(to)
    }

    fun inConnectionsOnlyHere(from: OnlyHereOfConnections): Int {
        FlatInConnectionsOnlyHere.startInConnectionsOnlyHere(to)
        from.fromMs?.let { present { FlatInConnectionsOnlyHere.addFromMs(to, it) } }
        FlatInConnectionsOnlyHere.addWasShared(to, from.wasShared)
        return FlatInConnectionsOnlyHere.endInConnectionsOnlyHere(to)
    }

    fun inConnectionsRuleSheet(from: RuleSheetOfConnections): Int {
        val sheet = all.permissions.inPermissionsSheet(from.sheet)
        FlatInConnectionsRuleSheet.startInConnectionsRuleSheet(to)
        FlatInConnectionsRuleSheet.addSheet(to, sheet)
        FlatInConnectionsRuleSheet.addHasChanged(to, from.hasChanged)
        FlatInConnectionsRuleSheet.addTakesATap(to, from.takesATap)
        return FlatInConnectionsRuleSheet.endInConnectionsRuleSheet(to)
    }

    fun inConnectionsRuleSharing(from: RuleSharingOfConnections): Int = when (from) {
        RuleSharingOfConnections.Outdated -> {
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.Outdated)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
        RuleSharingOfConnections.CantConfirm -> {
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.CantConfirm)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
        RuleSharingOfConnections.Adding -> {
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.Adding)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
        RuleSharingOfConnections.AddNotKnown -> {
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.AddNotKnown)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
        RuleSharingOfConnections.Publishing -> {
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.Publishing)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
        RuleSharingOfConnections.Published -> {
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.Published)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
        is RuleSharingOfConnections.NotPublished -> {
            val code = from.code?.let { text(it) } ?: 0
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.NotPublished)
            FlatInConnectionsRuleSharing.addCode(to, code)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
        RuleSharingOfConnections.PublishNotSent -> {
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.PublishNotSent)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
        RuleSharingOfConnections.PublishNotKnown -> {
            FlatInConnectionsRuleSharing.startInConnectionsRuleSharing(to)
            FlatInConnectionsRuleSharing.addVariant(to, FlatInConnectionsRuleSharingVariant.PublishNotKnown)
            FlatInConnectionsRuleSharing.endInConnectionsRuleSharing(to)
        }
    }

    fun inConnectionsUsePage(from: UsePageOfConnections): Int {
        val row = inConnectionsUseRow(from.row)
        val targets = places(from.targets) { inConnectionsUseTarget(it) }
        val byRule = from.byRule?.let { inConnectionsByRule(it) } ?: 0
        val code = from.code?.let { text(it.text) } ?: 0
        FlatInConnectionsUsePage.startInConnectionsUsePage(to)
        FlatInConnectionsUsePage.addRow(to, row)
        FlatInConnectionsUsePage.addTargets(to, targets)
        FlatInConnectionsUsePage.addByRule(to, byRule)
        FlatInConnectionsUsePage.addEnding(to, from.ending.ordinal)
        FlatInConnectionsUsePage.addCode(to, code)
        return FlatInConnectionsUsePage.endInConnectionsUsePage(to)
    }

    fun inConnectionsUseTarget(from: UseTargetOfConnections): Int {
        val value = from.value?.let { text(it.text) } ?: 0
        val byRule = from.byRule?.let { inConnectionsByRule(it) } ?: 0
        FlatInConnectionsUseTarget.startInConnectionsUseTarget(to)
        from.kind?.let { present { FlatInConnectionsUseTarget.addKind(to, it.ordinal) } }
        FlatInConnectionsUseTarget.addValue(to, value)
        FlatInConnectionsUseTarget.addByRule(to, byRule)
        return FlatInConnectionsUseTarget.endInConnectionsUseTarget(to)
    }

    fun inConnectionsByRule(from: ByRuleOfConnections): Int {
        val id = text(from.id)
        val now = from.now?.let { inConnectionsRuleRow(it) } ?: 0
        FlatInConnectionsByRule.startInConnectionsByRule(to)
        FlatInConnectionsByRule.addId(to, id)
        FlatInConnectionsByRule.addNow(to, now)
        return FlatInConnectionsByRule.endInConnectionsByRule(to)
    }
}
