// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InMakeupAbilityNote as FlatInMakeupAbilityNote
import io.cortexkit.alfonso.bridge.flat.InMakeupAbilityNoteVariant as FlatInMakeupAbilityNoteVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupAbilityRow as FlatInMakeupAbilityRow
import io.cortexkit.alfonso.bridge.flat.InMakeupBar as FlatInMakeupBar
import io.cortexkit.alfonso.bridge.flat.InMakeupCantSave as FlatInMakeupCantSave
import io.cortexkit.alfonso.bridge.flat.InMakeupChoiceRow as FlatInMakeupChoiceRow
import io.cortexkit.alfonso.bridge.flat.InMakeupClash as FlatInMakeupClash
import io.cortexkit.alfonso.bridge.flat.InMakeupConfirm as FlatInMakeupConfirm
import io.cortexkit.alfonso.bridge.flat.InMakeupConfirmVariant as FlatInMakeupConfirmVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupFlowRow as FlatInMakeupFlowRow
import io.cortexkit.alfonso.bridge.flat.InMakeupFrame as FlatInMakeupFrame
import io.cortexkit.alfonso.bridge.flat.InMakeupGroup as FlatInMakeupGroup
import io.cortexkit.alfonso.bridge.flat.InMakeupGroupVariant as FlatInMakeupGroupVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupHold as FlatInMakeupHold
import io.cortexkit.alfonso.bridge.flat.InMakeupHoldVariant as FlatInMakeupHoldVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupKey as FlatInMakeupKey
import io.cortexkit.alfonso.bridge.flat.InMakeupKeyVariant as FlatInMakeupKeyVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupLine as FlatInMakeupLine
import io.cortexkit.alfonso.bridge.flat.InMakeupMemory as FlatInMakeupMemory
import io.cortexkit.alfonso.bridge.flat.InMakeupMemoryVariant as FlatInMakeupMemoryVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupMissing as FlatInMakeupMissing
import io.cortexkit.alfonso.bridge.flat.InMakeupNeed as FlatInMakeupNeed
import io.cortexkit.alfonso.bridge.flat.InMakeupNeedVariant as FlatInMakeupNeedVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupNotSaved as FlatInMakeupNotSaved
import io.cortexkit.alfonso.bridge.flat.InMakeupPage as FlatInMakeupPage
import io.cortexkit.alfonso.bridge.flat.InMakeupPersonaChange as FlatInMakeupPersonaChange
import io.cortexkit.alfonso.bridge.flat.InMakeupPersonaChangeVariant as FlatInMakeupPersonaChangeVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupPluginNote as FlatInMakeupPluginNote
import io.cortexkit.alfonso.bridge.flat.InMakeupPluginNoteVariant as FlatInMakeupPluginNoteVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupPluginRow as FlatInMakeupPluginRow
import io.cortexkit.alfonso.bridge.flat.InMakeupRefusedAt as FlatInMakeupRefusedAt
import io.cortexkit.alfonso.bridge.flat.InMakeupRefusedAtVariant as FlatInMakeupRefusedAtVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupRemark as FlatInMakeupRemark
import io.cortexkit.alfonso.bridge.flat.InMakeupRemarkVariant as FlatInMakeupRemarkVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupRole as FlatInMakeupRole
import io.cortexkit.alfonso.bridge.flat.InMakeupRow as FlatInMakeupRow
import io.cortexkit.alfonso.bridge.flat.InMakeupRowVariant as FlatInMakeupRowVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupRunningFlow as FlatInMakeupRunningFlow
import io.cortexkit.alfonso.bridge.flat.InMakeupSaid as FlatInMakeupSaid
import io.cortexkit.alfonso.bridge.flat.InMakeupSaidVariant as FlatInMakeupSaidVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupSectionRow as FlatInMakeupSectionRow
import io.cortexkit.alfonso.bridge.flat.InMakeupSignSheet as FlatInMakeupSignSheet
import io.cortexkit.alfonso.bridge.flat.InMakeupSilent as FlatInMakeupSilent
import io.cortexkit.alfonso.bridge.flat.InMakeupSilentSource as FlatInMakeupSilentSource
import io.cortexkit.alfonso.bridge.flat.InMakeupSkillRow as FlatInMakeupSkillRow
import io.cortexkit.alfonso.bridge.flat.InMakeupSource as FlatInMakeupSource
import io.cortexkit.alfonso.bridge.flat.InMakeupState as FlatInMakeupState
import io.cortexkit.alfonso.bridge.flat.InMakeupStateVariant as FlatInMakeupStateVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupSummary as FlatInMakeupSummary
import io.cortexkit.alfonso.bridge.flat.InMakeupToolPage as FlatInMakeupToolPage
import io.cortexkit.alfonso.bridge.flat.InMakeupToolRow as FlatInMakeupToolRow
import io.cortexkit.alfonso.bridge.flat.InMakeupTrouble as FlatInMakeupTrouble
import io.cortexkit.alfonso.bridge.flat.InMakeupTroubleVariant as FlatInMakeupTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupWhyNotSaved as FlatInMakeupWhyNotSaved
import io.cortexkit.alfonso.bridge.flat.InMakeupWhyNotSavedVariant as FlatInMakeupWhyNotSavedVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheet as FlatInPermissionsSheet
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndBool as FlatPairOfTextAndBool
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText
import io.cortexkit.alfonso.bridge.makeup.AbilityNote as AbilityNoteOfMakeup
import io.cortexkit.alfonso.bridge.makeup.AbilityRow as AbilityRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Bar as BarOfMakeup
import io.cortexkit.alfonso.bridge.makeup.CantSave as CantSaveOfMakeup
import io.cortexkit.alfonso.bridge.makeup.ChoiceRow as ChoiceRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Clash as ClashOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Confirm as ConfirmOfMakeup
import io.cortexkit.alfonso.bridge.makeup.FlowRow as FlowRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Frame as FrameOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Group as GroupOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Hold as HoldOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Job as JobOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Key as KeyOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Line as LineOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Memory as MemoryOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Missing as MissingOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Need as NeedOfMakeup
import io.cortexkit.alfonso.bridge.makeup.NotSaved as NotSavedOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Page as PageOfMakeup
import io.cortexkit.alfonso.bridge.makeup.PersonaChange as PersonaChangeOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Place as PlaceOfMakeup
import io.cortexkit.alfonso.bridge.makeup.PluginNote as PluginNoteOfMakeup
import io.cortexkit.alfonso.bridge.makeup.PluginProblem as PluginProblemOfMakeup
import io.cortexkit.alfonso.bridge.makeup.PluginRow as PluginRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.PreviewTab as PreviewTabOfMakeup
import io.cortexkit.alfonso.bridge.makeup.RefusedAt as RefusedAtOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Remark as RemarkOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Role as RoleOfMakeup
import io.cortexkit.alfonso.bridge.makeup.RoleFrom as RoleFromOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Row as RowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.RunningFlow as RunningFlowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Said as SaidOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SectionRow as SectionRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Shortcut as ShortcutOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SignSheet as SignSheetOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Silent as SilentOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SilentSource as SilentSourceOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SkillRow as SkillRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Source as SourceOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Starts as StartsOfMakeup
import io.cortexkit.alfonso.bridge.makeup.State as StateOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Summary as SummaryOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Tab as TabOfMakeup
import io.cortexkit.alfonso.bridge.makeup.ToolPage as ToolPageOfMakeup
import io.cortexkit.alfonso.bridge.makeup.ToolRow as ToolRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Trouble as TroubleOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Use as UseOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Way as WayOfMakeup
import io.cortexkit.alfonso.bridge.makeup.WhyNotSaved as WhyNotSavedOfMakeup

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MakeupReader(private val all: DownReader) {
    private val inMakeupAbilityNoteNotReadTrouble = FlatInMakeupTrouble()
    private val inMakeupAbilityNoteNotSavedNotSaved = FlatInMakeupNotSaved()
    private val inMakeupAbilityRowNote = FlatInMakeupAbilityNote()
    private val inMakeupBarCantSave = FlatInMakeupCantSave()
    private val inMakeupBarHold = FlatInMakeupHold()
    private val inMakeupBarSaid = FlatInMakeupSaid()
    private val inMakeupCantSaveRow = FlatInMakeupKey()
    private val inMakeupCantSaveWhy = FlatInMakeupWhyNotSaved()
    private val inMakeupFlowRowNeed = FlatInMakeupNeed()
    private val inMakeupFlowRowNotSaved = FlatInMakeupNotSaved()
    private val inMakeupFlowRowState = FlatInMakeupState()
    private val inMakeupFrameSilent = FlatInMakeupSilent()
    private val inMakeupGroupToolsNeed = FlatInMakeupNeed()
    private val inMakeupHoldChooseMissing = FlatInMakeupMissing()
    private val inMakeupHoldClashClash = FlatInMakeupClash()
    private val inMakeupKeyGroupGroup = FlatInMakeupGroup()
    private val inMakeupLineKey = FlatInMakeupKey()
    private val inMakeupLineRow = FlatInMakeupRow()
    private val inMakeupPageLines = FlatInMakeupLine()
    private val inMakeupPluginNoteNotSavedNotSaved = FlatInMakeupNotSaved()
    private val inMakeupPluginRowNote = FlatInMakeupPluginNote()
    private val inMakeupRefusedAtRowKey = FlatInMakeupKey()
    private val inMakeupRemarkNotReadTrouble = FlatInMakeupTrouble()
    private val inMakeupRolePackageIt = FlatPairOfTextAndText()
    private val inMakeupRowAbilityAbilityRow = FlatInMakeupAbilityRow()
    private val inMakeupRowChoiceChoiceRow = FlatInMakeupChoiceRow()
    private val inMakeupRowFlowFlowRow = FlatInMakeupFlowRow()
    private val inMakeupRowMemoryMemory = FlatInMakeupMemory()
    private val inMakeupRowPluginPluginRow = FlatInMakeupPluginRow()
    private val inMakeupRowRemarkRemark = FlatInMakeupRemark()
    private val inMakeupRowRoleRole = FlatInMakeupRole()
    private val inMakeupRowRunningRunningFlow = FlatInMakeupRunningFlow()
    private val inMakeupRowSectionSectionRow = FlatInMakeupSectionRow()
    private val inMakeupRowSkillSkillRow = FlatInMakeupSkillRow()
    private val inMakeupRowSourceSilentSource = FlatInMakeupSilentSource()
    private val inMakeupRowToolToolRow = FlatInMakeupToolRow()
    private val inMakeupSignSheetSheet = FlatInPermissionsSheet()
    private val inMakeupSkillRowConfirm = FlatInMakeupConfirm()
    private val inMakeupSkillRowNeed = FlatInMakeupNeed()
    private val inMakeupSkillRowSource = FlatInMakeupSource()
    private val inMakeupToolPageClash = FlatInMakeupClash()
    private val inMakeupToolPageRow = FlatInMakeupToolRow()
    private val inMakeupToolPageServices = FlatPairOfTextAndBool()
    private val inMakeupToolPageTools = FlatPairOfTextAndBool()
    private val inMakeupToolRowState = FlatInMakeupState()

    fun inMakeupPersonaChange(from: FlatInMakeupPersonaChange): PersonaChangeOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupPersonaChangeVariant.Named -> PersonaChangeOfMakeup.Named(current = from.current(), next = from.next())
        FlatInMakeupPersonaChangeVariant.Unnamed -> PersonaChangeOfMakeup.Unnamed(current = from.current())
        FlatInMakeupPersonaChangeVariant.Version -> PersonaChangeOfMakeup.Version(current = from.current())
        else -> throw BadBytes("PersonaChangeOfMakeup $variant")
    }

    fun inMakeupSummary(from: FlatInMakeupSummary): SummaryOfMakeup = SummaryOfMakeup(
        tools = from.tools(),
        flows = from.flows(),
        skills = if (from.hasSkills()) from.skills() else null,
    )

    fun inMakeupFrame(from: FlatInMakeupFrame): FrameOfMakeup = FrameOfMakeup(
        tabs = list(from.tabsLength()) { inMakeupTab(from.tabs(it)) },
        place = inMakeupPlace(from.place()),
        silent = from.silent(inMakeupFrameSilent)?.let { inMakeupSilent(it) },
        refused = from.refused(),
        isOpen = from.isOpen(),
    )

    fun inMakeupTab(number: Int): TabOfMakeup = TabOfMakeup.entries[number]

    fun inMakeupPlace(number: Int): PlaceOfMakeup = PlaceOfMakeup.entries[number]

    fun inMakeupSilent(from: FlatInMakeupSilent): SilentOfMakeup = SilentOfMakeup(
        saidAt = if (from.hasSaidAt()) from.saidAt() else null,
    )

    fun inMakeupPage(from: FlatInMakeupPage): PageOfMakeup = PageOfMakeup(
        tab = inMakeupTab(from.tab()),
        lines = list(from.linesLength()) { inMakeupLine(from.lines(inMakeupPageLines, it)) },
    )

    fun inMakeupLine(from: FlatInMakeupLine): LineOfMakeup = LineOfMakeup(
        key = inMakeupKey(from.key(inMakeupLineKey)),
        row = inMakeupRow(from.row(inMakeupLineRow)),
    )

    fun inMakeupKey(from: FlatInMakeupKey): KeyOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupKeyVariant.Group -> KeyOfMakeup.Group(group = inMakeupGroup(from.group(inMakeupKeyGroupGroup)))
        FlatInMakeupKeyVariant.Remark -> KeyOfMakeup.Remark(number = from.number())
        FlatInMakeupKeyVariant.Source -> KeyOfMakeup.Source(number = from.sourceNumber())
        FlatInMakeupKeyVariant.Tool -> KeyOfMakeup.Tool(tag = from.tag())
        FlatInMakeupKeyVariant.Running -> KeyOfMakeup.Running(id = from.id())
        FlatInMakeupKeyVariant.Flow -> KeyOfMakeup.Flow(id = from.id())
        FlatInMakeupKeyVariant.Skill -> KeyOfMakeup.Skill(id = from.id())
        FlatInMakeupKeyVariant.Role -> KeyOfMakeup.Role(job = inMakeupJob(from.job()))
        FlatInMakeupKeyVariant.Plugin -> KeyOfMakeup.Plugin(id = from.id())
        FlatInMakeupKeyVariant.PluginAgain -> KeyOfMakeup.PluginAgain(id = from.id(), nth = from.nth())
        FlatInMakeupKeyVariant.Ability -> KeyOfMakeup.Ability(id = from.id())
        FlatInMakeupKeyVariant.Section -> KeyOfMakeup.Section(ability = from.ability(), list = from.list())
        FlatInMakeupKeyVariant.Choice -> KeyOfMakeup.Choice(ability = from.ability(), list = from.list(), choice = from.choice())
        FlatInMakeupKeyVariant.Memory -> KeyOfMakeup.Memory
        else -> throw BadBytes("KeyOfMakeup $variant")
    }

    fun inMakeupGroup(from: FlatInMakeupGroup): GroupOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupGroupVariant.Tools -> GroupOfMakeup.Tools(need = inMakeupNeed(from.need(inMakeupGroupToolsNeed)))
        FlatInMakeupGroupVariant.OtherTools -> GroupOfMakeup.OtherTools
        FlatInMakeupGroupVariant.Active -> GroupOfMakeup.Active
        FlatInMakeupGroupVariant.NotActive -> GroupOfMakeup.NotActive
        FlatInMakeupGroupVariant.ReadyToAdd -> GroupOfMakeup.ReadyToAdd
        FlatInMakeupGroupVariant.Available -> GroupOfMakeup.Available(starts = inMakeupStarts(from.starts()))
        FlatInMakeupGroupVariant.Skills -> GroupOfMakeup.Skills
        FlatInMakeupGroupVariant.Workers -> GroupOfMakeup.Workers
        FlatInMakeupGroupVariant.Plugins -> GroupOfMakeup.Plugins
        FlatInMakeupGroupVariant.Abilities -> GroupOfMakeup.Abilities
        FlatInMakeupGroupVariant.Memory -> GroupOfMakeup.Memory
        else -> throw BadBytes("GroupOfMakeup $variant")
    }

    fun inMakeupNeed(from: FlatInMakeupNeed): NeedOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupNeedVariant.Mandatory -> NeedOfMakeup.Mandatory
        FlatInMakeupNeedVariant.Recommended -> NeedOfMakeup.Recommended
        FlatInMakeupNeedVariant.Optional -> NeedOfMakeup.Optional
        FlatInMakeupNeedVariant.Other -> NeedOfMakeup.Other(word = from.word())
        else -> throw BadBytes("NeedOfMakeup $variant")
    }

    fun inMakeupStarts(number: Int): StartsOfMakeup = StartsOfMakeup.entries[number]

    fun inMakeupJob(number: Int): JobOfMakeup = JobOfMakeup.entries[number]

    fun inMakeupRow(from: FlatInMakeupRow): RowOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupRowVariant.Group -> RowOfMakeup.Group(
            count = if (from.hasCount()) from.count() else null,
            on = if (from.hasOn()) from.on() else null,
        )
        FlatInMakeupRowVariant.Remark -> RowOfMakeup.Remark(remark = inMakeupRemark(from.remark(inMakeupRowRemarkRemark)))
        FlatInMakeupRowVariant.Source -> RowOfMakeup.Source(
            silentSource = inMakeupSilentSource(from.silentSource(inMakeupRowSourceSilentSource)),
        )
        FlatInMakeupRowVariant.Tool -> RowOfMakeup.Tool(toolRow = inMakeupToolRow(from.toolRow(inMakeupRowToolToolRow)))
        FlatInMakeupRowVariant.Running -> RowOfMakeup.Running(
            runningFlow = inMakeupRunningFlow(from.runningFlow(inMakeupRowRunningRunningFlow)),
        )
        FlatInMakeupRowVariant.Flow -> RowOfMakeup.Flow(flowRow = inMakeupFlowRow(from.flowRow(inMakeupRowFlowFlowRow)))
        FlatInMakeupRowVariant.Skill -> RowOfMakeup.Skill(skillRow = inMakeupSkillRow(from.skillRow(inMakeupRowSkillSkillRow)))
        FlatInMakeupRowVariant.Role -> RowOfMakeup.Role(role = inMakeupRole(from.role(inMakeupRowRoleRole)))
        FlatInMakeupRowVariant.Plugin -> RowOfMakeup.Plugin(
            pluginRow = inMakeupPluginRow(from.pluginRow(inMakeupRowPluginPluginRow)),
        )
        FlatInMakeupRowVariant.Ability -> RowOfMakeup.Ability(
            abilityRow = inMakeupAbilityRow(from.abilityRow(inMakeupRowAbilityAbilityRow)),
        )
        FlatInMakeupRowVariant.Section -> RowOfMakeup.Section(
            sectionRow = inMakeupSectionRow(from.sectionRow(inMakeupRowSectionSectionRow)),
        )
        FlatInMakeupRowVariant.Choice -> RowOfMakeup.Choice(
            choiceRow = inMakeupChoiceRow(from.choiceRow(inMakeupRowChoiceChoiceRow)),
        )
        FlatInMakeupRowVariant.Memory -> RowOfMakeup.Memory(memory = inMakeupMemory(from.memory(inMakeupRowMemoryMemory)))
        else -> throw BadBytes("RowOfMakeup $variant")
    }

    fun inMakeupRemark(from: FlatInMakeupRemark): RemarkOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupRemarkVariant.Reading -> RemarkOfMakeup.Reading
        FlatInMakeupRemarkVariant.NotRead -> RemarkOfMakeup.NotRead(trouble = inMakeupTrouble(from.trouble(inMakeupRemarkNotReadTrouble)))
        FlatInMakeupRemarkVariant.Nothing -> RemarkOfMakeup.Nothing
        FlatInMakeupRemarkVariant.Unreadable -> RemarkOfMakeup.Unreadable(number = from.number())
        FlatInMakeupRemarkVariant.NoSkillsNow -> RemarkOfMakeup.NoSkillsNow
        FlatInMakeupRemarkVariant.FlowsNotShared -> RemarkOfMakeup.FlowsNotShared
        FlatInMakeupRemarkVariant.FlowsAreOld -> RemarkOfMakeup.FlowsAreOld
        FlatInMakeupRemarkVariant.FlowsIncomplete -> RemarkOfMakeup.FlowsIncomplete
        else -> throw BadBytes("RemarkOfMakeup $variant")
    }

    fun inMakeupTrouble(from: FlatInMakeupTrouble): TroubleOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupTroubleVariant.NoAnswer -> TroubleOfMakeup.NoAnswer
        FlatInMakeupTroubleVariant.Refused -> TroubleOfMakeup.Refused(code = from.code(), reason = from.reason())
        FlatInMakeupTroubleVariant.Unreadable -> TroubleOfMakeup.Unreadable
        else -> throw BadBytes("TroubleOfMakeup $variant")
    }

    fun inMakeupSilentSource(from: FlatInMakeupSilentSource): SilentSourceOfMakeup = SilentSourceOfMakeup(
        kind = from.kind(),
        reasonCode = from.reasonCode(),
        reason = from.reason(),
    )

    fun inMakeupToolRow(from: FlatInMakeupToolRow): ToolRowOfMakeup = ToolRowOfMakeup(
        name = from.name(),
        summary = from.summary(),
        checked = if (from.hasChecked()) from.checked() else null,
        isLocked = from.isLocked(),
        canChange = from.canChange(),
        isChanged = from.isChanged(),
        way = if (from.hasWay()) inMakeupWay(from.way()) else null,
        otherWay = from.otherWay(),
        state = inMakeupState(from.state(inMakeupToolRowState)),
        service = from.service(),
    )

    fun inMakeupWay(number: Int): WayOfMakeup = WayOfMakeup.entries[number]

    fun inMakeupState(from: FlatInMakeupState): StateOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupStateVariant.Fine -> StateOfMakeup.Fine
        FlatInMakeupStateVariant.ProviderMissing -> StateOfMakeup.ProviderMissing
        FlatInMakeupStateVariant.ProviderDown -> StateOfMakeup.ProviderDown
        FlatInMakeupStateVariant.Refused -> StateOfMakeup.Refused
        FlatInMakeupStateVariant.CatalogUnavailable -> StateOfMakeup.CatalogUnavailable
        FlatInMakeupStateVariant.NeedsSetup -> StateOfMakeup.NeedsSetup
        FlatInMakeupStateVariant.Other -> StateOfMakeup.Other(word = from.word())
        else -> throw BadBytes("StateOfMakeup $variant")
    }

    fun inMakeupRunningFlow(from: FlatInMakeupRunningFlow): RunningFlowOfMakeup = RunningFlowOfMakeup(
        id = from.id(),
        name = from.name(),
        isActive = from.isActive(),
        owner = from.owner(),
        template = from.template(),
    )

    fun inMakeupFlowRow(from: FlatInMakeupFlowRow): FlowRowOfMakeup = FlowRowOfMakeup(
        name = from.name(),
        `package` = from.packageIt(),
        purpose = from.purpose(),
        checked = from.checked(),
        isLocked = from.isLocked(),
        canChange = from.canChange(),
        isChanged = from.isChanged(),
        need = from.need(inMakeupFlowRowNeed)?.let { inMakeupNeed(it) },
        isOutside = from.isOutside(),
        state = inMakeupState(from.state(inMakeupFlowRowState)),
        module = from.module(),
        comesWith = from.comesWith(),
        active = if (from.hasActive()) from.active() else null,
        isBeingSetUp = from.isBeingSetUp(),
        notSaved = from.notSaved(inMakeupFlowRowNotSaved)?.let { inMakeupNotSaved(it) },
    )

    fun inMakeupNotSaved(from: FlatInMakeupNotSaved): NotSavedOfMakeup = NotSavedOfMakeup(
        code = from.code(),
        reason = from.reason(),
        token = from.token(),
        turningOn = from.turningOn(),
    )

    fun inMakeupSkillRow(from: FlatInMakeupSkillRow): SkillRowOfMakeup = SkillRowOfMakeup(
        title = from.title(),
        source = inMakeupSource(from.source(inMakeupSkillRowSource)),
        chosen = if (from.hasChosen()) inMakeupUse(from.chosen()) else null,
        offered = list(from.offeredLength()) { inMakeupUse(from.offered(it)) },
        isLocked = from.isLocked(),
        isUnavailable = from.isUnavailable(),
        isChanged = from.isChanged(),
        backTo = if (from.hasBackTo()) inMakeupUse(from.backTo()) else null,
        resetsTo = if (from.hasResetsTo()) inMakeupUse(from.resetsTo()) else null,
        confirm = from.confirm(inMakeupSkillRowConfirm)?.let { inMakeupConfirm(it) },
        need = from.need(inMakeupSkillRowNeed)?.let { inMakeupNeed(it) },
        isOverTheLimit = from.isOverTheLimit(),
        reasonCode = from.reasonCode(),
        reason = from.reason(),
        needsAReason = from.needsAReason(),
        shortcut = inMakeupShortcut(from.shortcut()),
        list = from.list(),
    )

    fun inMakeupSource(from: FlatInMakeupSource): SourceOfMakeup = SourceOfMakeup(
        kind = from.kind(),
        label = from.label(),
        reference = from.reference(),
    )

    fun inMakeupUse(number: Int): UseOfMakeup = UseOfMakeup.entries[number]

    fun inMakeupConfirm(from: FlatInMakeupConfirm): ConfirmOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupConfirmVariant.Keep -> ConfirmOfMakeup.Keep(use = inMakeupUse(from.useIt()))
        FlatInMakeupConfirmVariant.Use -> ConfirmOfMakeup.Use(use = inMakeupUse(from.useIt()))
        else -> throw BadBytes("ConfirmOfMakeup $variant")
    }

    fun inMakeupShortcut(number: Int): ShortcutOfMakeup = ShortcutOfMakeup.entries[number]

    fun inMakeupRole(from: FlatInMakeupRole): RoleOfMakeup = RoleOfMakeup(
        job = inMakeupJob(from.job()),
        from = inMakeupRoleFrom(from.from()),
        `package` = from.packageIt(inMakeupRolePackageIt)?.let { pairOfTextAndText(it) },
        isInvalid = from.isInvalid(),
    )

    fun inMakeupRoleFrom(number: Int): RoleFromOfMakeup = RoleFromOfMakeup.entries[number]

    fun inMakeupPluginRow(from: FlatInMakeupPluginRow): PluginRowOfMakeup = PluginRowOfMakeup(
        `package` = from.packageIt(),
        name = from.name(),
        checked = if (from.hasChecked()) from.checked() else null,
        canChange = from.canChange(),
        isChanged = from.isChanged(),
        isShared = from.isShared(),
        onlyHere = from.onlyHere(),
        problem = if (from.hasProblem()) inMakeupPluginProblem(from.problem()) else null,
        note = from.note(inMakeupPluginRowNote)?.let { inMakeupPluginNote(it) },
    )

    fun inMakeupPluginProblem(number: Int): PluginProblemOfMakeup = PluginProblemOfMakeup.entries[number]

    fun inMakeupPluginNote(from: FlatInMakeupPluginNote): PluginNoteOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupPluginNoteVariant.NotSaved -> PluginNoteOfMakeup.NotSaved(
            notSaved = inMakeupNotSaved(from.notSaved(inMakeupPluginNoteNotSavedNotSaved)),
        )
        FlatInMakeupPluginNoteVariant.TurningOff -> PluginNoteOfMakeup.TurningOff
        FlatInMakeupPluginNoteVariant.NotOffYet -> PluginNoteOfMakeup.NotOffYet(message = from.message())
        FlatInMakeupPluginNoteVariant.StillOn -> PluginNoteOfMakeup.StillOn
        FlatInMakeupPluginNoteVariant.NotKnown -> PluginNoteOfMakeup.NotKnown
        FlatInMakeupPluginNoteVariant.HasChanged -> PluginNoteOfMakeup.HasChanged
        FlatInMakeupPluginNoteVariant.OnlyHereNow -> PluginNoteOfMakeup.OnlyHereNow
        FlatInMakeupPluginNoteVariant.CantConfirm -> PluginNoteOfMakeup.CantConfirm
        FlatInMakeupPluginNoteVariant.CannotRevokeAll -> PluginNoteOfMakeup.CannotRevokeAll
        FlatInMakeupPluginNoteVariant.UnclearRevokeTarget -> PluginNoteOfMakeup.UnclearRevokeTarget
        else -> throw BadBytes("PluginNoteOfMakeup $variant")
    }

    fun inMakeupAbilityRow(from: FlatInMakeupAbilityRow): AbilityRowOfMakeup = AbilityRowOfMakeup(
        id = from.id(),
        title = from.title(),
        version = from.version(),
        acts = from.acts(),
        checked = if (from.hasChecked()) from.checked() else null,
        savedChanges = from.savedChanges(),
        changes = if (from.hasChanges()) from.changes() else null,
        canEditChanges = from.canEditChanges(),
        canChange = from.canChange(),
        isChanged = from.isChanged(),
        unavailable = from.unavailable(),
        reads = if (from.readsVector() == null) null else list(from.readsLength()) { from.reads(it) },
        isReading = from.isReading(),
        isOpen = from.isOpen(),
        canOpen = from.canOpen(),
        note = from.note(inMakeupAbilityRowNote)?.let { inMakeupAbilityNote(it) },
    )

    fun inMakeupAbilityNote(from: FlatInMakeupAbilityNote): AbilityNoteOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupAbilityNoteVariant.MayStillFinish -> AbilityNoteOfMakeup.MayStillFinish(message = from.message())
        FlatInMakeupAbilityNoteVariant.NotSaved -> AbilityNoteOfMakeup.NotSaved(
            notSaved = inMakeupNotSaved(from.notSaved(inMakeupAbilityNoteNotSavedNotSaved)),
        )
        FlatInMakeupAbilityNoteVariant.NotRead -> AbilityNoteOfMakeup.NotRead(
            trouble = inMakeupTrouble(from.trouble(inMakeupAbilityNoteNotReadTrouble)),
        )
        FlatInMakeupAbilityNoteVariant.ChooseAgain -> AbilityNoteOfMakeup.ChooseAgain
        FlatInMakeupAbilityNoteVariant.ChangesStillOff -> AbilityNoteOfMakeup.ChangesStillOff
        FlatInMakeupAbilityNoteVariant.SaveUnconfirmed -> AbilityNoteOfMakeup.SaveUnconfirmed
        FlatInMakeupAbilityNoteVariant.NotKnown -> AbilityNoteOfMakeup.NotKnown
        else -> throw BadBytes("AbilityNoteOfMakeup $variant")
    }

    fun inMakeupSectionRow(from: FlatInMakeupSectionRow): SectionRowOfMakeup = SectionRowOfMakeup(
        label = from.label(),
        min = from.min(),
        max = from.max(),
        hasSearch = from.hasSearch(),
        empty = from.empty(),
    )

    fun inMakeupChoiceRow(from: FlatInMakeupChoiceRow): ChoiceRowOfMakeup = ChoiceRowOfMakeup(
        label = from.label(),
        detail = from.detail(),
        isPicked = from.isPicked(),
        isRound = from.isRound(),
    )

    fun inMakeupMemory(from: FlatInMakeupMemory): MemoryOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupMemoryVariant.NoProject -> MemoryOfMakeup.NoProject
        FlatInMakeupMemoryVariant.Pack -> MemoryOfMakeup.Pack(name = from.name(), version = from.version())
        FlatInMakeupMemoryVariant.BuiltIn -> MemoryOfMakeup.BuiltIn
        FlatInMakeupMemoryVariant.Unresolved -> MemoryOfMakeup.Unresolved
        FlatInMakeupMemoryVariant.NotInUse -> MemoryOfMakeup.NotInUse
        FlatInMakeupMemoryVariant.NotSaid -> MemoryOfMakeup.NotSaid
        else -> throw BadBytes("MemoryOfMakeup $variant")
    }

    fun inMakeupToolPage(from: FlatInMakeupToolPage): ToolPageOfMakeup = ToolPageOfMakeup(
        tag = from.tag(),
        row = inMakeupToolRow(from.row(inMakeupToolPageRow)),
        ways = list(from.waysLength()) { inMakeupWay(from.ways(it)) },
        way = if (from.hasWay()) inMakeupWay(from.way()) else null,
        services = list(from.servicesLength()) { pairOfTextAndBool(from.services(inMakeupToolPageServices, it)) },
        tools = list(from.toolsLength()) { pairOfTextAndBool(from.tools(inMakeupToolPageTools, it)) },
        canChange = from.canChange(),
        clash = from.clash(inMakeupToolPageClash)?.let { inMakeupClash(it) },
    )

    fun inMakeupClash(from: FlatInMakeupClash): ClashOfMakeup = ClashOfMakeup(
        name = from.name(),
        tags = list(from.tagsLength()) { from.tags(it) },
        services = list(from.servicesLength()) { from.services(it) },
        titles = list(from.titlesLength()) { from.titles(it) },
    )

    fun inMakeupBar(from: FlatInMakeupBar): BarOfMakeup = BarOfMakeup(
        changes = from.changes(),
        hold = from.hold(inMakeupBarHold)?.let { inMakeupHold(it) },
        said = list(from.saidLength()) { inMakeupSaid(from.said(inMakeupBarSaid, it)) },
        canSave = from.canSave(),
        cantSave = list(from.cantSaveLength()) { inMakeupCantSave(from.cantSave(inMakeupBarCantSave, it)) },
        endsElsewhere = from.endsElsewhere(),
        isSaving = from.isSaving(),
        needsCheck = from.needsCheck(),
        canLeave = from.canLeave(),
    )

    fun inMakeupHold(from: FlatInMakeupHold): HoldOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupHoldVariant.Silent -> HoldOfMakeup.Silent
        FlatInMakeupHoldVariant.Moved -> HoldOfMakeup.Moved(place = inMakeupPlace(from.place()))
        FlatInMakeupHoldVariant.Compares -> HoldOfMakeup.Compares
        FlatInMakeupHoldVariant.WaitsForTools -> HoldOfMakeup.WaitsForTools(tool = from.tool())
        FlatInMakeupHoldVariant.Clash -> HoldOfMakeup.Clash(clash = inMakeupClash(from.clash(inMakeupHoldClashClash)))
        FlatInMakeupHoldVariant.ReadsChoices -> HoldOfMakeup.ReadsChoices(ability = from.ability())
        FlatInMakeupHoldVariant.ChoicesNotRead -> HoldOfMakeup.ChoicesNotRead(ability = from.ability())
        FlatInMakeupHoldVariant.Choose -> HoldOfMakeup.Choose(
            ability = from.ability(),
            missing = inMakeupMissing(from.missing(inMakeupHoldChooseMissing)),
        )
        FlatInMakeupHoldVariant.TooManyAbilities -> HoldOfMakeup.TooManyAbilities(number = from.number())
        FlatInMakeupHoldVariant.NoPlugins -> HoldOfMakeup.NoPlugins
        FlatInMakeupHoldVariant.NoAbilities -> HoldOfMakeup.NoAbilities
        FlatInMakeupHoldVariant.NotPossible -> HoldOfMakeup.NotPossible
        else -> throw BadBytes("HoldOfMakeup $variant")
    }

    fun inMakeupMissing(from: FlatInMakeupMissing): MissingOfMakeup = MissingOfMakeup(
        least = from.least(),
        noun = from.noun(),
    )

    fun inMakeupSaid(from: FlatInMakeupSaid): SaidOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupSaidVariant.Saved -> SaidOfMakeup.Saved
        FlatInMakeupSaidVariant.Changed -> SaidOfMakeup.Changed
        FlatInMakeupSaidVariant.SkillsChanged -> SaidOfMakeup.SkillsChanged
        FlatInMakeupSaidVariant.RowLocked -> SaidOfMakeup.RowLocked
        FlatInMakeupSaidVariant.FellOut -> SaidOfMakeup.FellOut(list = list(from.listLength()) { from.list(it) })
        FlatInMakeupSaidVariant.Refused -> SaidOfMakeup.Refused(code = from.code(), reason = from.reason())
        FlatInMakeupSaidVariant.NotSaved -> SaidOfMakeup.NotSaved
        FlatInMakeupSaidVariant.NotVerified -> SaidOfMakeup.NotVerified
        FlatInMakeupSaidVariant.AtMost -> SaidOfMakeup.AtMost(most = from.most())
        FlatInMakeupSaidVariant.BeingSetUp -> SaidOfMakeup.BeingSetUp
        FlatInMakeupSaidVariant.NotKnown -> SaidOfMakeup.NotKnown
        else -> throw BadBytes("SaidOfMakeup $variant")
    }

    fun inMakeupCantSave(from: FlatInMakeupCantSave): CantSaveOfMakeup = CantSaveOfMakeup(
        tab = inMakeupTab(from.tab()),
        row = inMakeupKey(from.row(inMakeupCantSaveRow)),
        name = from.name(),
        why = inMakeupWhyNotSaved(from.why(inMakeupCantSaveWhy)),
    )

    fun inMakeupWhyNotSaved(from: FlatInMakeupWhyNotSaved): WhyNotSavedOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupWhyNotSavedVariant.NoRevision -> WhyNotSavedOfMakeup.NoRevision
        FlatInMakeupWhyNotSavedVariant.NotOffered -> WhyNotSavedOfMakeup.NotOffered
        FlatInMakeupWhyNotSavedVariant.ProviderDown -> WhyNotSavedOfMakeup.ProviderDown(name = from.name())
        else -> throw BadBytes("WhyNotSavedOfMakeup $variant")
    }

    fun inMakeupSignSheet(from: FlatInMakeupSignSheet): SignSheetOfMakeup = SignSheetOfMakeup(
        sheet = all.permissions.inPermissionsSheet(from.sheet(inMakeupSignSheetSheet)),
        hasChanged = from.hasChanged(),
    )

    fun inMakeupRefusedAt(from: FlatInMakeupRefusedAt): RefusedAtOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupRefusedAtVariant.Bar -> RefusedAtOfMakeup.Bar
        FlatInMakeupRefusedAtVariant.Row -> RefusedAtOfMakeup.Row(key = inMakeupKey(from.key(inMakeupRefusedAtRowKey)))
        else -> throw BadBytes("RefusedAtOfMakeup $variant")
    }

    fun inMakeupPreviewTab(number: Int): PreviewTabOfMakeup = PreviewTabOfMakeup.entries[number]

    private fun pairOfTextAndBool(from: FlatPairOfTextAndBool) = Pair(from.first(), from.second())

    private fun pairOfTextAndText(from: FlatPairOfTextAndText) = Pair(from.first(), from.second())
}
