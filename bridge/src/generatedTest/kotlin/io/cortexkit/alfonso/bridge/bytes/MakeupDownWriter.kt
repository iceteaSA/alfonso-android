// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.makeup.Key as KeyOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Line as LineOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Memory as MemoryOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Missing as MissingOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Need as NeedOfMakeup
import io.cortexkit.alfonso.bridge.makeup.NotSaved as NotSavedOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Page as PageOfMakeup
import io.cortexkit.alfonso.bridge.makeup.PersonaChange as PersonaChangeOfMakeup
import io.cortexkit.alfonso.bridge.makeup.PluginNote as PluginNoteOfMakeup
import io.cortexkit.alfonso.bridge.makeup.PluginRow as PluginRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.RefusedAt as RefusedAtOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Remark as RemarkOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Role as RoleOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Row as RowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.RunningFlow as RunningFlowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Said as SaidOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SectionRow as SectionRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SignSheet as SignSheetOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Silent as SilentOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SilentSource as SilentSourceOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SkillRow as SkillRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Source as SourceOfMakeup
import io.cortexkit.alfonso.bridge.makeup.State as StateOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Summary as SummaryOfMakeup
import io.cortexkit.alfonso.bridge.makeup.ToolPage as ToolPageOfMakeup
import io.cortexkit.alfonso.bridge.makeup.ToolRow as ToolRowOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Trouble as TroubleOfMakeup
import io.cortexkit.alfonso.bridge.makeup.WhyNotSaved as WhyNotSavedOfMakeup

/** Each function puts one value into the buffer and returns its place there. */
internal class MakeupDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inMakeupPersonaChange(from: PersonaChangeOfMakeup): Int = when (from) {
        is PersonaChangeOfMakeup.Named -> {
            val current = text(from.current)
            val next = text(from.next)
            FlatInMakeupPersonaChange.startInMakeupPersonaChange(to)
            FlatInMakeupPersonaChange.addVariant(to, FlatInMakeupPersonaChangeVariant.Named)
            FlatInMakeupPersonaChange.addCurrent(to, current)
            FlatInMakeupPersonaChange.addNext(to, next)
            FlatInMakeupPersonaChange.endInMakeupPersonaChange(to)
        }
        is PersonaChangeOfMakeup.Unnamed -> {
            val current = text(from.current)
            FlatInMakeupPersonaChange.startInMakeupPersonaChange(to)
            FlatInMakeupPersonaChange.addVariant(to, FlatInMakeupPersonaChangeVariant.Unnamed)
            FlatInMakeupPersonaChange.addCurrent(to, current)
            FlatInMakeupPersonaChange.endInMakeupPersonaChange(to)
        }
        is PersonaChangeOfMakeup.Version -> {
            val current = text(from.current)
            FlatInMakeupPersonaChange.startInMakeupPersonaChange(to)
            FlatInMakeupPersonaChange.addVariant(to, FlatInMakeupPersonaChangeVariant.Version)
            FlatInMakeupPersonaChange.addCurrent(to, current)
            FlatInMakeupPersonaChange.endInMakeupPersonaChange(to)
        }
    }

    fun inMakeupSummary(from: SummaryOfMakeup): Int {
        FlatInMakeupSummary.startInMakeupSummary(to)
        FlatInMakeupSummary.addTools(to, from.tools)
        FlatInMakeupSummary.addFlows(to, from.flows)
        from.skills?.let { present { FlatInMakeupSummary.addSkills(to, it) } }
        return FlatInMakeupSummary.endInMakeupSummary(to)
    }

    fun inMakeupFrame(from: FrameOfMakeup): Int {
        val tabs = ordinals(from.tabs) { it.ordinal }
        val silent = from.silent?.let { inMakeupSilent(it) } ?: 0
        val refused = from.refused?.let { text(it) } ?: 0
        FlatInMakeupFrame.startInMakeupFrame(to)
        FlatInMakeupFrame.addTabs(to, tabs)
        FlatInMakeupFrame.addPlace(to, from.place.ordinal)
        FlatInMakeupFrame.addSilent(to, silent)
        FlatInMakeupFrame.addRefused(to, refused)
        FlatInMakeupFrame.addIsOpen(to, from.isOpen)
        return FlatInMakeupFrame.endInMakeupFrame(to)
    }

    fun inMakeupSilent(from: SilentOfMakeup): Int {
        FlatInMakeupSilent.startInMakeupSilent(to)
        from.saidAt?.let { present { FlatInMakeupSilent.addSaidAt(to, it) } }
        return FlatInMakeupSilent.endInMakeupSilent(to)
    }

    fun inMakeupPage(from: PageOfMakeup): Int {
        val lines = places(from.lines) { inMakeupLine(it) }
        FlatInMakeupPage.startInMakeupPage(to)
        FlatInMakeupPage.addTab(to, from.tab.ordinal)
        FlatInMakeupPage.addLines(to, lines)
        return FlatInMakeupPage.endInMakeupPage(to)
    }

    fun inMakeupLine(from: LineOfMakeup): Int {
        val key = inMakeupKey(from.key)
        val row = inMakeupRow(from.row)
        FlatInMakeupLine.startInMakeupLine(to)
        FlatInMakeupLine.addKey(to, key)
        FlatInMakeupLine.addRow(to, row)
        return FlatInMakeupLine.endInMakeupLine(to)
    }

    fun inMakeupKey(from: KeyOfMakeup): Int = when (from) {
        is KeyOfMakeup.Group -> {
            val group = inMakeupGroup(from.group)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Group)
            FlatInMakeupKey.addGroup(to, group)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Remark -> {
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Remark)
            FlatInMakeupKey.addNumber(to, from.number)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Source -> {
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Source)
            FlatInMakeupKey.addSourceNumber(to, from.number)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Tool -> {
            val tag = text(from.tag)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Tool)
            FlatInMakeupKey.addTag(to, tag)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Running -> {
            val id = text(from.id)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Running)
            FlatInMakeupKey.addId(to, id)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Flow -> {
            val id = text(from.id)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Flow)
            FlatInMakeupKey.addId(to, id)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Skill -> {
            val id = text(from.id)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Skill)
            FlatInMakeupKey.addId(to, id)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Role -> {
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Role)
            FlatInMakeupKey.addJob(to, from.job.ordinal)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Plugin -> {
            val id = text(from.id)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Plugin)
            FlatInMakeupKey.addId(to, id)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.PluginAgain -> {
            val id = text(from.id)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.PluginAgain)
            FlatInMakeupKey.addId(to, id)
            FlatInMakeupKey.addNth(to, from.nth)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Ability -> {
            val id = text(from.id)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Ability)
            FlatInMakeupKey.addId(to, id)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Section -> {
            val ability = text(from.ability)
            val list = text(from.list)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Section)
            FlatInMakeupKey.addAbility(to, ability)
            FlatInMakeupKey.addList(to, list)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        is KeyOfMakeup.Choice -> {
            val ability = text(from.ability)
            val list = text(from.list)
            val choice = text(from.choice)
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Choice)
            FlatInMakeupKey.addAbility(to, ability)
            FlatInMakeupKey.addList(to, list)
            FlatInMakeupKey.addChoice(to, choice)
            FlatInMakeupKey.endInMakeupKey(to)
        }
        KeyOfMakeup.Memory -> {
            FlatInMakeupKey.startInMakeupKey(to)
            FlatInMakeupKey.addVariant(to, FlatInMakeupKeyVariant.Memory)
            FlatInMakeupKey.endInMakeupKey(to)
        }
    }

    fun inMakeupGroup(from: GroupOfMakeup): Int = when (from) {
        is GroupOfMakeup.Tools -> {
            val need = inMakeupNeed(from.need)
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.Tools)
            FlatInMakeupGroup.addNeed(to, need)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.OtherTools -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.OtherTools)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.Active -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.Active)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.NotActive -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.NotActive)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.ReadyToAdd -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.ReadyToAdd)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        is GroupOfMakeup.Available -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.Available)
            FlatInMakeupGroup.addStarts(to, from.starts.ordinal)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.Skills -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.Skills)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.Workers -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.Workers)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.Plugins -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.Plugins)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.Abilities -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.Abilities)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
        GroupOfMakeup.Memory -> {
            FlatInMakeupGroup.startInMakeupGroup(to)
            FlatInMakeupGroup.addVariant(to, FlatInMakeupGroupVariant.Memory)
            FlatInMakeupGroup.endInMakeupGroup(to)
        }
    }

    fun inMakeupNeed(from: NeedOfMakeup): Int = when (from) {
        NeedOfMakeup.Mandatory -> {
            FlatInMakeupNeed.startInMakeupNeed(to)
            FlatInMakeupNeed.addVariant(to, FlatInMakeupNeedVariant.Mandatory)
            FlatInMakeupNeed.endInMakeupNeed(to)
        }
        NeedOfMakeup.Recommended -> {
            FlatInMakeupNeed.startInMakeupNeed(to)
            FlatInMakeupNeed.addVariant(to, FlatInMakeupNeedVariant.Recommended)
            FlatInMakeupNeed.endInMakeupNeed(to)
        }
        NeedOfMakeup.Optional -> {
            FlatInMakeupNeed.startInMakeupNeed(to)
            FlatInMakeupNeed.addVariant(to, FlatInMakeupNeedVariant.Optional)
            FlatInMakeupNeed.endInMakeupNeed(to)
        }
        is NeedOfMakeup.Other -> {
            val word = text(from.word)
            FlatInMakeupNeed.startInMakeupNeed(to)
            FlatInMakeupNeed.addVariant(to, FlatInMakeupNeedVariant.Other)
            FlatInMakeupNeed.addWord(to, word)
            FlatInMakeupNeed.endInMakeupNeed(to)
        }
    }

    fun inMakeupRow(from: RowOfMakeup): Int = when (from) {
        is RowOfMakeup.Group -> {
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Group)
            from.count?.let { present { FlatInMakeupRow.addCount(to, it) } }
            from.on?.let { present { FlatInMakeupRow.addOn(to, it) } }
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Remark -> {
            val remark = inMakeupRemark(from.remark)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Remark)
            FlatInMakeupRow.addRemark(to, remark)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Source -> {
            val silentSource = inMakeupSilentSource(from.silentSource)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Source)
            FlatInMakeupRow.addSilentSource(to, silentSource)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Tool -> {
            val toolRow = inMakeupToolRow(from.toolRow)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Tool)
            FlatInMakeupRow.addToolRow(to, toolRow)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Running -> {
            val runningFlow = inMakeupRunningFlow(from.runningFlow)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Running)
            FlatInMakeupRow.addRunningFlow(to, runningFlow)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Flow -> {
            val flowRow = inMakeupFlowRow(from.flowRow)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Flow)
            FlatInMakeupRow.addFlowRow(to, flowRow)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Skill -> {
            val skillRow = inMakeupSkillRow(from.skillRow)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Skill)
            FlatInMakeupRow.addSkillRow(to, skillRow)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Role -> {
            val role = inMakeupRole(from.role)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Role)
            FlatInMakeupRow.addRole(to, role)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Plugin -> {
            val pluginRow = inMakeupPluginRow(from.pluginRow)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Plugin)
            FlatInMakeupRow.addPluginRow(to, pluginRow)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Ability -> {
            val abilityRow = inMakeupAbilityRow(from.abilityRow)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Ability)
            FlatInMakeupRow.addAbilityRow(to, abilityRow)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Section -> {
            val sectionRow = inMakeupSectionRow(from.sectionRow)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Section)
            FlatInMakeupRow.addSectionRow(to, sectionRow)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Choice -> {
            val choiceRow = inMakeupChoiceRow(from.choiceRow)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Choice)
            FlatInMakeupRow.addChoiceRow(to, choiceRow)
            FlatInMakeupRow.endInMakeupRow(to)
        }
        is RowOfMakeup.Memory -> {
            val memory = inMakeupMemory(from.memory)
            FlatInMakeupRow.startInMakeupRow(to)
            FlatInMakeupRow.addVariant(to, FlatInMakeupRowVariant.Memory)
            FlatInMakeupRow.addMemory(to, memory)
            FlatInMakeupRow.endInMakeupRow(to)
        }
    }

    fun inMakeupRemark(from: RemarkOfMakeup): Int = when (from) {
        RemarkOfMakeup.Reading -> {
            FlatInMakeupRemark.startInMakeupRemark(to)
            FlatInMakeupRemark.addVariant(to, FlatInMakeupRemarkVariant.Reading)
            FlatInMakeupRemark.endInMakeupRemark(to)
        }
        is RemarkOfMakeup.NotRead -> {
            val trouble = inMakeupTrouble(from.trouble)
            FlatInMakeupRemark.startInMakeupRemark(to)
            FlatInMakeupRemark.addVariant(to, FlatInMakeupRemarkVariant.NotRead)
            FlatInMakeupRemark.addTrouble(to, trouble)
            FlatInMakeupRemark.endInMakeupRemark(to)
        }
        RemarkOfMakeup.Nothing -> {
            FlatInMakeupRemark.startInMakeupRemark(to)
            FlatInMakeupRemark.addVariant(to, FlatInMakeupRemarkVariant.Nothing)
            FlatInMakeupRemark.endInMakeupRemark(to)
        }
        is RemarkOfMakeup.Unreadable -> {
            FlatInMakeupRemark.startInMakeupRemark(to)
            FlatInMakeupRemark.addVariant(to, FlatInMakeupRemarkVariant.Unreadable)
            FlatInMakeupRemark.addNumber(to, from.number)
            FlatInMakeupRemark.endInMakeupRemark(to)
        }
        RemarkOfMakeup.NoSkillsNow -> {
            FlatInMakeupRemark.startInMakeupRemark(to)
            FlatInMakeupRemark.addVariant(to, FlatInMakeupRemarkVariant.NoSkillsNow)
            FlatInMakeupRemark.endInMakeupRemark(to)
        }
        RemarkOfMakeup.FlowsNotShared -> {
            FlatInMakeupRemark.startInMakeupRemark(to)
            FlatInMakeupRemark.addVariant(to, FlatInMakeupRemarkVariant.FlowsNotShared)
            FlatInMakeupRemark.endInMakeupRemark(to)
        }
        RemarkOfMakeup.FlowsAreOld -> {
            FlatInMakeupRemark.startInMakeupRemark(to)
            FlatInMakeupRemark.addVariant(to, FlatInMakeupRemarkVariant.FlowsAreOld)
            FlatInMakeupRemark.endInMakeupRemark(to)
        }
        RemarkOfMakeup.FlowsIncomplete -> {
            FlatInMakeupRemark.startInMakeupRemark(to)
            FlatInMakeupRemark.addVariant(to, FlatInMakeupRemarkVariant.FlowsIncomplete)
            FlatInMakeupRemark.endInMakeupRemark(to)
        }
    }

    fun inMakeupTrouble(from: TroubleOfMakeup): Int = when (from) {
        TroubleOfMakeup.NoAnswer -> {
            FlatInMakeupTrouble.startInMakeupTrouble(to)
            FlatInMakeupTrouble.addVariant(to, FlatInMakeupTroubleVariant.NoAnswer)
            FlatInMakeupTrouble.endInMakeupTrouble(to)
        }
        is TroubleOfMakeup.Refused -> {
            val code = text(from.code)
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInMakeupTrouble.startInMakeupTrouble(to)
            FlatInMakeupTrouble.addVariant(to, FlatInMakeupTroubleVariant.Refused)
            FlatInMakeupTrouble.addCode(to, code)
            FlatInMakeupTrouble.addReason(to, reason)
            FlatInMakeupTrouble.endInMakeupTrouble(to)
        }
        TroubleOfMakeup.Unreadable -> {
            FlatInMakeupTrouble.startInMakeupTrouble(to)
            FlatInMakeupTrouble.addVariant(to, FlatInMakeupTroubleVariant.Unreadable)
            FlatInMakeupTrouble.endInMakeupTrouble(to)
        }
    }

    fun inMakeupSilentSource(from: SilentSourceOfMakeup): Int {
        val kind = text(from.kind)
        val reasonCode = from.reasonCode?.let { text(it) } ?: 0
        val reason = from.reason?.let { text(it) } ?: 0
        FlatInMakeupSilentSource.startInMakeupSilentSource(to)
        FlatInMakeupSilentSource.addKind(to, kind)
        FlatInMakeupSilentSource.addReasonCode(to, reasonCode)
        FlatInMakeupSilentSource.addReason(to, reason)
        return FlatInMakeupSilentSource.endInMakeupSilentSource(to)
    }

    fun inMakeupToolRow(from: ToolRowOfMakeup): Int {
        val name = text(from.name)
        val summary = from.summary?.let { text(it) } ?: 0
        val otherWay = from.otherWay?.let { text(it) } ?: 0
        val state = inMakeupState(from.state)
        val service = from.service?.let { text(it) } ?: 0
        FlatInMakeupToolRow.startInMakeupToolRow(to)
        FlatInMakeupToolRow.addName(to, name)
        FlatInMakeupToolRow.addSummary(to, summary)
        from.checked?.let { present { FlatInMakeupToolRow.addChecked(to, it) } }
        FlatInMakeupToolRow.addIsLocked(to, from.isLocked)
        FlatInMakeupToolRow.addCanChange(to, from.canChange)
        FlatInMakeupToolRow.addIsChanged(to, from.isChanged)
        from.way?.let { present { FlatInMakeupToolRow.addWay(to, it.ordinal) } }
        FlatInMakeupToolRow.addOtherWay(to, otherWay)
        FlatInMakeupToolRow.addState(to, state)
        FlatInMakeupToolRow.addService(to, service)
        return FlatInMakeupToolRow.endInMakeupToolRow(to)
    }

    fun inMakeupState(from: StateOfMakeup): Int = when (from) {
        StateOfMakeup.Fine -> {
            FlatInMakeupState.startInMakeupState(to)
            FlatInMakeupState.addVariant(to, FlatInMakeupStateVariant.Fine)
            FlatInMakeupState.endInMakeupState(to)
        }
        StateOfMakeup.ProviderMissing -> {
            FlatInMakeupState.startInMakeupState(to)
            FlatInMakeupState.addVariant(to, FlatInMakeupStateVariant.ProviderMissing)
            FlatInMakeupState.endInMakeupState(to)
        }
        StateOfMakeup.ProviderDown -> {
            FlatInMakeupState.startInMakeupState(to)
            FlatInMakeupState.addVariant(to, FlatInMakeupStateVariant.ProviderDown)
            FlatInMakeupState.endInMakeupState(to)
        }
        StateOfMakeup.Refused -> {
            FlatInMakeupState.startInMakeupState(to)
            FlatInMakeupState.addVariant(to, FlatInMakeupStateVariant.Refused)
            FlatInMakeupState.endInMakeupState(to)
        }
        StateOfMakeup.CatalogUnavailable -> {
            FlatInMakeupState.startInMakeupState(to)
            FlatInMakeupState.addVariant(to, FlatInMakeupStateVariant.CatalogUnavailable)
            FlatInMakeupState.endInMakeupState(to)
        }
        StateOfMakeup.NeedsSetup -> {
            FlatInMakeupState.startInMakeupState(to)
            FlatInMakeupState.addVariant(to, FlatInMakeupStateVariant.NeedsSetup)
            FlatInMakeupState.endInMakeupState(to)
        }
        is StateOfMakeup.Other -> {
            val word = text(from.word)
            FlatInMakeupState.startInMakeupState(to)
            FlatInMakeupState.addVariant(to, FlatInMakeupStateVariant.Other)
            FlatInMakeupState.addWord(to, word)
            FlatInMakeupState.endInMakeupState(to)
        }
    }

    fun inMakeupRunningFlow(from: RunningFlowOfMakeup): Int {
        val id = text(from.id)
        val name = text(from.name)
        val owner = from.owner?.let { text(it) } ?: 0
        val template = from.template?.let { text(it) } ?: 0
        FlatInMakeupRunningFlow.startInMakeupRunningFlow(to)
        FlatInMakeupRunningFlow.addId(to, id)
        FlatInMakeupRunningFlow.addName(to, name)
        FlatInMakeupRunningFlow.addIsActive(to, from.isActive)
        FlatInMakeupRunningFlow.addOwner(to, owner)
        FlatInMakeupRunningFlow.addTemplate(to, template)
        return FlatInMakeupRunningFlow.endInMakeupRunningFlow(to)
    }

    fun inMakeupFlowRow(from: FlowRowOfMakeup): Int {
        val name = text(from.name)
        val packageIt = from.`package`?.let { text(it) } ?: 0
        val purpose = from.purpose?.let { text(it) } ?: 0
        val need = from.need?.let { inMakeupNeed(it) } ?: 0
        val state = inMakeupState(from.state)
        val module = from.module?.let { text(it) } ?: 0
        val comesWith = from.comesWith?.let { text(it) } ?: 0
        val notSaved = from.notSaved?.let { inMakeupNotSaved(it) } ?: 0
        FlatInMakeupFlowRow.startInMakeupFlowRow(to)
        FlatInMakeupFlowRow.addName(to, name)
        FlatInMakeupFlowRow.addPackageIt(to, packageIt)
        FlatInMakeupFlowRow.addPurpose(to, purpose)
        FlatInMakeupFlowRow.addChecked(to, from.checked)
        FlatInMakeupFlowRow.addIsLocked(to, from.isLocked)
        FlatInMakeupFlowRow.addCanChange(to, from.canChange)
        FlatInMakeupFlowRow.addIsChanged(to, from.isChanged)
        FlatInMakeupFlowRow.addNeed(to, need)
        FlatInMakeupFlowRow.addIsOutside(to, from.isOutside)
        FlatInMakeupFlowRow.addState(to, state)
        FlatInMakeupFlowRow.addModule(to, module)
        FlatInMakeupFlowRow.addComesWith(to, comesWith)
        from.active?.let { present { FlatInMakeupFlowRow.addActive(to, it) } }
        FlatInMakeupFlowRow.addIsBeingSetUp(to, from.isBeingSetUp)
        FlatInMakeupFlowRow.addNotSaved(to, notSaved)
        return FlatInMakeupFlowRow.endInMakeupFlowRow(to)
    }

    fun inMakeupNotSaved(from: NotSavedOfMakeup): Int {
        val code = from.code?.let { text(it) } ?: 0
        val reason = from.reason?.let { text(it) } ?: 0
        val token = from.token?.let { text(it) } ?: 0
        FlatInMakeupNotSaved.startInMakeupNotSaved(to)
        FlatInMakeupNotSaved.addCode(to, code)
        FlatInMakeupNotSaved.addReason(to, reason)
        FlatInMakeupNotSaved.addToken(to, token)
        FlatInMakeupNotSaved.addTurningOn(to, from.turningOn)
        return FlatInMakeupNotSaved.endInMakeupNotSaved(to)
    }

    fun inMakeupSkillRow(from: SkillRowOfMakeup): Int {
        val title = text(from.title)
        val source = inMakeupSource(from.source)
        val offered = ordinals(from.offered) { it.ordinal }
        val confirm = from.confirm?.let { inMakeupConfirm(it) } ?: 0
        val need = from.need?.let { inMakeupNeed(it) } ?: 0
        val reasonCode = from.reasonCode?.let { text(it) } ?: 0
        val reason = from.reason?.let { text(it) } ?: 0
        val list = text(from.list)
        FlatInMakeupSkillRow.startInMakeupSkillRow(to)
        FlatInMakeupSkillRow.addTitle(to, title)
        FlatInMakeupSkillRow.addSource(to, source)
        from.chosen?.let { present { FlatInMakeupSkillRow.addChosen(to, it.ordinal) } }
        FlatInMakeupSkillRow.addOffered(to, offered)
        FlatInMakeupSkillRow.addIsLocked(to, from.isLocked)
        FlatInMakeupSkillRow.addIsUnavailable(to, from.isUnavailable)
        FlatInMakeupSkillRow.addIsChanged(to, from.isChanged)
        from.backTo?.let { present { FlatInMakeupSkillRow.addBackTo(to, it.ordinal) } }
        from.resetsTo?.let { present { FlatInMakeupSkillRow.addResetsTo(to, it.ordinal) } }
        FlatInMakeupSkillRow.addConfirm(to, confirm)
        FlatInMakeupSkillRow.addNeed(to, need)
        FlatInMakeupSkillRow.addIsOverTheLimit(to, from.isOverTheLimit)
        FlatInMakeupSkillRow.addReasonCode(to, reasonCode)
        FlatInMakeupSkillRow.addReason(to, reason)
        FlatInMakeupSkillRow.addNeedsAReason(to, from.needsAReason)
        FlatInMakeupSkillRow.addShortcut(to, from.shortcut.ordinal)
        FlatInMakeupSkillRow.addList(to, list)
        return FlatInMakeupSkillRow.endInMakeupSkillRow(to)
    }

    fun inMakeupSource(from: SourceOfMakeup): Int {
        val kind = text(from.kind)
        val label = text(from.label)
        val reference = from.reference?.let { text(it) } ?: 0
        FlatInMakeupSource.startInMakeupSource(to)
        FlatInMakeupSource.addKind(to, kind)
        FlatInMakeupSource.addLabel(to, label)
        FlatInMakeupSource.addReference(to, reference)
        return FlatInMakeupSource.endInMakeupSource(to)
    }

    fun inMakeupConfirm(from: ConfirmOfMakeup): Int = when (from) {
        is ConfirmOfMakeup.Keep -> {
            FlatInMakeupConfirm.startInMakeupConfirm(to)
            FlatInMakeupConfirm.addVariant(to, FlatInMakeupConfirmVariant.Keep)
            FlatInMakeupConfirm.addUseIt(to, from.use.ordinal)
            FlatInMakeupConfirm.endInMakeupConfirm(to)
        }
        is ConfirmOfMakeup.Use -> {
            FlatInMakeupConfirm.startInMakeupConfirm(to)
            FlatInMakeupConfirm.addVariant(to, FlatInMakeupConfirmVariant.Use)
            FlatInMakeupConfirm.addUseIt(to, from.use.ordinal)
            FlatInMakeupConfirm.endInMakeupConfirm(to)
        }
    }

    fun inMakeupRole(from: RoleOfMakeup): Int {
        val packageIt = from.`package`?.let { pairOfTextAndText(it) } ?: 0
        FlatInMakeupRole.startInMakeupRole(to)
        FlatInMakeupRole.addJob(to, from.job.ordinal)
        FlatInMakeupRole.addFrom(to, from.from.ordinal)
        FlatInMakeupRole.addPackageIt(to, packageIt)
        FlatInMakeupRole.addIsInvalid(to, from.isInvalid)
        return FlatInMakeupRole.endInMakeupRole(to)
    }

    fun inMakeupPluginRow(from: PluginRowOfMakeup): Int {
        val packageIt = text(from.`package`)
        val name = text(from.name)
        val note = from.note?.let { inMakeupPluginNote(it) } ?: 0
        FlatInMakeupPluginRow.startInMakeupPluginRow(to)
        FlatInMakeupPluginRow.addPackageIt(to, packageIt)
        FlatInMakeupPluginRow.addName(to, name)
        from.checked?.let { present { FlatInMakeupPluginRow.addChecked(to, it) } }
        FlatInMakeupPluginRow.addCanChange(to, from.canChange)
        FlatInMakeupPluginRow.addIsChanged(to, from.isChanged)
        FlatInMakeupPluginRow.addIsShared(to, from.isShared)
        FlatInMakeupPluginRow.addOnlyHere(to, from.onlyHere)
        from.problem?.let { present { FlatInMakeupPluginRow.addProblem(to, it.ordinal) } }
        FlatInMakeupPluginRow.addNote(to, note)
        return FlatInMakeupPluginRow.endInMakeupPluginRow(to)
    }

    fun inMakeupPluginNote(from: PluginNoteOfMakeup): Int = when (from) {
        is PluginNoteOfMakeup.NotSaved -> {
            val notSaved = inMakeupNotSaved(from.notSaved)
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.NotSaved)
            FlatInMakeupPluginNote.addNotSaved(to, notSaved)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        PluginNoteOfMakeup.TurningOff -> {
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.TurningOff)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        is PluginNoteOfMakeup.NotOffYet -> {
            val message = from.message?.let { text(it) } ?: 0
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.NotOffYet)
            FlatInMakeupPluginNote.addMessage(to, message)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        PluginNoteOfMakeup.StillOn -> {
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.StillOn)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        PluginNoteOfMakeup.NotKnown -> {
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.NotKnown)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        PluginNoteOfMakeup.HasChanged -> {
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.HasChanged)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        PluginNoteOfMakeup.OnlyHereNow -> {
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.OnlyHereNow)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        PluginNoteOfMakeup.CantConfirm -> {
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.CantConfirm)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        PluginNoteOfMakeup.CannotRevokeAll -> {
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.CannotRevokeAll)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
        PluginNoteOfMakeup.UnclearRevokeTarget -> {
            FlatInMakeupPluginNote.startInMakeupPluginNote(to)
            FlatInMakeupPluginNote.addVariant(to, FlatInMakeupPluginNoteVariant.UnclearRevokeTarget)
            FlatInMakeupPluginNote.endInMakeupPluginNote(to)
        }
    }

    fun inMakeupAbilityRow(from: AbilityRowOfMakeup): Int {
        val id = text(from.id)
        val title = text(from.title)
        val version = text(from.version)
        val unavailable = from.unavailable?.let { text(it) } ?: 0
        val reads = from.reads?.let { places(it, evenIfEmpty = true) { text(it) } } ?: 0
        val note = from.note?.let { inMakeupAbilityNote(it) } ?: 0
        FlatInMakeupAbilityRow.startInMakeupAbilityRow(to)
        FlatInMakeupAbilityRow.addId(to, id)
        FlatInMakeupAbilityRow.addTitle(to, title)
        FlatInMakeupAbilityRow.addVersion(to, version)
        FlatInMakeupAbilityRow.addActs(to, from.acts)
        from.checked?.let { present { FlatInMakeupAbilityRow.addChecked(to, it) } }
        FlatInMakeupAbilityRow.addSavedChanges(to, from.savedChanges)
        from.changes?.let { present { FlatInMakeupAbilityRow.addChanges(to, it) } }
        FlatInMakeupAbilityRow.addCanEditChanges(to, from.canEditChanges)
        FlatInMakeupAbilityRow.addCanChange(to, from.canChange)
        FlatInMakeupAbilityRow.addIsChanged(to, from.isChanged)
        FlatInMakeupAbilityRow.addUnavailable(to, unavailable)
        FlatInMakeupAbilityRow.addReads(to, reads)
        FlatInMakeupAbilityRow.addIsReading(to, from.isReading)
        FlatInMakeupAbilityRow.addIsOpen(to, from.isOpen)
        FlatInMakeupAbilityRow.addCanOpen(to, from.canOpen)
        FlatInMakeupAbilityRow.addNote(to, note)
        return FlatInMakeupAbilityRow.endInMakeupAbilityRow(to)
    }

    fun inMakeupAbilityNote(from: AbilityNoteOfMakeup): Int = when (from) {
        is AbilityNoteOfMakeup.MayStillFinish -> {
            val message = from.message?.let { text(it) } ?: 0
            FlatInMakeupAbilityNote.startInMakeupAbilityNote(to)
            FlatInMakeupAbilityNote.addVariant(to, FlatInMakeupAbilityNoteVariant.MayStillFinish)
            FlatInMakeupAbilityNote.addMessage(to, message)
            FlatInMakeupAbilityNote.endInMakeupAbilityNote(to)
        }
        is AbilityNoteOfMakeup.NotSaved -> {
            val notSaved = inMakeupNotSaved(from.notSaved)
            FlatInMakeupAbilityNote.startInMakeupAbilityNote(to)
            FlatInMakeupAbilityNote.addVariant(to, FlatInMakeupAbilityNoteVariant.NotSaved)
            FlatInMakeupAbilityNote.addNotSaved(to, notSaved)
            FlatInMakeupAbilityNote.endInMakeupAbilityNote(to)
        }
        is AbilityNoteOfMakeup.NotRead -> {
            val trouble = inMakeupTrouble(from.trouble)
            FlatInMakeupAbilityNote.startInMakeupAbilityNote(to)
            FlatInMakeupAbilityNote.addVariant(to, FlatInMakeupAbilityNoteVariant.NotRead)
            FlatInMakeupAbilityNote.addTrouble(to, trouble)
            FlatInMakeupAbilityNote.endInMakeupAbilityNote(to)
        }
        AbilityNoteOfMakeup.ChooseAgain -> {
            FlatInMakeupAbilityNote.startInMakeupAbilityNote(to)
            FlatInMakeupAbilityNote.addVariant(to, FlatInMakeupAbilityNoteVariant.ChooseAgain)
            FlatInMakeupAbilityNote.endInMakeupAbilityNote(to)
        }
        AbilityNoteOfMakeup.ChangesStillOff -> {
            FlatInMakeupAbilityNote.startInMakeupAbilityNote(to)
            FlatInMakeupAbilityNote.addVariant(to, FlatInMakeupAbilityNoteVariant.ChangesStillOff)
            FlatInMakeupAbilityNote.endInMakeupAbilityNote(to)
        }
        AbilityNoteOfMakeup.SaveUnconfirmed -> {
            FlatInMakeupAbilityNote.startInMakeupAbilityNote(to)
            FlatInMakeupAbilityNote.addVariant(to, FlatInMakeupAbilityNoteVariant.SaveUnconfirmed)
            FlatInMakeupAbilityNote.endInMakeupAbilityNote(to)
        }
        AbilityNoteOfMakeup.NotKnown -> {
            FlatInMakeupAbilityNote.startInMakeupAbilityNote(to)
            FlatInMakeupAbilityNote.addVariant(to, FlatInMakeupAbilityNoteVariant.NotKnown)
            FlatInMakeupAbilityNote.endInMakeupAbilityNote(to)
        }
    }

    fun inMakeupSectionRow(from: SectionRowOfMakeup): Int {
        val label = text(from.label)
        val empty = from.empty?.let { text(it) } ?: 0
        FlatInMakeupSectionRow.startInMakeupSectionRow(to)
        FlatInMakeupSectionRow.addLabel(to, label)
        FlatInMakeupSectionRow.addMin(to, from.min)
        FlatInMakeupSectionRow.addMax(to, from.max)
        FlatInMakeupSectionRow.addHasSearch(to, from.hasSearch)
        FlatInMakeupSectionRow.addEmpty(to, empty)
        return FlatInMakeupSectionRow.endInMakeupSectionRow(to)
    }

    fun inMakeupChoiceRow(from: ChoiceRowOfMakeup): Int {
        val label = text(from.label)
        val detail = from.detail?.let { text(it) } ?: 0
        FlatInMakeupChoiceRow.startInMakeupChoiceRow(to)
        FlatInMakeupChoiceRow.addLabel(to, label)
        FlatInMakeupChoiceRow.addDetail(to, detail)
        FlatInMakeupChoiceRow.addIsPicked(to, from.isPicked)
        FlatInMakeupChoiceRow.addIsRound(to, from.isRound)
        return FlatInMakeupChoiceRow.endInMakeupChoiceRow(to)
    }

    fun inMakeupMemory(from: MemoryOfMakeup): Int = when (from) {
        MemoryOfMakeup.NoProject -> {
            FlatInMakeupMemory.startInMakeupMemory(to)
            FlatInMakeupMemory.addVariant(to, FlatInMakeupMemoryVariant.NoProject)
            FlatInMakeupMemory.endInMakeupMemory(to)
        }
        is MemoryOfMakeup.Pack -> {
            val name = text(from.name)
            val version = from.version?.let { text(it) } ?: 0
            FlatInMakeupMemory.startInMakeupMemory(to)
            FlatInMakeupMemory.addVariant(to, FlatInMakeupMemoryVariant.Pack)
            FlatInMakeupMemory.addName(to, name)
            FlatInMakeupMemory.addVersion(to, version)
            FlatInMakeupMemory.endInMakeupMemory(to)
        }
        MemoryOfMakeup.BuiltIn -> {
            FlatInMakeupMemory.startInMakeupMemory(to)
            FlatInMakeupMemory.addVariant(to, FlatInMakeupMemoryVariant.BuiltIn)
            FlatInMakeupMemory.endInMakeupMemory(to)
        }
        MemoryOfMakeup.Unresolved -> {
            FlatInMakeupMemory.startInMakeupMemory(to)
            FlatInMakeupMemory.addVariant(to, FlatInMakeupMemoryVariant.Unresolved)
            FlatInMakeupMemory.endInMakeupMemory(to)
        }
        MemoryOfMakeup.NotInUse -> {
            FlatInMakeupMemory.startInMakeupMemory(to)
            FlatInMakeupMemory.addVariant(to, FlatInMakeupMemoryVariant.NotInUse)
            FlatInMakeupMemory.endInMakeupMemory(to)
        }
        MemoryOfMakeup.NotSaid -> {
            FlatInMakeupMemory.startInMakeupMemory(to)
            FlatInMakeupMemory.addVariant(to, FlatInMakeupMemoryVariant.NotSaid)
            FlatInMakeupMemory.endInMakeupMemory(to)
        }
    }

    fun inMakeupToolPage(from: ToolPageOfMakeup): Int {
        val tag = text(from.tag)
        val row = inMakeupToolRow(from.row)
        val ways = ordinals(from.ways) { it.ordinal }
        val services = places(from.services) { pairOfTextAndBool(it) }
        val tools = places(from.tools) { pairOfTextAndBool(it) }
        val clash = from.clash?.let { inMakeupClash(it) } ?: 0
        FlatInMakeupToolPage.startInMakeupToolPage(to)
        FlatInMakeupToolPage.addTag(to, tag)
        FlatInMakeupToolPage.addRow(to, row)
        FlatInMakeupToolPage.addWays(to, ways)
        from.way?.let { present { FlatInMakeupToolPage.addWay(to, it.ordinal) } }
        FlatInMakeupToolPage.addServices(to, services)
        FlatInMakeupToolPage.addTools(to, tools)
        FlatInMakeupToolPage.addCanChange(to, from.canChange)
        FlatInMakeupToolPage.addClash(to, clash)
        return FlatInMakeupToolPage.endInMakeupToolPage(to)
    }

    fun inMakeupClash(from: ClashOfMakeup): Int {
        val name = text(from.name)
        val tags = places(from.tags) { text(it) }
        val services = places(from.services) { text(it) }
        val titles = places(from.titles) { text(it) }
        FlatInMakeupClash.startInMakeupClash(to)
        FlatInMakeupClash.addName(to, name)
        FlatInMakeupClash.addTags(to, tags)
        FlatInMakeupClash.addServices(to, services)
        FlatInMakeupClash.addTitles(to, titles)
        return FlatInMakeupClash.endInMakeupClash(to)
    }

    fun inMakeupBar(from: BarOfMakeup): Int {
        val hold = from.hold?.let { inMakeupHold(it) } ?: 0
        val said = places(from.said) { inMakeupSaid(it) }
        val cantSave = places(from.cantSave) { inMakeupCantSave(it) }
        FlatInMakeupBar.startInMakeupBar(to)
        FlatInMakeupBar.addChanges(to, from.changes)
        FlatInMakeupBar.addHold(to, hold)
        FlatInMakeupBar.addSaid(to, said)
        FlatInMakeupBar.addCanSave(to, from.canSave)
        FlatInMakeupBar.addCantSave(to, cantSave)
        FlatInMakeupBar.addEndsElsewhere(to, from.endsElsewhere)
        FlatInMakeupBar.addIsSaving(to, from.isSaving)
        FlatInMakeupBar.addNeedsCheck(to, from.needsCheck)
        FlatInMakeupBar.addCanLeave(to, from.canLeave)
        return FlatInMakeupBar.endInMakeupBar(to)
    }

    fun inMakeupHold(from: HoldOfMakeup): Int = when (from) {
        HoldOfMakeup.Silent -> {
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.Silent)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        is HoldOfMakeup.Moved -> {
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.Moved)
            FlatInMakeupHold.addPlace(to, from.place.ordinal)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        HoldOfMakeup.Compares -> {
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.Compares)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        is HoldOfMakeup.WaitsForTools -> {
            val tool = text(from.tool)
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.WaitsForTools)
            FlatInMakeupHold.addTool(to, tool)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        is HoldOfMakeup.Clash -> {
            val clash = inMakeupClash(from.clash)
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.Clash)
            FlatInMakeupHold.addClash(to, clash)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        is HoldOfMakeup.ReadsChoices -> {
            val ability = text(from.ability)
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.ReadsChoices)
            FlatInMakeupHold.addAbility(to, ability)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        is HoldOfMakeup.ChoicesNotRead -> {
            val ability = text(from.ability)
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.ChoicesNotRead)
            FlatInMakeupHold.addAbility(to, ability)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        is HoldOfMakeup.Choose -> {
            val ability = text(from.ability)
            val missing = inMakeupMissing(from.missing)
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.Choose)
            FlatInMakeupHold.addAbility(to, ability)
            FlatInMakeupHold.addMissing(to, missing)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        is HoldOfMakeup.TooManyAbilities -> {
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.TooManyAbilities)
            FlatInMakeupHold.addNumber(to, from.number)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        HoldOfMakeup.NoPlugins -> {
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.NoPlugins)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        HoldOfMakeup.NoAbilities -> {
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.NoAbilities)
            FlatInMakeupHold.endInMakeupHold(to)
        }
        HoldOfMakeup.NotPossible -> {
            FlatInMakeupHold.startInMakeupHold(to)
            FlatInMakeupHold.addVariant(to, FlatInMakeupHoldVariant.NotPossible)
            FlatInMakeupHold.endInMakeupHold(to)
        }
    }

    fun inMakeupMissing(from: MissingOfMakeup): Int {
        val noun = text(from.noun)
        FlatInMakeupMissing.startInMakeupMissing(to)
        FlatInMakeupMissing.addLeast(to, from.least)
        FlatInMakeupMissing.addNoun(to, noun)
        return FlatInMakeupMissing.endInMakeupMissing(to)
    }

    fun inMakeupSaid(from: SaidOfMakeup): Int = when (from) {
        SaidOfMakeup.Saved -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.Saved)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        SaidOfMakeup.Changed -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.Changed)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        SaidOfMakeup.SkillsChanged -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.SkillsChanged)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        SaidOfMakeup.RowLocked -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.RowLocked)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        is SaidOfMakeup.FellOut -> {
            val list = places(from.list) { text(it) }
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.FellOut)
            FlatInMakeupSaid.addList(to, list)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        is SaidOfMakeup.Refused -> {
            val code = text(from.code)
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.Refused)
            FlatInMakeupSaid.addCode(to, code)
            FlatInMakeupSaid.addReason(to, reason)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        SaidOfMakeup.NotSaved -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.NotSaved)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        SaidOfMakeup.NotVerified -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.NotVerified)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        is SaidOfMakeup.AtMost -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.AtMost)
            FlatInMakeupSaid.addMost(to, from.most)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        SaidOfMakeup.BeingSetUp -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.BeingSetUp)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
        SaidOfMakeup.NotKnown -> {
            FlatInMakeupSaid.startInMakeupSaid(to)
            FlatInMakeupSaid.addVariant(to, FlatInMakeupSaidVariant.NotKnown)
            FlatInMakeupSaid.endInMakeupSaid(to)
        }
    }

    fun inMakeupCantSave(from: CantSaveOfMakeup): Int {
        val row = inMakeupKey(from.row)
        val name = text(from.name)
        val why = inMakeupWhyNotSaved(from.why)
        FlatInMakeupCantSave.startInMakeupCantSave(to)
        FlatInMakeupCantSave.addTab(to, from.tab.ordinal)
        FlatInMakeupCantSave.addRow(to, row)
        FlatInMakeupCantSave.addName(to, name)
        FlatInMakeupCantSave.addWhy(to, why)
        return FlatInMakeupCantSave.endInMakeupCantSave(to)
    }

    fun inMakeupWhyNotSaved(from: WhyNotSavedOfMakeup): Int = when (from) {
        WhyNotSavedOfMakeup.NoRevision -> {
            FlatInMakeupWhyNotSaved.startInMakeupWhyNotSaved(to)
            FlatInMakeupWhyNotSaved.addVariant(to, FlatInMakeupWhyNotSavedVariant.NoRevision)
            FlatInMakeupWhyNotSaved.endInMakeupWhyNotSaved(to)
        }
        WhyNotSavedOfMakeup.NotOffered -> {
            FlatInMakeupWhyNotSaved.startInMakeupWhyNotSaved(to)
            FlatInMakeupWhyNotSaved.addVariant(to, FlatInMakeupWhyNotSavedVariant.NotOffered)
            FlatInMakeupWhyNotSaved.endInMakeupWhyNotSaved(to)
        }
        is WhyNotSavedOfMakeup.ProviderDown -> {
            val name = text(from.name)
            FlatInMakeupWhyNotSaved.startInMakeupWhyNotSaved(to)
            FlatInMakeupWhyNotSaved.addVariant(to, FlatInMakeupWhyNotSavedVariant.ProviderDown)
            FlatInMakeupWhyNotSaved.addName(to, name)
            FlatInMakeupWhyNotSaved.endInMakeupWhyNotSaved(to)
        }
    }

    fun inMakeupSignSheet(from: SignSheetOfMakeup): Int {
        val sheet = all.permissions.inPermissionsSheet(from.sheet)
        FlatInMakeupSignSheet.startInMakeupSignSheet(to)
        FlatInMakeupSignSheet.addSheet(to, sheet)
        FlatInMakeupSignSheet.addHasChanged(to, from.hasChanged)
        return FlatInMakeupSignSheet.endInMakeupSignSheet(to)
    }

    fun inMakeupRefusedAt(from: RefusedAtOfMakeup): Int = when (from) {
        RefusedAtOfMakeup.Bar -> {
            FlatInMakeupRefusedAt.startInMakeupRefusedAt(to)
            FlatInMakeupRefusedAt.addVariant(to, FlatInMakeupRefusedAtVariant.Bar)
            FlatInMakeupRefusedAt.endInMakeupRefusedAt(to)
        }
        is RefusedAtOfMakeup.Row -> {
            val key = inMakeupKey(from.key)
            FlatInMakeupRefusedAt.startInMakeupRefusedAt(to)
            FlatInMakeupRefusedAt.addVariant(to, FlatInMakeupRefusedAtVariant.Row)
            FlatInMakeupRefusedAt.addKey(to, key)
            FlatInMakeupRefusedAt.endInMakeupRefusedAt(to)
        }
    }

    private fun pairOfTextAndBool(from: Pair<String, Boolean>): Int {
        val first = text(from.first)
        FlatPairOfTextAndBool.startPairOfTextAndBool(to)
        FlatPairOfTextAndBool.addFirst(to, first)
        FlatPairOfTextAndBool.addSecond(to, from.second)
        return FlatPairOfTextAndBool.endPairOfTextAndBool(to)
    }

    private fun pairOfTextAndText(from: Pair<String, String>): Int {
        val first = text(from.first)
        val second = text(from.second)
        FlatPairOfTextAndText.startPairOfTextAndText(to)
        FlatPairOfTextAndText.addFirst(to, first)
        FlatPairOfTextAndText.addSecond(to, second)
        return FlatPairOfTextAndText.endPairOfTextAndText(to)
    }
}
